// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! Vector indexes: exact (FLAT) k-nearest-neighbour search, ADR-0004
//! (`extenddb@5252eda:docs/adr/0004-vector-search-exact-scan.md`), with the
//! shared build lifecycle of ADR-0005 (`extenddb_storage::vector_lifecycle`).
//! Mirrors storage-sqlite's observable behavior
//! (`crates/storage-sqlite/src/{vector_search.rs,data/vector_index.rs,update_table.rs}`).
//!
//! Storage. A vector index is a GSI-shaped space `<table_id>.<index_id>`
//! registered as `g:<name>` in the table state hash, so the write command
//! maintains it in the same command as the base write (no propagation queue,
//! so no ordering hazard during a backfill and nothing for `notify_active` to
//! wake). Partition = the index's HASH attribute, or one partition with an
//! empty key for an unscoped index; entry = base key -> `p::vector_entry`:
//! the vector packed as f32, then the item without it, projected to the
//! index projection plus the search-schema attributes. The base item stays
//! the source of truth (every write and the backfill derive the entry from
//! it); the packed copy exists because scoring from the decoded item's `L`
//! of `N` cost 78 us per 1024-dimension entry (zstd + 1024 decimal strings),
//! 20 ms per 256-entry page, against 0.45 ms packed
//! (`results/options/module-native/vector/stress-vector.txt`). The partition
//! pre-filter needs a copy keyed by an attribute that is usually not the
//! table key anyway. Items without the vector attribute get no entry.
//!
//! Search. `DDB.VSCAN` scores at most `page_entries(dims)` entries of the one
//! partition per call and answers that page's top-k; the client loops on the
//! cursor and merges (`merge`). So a scoped search reads only its partition,
//! and no call is O(partition).

use std::sync::Arc;
use std::time::Duration;

use extenddb_core::types::{
    AttributeValue, BillingMode, DistanceFunction, IndexStatus, Item, KeySchemaElement, KeyType, Projection,
    ProjectionType, SearchSchemaElementType, TableKeyInfo, UpdateTableInput, VectorIndexDescription, VectorIndexKeyInfo,
    VectorIndexSpecification,
};
use extenddb_storage::error::StorageError;
use extenddb_storage::util::index_arn;
use extenddb_storage::vector_lifecycle::{
    projected_payload, BatchOutcome, VectorIndexBuild, VectorIndexMeta, BACKFILL_BATCH,
};
use extenddb_storage::{BoxedFuture, VectorHit, VectorSearch, VectorSearchEngine, VectorSearchOutput, VectorSearchResult};
use redis::Value;
use xv_ddb_proto::{self as p, IndexDef, Proj};

use super::data::{arr, bytes, NativeData};
use super::meta::{parse_cursor_reply, put_cursor};
use super::table::{key_info, queue_drop, run_versioned, RETRY};
use super::Core;
use crate::cat::Tx;
use crate::meta::{DropJob, TableRecord, VecRec};

/// Components one `DDB.VSCAN` decodes and scores, at most (256 Ki: about 1 ms
/// of f64 arithmetic plus the decimal parsing).
pub const VSCAN_COMPONENT_BUDGET: usize = 256 * 1024;
/// Entry bounds per `DDB.VSCAN` (the module caps at 4096 too).
pub const VSCAN_MIN_ENTRIES: usize = 16;
pub const VSCAN_MAX_ENTRIES: usize = 4096;

/// Components one backfill step (`DDB.BFSTEP`) decodes, at most: the shared
/// driver's batch (`BACKFILL_BATCH`, 500 items) shrunk for wide vectors.
pub const BACKFILL_COMPONENT_BUDGET: usize = 64 * 1024;

pub fn backfill_batch(dims: u32) -> i64 {
    (BACKFILL_COMPONENT_BUDGET / (dims.max(1) as usize)).clamp(16, BACKFILL_BATCH as usize) as i64
}

pub fn page_entries(dims: usize) -> usize {
    (VSCAN_COMPONENT_BUDGET / dims.max(1)).clamp(VSCAN_MIN_ENTRIES, VSCAN_MAX_ENTRIES)
}

fn fn_tag(f: DistanceFunction) -> u8 {
    match f {
        DistanceFunction::Cosine => 0,
        DistanceFunction::Euclidean => 1,
        DistanceFunction::DotProduct => 2,
    }
}

fn hash_attr(d: &VectorIndexDescription) -> Option<String> {
    d.search_schema.iter().flatten().find(|e| e.element_type == SearchSchemaElementType::Hash).map(|e| e.attribute_name.clone())
}

/// The vector indexes' HASH elements as key schemas, so UpdateTable keeps
/// their attribute definitions when it recomputes them for GSI changes.
pub fn hash_key_schemas(rec: &TableRecord) -> Vec<Vec<KeySchemaElement>> {
    rec.desc.vector_indexes.iter().flatten().filter_map(hash_attr).map(|n| vec![KeySchemaElement { attribute_name: n, key_type: KeyType::Hash }]).collect()
}

pub fn vector_space(table_id: &str, index_id: &str) -> String {
    format!("{table_id}.{index_id}")
}

/// The module's definition of a vector index (`g:<name>` in the table state).
pub fn def_bytes(table_id: &str, index_id: &str, d: &VectorIndexDescription) -> Vec<u8> {
    let proj = d.projection.clone().unwrap_or(Projection { projection_type: ProjectionType::KeysOnly, non_key_attributes: None });
    let all = proj.projection_type == ProjectionType::All;
    let mut keep = if proj.projection_type == ProjectionType::Include { proj.non_key_attributes.unwrap_or_default() } else { Vec::new() };
    if !all {
        keep.extend(d.search_schema.iter().flatten().map(|e| e.attribute_name.clone()));
        keep.sort();
        keep.dedup();
    }
    let proj = Proj::Vector { attr: d.vector_attribute.attribute_name.clone(), all, keep };
    let def = IndexDef {
        lsi: false,
        name: d.index_name.clone(),
        space: vector_space(table_id, index_id),
        hash: hash_attr(d).into_iter().collect(),
        range: Vec::new(),
        proj,
    };
    let mut b = Vec::new();
    p::put_index_def(&mut b, &def);
    b
}

pub fn describe(region: &str, account_id: &str, table_name: &str, s: &VectorIndexSpecification, status: IndexStatus, backfilling: Option<bool>) -> VectorIndexDescription {
    VectorIndexDescription {
        index_name: s.index_name.clone(),
        vector_attribute: s.vector_attribute.clone(),
        dimensions: s.dimensions,
        search_schema: s.search_schema_for_storage().map(<[_]>::to_vec),
        distance_function: s.distance_function,
        index_status: status,
        backfilling,
        index_size_bytes: 0,
        item_count: 0,
        index_arn: index_arn(region, account_id, table_name, &s.index_name),
        projection: s.projection.clone(),
    }
}

/// CreateTable: the indexes start with the table's status (ACTIVE with it,
/// storage-sqlite `create_table.rs:505`), no `Backfilling` member. Returns the
/// `g:` state fields.
pub fn plan_create(core: &Core, rec: &mut TableRecord, specs: &[VectorIndexSpecification], status: IndexStatus) -> Vec<(String, Vec<u8>)> {
    let mut fields = Vec::new();
    for s in specs {
        let id = uuid::Uuid::new_v4().to_string();
        let d = describe(&core.region, &rec.account_id, &rec.table_name, s, status, None);
        fields.push((format!("g:{}", s.index_name), def_bytes(&rec.table_id, &id, &d)));
        rec.vectors.push(VecRec { name: s.index_name.clone(), index_id: id });
        rec.desc.vector_indexes.get_or_insert_with(Vec::new).push(d);
    }
    fields
}

/// The table went ACTIVE: indexes created with it go ACTIVE in the same write.
pub fn activate_with_table(rec: &mut TableRecord) {
    for d in rec.desc.vector_indexes.iter_mut().flatten() {
        if d.backfilling.is_none() {
            d.index_status = IndexStatus::Active;
        }
    }
}

pub fn key_infos(rec: &TableRecord) -> Vec<VectorIndexKeyInfo> {
    rec.desc
        .vector_indexes
        .iter()
        .flatten()
        .map(|d| VectorIndexKeyInfo {
            index_name: d.index_name.clone(),
            dimensions: d.dimensions,
            vector_attribute_name: d.vector_attribute.attribute_name.clone(),
            search_schema: d.search_schema.clone().unwrap_or_default(),
            projection: d.projection.clone().unwrap_or(Projection { projection_type: ProjectionType::KeysOnly, non_key_attributes: None }),
        })
        .collect()
}

pub fn index_id(rec: &TableRecord, name: &str) -> Option<String> {
    rec.vectors.iter().find(|v| v.name == name).map(|v| v.index_id.clone())
}

/// Spaces DeleteTable drops.
pub fn spaces(rec: &TableRecord) -> Vec<String> {
    rec.vectors.iter().map(|v| vector_space(&rec.table_id, &v.index_id)).collect()
}

/// DeleteTable refusal while an UpdateTable build is in flight
/// (storage-sqlite `delete_table.rs:186`).
pub fn refuse_delete(rec: &TableRecord) -> Result<(), StorageError> {
    if rec.desc.vector_indexes.iter().flatten().any(|d| d.backfilling.is_some()) {
        return Err(StorageError::IndexesInUse("Cannot delete table while indexes are being created, updated, or deleted.".to_owned()));
    }
    Ok(())
}

/// Checks UpdateTable runs before its other changes (storage-sqlite
/// `update_table.rs:146-200`): billing rules both ways.
pub fn check_billing(rec: &TableRecord, input: &UpdateTableInput) -> Result<(), StorageError> {
    let has = rec.desc.vector_indexes.as_ref().is_some_and(|v| !v.is_empty());
    let has_updates = input.vector_index_updates.as_ref().is_some_and(|u| !u.is_empty());
    if matches!(input.billing_mode, Some(BillingMode::Provisioned)) && has {
        let m = if has_updates { extenddb_core::types::VECTOR_TABLE_REQUIRES_PAY_PER_REQUEST_MODE } else { extenddb_core::types::VECTOR_INDEX_REQUIRES_PAY_PER_REQUEST };
        return Err(StorageError::Validation(m.to_owned()));
    }
    if input.vector_index_updates.as_ref().is_some_and(|u| u.iter().any(|x| x.create.is_some())) {
        let ppr = match input.billing_mode {
            Some(m) => m == BillingMode::PayPerRequest,
            None => rec.billing.as_deref() == Some("PAY_PER_REQUEST"),
        };
        if !ppr {
            return Err(StorageError::Validation(extenddb_core::types::VECTOR_INDEX_REQUIRES_PAY_PER_REQUEST.to_owned()));
        }
    }
    Ok(())
}

/// The vector part of UpdateTable, into `tx` (storage-sqlite
/// `update_table.rs:495-680`). Returns the names of the indexes created
/// (CREATING, `Backfilling: false`), whose builds the caller spawns after commit.
pub fn apply_updates(core: &Core, tx: &mut Tx, rec: &mut TableRecord, input: &UpdateTableInput) -> Result<Vec<String>, StorageError> {
    let Some(updates) = input.vector_index_updates.as_ref().filter(|u| !u.is_empty()) else { return Ok(Vec::new()) };
    let existing = rec.desc.vector_indexes.as_ref().map_or(0, Vec::len) as i64;
    let creates = updates.iter().filter(|u| u.create.is_some()).count() as i64;
    let deletes = updates.iter().filter(|u| u.delete.is_some()).count() as i64;
    if existing + creates - deletes > extenddb_core::types::MAX_VECTOR_INDEXES_PER_TABLE as i64 {
        return Err(StorageError::LimitExceeded(extenddb_core::types::VECTOR_INDEX_COUNT_LIMIT_UPDATE.to_owned()));
    }
    let tst = core.tst_key(&rec.table_id);
    let mut created = Vec::new();
    for u in updates {
        if let Some(c) = &u.create {
            let attr = &c.vector_attribute.attribute_name;
            if let Some(ks) = rec.desc.key_schema.iter().find(|k| &k.attribute_name == attr) {
                let ty = rec.desc.attribute_definitions.iter().find(|a| &a.attribute_name == attr).map_or("S", |a| match a.attribute_type {
                    extenddb_core::types::ScalarAttributeType::S => "S",
                    extenddb_core::types::ScalarAttributeType::N => "N",
                    extenddb_core::types::ScalarAttributeType::B => "B",
                });
                let kt = if ks.key_type == KeyType::Hash { "HASH" } else { "RANGE" };
                return Err(StorageError::Validation(extenddb_core::types::vector_attribute_redefines_key(attr, ty, kt, c.dimensions)));
            }
            if let Some(d) = rec.desc.vector_indexes.iter().flatten().find(|d| &d.vector_attribute.attribute_name == attr && d.dimensions != c.dimensions) {
                return Err(StorageError::Validation(extenddb_core::types::vector_attribute_redefines_vector(attr, d.dimensions, c.dimensions)));
            }
            let taken = rec.desc.global_secondary_indexes.iter().flatten().any(|g| g.index_name == c.index_name)
                || rec.desc.local_secondary_indexes.iter().flatten().any(|l| l.index_name == c.index_name)
                || rec.desc.vector_indexes.iter().flatten().any(|v| v.index_name == c.index_name);
            if taken {
                return Err(StorageError::IndexAlreadyExists(c.index_name.clone()));
            }
            let id = uuid::Uuid::new_v4().to_string();
            let d = describe(&core.region, &rec.account_id, &rec.table_name, c, IndexStatus::Creating, Some(false));
            let def = def_bytes(&rec.table_id, &id, &d);
            let f = format!("g:{}", c.index_name);
            tx.op("HSET", &[tst.as_bytes(), f.as_bytes(), def.as_slice()]);
            rec.vectors.push(VecRec { name: c.index_name.clone(), index_id: id });
            rec.desc.vector_indexes.get_or_insert_with(Vec::new).push(d);
            created.push(c.index_name.clone());
        }
        if let Some(del) = &u.delete {
            let pos = rec.desc.vector_indexes.iter().flatten().position(|d| d.index_name == del.index_name).ok_or_else(|| StorageError::IndexNotFound(del.index_name.clone()))?;
            let d = &rec.desc.vector_indexes.as_ref().expect("present")[pos];
            if d.index_status == IndexStatus::Creating && d.backfilling == Some(false) {
                return Err(StorageError::IndexesInUse(extenddb_core::types::vector_index_delete_in_allocation_phase(&rec.table_name, &del.index_name)));
            }
            if let Some(vs) = rec.desc.vector_indexes.as_mut() {
                vs.remove(pos);
                if vs.is_empty() {
                    rec.desc.vector_indexes = None;
                }
            }
            if let Some(i) = rec.vectors.iter().position(|v| v.name == del.index_name) {
                let v = rec.vectors.remove(i);
                let space = vector_space(&rec.table_id, &v.index_id);
                queue_drop(core, tx, &space, &DropJob { spaces: vec![space.clone()], ..Default::default() });
            }
            let f = format!("g:{}", del.index_name);
            tx.op("HDEL", &[tst.as_str(), f.as_str()]);
        }
    }
    Ok(created)
}

async fn setting_ms(core: &Core, key: &str, default: u64) -> u64 {
    let s = core.settings.read().ok().and_then(|g| g.clone());
    match s {
        Some(s) => s.get_setting(key).await.ok().flatten().and_then(|v| v.parse().ok()).unwrap_or(default),
        None => default,
    }
}

/// Spawn the build of `index_name` (UpdateTable): allocation delay, then
/// `Backfilling: true`, then the shared `complete_build` (storage-sqlite
/// `update_table.rs:930-1015`). A build that dies leaves the index CREATING.
pub fn spawn_build(core: Arc<Core>, account_id: String, table_name: String, index_name: String) {
    tokio::spawn(async move {
        let created_at = tokio::time::Instant::now();
        let batch_delay = Duration::from_millis(setting_ms(&core, extenddb_core::settings_keys::VECTOR_BACKFILL_BATCH_DELAY_MS, 0).await);
        let min_creating = Duration::from_millis(setting_ms(&core, extenddb_core::settings_keys::VECTOR_INDEX_MIN_CREATING_MS, 1_000).await);
        let alloc = Duration::from_millis(setting_ms(&core, extenddb_core::settings_keys::VECTOR_ALLOCATION_PHASE_DELAY_MS, 0).await);
        if !alloc.is_zero() {
            tokio::time::sleep(alloc).await;
        }
        let dims = match core.load(&account_id, &table_name).await {
            Ok(Some((rec, _))) => rec.desc.vector_indexes.iter().flatten().find(|d| d.index_name == index_name).map_or(1, |d| d.dimensions),
            _ => 1,
        };
        let mut ops = NativeVectorBuild { core, account_id, table_name, index_name: index_name.clone() };
        if let Err(e) = ops.set_backfilling().await {
            tracing::error!(index_name = %index_name, "could not mark the vector index as backfilling, leaving it CREATING: {e}");
            return;
        }
        extenddb_storage::vector_lifecycle::complete_build(ops, &index_name, backfill_batch(dims), batch_delay, Some(created_at + min_creating)).await;
    });
}

/// `VectorIndexBuild` on the module: a batch is one `DDB.BFSTEP` (the GSI
/// backfill step) with the index's definition; the cursor is the directory walk position.
pub struct NativeVectorBuild {
    pub core: Arc<Core>,
    pub account_id: String,
    pub table_name: String,
    pub index_name: String,
}

type Cursor = (Vec<u8>, Option<Vec<u8>>);

impl NativeVectorBuild {
    /// Version-checked edit of the table record; `f` false = nothing to write.
    async fn edit(&self, f: impl Fn(&Core, &mut TableRecord, &mut Tx) -> bool) -> Result<(), StorageError> {
        let core = &self.core;
        for _ in 0..16 {
            let Some((mut rec, ver)) = core.load(&self.account_id, &self.table_name).await? else { return Ok(()) };
            let k = core.tbl_key(&self.account_id, &self.table_name);
            let mut tx = core.cat.tx();
            tx.version_is(&k, &ver);
            if !f(core, &mut rec, &mut tx) {
                return Ok(());
            }
            tx.put_json(&k, &rec);
            match run_versioned(core, tx).await {
                Err(StorageError::Transient(m)) if m == RETRY => continue,
                r => return r,
            }
        }
        Err(StorageError::Transient("vector index build: the table changed concurrently".into()))
    }
}

impl VectorIndexBuild for NativeVectorBuild {
    type Cursor = Cursor;

    async fn backfill_batch(&mut self, cursor: Option<Cursor>, limit: i64) -> Result<BatchOutcome<Cursor>, StorageError> {
        let core = &self.core;
        let done = BatchOutcome { written: 0, skipped: 0, fetched: 0, cursor: None };
        let Some((rec, _)) = core.load(&self.account_id, &self.table_name).await? else { return Ok(done) };
        let (Some(d), Some(id)) = (rec.desc.vector_indexes.iter().flatten().find(|d| d.index_name == self.index_name), index_id(&rec, &self.index_name)) else { return Ok(done) };
        let def = def_bytes(&rec.table_id, &id, d);
        let def = p::Rd::new(&def).index_def().map_err(|e| StorageError::Internal(e.to_string()))?;
        let mut s = core.schema(&key_info(&rec)?)?;
        s.indexes = vec![def];
        let mut pl = Vec::new();
        p::put_schema(&mut pl, &s);
        put_cursor(&mut pl, cursor.as_ref());
        p::put_varint(&mut pl, limit.max(1) as u64);
        let v = core.cmd(redis::cmd("DDB.BFSTEP").arg(p::dir_key(&core.prefix, &rec.table_id)).arg(pl)).await?;
        let n = match &v {
            Value::Array(a) => match a.get(3) {
                Some(Value::Int(n)) => *n,
                _ => 0,
            },
            _ => 0,
        };
        let next = parse_cursor_reply(v)?;
        // A short walk before the end still has a cursor: report a full batch so the driver continues.
        let fetched = if next.is_some() { limit.max(n) } else { n };
        Ok(BatchOutcome { written: n as usize, skipped: 0, fetched, cursor: next })
    }

    async fn set_backfilling(&mut self) -> Result<(), StorageError> {
        let name = self.index_name.clone();
        self.edit(move |_, rec, _| match rec.desc.vector_indexes.iter_mut().flatten().find(|d| d.index_name == name) {
            Some(d) if d.index_status == IndexStatus::Creating => {
                d.backfilling = Some(true);
                true
            }
            _ => false,
        })
        .await
    }

    async fn mark_active(&mut self, skipped: usize) -> Result<(), StorageError> {
        let _ = skipped; // Poison rows are skipped at search time; nothing to count here.
        let name = self.index_name.clone();
        self.edit(move |_, rec, _| match rec.desc.vector_indexes.iter_mut().flatten().find(|d| d.index_name == name) {
            Some(d) if d.index_status == IndexStatus::Creating => {
                d.index_status = IndexStatus::Active;
                d.backfilling = None;
                true
            }
            _ => false,
        })
        .await
    }

    /// A fresh index id (new, empty space; the `g:` field points at it) and
    /// the old space queued for the background drop: bounded, idempotent.
    async fn reset_data_table(&mut self) -> Result<(), StorageError> {
        let name = self.index_name.clone();
        self.edit(move |core, rec, tx| {
            let Some(d) = rec.desc.vector_indexes.iter().flatten().find(|d| d.index_name == name).cloned() else { return false };
            let Some(v) = rec.vectors.iter_mut().find(|v| v.name == name) else { return false };
            let old = vector_space(&rec.table_id, &v.index_id);
            v.index_id = uuid::Uuid::new_v4().to_string();
            let def = def_bytes(&rec.table_id, &v.index_id, &d);
            let tst = core.tst_key(&rec.table_id);
            let f = format!("g:{name}");
            tx.op("HSET", &[tst.as_bytes(), f.as_bytes(), def.as_slice()]);
            queue_drop(core, tx, &old, &DropJob { spaces: vec![old.clone()], ..Default::default() });
            true
        })
        .await
    }

    fn notify_active(&mut self) {}
}

/// Merge one page's hits into the running top-k (ties keep the earlier hit).
fn merge(top: &mut Vec<(f64, Vec<u8>)>, k: usize, f: DistanceFunction, page: Vec<(f64, Vec<u8>)>) {
    for (s, raw) in page {
        if top.len() >= k && !f.ranks_before(s, top[k - 1].0) {
            continue;
        }
        let pos = top.iter().position(|(x, _)| f.ranks_before(s, *x)).unwrap_or(top.len());
        top.insert(pos, (s, raw));
        top.truncate(k);
    }
}

fn base_ks(ki: &TableKeyInfo) -> Vec<KeySchemaElement> {
    ki.base_key_schema.clone()
}

impl NativeData {
    async fn search(&self, ki: TableKeyInfo, index_name: String, q: Vec<f32>, top_k: i64, hash: Option<(String, AttributeValue)>, filters: Vec<(String, AttributeValue)>) -> VectorSearchResult {
        let core = &self.0;
        let (rec, _) = core.load_by_id(&ki.table_id).await?.ok_or_else(|| StorageError::IndexNotFound(index_name.clone()))?;
        let d = rec.desc.vector_indexes.iter().flatten().find(|d| d.index_name == index_name).cloned().ok_or_else(|| StorageError::IndexNotFound(index_name.clone()))?;
        let id = index_id(&rec, &index_name).ok_or_else(|| StorageError::IndexNotFound(index_name.clone()))?;
        let dims = d.dimensions as usize;
        if q.len() != dims {
            return Err(StorageError::Validation(format!("query vector has {} dimensions, index expects {dims}", q.len())));
        }
        let hash_name = hash_attr(&d);
        let pk_enc = match (&hash_name, &hash) {
            (Some(n), Some((_, v))) => {
                let mut it = Item::new();
                it.insert(n.clone(), v.clone());
                p::key_tuple(&it, std::slice::from_ref(n)).ok_or_else(|| StorageError::Validation(format!("invalid value for search key {n}")))?
            }
            (None, _) => Vec::new(),
            (Some(n), None) => return Err(StorageError::Validation(format!("vector index {index_name} requires an equality on {n}"))),
        };
        let key = core.pkey(&vector_space(&rec.table_id, &id), &pk_enc);
        let f = d.distance_function;
        let k = usize::try_from(top_k.max(0)).unwrap_or(0);
        let mut qb = Vec::with_capacity(dims * 4);
        for x in &q {
            qb.extend_from_slice(&x.to_le_bytes());
        }
        let mut top: Vec<(f64, Vec<u8>)> = Vec::with_capacity(k + 1);
        let mut cursor: Option<Vec<u8>> = None;
        loop {
            let mut pl = Vec::new();
            p::put_varint(&mut pl, dims as u64);
            pl.push(fn_tag(f));
            p::put_varint(&mut pl, k as u64);
            p::put_varint(&mut pl, page_entries(dims) as u64);
            p::put_varint(&mut pl, filters.len() as u64);
            for (n, v) in &filters {
                p::put_str(&mut pl, n);
                p::put_av(&mut pl, v);
            }
            p::put_opt_bytes(&mut pl, cursor.as_deref());
            p::put_bytes(&mut pl, &qb);
            let mut reply = arr(core.cmd(redis::cmd("DDB.VSCAN").arg(&key).arg(pl)).await?)?.into_iter();
            let next = reply.next().as_ref().and_then(bytes);
            let _examined = reply.next();
            let mut page = Vec::new();
            for h in arr(reply.next().unwrap_or(Value::Nil))? {
                let mut h = arr(h)?.into_iter();
                let (Some(Value::Int(bits)), Some(raw)) = (h.next(), h.next().as_ref().and_then(bytes)) else {
                    return Err(StorageError::Internal("DDB.VSCAN: malformed hit".into()));
                };
                page.push((f64::from_bits(bits as u64), raw));
            }
            merge(&mut top, k, f, page);
            match next {
                Some(c) => cursor = Some(c),
                None => break,
            }
        }
        let meta = VectorIndexMeta {
            index_id: id,
            dimensions: dims,
            vector_attribute_name: d.vector_attribute.attribute_name.clone(),
            projection: d.projection.clone().unwrap_or(Projection { projection_type: ProjectionType::KeysOnly, non_key_attributes: None }),
            hash_attribute_name: hash_name,
            search_schema_attribute_names: d.search_schema.iter().flatten().map(|e| e.attribute_name.clone()).collect(),
        };
        let bks = base_ks(&ki);
        let mut hits = Vec::with_capacity(top.len());
        for (score, raw) in top {
            let ie = |e: p::DecodeError| StorageError::Internal(format!("vector index entry: {e}"));
            let (vb, ib) = p::split_vector_entry(&raw).map_err(ie)?;
            let comps = p::unpack_f32(vb);
            let item = p::decode_item(ib).map_err(ie)?;
            let mut out = projected_payload(&item, &bks, &meta);
            // The narrowed f32 value that was scored, as storage-sqlite returns it.
            out.insert(meta.vector_attribute_name.clone(), extenddb_core::validation::vector_item::vector_attribute(&comps));
            hits.push(VectorHit { item: out, score });
        }
        Ok(VectorSearchOutput { hits, distance_function: f })
    }
}

impl VectorSearchEngine for NativeData {
    fn search_vectors(&self, req: VectorSearch<'_>) -> BoxedFuture<'_, VectorSearchResult> {
        let ki = req.key_info.clone();
        let index_name = req.index_name.to_owned();
        let q = req.query_vector.to_vec();
        let top_k = req.top_k;
        let hash = req.hash_key.map(|(n, v)| (n.to_owned(), v.clone()));
        let filters: Vec<(String, AttributeValue)> = req.filters.iter().map(|(n, v)| ((*n).to_owned(), (*v).clone())).collect();
        Box::pin(async move { self.search(ki, index_name, q, top_k, hash, filters).await })
    }
}

/// Startup repair (storage-sqlite's `reconcile_incomplete_vector_indexes`):
/// an UpdateTable build is a task of the server that took the request, so an
/// index still CREATING when a server starts lost its build; rebuild it with
/// the shared `rebuild_index` (fresh space, backfill, ACTIVE). Several
/// servers on one Valkey would each rebuild it once; a rebuild is idempotent.
pub async fn reconcile(core: Arc<Core>) {
    let members = match core.cat.members(&core.cat.key(&["tblall"])).await {
        Ok(m) => m,
        Err(e) => return tracing::warn!(error = %e, "vector index reconcile: listing tables failed"),
    };
    for m in members {
        let Some((a, n)) = super::table::split_member(&m) else { continue };
        let Ok(Some((rec, _))) = core.load(a, n).await else { continue };
        for d in rec.desc.vector_indexes.iter().flatten().filter(|d| d.index_status == IndexStatus::Creating && d.backfilling.is_some()) {
            let mut ops = NativeVectorBuild { core: core.clone(), account_id: a.to_owned(), table_name: n.to_owned(), index_name: d.index_name.clone() };
            let batch = backfill_batch(d.dimensions);
            tokio::spawn(async move {
                match extenddb_storage::vector_lifecycle::rebuild_index(&mut ops, batch).await {
                    Ok(w) => tracing::info!(index_name = %ops.index_name, vectors_indexed = w, "reconciled incomplete vector index"),
                    Err(e) => tracing::warn!(index_name = %ops.index_name, error = %e, "vector index rebuild failed, still CREATING"),
                }
            });
        }
    }
}
