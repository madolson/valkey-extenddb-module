// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! DataEngine, ported from the hybrid `rust-module` layout
//! (`crates/valkey-extenddb-storage/src/layouts/rust_module/mod.rs`) with the
//! same semantics: one `DDB.*` command per call, conditions and update
//! expressions evaluated in the module. What changed: the schema carries
//! `state`, so the module reads the table state (GSIs, counters, TTL index,
//! stream shards) itself; the stream section names no shard (no catalog read
//! per write); a write to a table whose state is gone is `TableNotFound`.

use std::collections::HashMap;
use std::sync::Arc;

use extenddb_core::expression::{CompareOp, Expr, ExpressionMaps, KeyCondition, PathElement, SortKeyCondition, UpdateAction};
use extenddb_core::types::{
    CancellationReason, IndexInfo, IndexType, Item, KeyType, ProjectionType, ReturnValuesOnConditionCheckFailure,
    ScalarAttributeType, TableKeyInfo,
};
use extenddb_storage::error::StorageError;
use extenddb_storage::{DataEngine, IdempotencyKey, ItemPairResult, QueryResult, StreamCapture, TransactGetOp, TransactWriteOp};
use futures::future::BoxFuture;
use redis::Value;
use xv_ddb_proto::{self as p, AttrDef, Bound, IndexDef, Proj, Schema};

use super::Core;

/// Idempotency window for ClientRequestToken (DynamoDB: 10 minutes).
const TOKEN_TTL_MS: u64 = 600_000;



pub(crate) fn map_err(e: redis::RedisError) -> StorageError {
    if e.code() == Some("DDBNF") {
        return StorageError::TableNotFound(e.detail().unwrap_or_default().to_owned());
    }
    crate::errors::map_redis(e)
}

pub(crate) fn bytes(v: &Value) -> Option<Vec<u8>> {
    match v {
        Value::BulkString(b) => Some(b.clone()),
        _ => None,
    }
}
pub(crate) fn status(v: &Value) -> &str {
    match v {
        Value::SimpleString(s) => s.as_str(),
        Value::Okay => "OK",
        Value::BulkString(b) => std::str::from_utf8(b).unwrap_or(""),
        _ => "",
    }
}
pub(crate) fn arr(v: Value) -> Result<Vec<Value>, StorageError> {
    match v {
        Value::Array(a) => Ok(a),
        other => Err(StorageError::Internal(format!("unexpected DDB reply {other:?}"))),
    }
}
pub(crate) fn item_of(b: &[u8]) -> Result<Item, StorageError> {
    p::decode_item(b).map_err(|e| StorageError::Internal(e.to_string()))
}
pub(crate) fn opt_item(v: &Value) -> Result<Option<Item>, StorageError> {
    bytes(v).map(|b| item_of(&b)).transpose()
}

pub(crate) fn names(ks: &[extenddb_core::types::KeySchemaElement], t: KeyType) -> Vec<String> {
    ks.iter().filter(|k| k.key_type == t).map(|k| k.attribute_name.clone()).collect()
}

pub(crate) fn index_def(ki: &TableKeyInfo, i: &IndexInfo) -> IndexDef {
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

fn vector_json(ki: &TableKeyInfo) -> String {
    if ki.vector_indexes.is_empty() {
        return String::new();
    }
    let v: Vec<serde_json::Value> = ki
        .vector_indexes
        .iter()
        .map(|x| {
            serde_json::json!({"n": x.index_name, "d": x.dimensions, "a": x.vector_attribute_name,
                               "s": x.search_schema, "p": x.projection})
        })
        .collect();
    serde_json::Value::Array(v).to_string()
}

impl Core {
    /// The write schema of a table (base key schema, every index).
    pub(crate) fn schema(&self, ki: &TableKeyInfo) -> Result<Schema, StorageError> {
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
            // Cluster too: every key of a table is in the table's slot (`p::table_slot`).
            in_command_dirs: true,
            max_item_bytes: self.max_item_bytes,
            state: true,
            vector_json: vector_json(ki),
        })
    }

    pub(crate) fn pkey(&self, space: &str, pk_enc: &[u8]) -> Vec<u8> {
        p::partition_key(&self.prefix, space, pk_enc)
    }

    pub(crate) fn pk_of(&self, item: &Item, s: &Schema) -> Result<Vec<u8>, StorageError> {
        p::key_tuple(item, &s.hash).ok_or_else(|| StorageError::Internal("missing or invalid partition key".into()))
    }

    pub(crate) async fn cmd(&self, c: &redis::Cmd) -> Result<Value, StorageError> {
        self.client.query::<Value>(c).await.map_err(map_err)
    }

    /// An item write. With `data_sync_replicas` = n > 0, `WAIT n t` rides in the same
    /// pipeline; fewer acks than n is `Transient` (503): the write applied on the primary but is
    /// not known to survive a failover, so the client must not take it as durable.
    pub(crate) async fn wcmd(&self, c: &redis::Cmd) -> Result<Value, StorageError> {
        let (n, t) = self.data_sync;
        if n == 0 {
            return self.cmd(c).await;
        }
        let mut p = redis::pipe();
        p.ignore_errors();
        p.add_command(c.clone()).cmd("WAIT").arg(n).arg(t);
        let mut r: Vec<Value> = self.client.pipe(&p).await.map_err(map_err)?;
        if r.len() != 2 {
            return Err(StorageError::Internal("short pipeline reply".into()));
        }
        let w = r.pop().unwrap_or(Value::Nil);
        let v = r.pop().unwrap_or(Value::Nil);
        if let Value::ServerError(e) = v {
            return Err(map_err(redis::RedisError::from(e)));
        }
        let acks: i64 = redis::from_redis_value(w).unwrap_or(0);
        if acks < i64::from(n) {
            return Err(StorageError::Transient(format!("write not acknowledged by {n} replica(s) within {t} ms (WAIT answered {acks})")));
        }
        Ok(v)
    }

    /// One single-item write. Returns (status, old, new).
    #[allow(clippy::too_many_arguments)]
    async fn write(&self, ki: &TableKeyInfo, s: &Schema, tag: u8, item: &Item, actions: Option<&[UpdateAction]>, cond: Option<&Expr>, maps: &ExpressionMaps, stream: Option<&StreamCapture>, flags: u8) -> Result<(String, Option<Item>, Option<Item>), StorageError> {
        let pk = self.pk_of(item, s)?;
        let ss = self.stream_section(ki, stream)?;
        let mut pl = Vec::with_capacity(256);
        put_op(&mut pl, s, tag, item, actions, cond, maps, &ss);
        pl.push(flags);
        let r = arr(self.wcmd(redis::cmd("DDB.WRITE").arg(self.pkey(&s.table_id, &pk)).arg(pl)).await?)?;
        let [st, old, new, pf] = r.as_slice() else { return Err(StorageError::Internal("DDB.WRITE reply".into())) };
        let _ = pf;
        Ok((status(st).to_owned(), opt_item(old)?, opt_item(new)?))
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn put_op(out: &mut Vec<u8>, s: &Schema, tag: u8, item: &Item, actions: Option<&[UpdateAction]>, cond: Option<&Expr>, maps: &ExpressionMaps, stream: &[u8]) {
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

impl Core {
    /// The stream part of a write payload: `[0]` without a capture, else
    /// `[2]` and the record's fixed fields; the module takes the shard and
    /// view type from the table state (no catalog read per write).
    fn stream_section(&self, ki: &TableKeyInfo, cap: Option<&StreamCapture>) -> Result<Vec<u8>, StorageError> {
        let Some(cap) = cap else { return Ok(vec![0]) };
        let mut out = vec![2];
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
}

pub(crate) fn now_ms() -> u64 {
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
pub(crate) fn page(v: Value) -> Result<(Vec<Item>, bool), StorageError> {
    let a = arr(v)?;
    let more = matches!(a.first(), Some(Value::Int(1)));
    let items = a.iter().skip(1).filter_map(bytes).map(|b| item_of(&b)).collect::<Result<Vec<_>, _>>()?;
    Ok((items, more))
}

/// Items one Query or Scan command returns at most: the engine asks for
/// chunks of up to 1,024; a caller passing no limit gets pages of this size
/// (with a LastEvaluatedKey), so no command walks a whole table.
pub(crate) const MAX_PAGE_ITEMS: u64 = 10_000;

pub(crate) fn limit_of(limit: Option<i64>) -> u64 {
    limit.map_or(MAX_PAGE_ITEMS, |l| (l.max(0) as u64).min(MAX_PAGE_ITEMS))
}

// ---------------- DataEngine ----------------

/// The data plane: every call is one `DDB.*` command.
pub struct NativeData(pub Arc<Core>);

impl DataEngine for NativeData {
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

    fn as_vector_search(&self) -> Option<&dyn extenddb_storage::VectorSearchEngine> {
        Some(self)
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
            let _ = dirs;
            let mut pl = Vec::with_capacity(1024);
            p::put_varint(&mut pl, parts.len() as u64);
            for (head, rv, cap) in parts {
                pl.extend_from_slice(&head);
                match cap {
                    Some((ki, _item, c)) => pl.extend_from_slice(&self.0.stream_section(&ki, Some(&c))?),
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
            let r = arr(self.0.wcmd(&c).await?)?;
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
