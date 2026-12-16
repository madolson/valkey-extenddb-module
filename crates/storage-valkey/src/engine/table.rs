// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! TableEngine on the catalog slot. Mirrors storage-sqlite's observable
//! behavior (`extenddb@5252eda:crates/storage-sqlite/src/{create_table,
//! update_table,delete_table,table_engine,table_helpers}.rs`): statuses,
//! errors, ListTables paging, ARNs, the online-index limit, deletion
//! protection, warm throughput records, stream lineage.
//!
//! Differences, on purpose:
//! * A GSI added by UpdateTable is CREATING until the background task's
//!   bounded backfill (`DDB.BFSTEP`) reaches the end, then ACTIVE (RFC-0003
//!   2.4); storage-sqlite builds it inside the UpdateTable call.
//! * DeleteTable drops data in bounded batches in the background
//!   (`DDB.DROPSTEP`); with `control_plane_delay_seconds < 1` the record goes
//!   at once (the name is free, as on storage-sqlite), otherwise it reads
//!   DELETING until the delay passes.
//! * ItemCount and TableSizeBytes are exact: counters kept by the module.

use extenddb_core::types::{
    AttributeDefinition, BillingMode, BillingModeSummary, CreateTableInput, DeleteTableInput, DescribeTableInput,
    GsiDescription, IndexInfo, IndexStatus, IndexType, KeySchemaElement, KeyType, ListTablesInput, ListTablesOutput, LsiDescription,
    Projection, ProjectionType, ProvisionedThroughputDescription, SseDescription, SseType, StreamSpecification,
    StreamViewType, TableDescription, TableKeyInfo, TableStatus, UpdateTableInput,
};
use extenddb_storage::error::StorageError;
use extenddb_storage::stream_lineage::{self, ShardRow, StreamChange, TableStreamRow};
use extenddb_storage::util::{
    building_refuses, effective_attribute_definitions, index_arn, parse_warm_throughput_record, stream_arn, table_arn,
    warm_throughput_record_for_create, warm_throughput_record_for_update, warm_throughput_record_json,
};
use extenddb_storage::TableEngine;
use futures::future::BoxFuture;
use std::sync::Arc;
use xv_ddb_proto::{self as p, IndexDef, Proj};

use super::{now_ms, Core};
use crate::cat::{CatError, Tx};
use crate::errors::map_cat;
use crate::meta::{self, DropJob, IndexRec, ShardRec, TableRecord};

pub struct NativeTable(pub Arc<Core>);

/// Starting sequence number of a shard: the full module-native width.
pub fn zero_seq() -> String {
    "0".repeat(p::SEQ_WIDTH)
}

pub fn member(account_id: &str, table_name: &str) -> String {
    format!("{account_id}:{table_name}")
}

pub fn split_member(m: &str) -> Option<(&str, &str)> {
    m.split_once(':')
}

impl Core {
    pub fn tbl_key(&self, account_id: &str, table_name: &str) -> String {
        meta::table_key(&self.cat, account_id, table_name)
    }
    pub fn tst_key(&self, table_id: &str) -> String {
        String::from_utf8_lossy(&p::table_state_key(&self.prefix, table_id)).into_owned()
    }
    pub fn tag_key(&self, arn: &str) -> String {
        self.cat.key(&["tag", arn])
    }

    pub async fn load(&self, account_id: &str, table_name: &str) -> Result<Option<(TableRecord, String)>, StorageError> {
        self.cat.get_json(&self.tbl_key(account_id, table_name)).await.map_err(map_cat)
    }

    /// One round trip (`DDB.CDEREF tblid:<id> tbl: a n`): ExtendDB calls this on every GSI
    /// Query (`index_info_by_table_id`), and under appendfsync always each round trip waits
    /// for an event-loop fsync (results/options/module-native-r4/gsi-profile/).
    pub async fn load_by_id(&self, table_id: &str) -> Result<Option<(TableRecord, String)>, StorageError> {
        let ptr = meta::table_id_key(&self.cat, table_id);
        let r: crate::cat::Rec = self
            .client
            .query_at(redis::cmd("DDB.CDEREF").arg(&ptr).arg(self.cat.key(&["tbl", ""])).arg("a").arg("n"), ptr.as_bytes())
            .await
            .map_err(crate::errors::map_redis)?;
        if r.is_empty() {
            return Ok(None);
        }
        let got = crate::cat::parse_rec::<TableRecord>(&r).map_err(map_cat)?;
        Ok(Some(got).filter(|(rec, _)| rec.table_id == table_id))
    }

    /// `(item count, size bytes)` from the table state.
    pub async fn counters(&self, table_id: &str) -> Result<(i64, i64), StorageError> {
        let v: Vec<Option<i64>> = self
            .client
            .query(redis::cmd("HMGET").arg(self.tst_key(table_id)).arg("n").arg("b"))
            .await
            .map_err(crate::errors::map_redis)?;
        Ok((v.first().copied().flatten().unwrap_or(0).max(0), v.get(1).copied().flatten().unwrap_or(0).max(0)))
    }

    /// The description as DescribeTable answers it.
    pub async fn describe(&self, rec: &TableRecord) -> Result<TableDescription, StorageError> {
        let (n, b) = self.counters(&rec.table_id).await?;
        Ok(described(rec, n, b))
    }

    /// Queue background work on a table (transition, backfill).
    pub fn queue(&self, tx: &mut Tx, rec: &TableRecord) {
        tx.zadd(&self.cat.key(&["tbljob"]), &member(&rec.account_id, &rec.table_name));
    }
}

/// `rec.desc` with the parts it does not serialize put back.
pub fn described(rec: &TableRecord, item_count: i64, size_bytes: i64) -> TableDescription {
    let mut d = rec.desc.clone();
    d.item_count = item_count;
    d.table_size_bytes = size_bytes;
    d.warm_throughput_record = parse_warm_throughput_record(rec.warm.as_deref());
    if let Some(gs) = d.global_secondary_indexes.as_mut() {
        for g in gs {
            g.warm_throughput_record = parse_warm_throughput_record(rec.indexes.iter().find(|i| i.name == g.index_name).and_then(|i| i.warm.as_deref()));
        }
    }
    d.billing_mode_summary = (rec.billing.as_deref() == Some("PAY_PER_REQUEST")).then(|| BillingModeSummary {
        billing_mode: BillingMode::PayPerRequest,
        last_update_to_pay_per_request_date_time: Some(d.creation_date_time),
    });
    d
}

pub fn index_id(rec: &TableRecord, name: &str) -> Option<String> {
    rec.indexes.iter().find(|i| i.name == name).map(|i| i.index_id.clone())
}

fn names(ks: &[KeySchemaElement], t: KeyType) -> Vec<String> {
    ks.iter().filter(|k| k.key_type == t).map(|k| k.attribute_name.clone()).collect()
}

/// The module's definition of a GSI (`g:<name>` in the table state).
pub fn gsi_def_bytes(table_id: &str, index_id: &str, name: &str, ks: &[KeySchemaElement], proj: &Projection) -> Vec<u8> {
    let d = IndexDef {
        lsi: false,
        name: name.to_owned(),
        space: format!("{table_id}.{index_id}"),
        hash: names(ks, KeyType::Hash),
        range: names(ks, KeyType::Range),
        proj: match proj.projection_type {
            ProjectionType::All => Proj::All,
            ProjectionType::KeysOnly => Proj::KeysOnly,
            ProjectionType::Include => Proj::Include(proj.non_key_attributes.clone().unwrap_or_default()),
        },
    };
    let mut b = Vec::new();
    p::put_index_def(&mut b, &d);
    b
}

pub fn shard_rows(rec: &TableRecord) -> Vec<ShardRow> {
    rec.shards
        .iter()
        .map(|s| ShardRow {
            table_id: rec.table_id.clone(),
            shard_id: s.shard_id.clone(),
            parent_shard_id: s.parent.clone(),
            starting_sequence_number: s.start.clone(),
            ending_sequence_number: s.end.clone(),
        })
        .collect()
}

pub fn stream_row(rec: &TableRecord) -> TableStreamRow {
    TableStreamRow {
        table_name: rec.table_name.clone(),
        table_id: rec.table_id.clone(),
        table_status: status_str(&rec.desc.table_status).to_owned(),
        stream_label: rec.desc.latest_stream_label.clone(),
        stream_specification: rec.desc.stream_specification.clone(),
    }
}

pub fn status_str(s: &TableStatus) -> &'static str {
    match s {
        TableStatus::Active => "ACTIVE",
        TableStatus::Creating => "CREATING",
        TableStatus::Deleting => "DELETING",
        TableStatus::Updating => "UPDATING",
        #[allow(unreachable_patterns)]
        _ => "ACTIVE",
    }
}

fn view_digit(v: StreamViewType) -> &'static str {
    match v {
        StreamViewType::KeysOnly => "0",
        StreamViewType::NewImage => "1",
        StreamViewType::OldImage => "2",
        StreamViewType::NewAndOldImages => "3",
    }
}

/// A new stream on `rec`: label, four shards, the record's stream fields, and
/// the table state's `sv`/`sh` in `tx`.
fn open_stream(core: &Core, tx: &mut Tx, rec: &mut TableRecord, view: StreamViewType) -> Result<(), StorageError> {
    let label = stream_lineage::next_stream_label(rec.desc.latest_stream_label.as_deref());
    let mut ids = Vec::new();
    for i in 0..stream_lineage::SHARDS_PER_STREAM {
        let id = stream_lineage::shard_id(&rec.table_id, &label, view, i)?;
        rec.shards.push(ShardRec { shard_id: id.clone(), parent: None, start: zero_seq(), end: None });
        ids.push(id);
    }
    rec.desc.latest_stream_arn = Some(stream_arn(&core.region, &rec.account_id, &rec.table_name, &label));
    rec.desc.latest_stream_label = Some(label);
    let sh = ids.join(",");
    tx.hset(&core.tst_key(&rec.table_id), &[("sv", view_digit(view)), ("sh", sh.as_str())]);
    Ok(())
}

/// Close every open shard: `EndingSequenceNumber` = the shard log's last
/// number, or its starting number when empty (storage-sqlite's
/// `close_stream_shards`). Reads the logs; the caller has already stopped
/// new records (removed `sv`/`sh`) or does so in the same write.
async fn close_shards(core: &Core, rec: &mut TableRecord) -> Result<(), StorageError> {
    for s in rec.shards.iter_mut().filter(|s| s.end.is_none()) {
        let v: Option<String> = core
            .client
            .query(redis::cmd("DDB.SLAST").arg(p::log_key(&core.prefix, &s.shard_id)))
            .await
            .map_err(crate::errors::map_redis)?;
        s.end = Some(v.unwrap_or_else(|| s.start.clone()));
    }
    Ok(())
}

/// Ops that remove a table's catalog entries now and queue its data for the
/// background drop (keyed by table id, so the name is free at once).
pub fn removal_ops(core: &Core, tx: &mut Tx, rec: &TableRecord) {
    let (a, n) = (&rec.account_id, &rec.table_name);
    tx.del(&core.tbl_key(a, n));
    tx.zrem(&meta::tables_index(&core.cat, a), n);
    let m = member(a, n);
    for z in ["tblall", "tbljob", "ttltbls"] {
        tx.zrem(&core.cat.key(&[z]), &m);
    }
    tx.del(&meta::table_id_key(&core.cat, &rec.table_id));
    tx.del(&core.tst_key(&rec.table_id));
    tx.del(&core.tag_key(&rec.desc.table_arn));
    let mut job = DropJob { spaces: vec![rec.table_id.clone()], ..Default::default() };
    for i in rec.indexes.iter().filter(|i| i.gsi) {
        job.spaces.push(format!("{}.{}", rec.table_id, i.index_id));
    }
    job.spaces.extend(super::vector::spaces(rec));
    job.keys.push(p::ttl_key(&core.prefix, &rec.table_id));
    job.keys.push(p::index_registry_key(&core.prefix, &rec.table_id));
    job.logs = rec.shards.iter().map(|s| p::log_key(&core.prefix, &s.shard_id)).collect();
    if p::table_slot() {
        // Cluster layout: the state hash is deleted by a second command after
        // this one (`Cat::run`); the drop job deletes it again after a crash in between.
        job.keys.push(core.tst_key(&rec.table_id).into_bytes());
        let (e, q) = p::epoch_keys(Some(&rec.table_id));
        job.keys.extend([e, q, p::streams_dir_key(&core.prefix, &rec.table_id), p::restore_shadow_key(&core.prefix, &rec.table_id)]);
    }
    queue_drop(core, tx, &rec.table_id, &job);
}

pub fn queue_drop(core: &Core, tx: &mut Tx, id: &str, job: &DropJob) {
    tx.put_json(&core.cat.key(&["drop", id]), job);
    tx.zadd(&core.cat.key(&["drops"]), id);
}

pub fn key_info(rec: &TableRecord) -> Result<TableKeyInfo, StorageError> {
    let d = &rec.desc;
    let info = |name: &str, ks: &[KeySchemaElement], proj: &Projection, t: IndexType| IndexInfo {
        index_name: name.to_owned(),
        index_id: index_id(rec, name).unwrap_or_default(),
        index_type: t,
        key_schema: ks.to_vec(),
        projection: proj.clone(),
    };
    let gsis: Vec<IndexInfo> = d.global_secondary_indexes.iter().flatten().map(|g| info(&g.index_name, &g.key_schema, &g.projection, IndexType::Gsi)).collect();
    let lsis: Vec<IndexInfo> = d.local_secondary_indexes.iter().flatten().map(|l| info(&l.index_name, &l.key_schema, &l.projection, IndexType::Lsi)).collect();
    let ki = TableKeyInfo {
        table_name: rec.table_name.clone(),
        account_id: rec.account_id.clone(),
        table_id: rec.table_id.clone(),
        key_schema: d.key_schema.clone(),
        base_key_schema: d.key_schema.clone(),
        attribute_definitions: d.attribute_definitions.clone(),
        has_lsi: !lsis.is_empty(),
        global_secondary_indexes: gsis,
        local_secondary_indexes: lsis,
        stream_specification: d.stream_specification.clone(),
        vector_indexes: super::vector::key_infos(rec),
    };
    ki.validate_sort_key_definitions().map_err(StorageError::Internal)?;
    Ok(ki)
}

fn zero_pt() -> ProvisionedThroughputDescription {
    ProvisionedThroughputDescription { read_capacity_units: 0, write_capacity_units: 0, number_of_decreases_today: 0, last_increase_date_time: None, last_decrease_date_time: None }
}

impl NativeTable {
    /// CreateTable. `defer_active`: CREATING with no scheduled transition (a
    /// restore target; the restore flips it ACTIVE itself).
    pub async fn create(&self, account_id: &str, input: CreateTableInput, defer_active: bool) -> Result<TableDescription, StorageError> {
        let core = &self.0;
        let name = input.table_name.clone();
        let (rec, tx) = self.plan_create(account_id, input, defer_active).await?;
        let transition = rec.transition_at_ms;
        match core.cat.run(tx).await {
            Ok(_) => {}
            Err(CatError::Cond(0)) => return Err(StorageError::TableAlreadyExists(name)),
            // storage-sqlite: the tables row's account foreign key fails, an internal error.
            Err(CatError::Cond(1)) => return Err(StorageError::Internal(format!("account {account_id} does not exist (FOREIGN KEY constraint failed)"))),
            Err(e) => return Err(map_cat(e)),
        }
        if transition.is_some() {
            core.notify.notify_one();
        }
        Ok(described(&rec, 0, 0))
    }

    /// The record CreateTable writes and the write that creates it (its
    /// condition 0: the name is free), not run: a restore's registration
    /// adds its own conditions and records to the same `DDB.CX`.
    pub async fn plan_create(&self, account_id: &str, input: CreateTableInput, defer_active: bool) -> Result<(TableRecord, Tx), StorageError> {
        let core = &self.0;
        let input = stream_lineage::without_disabled_specification(input);
        let table_id = uuid::Uuid::new_v4().to_string();
        let arn = table_arn(&core.region, account_id, &input.table_name);
        let billing = input.billing_mode.unwrap_or(BillingMode::Provisioned);
        let delay = core.control_plane_delay_secs().await;
        let warm = warm_throughput_record_for_create(input.warm_throughput.as_ref(), delay);
        let now = now_ms();
        let creation = (now / 1000) as f64;
        let (status, transition) = if defer_active {
            (TableStatus::Creating, None)
        } else if delay <= 0.0 {
            (TableStatus::Active, None)
        } else {
            (TableStatus::Creating, Some(now + (delay * 1000.0) as i64))
        };
        let mut indexes = Vec::new();
        let gsis = input.global_secondary_indexes.as_ref().map(|gs| {
            gs.iter()
                .map(|g| {
                    let w = warm_throughput_record_for_create(g.warm_throughput.as_ref(), delay);
                    indexes.push(IndexRec {
                        name: g.index_name.clone(),
                        index_id: uuid::Uuid::new_v4().to_string(),
                        gsi: true,
                        warm: w.as_ref().and_then(|w| warm_throughput_record_json(w).ok()),
                        cursor: None,
                    });
                    GsiDescription {
                        index_name: g.index_name.clone(),
                        key_schema: g.key_schema.clone(),
                        projection: g.projection.clone(),
                        index_status: "ACTIVE".to_owned(),
                        provisioned_throughput: Some(ProvisionedThroughputDescription {
                            read_capacity_units: g.provisioned_throughput.as_ref().map_or(0, |pt| pt.read_capacity_units),
                            write_capacity_units: g.provisioned_throughput.as_ref().map_or(0, |pt| pt.write_capacity_units),
                            ..zero_pt()
                        }),
                        index_size_bytes: 0,
                        item_count: 0,
                        index_arn: index_arn(&core.region, account_id, &input.table_name, &g.index_name),
                        warm_throughput: None,
                        warm_throughput_record: w,
                    }
                })
                .collect::<Vec<_>>()
        });
        let lsis = input.local_secondary_indexes.as_ref().map(|ls| {
            ls.iter()
                .map(|l| {
                    indexes.push(IndexRec { name: l.index_name.clone(), index_id: uuid::Uuid::new_v4().to_string(), gsi: false, warm: None, cursor: None });
                    LsiDescription {
                        index_name: l.index_name.clone(),
                        key_schema: l.key_schema.clone(),
                        projection: l.projection.clone(),
                        index_size_bytes: 0,
                        item_count: 0,
                        index_arn: index_arn(&core.region, account_id, &input.table_name, &l.index_name),
                    }
                })
                .collect::<Vec<_>>()
        });
        let (rcu, wcu) = input.provisioned_throughput.as_ref().map_or((0, 0), |pt| (pt.read_capacity_units, pt.write_capacity_units));
        let sse_description = input.sse_specification.as_ref().and_then(|spec| {
            spec.get("Enabled").and_then(serde_json::Value::as_bool).unwrap_or(false).then(|| SseDescription {
                status: "ENABLED".to_owned(),
                sse_type: Some(SseType::KMS),
                kms_master_key_arn: Some(format!("arn:aws:kms:{}:{}:key/default", core.region, account_id)),
            })
        });
        let desc = TableDescription {
            table_name: input.table_name.clone(),
            key_schema: input.key_schema.clone(),
            attribute_definitions: input.attribute_definitions.clone(),
            table_status: status,
            creation_date_time: creation,
            table_arn: arn.clone(),
            table_id: table_id.clone(),
            provisioned_throughput: ProvisionedThroughputDescription { read_capacity_units: rcu, write_capacity_units: wcu, ..zero_pt() },
            global_secondary_indexes: gsis,
            local_secondary_indexes: lsis,
            stream_specification: input.stream_specification.clone(),
            deletion_protection_enabled: input.deletion_protection_enabled.unwrap_or(false),
            sse_description,
            table_class_summary: input.table_class.as_ref().map(|tc| serde_json::json!({ "TableClass": tc })),
            on_demand_throughput: input.on_demand_throughput.clone(),
            ..Default::default()
        };
        let mut rec = TableRecord {
            account_id: account_id.to_owned(),
            table_name: input.table_name.clone(),
            table_id: table_id.clone(),
            desc,
            extra: Default::default(),
            indexes,
            shards: Vec::new(),
            ttl: None,
            billing: Some(if billing == BillingMode::PayPerRequest { "PAY_PER_REQUEST" } else { "PROVISIONED" }.to_owned()),
            transition_at_ms: transition,
            warm: warm.as_ref().map(warm_throughput_record_json).transpose()?,
            vectors: Vec::new(),
        };
        let key = core.tbl_key(account_id, &input.table_name);
        let mut tx = core.cat.tx();
        tx.not_exists(&key);
        // Condition 1: the account exists, in the same write, so
        // delete_account's emptiness check on `tbls:<account>` cannot race
        // a CreateTable.
        if core.check_account.load(std::sync::atomic::Ordering::Relaxed) {
            tx.exists(&core.cat.key(&["acct", account_id]));
        }
        let tst = core.tst_key(&table_id);
        let mut state: Vec<(String, Vec<u8>)> = vec![("x".into(), b"1".to_vec()), ("n".into(), b"0".to_vec()), ("b".into(), b"0".to_vec())];
        for g in rec.desc.global_secondary_indexes.iter().flatten() {
            let id = index_id(&rec, &g.index_name).unwrap_or_default();
            state.push((format!("g:{}", g.index_name), gsi_def_bytes(&table_id, &id, &g.index_name, &g.key_schema, &g.projection)));
        }
        if let Some(vis) = input.vector_indexes.as_ref() {
            let st = if status == TableStatus::Active { IndexStatus::Active } else { IndexStatus::Creating };
            state.extend(super::vector::plan_create(core, &mut rec, vis, st));
        }
        let mut hs: Vec<&[u8]> = vec![tst.as_bytes()];
        for (f, v) in &state {
            hs.push(f.as_bytes());
            hs.push(v);
        }
        tx.op("HSET", &hs);
        let mut undo = core.cat.tx();
        undo.del(&tst);
        tx.side_first(undo);
        if let Some(view) = input.stream_specification.as_ref().filter(|s| s.stream_enabled).and_then(|s| s.stream_view_type) {
            open_stream(core, &mut tx, &mut rec, view)?;
        }
        tx.put_json(&key, &rec);
        tx.zadd(&meta::tables_index(&core.cat, account_id), &input.table_name);
        tx.zadd(&core.cat.key(&["tblall"]), &member(account_id, &input.table_name));
        tx.hset(&meta::table_id_key(&core.cat, &table_id), &[("a", account_id), ("n", &input.table_name)]);
        if let Some(tags) = input.tags.as_ref().filter(|t| !t.is_empty()) {
            let tk = core.tag_key(&arn);
            let mut a: Vec<&str> = vec![tk.as_str()];
            for t in tags {
                a.push(&t.key);
                a.push(&t.value);
            }
            tx.op("HSET", &a);
        }
        if transition.is_some() {
            core.queue(&mut tx, &rec);
        }
        Ok((rec, tx))
    }

    async fn describe_impl(&self, account_id: &str, name: &str) -> Result<TableDescription, StorageError> {
        let (rec, _) = self.0.load(account_id, name).await?.ok_or_else(|| StorageError::TableNotFound(name.to_owned()))?;
        self.0.describe(&rec).await
    }

    async fn list(&self, account_id: &str, input: ListTablesInput) -> Result<ListTablesOutput, StorageError> {
        let limit = i64::from(input.limit.unwrap_or(100)).max(0);
        let min = match &input.exclusive_start_table_name {
            Some(s) => format!("({s}"),
            None => "-".to_owned(),
        };
        let names: Vec<String> = self
            .0
            .client
            .query(redis::cmd("ZRANGE").arg(meta::tables_index(&self.0.cat, account_id)).arg(min).arg("+").arg("BYLEX").arg("LIMIT").arg(0).arg(limit + 1))
            .await
            .map_err(crate::errors::map_redis)?;
        let l = limit as usize;
        Ok(if names.len() > l {
            ListTablesOutput { last_evaluated_table_name: l.checked_sub(1).map(|i| names[i].clone()), table_names: names[..l].to_vec() }
        } else {
            ListTablesOutput { table_names: names, last_evaluated_table_name: None }
        })
    }

    async fn key_info_impl(&self, account_id: &str, name: &str) -> Result<TableKeyInfo, StorageError> {
        let (rec, _) = self.0.load(account_id, name).await?.ok_or_else(|| StorageError::TableNotFound(name.to_owned()))?;
        match rec.desc.table_status {
            TableStatus::Active => key_info(&rec),
            TableStatus::Creating | TableStatus::Deleting => Err(StorageError::TableNotFound(name.to_owned())),
            _ => Err(StorageError::TableNotActive(name.to_owned())),
        }
    }

    fn index_of(rec: &TableRecord, index_name: &str) -> Result<IndexInfo, StorageError> {
        let nf = || StorageError::IndexNotFound(index_name.to_owned());
        if let Some(g) = rec.desc.global_secondary_indexes.iter().flatten().find(|g| g.index_name == index_name) {
            if g.index_status == "CREATING" {
                return Err(nf());
            }
            return Ok(IndexInfo { index_name: index_name.to_owned(), index_id: index_id(rec, index_name).unwrap_or_default(), index_type: IndexType::Gsi, key_schema: g.key_schema.clone(), projection: g.projection.clone() });
        }
        let l = rec.desc.local_secondary_indexes.iter().flatten().find(|l| l.index_name == index_name).ok_or_else(nf)?;
        Ok(IndexInfo { index_name: index_name.to_owned(), index_id: index_id(rec, index_name).unwrap_or_default(), index_type: IndexType::Lsi, key_schema: l.key_schema.clone(), projection: l.projection.clone() })
    }

    async fn index_info_impl(&self, account_id: &str, name: &str, index_name: &str) -> Result<IndexInfo, StorageError> {
        let (rec, _) = self.0.load(account_id, name).await?.ok_or_else(|| StorageError::TableNotFound(name.to_owned()))?;
        match rec.desc.table_status {
            TableStatus::Active => Self::index_of(&rec, index_name),
            TableStatus::Creating | TableStatus::Deleting => Err(StorageError::TableNotFound(name.to_owned())),
            _ => Err(StorageError::TableNotActive(name.to_owned())),
        }
    }

    async fn delete(&self, account_id: &str, input: DeleteTableInput) -> Result<TableDescription, StorageError> {
        let core = &self.0;
        for _ in 0..8 {
            let (mut rec, ver) = core.load(account_id, &input.table_name).await?.ok_or_else(|| StorageError::TableNotFound(input.table_name.clone()))?;
            if rec.desc.table_status == TableStatus::Deleting {
                return core.describe(&rec).await;
            }
            if rec.desc.deletion_protection_enabled {
                return Err(StorageError::DeletionProtected(rec.desc.table_arn.clone()));
            }
            super::vector::refuse_delete(&rec)?;
            if rec.desc.table_status == TableStatus::Creating && rec.transition_at_ms.is_none() {
                return Err(StorageError::IndexesInUse(format!(
                    "Attempt to change a resource which is still in use: Table is being restored: {}",
                    rec.table_name
                )));
            }
            let (n, b) = core.counters(&rec.table_id).await?;
            let delay = core.delay_for_delete().await;
            let mut tx = core.cat.tx();
            // Runs on a full instance (DDB.CXF): it frees memory.
            tx.frees();
            tx.version_is(&core.tbl_key(account_id, &input.table_name), &ver);
            let mut out = described(&rec, n, b);
            out.table_status = TableStatus::Deleting;
            if delay < 1.0 {
                removal_ops(core, &mut tx, &rec);
            } else {
                rec.desc.table_status = TableStatus::Deleting;
                rec.transition_at_ms = Some(now_ms() + (delay * 1000.0) as i64);
                tx.put_json(&core.tbl_key(account_id, &input.table_name), &rec);
                core.queue(&mut tx, &rec);
            }
            match core.cat.run(tx).await {
                Ok(_) => {
                    core.notify.notify_one();
                    return Ok(out);
                }
                Err(CatError::Cond(0)) => continue,
                Err(e) => return Err(map_cat(e)),
            }
        }
        Err(StorageError::Transient("DeleteTable: the table changed concurrently, retry".into()))
    }

    async fn update(&self, account_id: &str, input: UpdateTableInput) -> Result<TableDescription, StorageError> {
        let core = &self.0;
        for _ in 0..8 {
            let (rec, ver) = core.load(account_id, &input.table_name).await?.ok_or_else(|| StorageError::TableNotFound(input.table_name.clone()))?;
            match self.update_once(account_id, &input, rec, &ver).await {
                Err(StorageError::Transient(m)) if m == RETRY => continue,
                r => return r,
            }
        }
        Err(StorageError::Transient("UpdateTable: the table changed concurrently, retry".into()))
    }

    async fn update_once(&self, account_id: &str, input: &UpdateTableInput, mut rec: TableRecord, ver: &str) -> Result<TableDescription, StorageError> {
        let core = &self.0;
        let name = &input.table_name;
        let gsi_updates = input.global_secondary_index_updates.as_deref().unwrap_or(&[]);
        let building: Vec<String> = rec.desc.global_secondary_indexes.iter().flatten().filter(|g| g.index_status == "CREATING").map(|g| g.index_name.clone()).collect();
        if !gsi_updates.is_empty() && building_refuses(&building, gsi_updates) {
            return Err(StorageError::LimitExceeded(extenddb_core::types::ONLINE_INDEX_LIMIT.to_owned()));
        }
        if rec.desc.table_status != TableStatus::Active {
            return Err(StorageError::TableNotActive(name.clone()));
        }
        super::vector::check_billing(&rec, input)?;
        let stored_ppr = rec.billing.as_deref() == Some("PAY_PER_REQUEST");
        if input.provisioned_throughput.is_some() {
            let effective_ppr = match input.billing_mode {
                Some(BillingMode::PayPerRequest) => true,
                Some(BillingMode::Provisioned) => false,
                None => stored_ppr,
            };
            if effective_ppr {
                return Err(StorageError::Validation(
                    "One or more parameter values were invalid: Neither ReadCapacityUnits nor WriteCapacityUnits can be specified when BillingMode is PAY_PER_REQUEST".to_owned(),
                ));
            }
        }
        if matches!(input.billing_mode, Some(BillingMode::Provisioned))
            && let Some(pt) = &input.provisioned_throughput
        {
            let (cur_rcu, cur_wcu) = (rec.desc.provisioned_throughput.read_capacity_units, rec.desc.provisioned_throughput.write_capacity_units);
            if !stored_ppr && cur_rcu == pt.read_capacity_units && cur_wcu == pt.write_capacity_units {
                return Err(StorageError::NoOpUpdate(format!(
                    "The provisioned throughput for the table will not change. \
                     The requested value equals the current value. \
                     Current ReadCapacityUnits provisioned for the table: {cur_rcu}. \
                     Requested ReadCapacityUnits: {}. \
                     Current WriteCapacityUnits provisioned for the table: {cur_wcu}. \
                     Requested WriteCapacityUnits: {}.",
                    pt.read_capacity_units, pt.write_capacity_units
                )));
            }
        }
        let tkey = core.tbl_key(account_id, name);
        let tst = core.tst_key(&rec.table_id);
        let mut tx = core.cat.tx();
        tx.version_is(&tkey, ver);
        if let Some(bm) = &input.billing_mode {
            rec.billing = Some(if *bm == BillingMode::PayPerRequest { "PAY_PER_REQUEST" } else { "PROVISIONED" }.to_owned());
        }
        if let Some(pt) = &input.provisioned_throughput {
            rec.desc.provisioned_throughput.read_capacity_units = pt.read_capacity_units;
            rec.desc.provisioned_throughput.write_capacity_units = pt.write_capacity_units;
        }
        if let Some(dp) = input.deletion_protection_enabled {
            rec.desc.deletion_protection_enabled = dp;
        }
        if let Some(tc) = &input.table_class {
            rec.desc.table_class_summary = Some(serde_json::json!({ "TableClass": tc }));
        }
        if let Some(odt) = &input.on_demand_throughput {
            rec.desc.on_demand_throughput = Some(odt.clone());
        }
        let mut closing = false;
        if let Some(spec) = &input.stream_specification {
            let current = rec.desc.stream_specification.clone();
            match stream_lineage::stream_change(name, current.as_ref(), spec) {
                Err(refusal) => {
                    if stream_lineage::disabled_stream_to_close(current.as_ref(), rec.desc.latest_stream_label.as_deref(), spec).is_some()
                        && rec.shards.iter().any(|s| s.end.is_none())
                    {
                        let mut r2 = rec.clone();
                        close_shards(core, &mut r2).await?;
                        let mut t2 = core.cat.tx();
                        t2.version_is(&tkey, ver);
                        t2.put_json(&tkey, &r2);
                        t2.op("HDEL", &[tst.as_str(), "sv", "sh"]);
                        run_versioned(core, t2).await?;
                    }
                    return Err(refusal);
                }
                Ok(change) => {
                    rec.desc.stream_specification = Some(stream_lineage::stored_specification(change, current.as_ref(), spec));
                    match change {
                        StreamChange::Disable => {
                            tx.op("HDEL", &[tst.as_str(), "sv", "sh"]);
                            closing = true;
                        }
                        StreamChange::Enable(view) => {
                            // Close what an earlier disable left open, then open the new stream.
                            if rec.shards.iter().any(|s| s.end.is_none()) {
                                close_shards(core, &mut rec).await?;
                            }
                            open_stream(core, &mut tx, &mut rec, view)?;
                        }
                    }
                }
            }
        }
        let delay = if input.warm_throughput.is_some() || gsi_updates.iter().any(|u| u.create.is_some() || u.update.as_ref().is_some_and(|x| x.warm_throughput.is_some())) {
            core.control_plane_delay_secs().await
        } else {
            0.0
        };
        if let Some(spec) = &input.warm_throughput {
            rec.warm = Some(warm_throughput_record_json(&warm_throughput_record_for_update(rec.warm.as_deref(), spec, delay))?);
        }
        for u in gsi_updates.iter().filter_map(|u| u.update.as_ref()) {
            let Some(spec) = &u.warm_throughput else { continue };
            let is_gsi = rec.desc.global_secondary_indexes.iter().flatten().any(|g| g.index_name == u.index_name);
            let Some(ir) = rec.indexes.iter_mut().find(|i| i.name == u.index_name && i.gsi).filter(|_| is_gsi) else {
                return Err(StorageError::IndexNotFound(u.index_name.clone()));
            };
            ir.warm = Some(warm_throughput_record_json(&warm_throughput_record_for_update(ir.warm.as_deref(), spec, delay))?);
        }
        let vec_created = super::vector::apply_updates(core, &mut tx, &mut rec, input)?;
        let mut created = false;
        if !gsi_updates.is_empty() {
            for u in gsi_updates {
                if let Some(c) = &u.create {
                    let taken = rec.desc.global_secondary_indexes.iter().flatten().any(|g| g.index_name == c.index_name)
                        || rec.desc.local_secondary_indexes.iter().flatten().any(|l| l.index_name == c.index_name);
                    if taken {
                        return Err(StorageError::IndexAlreadyExists(c.index_name.clone()));
                    }
                    let id = uuid::Uuid::new_v4().to_string();
                    let w = warm_throughput_record_for_create(c.warm_throughput.as_ref(), delay);
                    rec.indexes.push(IndexRec { name: c.index_name.clone(), index_id: id.clone(), gsi: true, warm: w.as_ref().map(warm_throughput_record_json).transpose()?, cursor: None });
                    rec.desc.global_secondary_indexes.get_or_insert_with(Vec::new).push(GsiDescription {
                        index_name: c.index_name.clone(),
                        key_schema: c.key_schema.clone(),
                        projection: c.projection.clone(),
                        index_status: "CREATING".to_owned(),
                        provisioned_throughput: Some(c.provisioned_throughput.as_ref().map_or_else(zero_pt, |pt| ProvisionedThroughputDescription {
                            read_capacity_units: pt.read_capacity_units,
                            write_capacity_units: pt.write_capacity_units,
                            ..zero_pt()
                        })),
                        index_size_bytes: 0,
                        item_count: 0,
                        index_arn: index_arn(&core.region, account_id, name, &c.index_name),
                        warm_throughput: None,
                        warm_throughput_record: None,
                    });
                    let def = gsi_def_bytes(&rec.table_id, &id, &c.index_name, &c.key_schema, &c.projection);
                    let f = format!("g:{}", c.index_name);
                    tx.op("HSET", &[tst.as_bytes(), f.as_bytes(), def.as_slice()]);
                    created = true;
                }
                if let Some(d) = &u.delete {
                    let pos = rec.desc.global_secondary_indexes.iter().flatten().position(|g| g.index_name == d.index_name).ok_or_else(|| StorageError::IndexNotFound(d.index_name.clone()))?;
                    if let Some(gs) = rec.desc.global_secondary_indexes.as_mut() {
                        gs.remove(pos);
                        if gs.is_empty() {
                            rec.desc.global_secondary_indexes = None;
                        }
                    }
                    if let Some(i) = rec.indexes.iter().position(|i| i.name == d.index_name && i.gsi) {
                        let ir = rec.indexes.remove(i);
                        let space = format!("{}.{}", rec.table_id, ir.index_id);
                        queue_drop(core, &mut tx, &space, &DropJob { spaces: vec![space.clone()], ..Default::default() });
                    }
                    let f = format!("g:{}", d.index_name);
                    tx.op("HDEL", &[tst.as_str(), f.as_str()]);
                }
            }
            let mut surviving: Vec<Vec<KeySchemaElement>> = rec.desc.global_secondary_indexes.iter().flatten().map(|g| g.key_schema.clone()).collect();
            surviving.extend(rec.desc.local_secondary_indexes.iter().flatten().map(|l| l.key_schema.clone()));
            surviving.extend(super::vector::hash_key_schemas(&rec));
            let eff: Vec<AttributeDefinition> = effective_attribute_definitions(&rec.desc.attribute_definitions, input.attribute_definitions.as_deref().unwrap_or(&[]), &rec.desc.key_schema, &surviving);
            rec.desc.attribute_definitions = eff;
        }
        if closing {
            // New records already stopped in this write; ending numbers next.
            tx.put_json(&tkey, &rec);
            run_versioned(core, tx).await?;
            for _ in 0..8 {
                let Some((mut r2, v2)) = core.load(account_id, name).await? else { break };
                close_shards(core, &mut r2).await?;
                let mut t2 = core.cat.tx();
                t2.version_is(&tkey, &v2);
                t2.put_json(&tkey, &r2);
                match core.cat.run(t2).await {
                    Ok(_) => {
                        rec = r2;
                        break;
                    }
                    Err(CatError::Cond(0)) => continue,
                    Err(e) => return Err(map_cat(e)),
                }
            }
        } else {
            tx.put_json(&tkey, &rec);
            if created {
                core.queue(&mut tx, &rec);
            }
            run_versioned(core, tx).await?;
        }
        if created {
            core.notify.notify_one();
        }
        for n in vec_created {
            super::vector::spawn_build(self.0.clone(), account_id.to_owned(), name.clone(), n);
        }
        core.describe(&rec).await
    }
}

impl NativeTable {
    /// Flip a CREATING table with no scheduled transition (a restore target
    /// created with `create(.., defer_active = true)`) to ACTIVE.
    pub async fn activate(&self, account_id: &str, table_name: &str) -> Result<(), StorageError> {
        let core = &self.0;
        for _ in 0..8 {
            let (mut rec, ver) = core.load(account_id, table_name).await?.ok_or_else(|| StorageError::TableNotFound(table_name.to_owned()))?;
            if rec.desc.table_status != TableStatus::Creating {
                return Err(StorageError::TableNotActive(table_name.to_owned()));
            }
            rec.desc.table_status = TableStatus::Active;
            rec.transition_at_ms = None;
            super::vector::activate_with_table(&mut rec);
            let k = core.tbl_key(account_id, table_name);
            let mut tx = core.cat.tx();
            tx.version_is(&k, &ver);
            tx.put_json(&k, &rec);
            match run_versioned(core, tx).await {
                Err(StorageError::Transient(m)) if m == RETRY => continue,
                r => return r,
            }
        }
        Err(StorageError::Transient("activate: the table changed concurrently, retry".into()))
    }
}

pub(crate) const RETRY: &str = "xv-retry";

pub(crate) async fn run_versioned(core: &Core, tx: Tx) -> Result<(), StorageError> {
    match core.cat.run(tx).await {
        Ok(_) => Ok(()),
        Err(CatError::Cond(0)) => Err(StorageError::Transient(RETRY.into())),
        Err(e) => Err(map_cat(e)),
    }
}

impl Core {
    async fn delay_for_delete(&self) -> f64 {
        self.control_plane_delay_secs().await
    }
}

#[allow(dead_code)]
fn _spec(_: StreamSpecification) {}

impl TableEngine for NativeTable {
    fn create_table(&self, account_id: &str, input: CreateTableInput) -> BoxFuture<'_, Result<TableDescription, StorageError>> {
        let a = account_id.to_owned();
        Box::pin(async move { self.create(&a, input, false).await })
    }
    fn delete_table(&self, account_id: &str, input: DeleteTableInput) -> BoxFuture<'_, Result<TableDescription, StorageError>> {
        let a = account_id.to_owned();
        Box::pin(async move { self.delete(&a, input).await })
    }
    fn describe_table(&self, account_id: &str, input: DescribeTableInput) -> BoxFuture<'_, Result<TableDescription, StorageError>> {
        let a = account_id.to_owned();
        Box::pin(async move { self.describe_impl(&a, &input.table_name).await })
    }
    fn list_tables(&self, account_id: &str, input: ListTablesInput) -> BoxFuture<'_, Result<ListTablesOutput, StorageError>> {
        let a = account_id.to_owned();
        Box::pin(async move { self.list(&a, input).await })
    }
    fn update_table(&self, account_id: &str, input: UpdateTableInput) -> BoxFuture<'_, Result<TableDescription, StorageError>> {
        let a = account_id.to_owned();
        Box::pin(async move { self.update(&a, input).await })
    }
    fn table_key_info(&self, account_id: &str, table_name: &str) -> BoxFuture<'_, Result<TableKeyInfo, StorageError>> {
        let (a, n) = (account_id.to_owned(), table_name.to_owned());
        Box::pin(async move { self.key_info_impl(&a, &n).await })
    }
    fn index_info(&self, account_id: &str, table_name: &str, index_name: &str) -> BoxFuture<'_, Result<IndexInfo, StorageError>> {
        let (a, n, i) = (account_id.to_owned(), table_name.to_owned(), index_name.to_owned());
        Box::pin(async move { self.index_info_impl(&a, &n, &i).await })
    }
    fn index_info_by_table_id(&self, table_id: &str, index_name: &str) -> BoxFuture<'_, Result<IndexInfo, StorageError>> {
        let (t, i) = (table_id.to_owned(), index_name.to_owned());
        Box::pin(async move {
            let (rec, _) = self.0.load_by_id(&t).await?.ok_or_else(|| StorageError::IndexNotFound(i.clone()))?;
            Self::index_of(&rec, &i)
        })
    }
}
