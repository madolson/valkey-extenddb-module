// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! Layout `rust-module`: items live in the `xvddb` Valkey module
//! (`crates/xv-ddb-module`), one native key per partition. Every DataEngine
//! call is one `DDB.*` command; the module evaluates conditions and update
//! expressions with `extenddb-core` inside the command, so a conditional write
//! is one round trip and atomic.
//!
//! Built: TableEngine (SQLite catalog, plus data cleanup on DeleteTable),
//! every DataEngine method, GSI and LSI maintained synchronously in the write
//! command (standalone), TransactWriteItems / TransactGetItems as one
//! `DDB.TXN` / `DDB.MGET` (standalone; one slot in cluster mode).
//! Not built, explicit `Unsupported`: Streams, TTL, backups/restore, adding a
//! vector indexes, GSIs and Scan in cluster mode. Adding a GSI backfills in
//! one blocking `DDB.BACKFILL` command.

mod fwd;

use std::collections::HashMap;
use std::sync::Arc;

use extenddb_core::expression::{CompareOp, Expr, ExpressionMaps, KeyCondition, PathElement, SortKeyCondition, UpdateAction};
use extenddb_core::types::{
    StreamRecord, StreamViewType, CancellationReason, CreateTableInput, DeleteTableInput, IndexInfo, IndexType, Item, KeyType, ProjectionType,
    ReturnValuesOnConditionCheckFailure, ScalarAttributeType, TableDescription, TableKeyInfo, UpdateTableInput,
};
use extenddb_storage::error::StorageError;
use extenddb_storage::server_components::BackendError;
use extenddb_storage::{
    DataEngine, IdempotencyKey, ItemPairResult, MetadataEngine, QueryResult, StorageEngine, StreamCapture,
    StreamRecordsResult, TableEngine, TransactGetOp, TransactWriteOp,
};
use futures::future::BoxFuture;
use redis::Value;
use xv_ddb_proto::{self as p, AttrDef, Bound, IndexDef, Proj, Schema};

use crate::client::ValkeyClient;
use crate::engine::ValkeyEngine;
use crate::layout::LayoutContext;

/// The name `MODULE LIST` reports.
pub const MODULE_NAME: &str = "xvddb";
/// Idempotency window for ClientRequestToken (DynamoDB: 10 minutes).
const TOKEN_TTL_MS: u64 = 600_000;

pub async fn build(ctx: LayoutContext) -> Result<ValkeyEngine, BackendError> {
    let client = ctx.connect().await?;
    let facts = client
        .server_facts()
        .await
        .map_err(|e| BackendError::InitializationFailed(format!("valkey INFO/MODULE LIST: {e}")))?;
    if !facts.modules.iter().any(|m| m == MODULE_NAME) {
        return Err(BackendError::InitializationFailed(format!(
            "layout rust-module needs the {MODULE_NAME} module (loadmodule libxv_ddb_module.so); loaded: {:?}",
            facts.modules
        )));
    }
    tracing::info!(valkey_version = %facts.valkey_version, modules = ?facts.modules, cluster = client.cluster, "valkey connected (layout rust-module)");
    let rm = Arc::new(Rm {
        catalog: ctx.catalog_engine.clone(),
        region: ctx.region.clone(),
        cluster: client.cluster,
        client,
        prefix: ctx.config.valkey.key_prefix.clone(),
        max_item_bytes: extenddb_core::limits::DEFAULT_MAX_ITEM_SIZE_BYTES as u32,
    });
    let cat = ctx.catalog_engine.clone();
    let mut e = ValkeyEngine::all_from(ctx.catalog_engine);
    e.data = Arc::new(RmData(rm.clone()));
    workers::spawn(rm.clone());
    e.table = Arc::new(RmTable { inner: cat.clone(), rm: rm.clone() });
    e.metadata = Arc::new(RmMeta { inner: cat.clone(), cluster: rm.cluster });
    e.stream = Arc::new(RmStream { inner: cat.clone(), rm: rm.clone() });
    let rr = Arc::new(RmRestore { inner: cat.clone(), rm: rm.clone() });
    e.restore = rr.clone();
    e.snapshot = rr;
    Ok(e)
}

struct Rm {
    /// The SQLite catalog engine: stream shards and TTL settings live there.
    catalog: Arc<dyn StorageEngine>,
    region: String,
    client: ValkeyClient,
    cluster: bool,
    prefix: String,
    max_item_bytes: u32,
}

fn unsupported(what: &str) -> StorageError {
    StorageError::Unsupported(format!("{what} is not supported by the Valkey layout 'rust-module'"))
}


fn map_err(e: redis::RedisError) -> StorageError {
    match e.code() {
        Some("DDBV") => StorageError::Validation(e.detail().unwrap_or_default().to_owned()),
        Some("DDBU") => StorageError::Unsupported(e.detail().unwrap_or_default().to_owned()),
        Some("CROSSSLOT") => unsupported("A multi-item operation across hash slots (cluster mode)"),
        _ if e.is_io_error() || e.is_timeout() || e.is_connection_dropped() => StorageError::Transient(format!("valkey: {e}")),
        _ => StorageError::Internal(format!("valkey: {e}")),
    }
}

fn bytes(v: &Value) -> Option<Vec<u8>> {
    match v {
        Value::BulkString(b) => Some(b.clone()),
        _ => None,
    }
}
fn status(v: &Value) -> &str {
    match v {
        Value::SimpleString(s) => s.as_str(),
        Value::Okay => "OK",
        Value::BulkString(b) => std::str::from_utf8(b).unwrap_or(""),
        _ => "",
    }
}
fn arr(v: Value) -> Result<Vec<Value>, StorageError> {
    match v {
        Value::Array(a) => Ok(a),
        other => Err(StorageError::Internal(format!("unexpected DDB reply {other:?}"))),
    }
}
fn item_of(b: &[u8]) -> Result<Item, StorageError> {
    p::decode_item(b).map_err(|e| StorageError::Internal(e.to_string()))
}
fn opt_item(v: &Value) -> Result<Option<Item>, StorageError> {
    bytes(v).map(|b| item_of(&b)).transpose()
}

fn names(ks: &[extenddb_core::types::KeySchemaElement], t: KeyType) -> Vec<String> {
    ks.iter().filter(|k| k.key_type == t).map(|k| k.attribute_name.clone()).collect()
}

fn index_def(ki: &TableKeyInfo, i: &IndexInfo) -> IndexDef {
    IndexDef {
        lsi: i.index_type == IndexType::Lsi,
        name: i.index_name.clone(),
        space: format!("{}.{}", ki.table_id, i.index_id),
        hash: names(&i.key_schema, KeyType::Hash),
        range: names(&i.key_schema, KeyType::Range),
        proj: match i.projection.projection_type {
            ProjectionType::All => Proj::All,
            ProjectionType::KeysOnly => Proj::KeysOnly,
            ProjectionType::Include => Proj::Include(i.projection.non_key_attributes.clone().unwrap_or_default()),
        },
    }
}

impl Rm {
    /// The write schema of a table (base key schema, every index).
    fn schema(&self, ki: &TableKeyInfo) -> Result<Schema, StorageError> {
        if !ki.vector_indexes.is_empty() {
            return Err(unsupported("A vector index"));
        }
        if self.cluster && !ki.global_secondary_indexes.is_empty() {
            return Err(unsupported("A global secondary index in cluster mode"));
        }
        let indexes = ki.global_secondary_indexes.iter().chain(&ki.local_secondary_indexes).map(|i| index_def(ki, i)).collect();
        Ok(Schema {
            prefix: self.prefix.clone(),
            table_id: ki.table_id.clone(),
            hash: names(&ki.base_key_schema, KeyType::Hash),
            range: names(&ki.base_key_schema, KeyType::Range),
            attr_defs: ki
                .attribute_definitions
                .iter()
                .map(|a| AttrDef {
                    name: a.attribute_name.clone(),
                    ty: match a.attribute_type {
                        ScalarAttributeType::S => 0,
                        ScalarAttributeType::N => 1,
                        ScalarAttributeType::B => 2,
                    },
        })
                .collect(),
            indexes,
            in_command_dirs: !self.cluster,
            max_item_bytes: self.max_item_bytes,
            state: false,
            vector_json: String::new(),
        })
    }

    fn pkey(&self, space: &str, pk_enc: &[u8]) -> Vec<u8> {
        p::partition_key(&self.prefix, space, pk_enc)
    }

    fn pk_of(&self, item: &Item, s: &Schema) -> Result<Vec<u8>, StorageError> {
        p::key_tuple(item, &s.hash).ok_or_else(|| StorageError::Internal("missing or invalid partition key".into()))
    }

    async fn cmd(&self, c: &redis::Cmd) -> Result<Value, StorageError> {
        self.client.query::<Value>(c).await.map_err(map_err)
    }

    /// Cluster mode: the directory is in another slot, so keep it with a second command.
    async fn dir_upkeep(&self, space: &str, pk_enc: &[u8], flags: i64) -> Result<(), StorageError> {
        if !self.cluster || flags == 0 {
            return Ok(());
        }
        let op = if flags & 1 != 0 { "ADD" } else { "DEL" };
        self.cmd(redis::cmd("DDB.DIR").arg(p::dir_key(&self.prefix, space)).arg(op).arg(p::dir_member(pk_enc))).await?;
        Ok(())
    }

    /// One single-item write. Returns (status, old, new).
    #[allow(clippy::too_many_arguments)]
    async fn write(&self, ki: &TableKeyInfo, s: &Schema, tag: u8, item: &Item, actions: Option<&[UpdateAction]>, cond: Option<&Expr>, maps: &ExpressionMaps, stream: Option<&StreamCapture>, flags: u8) -> Result<(String, Option<Item>, Option<Item>), StorageError> {
        let pk = self.pk_of(item, s)?;
        let ss = self.stream_section(ki, item, stream).await?;
        let mut pl = Vec::with_capacity(256);
        put_op(&mut pl, s, tag, item, actions, cond, maps, &ss);
        pl.push(flags);
        let r = arr(self.cmd(redis::cmd("DDB.WRITE").arg(self.pkey(&s.table_id, &pk)).arg(pl)).await?)?;
        let [st, old, new, pf] = r.as_slice() else { return Err(StorageError::Internal("DDB.WRITE reply".into())) };
        let pf = match pf {
            Value::Int(i) => *i,
            _ => 0,
        };
        self.dir_upkeep(&s.table_id, &pk, pf).await?;
        Ok((status(st).to_owned(), opt_item(old)?, opt_item(new)?))
    }
}

#[allow(clippy::too_many_arguments)]
fn put_op(out: &mut Vec<u8>, s: &Schema, tag: u8, item: &Item, actions: Option<&[UpdateAction]>, cond: Option<&Expr>, maps: &ExpressionMaps, stream: &[u8]) {
    p::put_schema(out, s);
    out.push(tag);
    p::put_bytes(out, &p::encode_item(item));
    if let Some(a) = actions {
        p::put_actions(out, a);
    }
    p::put_opt_expr(out, cond);
    p::put_maps(out, maps);
    out.extend_from_slice(stream);
}

impl Rm {
    /// The stream part of a write payload: `[0]` without a capture, else the
    /// shard log key and the record's fixed fields. The shard comes from the
    /// catalog (`StreamEngine::assign_shard` on SQLite), read per write.
    async fn stream_section(&self, ki: &TableKeyInfo, item: &Item, cap: Option<&StreamCapture>) -> Result<Vec<u8>, StorageError> {
        let Some(cap) = cap else { return Ok(vec![0]) };
        if self.cluster {
            return Err(unsupported("Streams in cluster mode"));
        }
        let pk_name = &ki.base_key_schema[0].attribute_name;
        let pk_str = match item.get(pk_name) {
            Some(extenddb_core::types::AttributeValue::S(s)) => s.clone(),
            Some(extenddb_core::types::AttributeValue::N(n)) => n.clone(),
            Some(extenddb_core::types::AttributeValue::B(b)) => b.iter().map(|x| format!("{x:02x}")).collect(),
            _ => String::new(),
        };
        let shard = match self.catalog.assign_shard(&ki.account_id, &ki.table_name, &pk_str).await {
            Ok(s) => s,
            // No open shard: the stream was disabled after the engine read the
            // key info; like storage-sqlite, record nothing.
            Err(StorageError::Internal(m)) if m.starts_with("No stream shards") => return Ok(vec![0]),
            Err(e) => return Err(e),
        };
        let mut out = vec![1];
        p::put_bytes(&mut out, &self.log_key(&shard));
        out.push(match cap.view_type {
            StreamViewType::KeysOnly => 0,
            StreamViewType::NewImage => 1,
            StreamViewType::OldImage => 2,
            StreamViewType::NewAndOldImages => 3,
        });
        p::put_str(&mut out, &cap.region);
        match &cap.user_identity {
            Some(u) => {
                out.push(1);
                p::put_str(&mut out, &u.identity_type);
                p::put_str(&mut out, &u.principal_id);
            }
            None => out.push(0),
        }
        p::put_str(&mut out, &uuid::Uuid::new_v4().to_string());
        p::put_varint(&mut out, now_ms());
        p::put_strings(&mut out, &ki.base_key_schema.iter().map(|k| k.attribute_name.clone()).collect::<Vec<_>>());
        Ok(out)
    }

    fn log_key(&self, shard: &str) -> Vec<u8> {
        format!("{}:s:{{{shard}}}", self.prefix).into_bytes()
    }
}

fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

fn index_refs(ki: &TableKeyInfo) -> Vec<extenddb_core::validation::IndexKeyRef<'_>> {
    ki.global_secondary_indexes
        .iter()
        .chain(&ki.local_secondary_indexes)
        .map(|i| extenddb_core::validation::IndexKeyRef { index_name: &i.index_name, key_schema: &i.key_schema })
        .collect()
}

fn validate_put_index_keys(ki: &TableKeyInfo, item: &Item) -> Result<(), StorageError> {
    let refs = index_refs(ki);
    if refs.is_empty() {
        return Ok(());
    }
    extenddb_core::validation::validate_index_keys(item, &refs, &ki.attribute_definitions).map_err(|e| StorageError::Validation(e.to_string()))
}

/// TransactWriteItems key checks, before anything is sent: the same checks
/// and reason codes as `extenddb@2ef5613:crates/storage-sqlite/src/data/transactions.rs:299-356`.
fn twi_key_checks(op: &TransactWriteOp<'_>) -> Result<(), CancellationReason> {
    use extenddb_core::validation as v;
    let km = |e: extenddb_core::error::DynamoDbError| CancellationReason::key_type_mismatch(e.to_string());
    match op {
        TransactWriteOp::Put { key_info, item, .. } => {
            v::validate_item_keys(item, &key_info.key_schema, &key_info.attribute_definitions).map_err(km)?;
            let refs = index_refs(key_info);
            v::validate_index_key_types(item, &refs, &key_info.attribute_definitions).map_err(km)?;
            v::validate_index_key_not_empty(item, &refs, v::SecondaryIndexEmptyContext::Item).map_err(|e| CancellationReason::index_key_empty_abort(e.to_string()))
        }
        TransactWriteOp::Update { key_info, key, actions, maps, .. } => {
            v::validate_batch_key_only(key, &key_info.key_schema, &key_info.attribute_definitions).map_err(km)?;
            v::validate_index_key_literal_operands(actions, &index_refs(key_info), &key_info.attribute_definitions, maps).map_err(km)
        }
        TransactWriteOp::Delete { key_info, key, .. } | TransactWriteOp::ConditionCheck { key_info, key, .. } => {
            v::validate_batch_key_only(key, &key_info.key_schema, &key_info.attribute_definitions).map_err(km)
        }
    }
}


// ---------------- query and scan targets ----------------

/// Where a Query/Scan reads, and how its entry keys are built.
struct Target {
    /// Partition space (table id, or `<table_id>.<index_id>` for a GSI).
    space: String,
    lsi: Option<String>,
    /// Hash attributes of the partitions read.
    hash: Vec<String>,
    /// Range attributes at the front of the entry key.
    range: Vec<String>,
    /// Attributes appended to the entry key after `range` (index entries carry the base key).
    suffix: Vec<Vec<String>>,
    /// Key attributes of a LastEvaluatedKey.
    lek: Vec<String>,
}

fn target(ki: &TableKeyInfo, index_name: Option<&str>) -> Result<Target, StorageError> {
    let bh = names(&ki.base_key_schema, KeyType::Hash);
    let br = names(&ki.base_key_schema, KeyType::Range);
    let Some(name) = index_name else {
        let mut lek = bh.clone();
        lek.extend(br.iter().cloned());
        return Ok(Target { space: ki.table_id.clone(), lsi: None, hash: bh, range: br, suffix: vec![], lek });
    };
    let idx = ki
        .global_secondary_indexes
        .iter()
        .chain(&ki.local_secondary_indexes)
        .find(|i| i.index_name == name)
        .ok_or_else(|| StorageError::IndexNotFound(name.to_owned()))?;
    let ih = names(&idx.key_schema, KeyType::Hash);
    let ir = names(&idx.key_schema, KeyType::Range);
    let mut lek: Vec<String> = ih.iter().chain(&ir).cloned().collect();
    for n in bh.iter().chain(&br) {
        if !lek.contains(n) {
            lek.push(n.clone());
        }
    }
    Ok(if idx.index_type == IndexType::Lsi {
        Target { space: ki.table_id.clone(), lsi: Some(idx.index_name.clone()), hash: bh, range: ir, suffix: vec![br], lek }
    } else {
        Target { space: format!("{}.{}", ki.table_id, idx.index_id), lsi: None, hash: ih, range: ir, suffix: vec![bh, br], lek }
    })
}

impl Target {
    fn entry_key(&self, it: &Item) -> Option<Vec<u8>> {
        let mut k = p::key_tuple(it, &self.range)?;
        for s in &self.suffix {
            k.extend_from_slice(&p::key_tuple(it, s)?);
        }
        Some(k)
    }
    fn lek(&self, it: &Item) -> Item {
        self.lek.iter().filter_map(|n| it.get(n).map(|v| (n.clone(), v.clone()))).collect()
    }
}

fn bad_start_key() -> StorageError {
    StorageError::Validation("The provided starting key is invalid: The provided key element does not match the schema".into())
}

fn attr_name(path: &[PathElement], maps: &ExpressionMaps) -> Option<String> {
    match path.first() {
        Some(PathElement::Attribute(n)) => match n.strip_prefix('#') {
            Some(r) => maps.names.get(r).cloned(),
            None => Some(n.clone()),
        },
        _ => None,
    }
}

fn value_of(e: &Expr, maps: &ExpressionMaps) -> Result<extenddb_core::types::AttributeValue, StorageError> {
    match e {
        Expr::Placeholder(n) => maps.resolve_value(n).cloned().map_err(|e| StorageError::Validation(e.to_string())),
        _ => Err(StorageError::Internal("key condition operand is not a placeholder".into())),
    }
}

fn enc(v: &extenddb_core::types::AttributeValue) -> Result<Vec<u8>, StorageError> {
    p::keys::encode_key_value(v).map_err(|e| StorageError::Validation(e.to_string()))
}

fn succ(v: Vec<u8>) -> Bound {
    p::prefix_successor(&v).map_or(Bound::Unbounded, Bound::Excl)
}

/// Partition key and entry-key bounds of a key condition.
fn query_bounds(t: &Target, kc: &KeyCondition, maps: &ExpressionMaps) -> Result<(Vec<u8>, Bound, Bound), StorageError> {
    let mut pkv: HashMap<String, &Expr> = HashMap::new();
    pkv.insert(attr_name(&kc.pk_path, maps).unwrap_or_default(), &kc.pk_value);
    for (path, v) in &kc.extra_pk_conditions {
        pkv.insert(attr_name(path, maps).unwrap_or_default(), v);
    }
    let mut pk = Vec::new();
    if t.hash.len() == 1 && pkv.len() == 1 {
        pk = enc(&value_of(kc.pk_value_ref(), maps)?)?;
    } else {
        for h in &t.hash {
            let e = pkv.get(h).ok_or_else(|| StorageError::Validation(format!("Query condition missed key schema element: {h}")))?;
            pk.extend_from_slice(&enc(&value_of(e, maps)?)?);
        }
    }
    // Range: equalities on a prefix of the RANGE attributes, then at most one other condition.
    let mut eq: HashMap<String, &Expr> = HashMap::new();
    for (path, v) in &kc.extra_sk_conditions {
        if let Some(n) = attr_name(path, maps) {
            eq.insert(n, v);
        }
    }
    let mut other: Option<(usize, &SortKeyCondition)> = None;
    if let Some(sc) = &kc.sk_condition {
        let path = match sc {
            SortKeyCondition::Compare { path, .. } | SortKeyCondition::Between { path, .. } | SortKeyCondition::BeginsWith { path, .. } => path,
        };
        let pos = attr_name(path, maps).and_then(|n| t.range.iter().position(|r| *r == n)).unwrap_or(0);
        match sc {
            SortKeyCondition::Compare { op: CompareOp::Eq, value, .. } if pos < t.range.len() => {
                eq.insert(t.range[pos].clone(), value);
            }
            _ => other = Some((pos, sc)),
        }
    }
    let mut prefix = Vec::new();
    let mut i = 0;
    while i < t.range.len() {
        match eq.get(&t.range[i]) {
            Some(e) => prefix.extend_from_slice(&enc(&value_of(e, maps)?)?),
            None => break,
        }
        i += 1;
    }
    let whole = |prefix: &Vec<u8>| -> (Bound, Bound) {
        if prefix.is_empty() { (Bound::Unbounded, Bound::Unbounded) } else { (Bound::Incl(prefix.clone()), succ(prefix.clone())) }
    };
    let (lo, hi) = match other {
        None => whole(&prefix),
        Some((_, sc)) => {
            let (plo, phi) = whole(&prefix);
            let with = |v: Vec<u8>| -> Vec<u8> {
                let mut k = prefix.clone();
                k.extend_from_slice(&v);
                k
            };
            match sc {
                SortKeyCondition::Compare { op, value, .. } => {
                    let k = with(enc(&value_of(value, maps)?)?);
                    match op {
                        CompareOp::Lt => (plo, Bound::Excl(k)),
                        CompareOp::Le => (plo, succ(k)),
                        CompareOp::Gt => (p::prefix_successor(&k).map_or(Bound::Excl(k), Bound::Incl), phi),
                        CompareOp::Ge => (Bound::Incl(k), phi),
                        CompareOp::Eq => (Bound::Incl(k.clone()), succ(k)),
                        CompareOp::Ne => return Err(StorageError::Validation("Unsupported operator on KeyConditionExpression: <>".into())),
                    }
                }
                SortKeyCondition::Between { low, high, .. } => {
                    let a = with(enc(&value_of(low, maps)?)?);
                    let b = with(enc(&value_of(high, maps)?)?);
                    (Bound::Incl(a), succ(b))
                }
                SortKeyCondition::BeginsWith { prefix: pe, .. } => {
                    let raw = match value_of(pe, maps)? {
                        extenddb_core::types::AttributeValue::S(s) => s.into_bytes(),
                        extenddb_core::types::AttributeValue::B(b) => b,
                        _ => return Err(StorageError::Validation("begins_with operand must be S or B".into())),
                    };
                    let k = with(p::keys::begins_with_prefix(&raw));
                    (Bound::Incl(k.clone()), succ(k))
                }
            }
        }
    };
    Ok((pk, lo, hi))
}

trait PkValue {
    fn pk_value_ref(&self) -> &Expr;
}
impl PkValue for KeyCondition {
    fn pk_value_ref(&self) -> &Expr {
        &self.pk_value
    }
}

/// `[more, item...]` -> (items, more).
fn page(v: Value) -> Result<(Vec<Item>, bool), StorageError> {
    let a = arr(v)?;
    let more = matches!(a.first(), Some(Value::Int(1)));
    let items = a.iter().skip(1).filter_map(bytes).map(|b| item_of(&b)).collect::<Result<Vec<_>, _>>()?;
    Ok((items, more))
}

fn limit_of(limit: Option<i64>) -> u64 {
    limit.map_or(1_000_000, |l| l.max(0) as u64)
}

// ---------------- DataEngine ----------------

struct RmData(Arc<Rm>);

impl DataEngine for RmData {
    fn put_item(&self, ki: &TableKeyInfo, item: Item, return_old: bool, condition: Option<&Expr>, maps: &ExpressionMaps, stream: Option<&StreamCapture>) -> BoxFuture<'_, Result<Option<Item>, StorageError>> {
        let r = (|| {
            validate_put_index_keys(ki, &item)?;
            self.0.schema(ki)
        })();
        let (ki, cond, maps, stream) = (ki.clone(), condition.cloned(), maps.clone(), stream.cloned());
        Box::pin(async move {
            let s = r?;
            let (st, old, _) = self.0.write(&ki, &s, 0, &item, None, cond.as_ref(), &maps, stream.as_ref(), u8::from(return_old)).await?;
            match st.as_str() {
                "CCF" => Err(StorageError::ConditionFailed(old)),
                _ => Ok(old),
            }
        })
    }

    fn get_item(&self, ki: &TableKeyInfo, key: &Item) -> BoxFuture<'_, Result<Option<Item>, StorageError>> {
        let ki = ki.clone();
        let key = key.clone();
        Box::pin(async move {
            let s = self.0.schema(&ki)?;
            let pk = self.0.pk_of(&key, &s)?;
            let sk = if s.range.is_empty() { Vec::new() } else { p::key_tuple(&key, &s.range).ok_or_else(|| StorageError::Internal("missing sort key".into()))? };
            let v = self.0.cmd(redis::cmd("DDB.GET").arg(self.0.pkey(&s.table_id, &pk)).arg(sk)).await?;
            opt_item(&v)
        })
    }

    fn delete_item(&self, ki: &TableKeyInfo, key: &Item, return_old: bool, condition: Option<&Expr>, maps: &ExpressionMaps, stream: Option<&StreamCapture>) -> BoxFuture<'_, Result<Option<Item>, StorageError>> {
        let r = self.0.schema(ki);
        let (ki, key, cond, maps, stream) = (ki.clone(), key.clone(), condition.cloned(), maps.clone(), stream.cloned());
        Box::pin(async move {
            let s = r?;
            let (st, old, _) = self.0.write(&ki, &s, 1, &key, None, cond.as_ref(), &maps, stream.as_ref(), u8::from(return_old)).await?;
            match st.as_str() {
                "CCF" => Err(StorageError::ConditionFailed(old)),
                _ => Ok(old),
            }
        })
    }

    fn update_item(&self, ki: &TableKeyInfo, key: &Item, actions: &[UpdateAction], return_old: bool, return_new: bool, condition: Option<&Expr>, maps: &ExpressionMaps, stream: Option<&StreamCapture>) -> BoxFuture<'_, ItemPairResult> {
        let r = (|| {
            let refs = index_refs(ki);
            if !refs.is_empty() {
                extenddb_core::validation::validate_index_key_literal_operands(actions, &refs, &ki.attribute_definitions, maps).map_err(|e| StorageError::Validation(e.to_string()))?;
            }
            self.0.schema(ki)
        })();
        let (ki, key, actions, cond, maps, stream) = (ki.clone(), key.clone(), actions.to_vec(), condition.cloned(), maps.clone(), stream.cloned());
        Box::pin(async move {
            let s = r?;
            let flags = u8::from(return_old) | (u8::from(return_new) << 1);
            let (st, old, new) = self.0.write(&ki, &s, 2, &key, Some(&actions), cond.as_ref(), &maps, stream.as_ref(), flags).await?;
            match st.as_str() {
                "CCF" => Err(StorageError::ConditionFailed(old)),
                _ => Ok((old, new)),
            }
        })
    }

    fn query(&self, ki: &TableKeyInfo, kc: &KeyCondition, maps: &ExpressionMaps, forward: bool, limit: Option<i64>, esk: Option<&Item>, index_name: Option<&str>) -> BoxFuture<'_, QueryResult> {
        let prep = (|| {
            let t = target(ki, index_name)?;
            let (pk, lo, hi) = query_bounds(&t, kc, maps)?;
            let start = match esk {
                None => None,
                Some(k) => Some(t.entry_key(k).ok_or_else(bad_start_key)?),
            };
            Ok::<_, StorageError>((t, pk, lo, hi, start))
        })();
        let hash_only_base = esk.is_some() && index_name.is_none() && names(&ki.base_key_schema, KeyType::Range).is_empty();
        Box::pin(async move {
            let (t, pk, lo, hi, start) = prep?;
            if hash_only_base {
                return Ok((Vec::new(), None));
            }
            let mut pl = Vec::new();
            p::put_opt_bytes(&mut pl, t.lsi.as_deref().map(str::as_bytes));
            p::put_bound(&mut pl, &lo);
            p::put_bound(&mut pl, &hi);
            p::put_bool(&mut pl, forward);
            p::put_varint(&mut pl, limit_of(limit));
            p::put_opt_bytes(&mut pl, start.as_deref());
            let (items, more) = page(self.0.cmd(redis::cmd("DDB.QUERY").arg(self.0.pkey(&t.space, &pk)).arg(pl)).await?)?;
            let lek = if more { items.last().map(|i| t.lek(i)) } else { None };
            Ok((items, lek))
        })
    }

    fn scan(&self, ki: &TableKeyInfo, limit: Option<i64>, esk: Option<&Item>, segment: Option<i64>, total_segments: Option<i64>, index_name: Option<&str>) -> BoxFuture<'_, QueryResult> {
        let prep = (|| {
            let t = target(ki, index_name)?;
            let start = match esk {
                None => None,
                Some(k) => {
                    let pk = p::key_tuple(k, &t.hash).ok_or_else(bad_start_key)?;
                    Some((p::dir_member(&pk), t.entry_key(k).ok_or_else(bad_start_key)?))
                }
            };
            Ok((t, start))
        })();
        Box::pin(async move {
            let (t, start) = prep?;
            let (lo, hi) = match (segment, total_segments) {
                (Some(s), Some(n)) if n > 0 => p::segment_bounds(s as u64, n as u64),
                _ => (0, None),
            };
            if self.0.cluster {
                return self.0.scan_cluster(&t, lo, hi, start, limit_of(limit)).await;
            }
            let mut pl = Vec::new();
            p::put_str(&mut pl, &self.0.prefix);
            p::put_str(&mut pl, &t.space);
            p::put_opt_bytes(&mut pl, t.lsi.as_deref().map(str::as_bytes));
            p::put_varint(&mut pl, lo);
            match hi {
                Some(h) => {
                    pl.push(1);
                    p::put_varint(&mut pl, h);
                }
                None => pl.push(0),
            }
            p::put_opt_bytes(&mut pl, start.as_ref().map(|s| s.0.as_slice()));
            p::put_opt_bytes(&mut pl, start.as_ref().map(|s| s.1.as_slice()));
            p::put_varint(&mut pl, limit_of(limit));
            let (items, more) = page(self.0.cmd(redis::cmd("DDB.SCAN").arg(p::dir_key(&self.0.prefix, &t.space)).arg(pl)).await?)?;
            let lek = if more { items.last().map(|i| t.lek(i)) } else { None };
            Ok((items, lek))
        })
    }

    fn scan_key_in_segment(&self, ki: &TableKeyInfo, key: &Item, segment: i64, total_segments: i64, index_name: Option<&str>) -> BoxFuture<'_, Result<bool, StorageError>> {
        let r = target(ki, index_name).map(|t| match p::key_tuple(key, &t.hash) {
            Some(pk) => total_segments <= 0 || p::segment_of(&pk, total_segments as u64) == segment as u64,
            None => true,
        });
        Box::pin(async move { r })
    }

    fn transact_get_items(&self, ops: &[TransactGetOp<'_>]) -> BoxFuture<'_, Result<Vec<Option<Item>>, StorageError>> {
        let reasons: Vec<CancellationReason> = ops
            .iter()
            .map(|op| match extenddb_core::validation::validate_key_only(op.key, &op.key_info.key_schema, &op.key_info.attribute_definitions) {
                Ok(()) => CancellationReason::none(),
                Err(e) => CancellationReason::validation_error(e.to_string()),
            })
            .collect();
        if reasons.iter().any(|r| r.code != "None") {
            return Box::pin(async move { Err(StorageError::TransactionCanceled(reasons)) });
        }
        let prep = ops
            .iter()
            .map(|op| {
                let s = self.0.schema(op.key_info)?;
                let pk = self.0.pk_of(op.key, &s)?;
                let sk = if s.range.is_empty() { Vec::new() } else { p::key_tuple(op.key, &s.range).ok_or_else(|| StorageError::Internal("missing sort key".into()))? };
                Ok((self.0.pkey(&s.table_id, &pk), sk))
            })
            .collect::<Result<Vec<_>, StorageError>>();
        Box::pin(async move {
            let keys = prep?;
            if keys.is_empty() {
                return Ok(Vec::new());
            }
            let mut c = redis::cmd("DDB.MGET");
            let mut pl = Vec::new();
            p::put_varint(&mut pl, keys.len() as u64);
            for (k, sk) in &keys {
                c.arg(k);
                p::put_bytes(&mut pl, sk);
            }
            c.arg(pl);
            arr(self.0.cmd(&c).await?)?.iter().map(opt_item).collect()
        })
    }

    fn transact_write_items(&self, ops: &[TransactWriteOp<'_>], idempotency: Option<IdempotencyKey<'_>>) -> BoxFuture<'_, Result<(), StorageError>> {
        let faults: Vec<CancellationReason> = ops.iter().map(|op| twi_key_checks(op).err().unwrap_or_else(CancellationReason::none)).collect();
        if faults.iter().any(|r| r.code != "None") {
            let e = match CancellationReason::resolve_key_faults(faults) {
                Ok(r) => StorageError::TransactionCanceled(r),
                Err(m) => StorageError::Validation(m),
            };
            return Box::pin(async move { Err(e) });
        }
        let prep = (|| {
            let mut keys: Vec<Vec<u8>> = Vec::new();
            let mut dirs: Vec<(String, Vec<u8>)> = Vec::new();
            // Per op: encoded head, return-on-CCF flag, stream capture to resolve.
            let mut parts: Vec<(Vec<u8>, bool, Option<(TableKeyInfo, Item, StreamCapture)>)> = Vec::with_capacity(ops.len());
            for op in ops {
                let (ki, item, actions, cond, maps, rv, stream, tag) = match op {
                    TransactWriteOp::Put { key_info, item, condition, maps, return_values_on_ccf, stream } => (*key_info, *item, None, *condition, *maps, *return_values_on_ccf, stream.as_ref(), 0u8),
                    TransactWriteOp::Delete { key_info, key, condition, maps, return_values_on_ccf, stream } => (*key_info, *key, None, *condition, *maps, *return_values_on_ccf, stream.as_ref(), 1),
                    TransactWriteOp::Update { key_info, key, actions, condition, maps, return_values_on_ccf, stream } => (*key_info, *key, Some(*actions), *condition, *maps, *return_values_on_ccf, stream.as_ref(), 2),
                    TransactWriteOp::ConditionCheck { key_info, key, condition, maps, return_values_on_ccf } => (*key_info, *key, None, Some(*condition), *maps, *return_values_on_ccf, None, 3),
                };
                let s = self.0.schema(ki)?;
                let pk = self.0.pk_of(item, &s)?;
                let k = self.0.pkey(&s.table_id, &pk);
                if !keys.contains(&k) {
                    keys.push(k);
                    if matches!(tag, 0 | 2) {
                        dirs.push((s.table_id.clone(), pk));
                    }
                }
                let mut head = Vec::with_capacity(256);
                put_op(&mut head, &s, tag, item, actions, cond, maps, &[]);
                parts.push((head, rv == ReturnValuesOnConditionCheckFailure::AllOld, stream.map(|c| (ki.clone(), item.clone(), c.clone()))));
            }
            let mut tail = Vec::new();
            match &idempotency {
                Some(t) => {
                    p::put_opt_bytes(&mut tail, Some(t.fingerprint.as_bytes()));
                    // Cluster: the token shares the first op's slot, so a replay with
                    // a different first item is not detected (documented gap).
                    let tag = if self.0.cluster {
                        let k = &keys[0];
                        let (a, b) = (k.iter().position(|&c| c == b'{').unwrap_or(0), k.iter().position(|&c| c == b'}').unwrap_or(0));
                        String::from_utf8_lossy(&k[a..=b]).into_owned()
                    } else {
                        format!("{{{}}}", t.account_id)
                    };
                    keys.push(format!("{}:tok:{tag}:{}:{}", self.0.prefix, t.account_id, t.token).into_bytes());
                }
                None => p::put_opt_bytes(&mut tail, None),
            }
            p::put_varint(&mut tail, TOKEN_TTL_MS);
            Ok::<_, StorageError>((keys, parts, tail, dirs))
        })();
        Box::pin(async move {
            let (keys, parts, tail, dirs) = prep?;
            // Cluster: directory entries first (a phantom entry is harmless to
            // Scan, a missing one would hide items).
            for (space, pk) in &dirs {
                self.0.dir_upkeep(space, pk, 1).await?;
            }
            let mut pl = Vec::with_capacity(1024);
            p::put_varint(&mut pl, parts.len() as u64);
            for (head, rv, cap) in parts {
                pl.extend_from_slice(&head);
                match cap {
                    Some((ki, item, c)) => pl.extend_from_slice(&self.0.stream_section(&ki, &item, Some(&c)).await?),
                    None => pl.push(0),
                }
                p::put_bool(&mut pl, rv);
            }
            pl.extend_from_slice(&tail);
            let mut c = redis::cmd("DDB.TXN");
            for k in &keys {
                c.arg(k);
            }
            c.arg(pl);
            let r = arr(self.0.cmd(&c).await?)?;
            match r.first().map(status) {
                Some("OK") => Ok(()),
                Some("REPLAY") => Err(StorageError::IdempotentReplay),
                Some("MISMATCH") => Err(StorageError::IdempotentMismatch),
                Some("CANCEL") => {
                    let reasons = match r.get(1) {
                        Some(Value::Array(a)) => a
                            .iter()
                            .map(|x| match x {
                                Value::Array(r) if r.len() == 3 => Ok(match status(&r[0]) {
                                    "None" => CancellationReason::none(),
                                    "ConditionalCheckFailed" => CancellationReason::condition_check_failed_with_item(opt_item(&r[1])?),
                                    code => CancellationReason {
                                        code: code.to_owned(),
                                        message: bytes(&r[2]).map(|b| String::from_utf8_lossy(&b).into_owned()),
                                        item: None,
                                    },
                                }),
                                _ => Err(StorageError::Internal("DDB.TXN reason".into())),
                            })
                            .collect::<Result<Vec<_>, StorageError>>()?,
                        _ => return Err(StorageError::Internal("DDB.TXN cancel reply".into())),
                    };
                    Err(match CancellationReason::resolve_key_faults(reasons) {
                        Ok(r) => StorageError::TransactionCanceled(r),
                        Err(m) => StorageError::Validation(m),
                    })
                }
                _ => Err(StorageError::Internal(format!("DDB.TXN reply {r:?}"))),
            }
        })
    }

    fn cleanup_expired_idempotency_tokens(&self, _max_age_seconds: i64) -> BoxFuture<'_, Result<u64, StorageError>> {
        // Token keys carry a Valkey TTL; nothing to sweep.
        Box::pin(async { Ok(0) })
    }
}

// ---------------- TableEngine: SQLite catalog plus Valkey data lifecycle ----------------

pub(crate) struct RmTable {
    inner: Arc<dyn StorageEngine>,
    rm: Arc<Rm>,
}

impl RmTable {
    fn create_table_checked(&self, account_id: &str, input: CreateTableInput) -> BoxFuture<'_, Result<TableDescription, StorageError>> {
        let refuse = if self.rm.cluster && input.stream_specification.as_ref().is_some_and(|s| s.stream_enabled) {
            Some(unsupported("Streams in cluster mode"))
        } else if input.vector_indexes.as_ref().is_some_and(|v| !v.is_empty()) {
            Some(unsupported("A vector index"))
        } else if self.rm.cluster && input.global_secondary_indexes.as_ref().is_some_and(|g| !g.is_empty()) {
            Some(unsupported("A global secondary index in cluster mode"))
        } else {
            None
        };
        let account_id = account_id.to_owned();
        Box::pin(async move {
            if let Some(e) = refuse {
                return Err(e);
            }
            self.inner.create_table(&account_id, input).await
        })
    }

    fn update_table_checked(&self, account_id: &str, input: UpdateTableInput) -> BoxFuture<'_, Result<TableDescription, StorageError>> {
        let refuse = if self.rm.cluster && input.stream_specification.as_ref().is_some_and(|s| s.stream_enabled) {
            Some(unsupported("Streams in cluster mode"))
        } else if input.vector_index_updates.as_ref().is_some_and(|v| !v.is_empty()) {
            Some(unsupported("A vector index"))
        } else if self.rm.cluster && input.global_secondary_index_updates.as_ref().is_some_and(|u| u.iter().any(|x| x.create.is_some())) {
            Some(unsupported("A global secondary index in cluster mode"))
        } else {
            None
        };
        let deleted: Vec<String> = input
            .global_secondary_index_updates
            .iter()
            .flatten()
            .filter_map(|u| u.delete.as_ref().map(|d| d.index_name.clone()))
            .collect();
        let created: Vec<String> = input
            .global_secondary_index_updates
            .iter()
            .flatten()
            .filter_map(|u| u.create.as_ref().map(|c| c.index_name.clone()))
            .collect();
        let account_id = account_id.to_owned();
        let table_name = input.table_name.clone();
        Box::pin(async move {
            if let Some(e) = refuse {
                return Err(e);
            }
            let before = if deleted.is_empty() { None } else { self.inner.table_key_info(&account_id, &input.table_name).await.ok() };
            let out = self.inner.update_table(&account_id, input).await?;
            if let Some(ki) = before {
                for g in ki.global_secondary_indexes.iter().filter(|g| deleted.contains(&g.index_name)) {
                    if !self.rm.cluster {
                        self.rm.cmd(redis::cmd("DDB.IDXDEL").arg(p::index_registry_key(&self.rm.prefix, &ki.table_id)).arg(&g.index_name)).await?;
                    }
                    self.rm.drop_space(&format!("{}.{}", ki.table_id, g.index_id)).await;
                }
            }
            if !created.is_empty() {
                // The catalog built its (empty) SQLite index and marked it ACTIVE;
                // build the Valkey entries from every item in one command.
                let ki = self.inner.table_key_info(&account_id, &table_name).await?;
                let mut s = self.rm.schema(&ki)?;
                s.indexes.retain(|i| !i.lsi && created.contains(&i.name));
                let mut pl = Vec::new();
                p::put_schema(&mut pl, &s);
                self.rm.cmd(redis::cmd("DDB.BACKFILL").arg(p::dir_key(&self.rm.prefix, &ki.table_id)).arg(pl)).await?;
            }
            Ok(out)
        })
    }

    fn delete_table_and_data(&self, account_id: &str, input: DeleteTableInput) -> BoxFuture<'_, Result<TableDescription, StorageError>> {
        let account_id = account_id.to_owned();
        Box::pin(async move {
            let ki = self.inner.table_key_info(&account_id, &input.table_name).await.ok();
            let out = self.inner.delete_table(&account_id, input).await?;
            if let Some(ki) = ki {
                let _ = self.rm.cmd(redis::cmd("DEL").arg(p::index_registry_key(&self.rm.prefix, &ki.table_id))).await;
                self.rm.drop_space(&ki.table_id).await;
                for g in &ki.global_secondary_indexes {
                    self.rm.drop_space(&format!("{}.{}", ki.table_id, g.index_id)).await;
                }
            }
            Ok(out)
        })
    }
}

impl Rm {
    /// Delete a space's partitions and directory. Standalone: one command.
    /// Cluster: not built (the partitions are in other slots); the data stays
    /// until the keyspace is flushed. Logged, not an error: the catalog delete
    /// already succeeded.
    async fn drop_space(&self, space: &str) {
        if self.cluster {
            // Partitions are in other slots than the directory: delete them one by one.
            let mut start: Option<Vec<u8>> = None;
            loop {
                let (members, more) = match self.dir_range(space, 0, None, start.as_deref(), 256).await {
                    Ok(x) => x,
                    Err(e) => {
                        tracing::warn!(space, error = %e, "rust-module: DeleteTable directory read failed");
                        return;
                    }
                };
                for m in &members {
                    let _ = self.cmd(redis::cmd("DEL").arg(self.pkey(space, &m[8..]))).await;
                }
                match members.last() {
                    Some(l) if more => {
                        let mut n = l.clone();
                        n.push(0);
                        start = Some(n);
                    }
                    _ => break,
                }
            }
            let _ = self.cmd(redis::cmd("DEL").arg(p::dir_key(&self.prefix, space))).await;
            return;
        }
        let r = self.cmd(redis::cmd("DDB.DROPSPACE").arg(p::dir_key(&self.prefix, space)).arg(&self.prefix).arg(space)).await;
        if let Err(e) = r {
            tracing::warn!(space, error = %e, "rust-module: DDB.DROPSPACE failed");
        }
    }
}

pub(crate) struct RmMeta {
    inner: Arc<dyn StorageEngine>,
    cluster: bool,
}

impl RmMeta {
    fn update_ttl_checked(&self, account_id: &str, table_name: &str, attribute_name: &str, enabled: bool) -> BoxFuture<'_, Result<(), StorageError>> {
        let _ = self.cluster;
        self.inner.update_ttl(account_id, table_name, attribute_name, enabled)
    }
}

/// Backups and restores reuse the SQLite catalog's machinery (backup catalog,
/// job claims, file formats, progress), with the items read from and written
/// to Valkey:
/// * Snapshot: SQLite's `open_table_snapshot` supplies the description and
///   info; its (empty) item stream is replaced by every item of the table read
///   in one `DDB.SCAN` command, so the item set is one point in time. Cost:
///   the server is blocked for the scan, and the reply holds the whole table.
/// * Restore: `bulk_load` lands items in SQLite's restore-target table (so
///   SQLite's generation fencing, counts and progress stay authoritative);
///   `finish_restore` copies them into Valkey before SQLite flips the table
///   ACTIVE, so the table is complete when it first reads as ACTIVE. The SQLite
///   copy stays in the catalog file (dead weight; proposed: drop it).
pub(crate) struct RmRestore {
    inner: Arc<dyn StorageEngine>,
    rm: Arc<Rm>,
}

impl RmRestore {
    fn open_table_snapshot_valkey(&self, account_id: &str, table_name: &str) -> BoxFuture<'_, Result<extenddb_storage::snapshot::TableSnapshot, StorageError>> {
        let (account_id, table_name) = (account_id.to_owned(), table_name.to_owned());
        Box::pin(async move {
            if self.rm.cluster {
                return Err(unsupported("A backup in cluster mode"));
            }
            let ki = self.inner.table_key_info(&account_id, &table_name).await?;
            let mut snap = self.inner.open_table_snapshot(&account_id, &table_name).await?;
            let data = RmData(self.rm.clone());
            let (items, _) = data.scan(&ki, Some(i64::MAX / 2), None, None, None, None).await?;
            snap.items = Box::pin(futures::stream::iter(items.into_iter().map(Ok)));
            snap.key_ordered = false;
            Ok(snap)
        })
    }

    fn finish_restore_valkey<'a>(&'a self, target: &'a extenddb_storage::backup_catalog::RestoreTargetKey, claim: &'a dyn extenddb_storage::backup_catalog::JobClaim, item_count: u64, size_bytes: u64) -> BoxFuture<'a, Result<extenddb_storage::restore_engine::Finished, StorageError>> {
        Box::pin(async move {
            if self.rm.cluster {
                return Err(unsupported("A restore in cluster mode"));
            }
            let ki = self.target_key_info(target).await?;
            let s = self.rm.schema(&ki)?;
            let maps = ExpressionMaps::new(HashMap::new(), HashMap::new());
            let mut esk: Option<Item> = None;
            let mut copied = 0u64;
            loop {
                let (items, lek) = self.inner.scan(&ki, Some(1000), esk.as_ref(), None, None, None).await?;
                let mut pipe = redis::pipe();
                for it in &items {
                    let mut pl = Vec::with_capacity(256);
                    put_op(&mut pl, &s, 0, it, None, None, &maps, &[0]);
                    pl.push(0);
                    pipe.cmd("DDB.WRITE").arg(self.rm.pkey(&s.table_id, &self.rm.pk_of(it, &s)?)).arg(pl);
                }
                if !items.is_empty() {
                    let _: Vec<Value> = self.rm.client.pipe(&pipe).await.map_err(map_err)?;
                }
                copied += items.len() as u64;
                match lek {
                    Some(k) => esk = Some(k),
                    None => break,
                }
            }
            tracing::info!(table = %target.table_name, copied, "rust-module: restore copied items into Valkey");
            self.inner.finish_restore(target, claim, item_count, size_bytes).await
        })
    }

    /// Key info of a CREATING restore target, from DescribeTable (the
    /// catalog's `table_key_info` serves ACTIVE tables only).
    async fn target_key_info(&self, t: &extenddb_storage::backup_catalog::RestoreTargetKey) -> Result<TableKeyInfo, StorageError> {
        if let Ok(ki) = self.inner.table_key_info(&t.account_id, &t.table_name).await {
            return Ok(ki);
        }
        let d = self.inner.describe_table(&t.account_id, extenddb_core::types::DescribeTableInput { table_name: t.table_name.clone() }).await?;
        let mut gsis = Vec::new();
        for g in d.global_secondary_indexes.iter().flatten() {
            gsis.push(self.inner.index_info_by_table_id(&d.table_id, &g.index_name).await?);
        }
        let mut lsis = Vec::new();
        for l in d.local_secondary_indexes.iter().flatten() {
            lsis.push(self.inner.index_info_by_table_id(&d.table_id, &l.index_name).await?);
        }
        Ok(TableKeyInfo {
            table_name: d.table_name.clone(),
            account_id: t.account_id.clone(),
            table_id: d.table_id.clone(),
            key_schema: d.key_schema.clone(),
            base_key_schema: d.key_schema.clone(),
            attribute_definitions: d.attribute_definitions.clone(),
            has_lsi: !lsis.is_empty(),
            global_secondary_indexes: gsis,
            local_secondary_indexes: lsis,
            stream_specification: None,
            vector_indexes: Vec::new(),
        })
    }
}

#[allow(dead_code)]
fn _uses(_: &dyn MetadataEngine, _: &dyn TableEngine) {}

// ---------------- StreamEngine: shards on the SQLite catalog, records in Valkey ----------------

/// Shard metadata (DescribeStream, ListStreams, shard validation, assignment)
/// stays on the SQLite catalog; records are written by the data commands into
/// one module log per shard (`xv:s:{<shard id>}`) and read here.
pub(crate) struct RmStream {
    inner: Arc<dyn StorageEngine>,
    rm: Arc<Rm>,
}

impl RmStream {
    fn get_stream_records_valkey(&self, account_id: &str, stream_arn: &str, shard_id: &str, after_sequence: Option<&str>, limit: i64) -> BoxFuture<'_, StreamRecordsResult> {
        let (account_id, stream_arn, shard_id) = (account_id.to_owned(), stream_arn.to_owned(), shard_id.to_owned());
        let after = after_sequence.filter(|a| !a.is_empty()).map(|a| p::parse_seq(a).ok_or(()));
        Box::pin(async move {
            // The shard must belong to the stream the ARN names (and the caller's account).
            // storage-sqlite's GetRecords answers "Stream does not exist" for a
            // shard outside the ARN's stream; validate_shard says "Shard".
            self.inner.validate_shard(&account_id, &stream_arn, &shard_id).await.map_err(|e| {
                if e.to_string() == extenddb_storage::util::shard_does_not_exist().to_string() {
                    extenddb_storage::util::stream_does_not_exist()
                } else {
                    e
                }
            })?;
            let mut pl = Vec::new();
            match after {
                None => pl.push(0),
                Some(Ok(a)) => {
                    pl.push(1);
                    p::put_u128(&mut pl, a);
                }
                Some(Err(_)) => return Err(StorageError::Validation("Invalid SequenceNumber".into())),
            }
            p::put_varint(&mut pl, limit.max(0) as u64);
            let recs = arr(self.rm.cmd(redis::cmd("DDB.SREAD").arg(self.rm.log_key(&shard_id)).arg(pl)).await?)?
                .iter()
                .filter_map(bytes)
                .map(|b| serde_json::from_slice::<StreamRecord>(&b).map_err(|e| StorageError::Internal(e.to_string())))
                .collect::<Result<Vec<_>, _>>()?;
            let last = recs.last().map(|r| r.dynamodb.sequence_number.clone());
            Ok((recs, last))
        })
    }

    /// storage-sqlite closes a shard with the last sequence number of its own
    /// record table, which is empty here; take the shard log's last number.
    fn describe_stream_valkey(&self, account_id: &str, input: &extenddb_core::types::DescribeStreamInput) -> BoxFuture<'_, Result<extenddb_core::types::StreamDescription, StorageError>> {
        let inner = self.inner.describe_stream(account_id, input);
        Box::pin(async move {
            let mut d = inner.await?;
            for sh in &mut d.shards {
                if let Some(end) = &sh.sequence_number_range.ending_sequence_number
                    && let Some(last) = bytes(&self.rm.cmd(redis::cmd("DDB.SLAST").arg(self.rm.log_key(&sh.shard_id))).await?)
                {
                    let last = String::from_utf8_lossy(&last).into_owned();
                    if last > *end {
                        sh.sequence_number_range.ending_sequence_number = Some(last);
                    }
                }
            }
            Ok(d)
        })
    }

    fn latest_sequence_number_valkey(&self, shard_id: &str) -> BoxFuture<'_, Result<Option<String>, StorageError>> {
        let k = self.rm.log_key(shard_id);
        Box::pin(async move { Ok(bytes(&self.rm.cmd(redis::cmd("DDB.SLAST").arg(k)).await?).map(|b| String::from_utf8_lossy(&b).into_owned())) })
    }

    fn write_stream_record_valkey(&self, _account_id: &str, record: &StreamRecord, shard_id: &str, _table_name: &str) -> BoxFuture<'_, Result<(), StorageError>> {
        let k = self.rm.log_key(shard_id);
        let json = serde_json::to_vec(record).map_err(|e| StorageError::Internal(e.to_string()));
        let seq = record.dynamodb.sequence_number.clone();
        let ms = (record.dynamodb.approximate_creation_date_time.max(0) as u64) * 1000;
        Box::pin(async move {
            self.rm.cmd(redis::cmd("DDB.SAPPEND").arg(k).arg(&self.rm.prefix).arg(seq.trim_start_matches('0')).arg(ms).arg(json?)).await?;
            Ok(())
        })
    }

    fn cleanup_expired_stream_records_valkey(&self, retention_hours: i64) -> BoxFuture<'_, Result<u64, StorageError>> {
        let rm = self.rm.clone();
        Box::pin(async move { rm.trim_streams(retention_hours).await })
    }
}

impl Rm {
    /// Directory members `[start, ...)` in `[lo, hi)`, up to `count`.
    async fn dir_range(&self, space: &str, lo: u64, hi: Option<u64>, start: Option<&[u8]>, count: u64) -> Result<(Vec<Vec<u8>>, bool), StorageError> {
        let mut pl = Vec::new();
        p::put_varint(&mut pl, lo);
        match hi {
            Some(h) => {
                pl.push(1);
                p::put_varint(&mut pl, h);
            }
            None => pl.push(0),
        }
        p::put_opt_bytes(&mut pl, start);
        p::put_varint(&mut pl, count);
        let a = arr(self.cmd(redis::cmd("DDB.DIRRANGE").arg(p::dir_key(&self.prefix, space)).arg(pl)).await?)?;
        let more = matches!(a.first(), Some(Value::Int(1)));
        Ok((a.iter().skip(1).filter_map(bytes).collect(), more))
    }

    /// Cluster-mode Scan: the directory lives in its own slot, so read a run
    /// of members, then query each partition with its own command (one round
    /// trip per partition). Not a snapshot, like DynamoDB's Scan.
    async fn scan_cluster(&self, t: &Target, lo: u64, hi: Option<u64>, start: Option<(Vec<u8>, Vec<u8>)>, limit: u64) -> QueryResult {
        let mut items: Vec<Item> = Vec::new();
        let mut cursor: Option<Vec<u8>> = start.as_ref().map(|s| s.0.clone());
        let mut first_entry = start.map(|s| s.1);
        loop {
            let (members, more_dir) = self.dir_range(&t.space, lo, hi, cursor.as_deref(), 64).await?;
            for m in &members {
                let want = limit - items.len() as u64;
                let entry = if Some(m) == cursor.as_ref() { first_entry.take() } else { None };
                let mut pl = Vec::new();
                p::put_opt_bytes(&mut pl, t.lsi.as_deref().map(str::as_bytes));
                p::put_bound(&mut pl, &Bound::Unbounded);
                p::put_bound(&mut pl, &Bound::Unbounded);
                p::put_bool(&mut pl, true);
                p::put_varint(&mut pl, want);
                p::put_opt_bytes(&mut pl, entry.as_deref());
                let (got, more) = page(self.cmd(redis::cmd("DDB.QUERY").arg(self.pkey(&t.space, &m[8..])).arg(pl)).await?)?;
                items.extend(got);
                if items.len() as u64 >= limit {
                    let is_last = m == members.last().expect("non-empty");
                    let any_more = more || !is_last || more_dir;
                    let lek = if any_more { items.last().map(|i| t.lek(i)) } else { None };
                    return Ok((items, lek));
                }
            }
            if !more_dir || members.is_empty() {
                return Ok((items, None));
            }
            // Next run starts after the last member read.
            let mut next = members.last().expect("non-empty").clone();
            next.push(0);
            cursor = Some(next);
            first_entry = None;
        }
    }

    async fn trim_streams(&self, retention_hours: i64) -> Result<u64, StorageError> {
        let cutoff = now_ms().saturating_sub(retention_hours.max(0) as u64 * 3_600_000);
        let v = self.cmd(redis::cmd("DDB.STRIM").arg(p::dir_key(&self.prefix, "__streams")).arg(cutoff)).await?;
        Ok(match v {
            Value::Int(n) => n.max(0) as u64,
            _ => 0,
        })
    }
}

/// Background workers the SQLite runtime hooks cannot provide (theirs run
/// against the SQLite engine): stream retention and the TTL sweep.
mod workers {
    use super::*;

    /// DynamoDB keeps stream records 24 hours.
    const STREAM_RETENTION_HOURS: i64 = 24;
    const TRIM_EVERY: std::time::Duration = std::time::Duration::from_secs(300);

    pub(super) fn spawn(rm: Arc<Rm>) {
        let r = rm.clone();
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(TRIM_EVERY).await;
                if let Err(e) = r.trim_streams(STREAM_RETENTION_HOURS).await {
                    tracing::warn!(error = %e, "rust-module: stream retention trim failed");
                }
            }
        });
        let every = std::env::var("XV_RM_TTL_SWEEP_SECS").ok().and_then(|v| v.parse().ok()).unwrap_or(60u64);
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(std::time::Duration::from_secs(every)).await;
                if let Err(e) = ttl_sweep(&rm).await {
                    tracing::warn!(error = %e, "rust-module: TTL sweep failed");
                }
            }
        });
    }

    /// Scan every TTL-enabled table and delete expired items with the
    /// condition `attribute_exists(#ttl) AND #ttl <= :now` and the TTL
    /// service identity, as `extenddb@2ef5613:crates/storage-sqlite/src/workers.rs:195-306`
    /// does. A full scan per sweep (proposed: an expiry index kept by the
    /// write command).
    pub(super) async fn ttl_sweep(rm: &Arc<Rm>) -> Result<u64, StorageError> {
        let tables = rm.catalog.all_tables_with_ttl().await?;
        let now = now_ms() / 1000;
        let data = RmData(rm.clone());
        let identity = extenddb_core::types::UserIdentity { identity_type: "Service".into(), principal_id: "dynamodb.amazonaws.com".into() };
        let mut deleted = 0u64;
        for (account_id, table_name, ttl_attribute) in tables {
            let ki = match rm.catalog.table_key_info(&account_id, &table_name).await {
                Ok(k) => k,
                Err(_) => continue,
            };
            let view = ki.stream_specification.as_ref().filter(|s| s.stream_enabled).and_then(|s| s.stream_view_type);
            let cap = view.map(|vt| StreamCapture { view_type: vt, user_identity: Some(identity.clone()), region: Arc::from(rm.region.as_str()) });
            let (cond, maps) = ttl_condition(&ttl_attribute, now);
            let mut esk: Option<Item> = None;
            loop {
                let (items, lek) = data.scan(&ki, Some(500), esk.as_ref(), None, None, None).await?;
                for it in &items {
                    let expired = matches!(it.get(&ttl_attribute), Some(extenddb_core::types::AttributeValue::N(n)) if n.parse::<f64>().is_ok_and(|v| v <= now as f64));
                    if !expired {
                        continue;
                    }
                    let key: Item = ki.base_key_schema.iter().filter_map(|k| it.get(&k.attribute_name).map(|v| (k.attribute_name.clone(), v.clone()))).collect();
                    match data.delete_item(&ki, &key, false, Some(&cond), &maps, cap.as_ref()).await {
                        Ok(_) => deleted += 1,
                        Err(StorageError::ConditionFailed(_)) => {}
                        Err(e) => tracing::warn!(error = %e, table = %table_name, "rust-module: TTL delete failed"),
                    }
                }
                match lek {
                    Some(k) => esk = Some(k),
                    None => break,
                }
            }
        }
        if deleted > 0 {
            tracing::info!(deleted, "rust-module: TTL sweep deleted expired items");
        }
        Ok(deleted)
    }

    fn ttl_condition(attr: &str, now: u64) -> (Expr, ExpressionMaps) {
        let path = vec![PathElement::Attribute("#ttl".to_owned())];
        let cond = Expr::And(
            Box::new(Expr::Function { name: "attribute_exists".to_owned(), args: vec![Expr::Path(path.clone())] }),
            Box::new(Expr::Compare { left: Box::new(Expr::Path(path)), op: CompareOp::Le, right: Box::new(Expr::Placeholder("now".to_owned())) }),
        );
        let names = HashMap::from([("ttl".to_owned(), attr.to_owned())]);
        let values = HashMap::from([("now".to_owned(), extenddb_core::types::AttributeValue::N(now.to_string()))]);
        (cond, ExpressionMaps::new(names, values))
    }
}
