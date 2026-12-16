// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! `xvddb`: a Valkey module that stores DynamoDB partitions as a native type
//! and evaluates conditions and update expressions server-side with
//! `extenddb-core`, the evaluator every ExtendDB backend calls.
//!
//! One key per partition (`xv:p:{<space>:<hash>}:<enc pk>`) holds an ordered
//! map from encoded sort key to the encoded item, plus one ordered map per LSI.
//! A GSI is its own space (`<table_id>.<index_id>`) of the same type, keyed by
//! `enc(gsi sk) enc(base pk) enc(base sk)`. A scan directory per space
//! (`xv:d:{<space>}`, same type) lists the partitions in hash order.
//!
//! Commands are `DDB.<OP> <key>... <payload>` (see `xv-ddb-proto`). Writes
//! replicate verbatim: every command is deterministic given its arguments.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::ops::Bound as SB;
use std::os::raw::{c_int, c_void};

use extenddb_core::expression::{self, ExpressionMaps, UpdateAction};
use extenddb_core::types::{
    item_size_bytes, AttributeDefinition, AttributeValue, Item, KeySchemaElement, KeyType, ScalarAttributeType, StreamEventName,
    StreamRecord, StreamRecordData, StreamViewType, UserIdentity,
};
use extenddb_core::validation::{self, IndexKeyRef, SecondaryIndexEmptyContext};
use valkey_module::alloc::ValkeyAlloc;
use valkey_module::defrag::Defrag;
use valkey_module::key::ValkeyKeyWritable;
use valkey_module::native_types::ValkeyType;
use valkey_module::{raw, valkey_module, Context, ValkeyError, ValkeyResult, ValkeyString, ValkeyValue};
use xv_ddb_proto::{self as p, Bound, IndexDef, Proj, Rd, Schema};

pub mod bulk;
pub mod cat;
pub mod snap;
pub mod native;
pub mod vector;

// ---------------- the native type ----------------

pub use xv_ddb_proto::entries::Entries;

#[derive(Default, Debug)]
pub struct Part {
    pub items: Entries,
    pub lsi: BTreeMap<String, Entries>,
}

impl Part {
    fn is_empty(&self) -> bool {
        self.items.is_empty() && self.lsi.values().all(Entries::is_empty)
    }
}

/// One stream shard's records: sequence number -> (created ms, record JSON).
/// A sequence number is `(epoch << 64) | counter` (`p::format_seq`); the
/// hybrid layouts use epoch 0.
#[derive(Default, Debug)]
pub struct Log {
    pub last: u128,
    pub recs: BTreeMap<u128, (u64, Vec<u8>)>,
}

#[derive(Debug)]
pub enum Val {
    Part(Part),
    Dir(BTreeSet<Vec<u8>>),
    Log(Log),
}

const ENC_VER: u8 = 1;

fn put_entries(out: &mut Vec<u8>, m: &Entries) {
    p::put_varint(out, m.len() as u64);
    for (k, v) in m.iter() {
        p::put_bytes(out, k);
        p::put_bytes(out, v);
    }
}

fn read_entries(r: &mut Rd<'_>) -> p::R<Entries> {
    let n = r.count()?;
    let mut v = Vec::with_capacity(n);
    for _ in 0..n {
        let k = r.bytes()?.to_vec();
        v.push((k, r.bytes()?.to_vec()));
    }
    Ok(v.into_iter().collect())
}

pub fn serialize_val(v: &Val) -> Vec<u8> {
    let mut out = vec![ENC_VER];
    match v {
        Val::Part(pt) => {
            out.push(0);
            put_entries(&mut out, &pt.items);
            p::put_varint(&mut out, pt.lsi.len() as u64);
            for (name, m) in &pt.lsi {
                p::put_str(&mut out, name);
                put_entries(&mut out, m);
            }
        }
        Val::Dir(d) => {
            out.push(1);
            p::put_varint(&mut out, d.len() as u64);
            d.iter().for_each(|m| p::put_bytes(&mut out, m));
        }
        Val::Log(l) => {
            out.push(3);
            p::put_u128(&mut out, l.last);
            p::put_varint(&mut out, l.recs.len() as u64);
            for (seq, (ms, j)) in &l.recs {
                p::put_u128(&mut out, *seq);
                p::put_varint(&mut out, *ms);
                p::put_bytes(&mut out, j);
            }
        }
    }
    out
}

pub fn deserialize_val(b: &[u8]) -> p::R<Val> {
    let mut r = Rd::new(b);
    if r.u8()? != ENC_VER {
        return Err(p::DecodeError("value version"));
    }
    Ok(match r.u8()? {
        0 => {
            let items = read_entries(&mut r)?;
            let n = r.count()?;
            let mut lsi = BTreeMap::new();
            for _ in 0..n {
                let name = r.string()?;
                lsi.insert(name, read_entries(&mut r)?);
            }
            Val::Part(Part { items, lsi })
        }
        1 => {
            let n = r.count()?;
            Val::Dir((0..n).map(|_| r.bytes().map(<[u8]>::to_vec)).collect::<p::R<_>>()?)
        }
        t @ (2 | 3) => {
            let wide = t == 3;
            let last = if wide { r.u128()? } else { u128::from(r.varint()?) };
            let n = r.count()?;
            let mut recs = BTreeMap::new();
            for _ in 0..n {
                let seq = if wide { r.u128()? } else { u128::from(r.varint()?) };
                let ms = r.varint()?;
                recs.insert(seq, (ms, r.bytes()?.to_vec()));
            }
            Val::Log(Log { last, recs })
        }
        _ => return Err(p::DecodeError("value tag")),
    })
}

fn val_mem(v: &Val) -> usize {
    // Approximate: payload bytes plus per-entry BTreeMap and Vec overhead.
    const ENTRY: usize = 2 * 24 + 16;
    let _ = ENTRY;
    let ent = |m: &Entries| m.heap_bytes();
    std::mem::size_of::<Val>()
        + match v {
            Val::Part(pt) => ent(&pt.items) + pt.lsi.iter().map(|(n, m)| n.len() + ent(m)).sum::<usize>(),
            Val::Dir(d) => d.iter().map(|m| m.capacity() + 24 + 16).sum(),
            Val::Log(l) => l.recs.values().map(|(_, j)| j.capacity() + 8 + 8 + 24 + 16).sum(),
        }
}

pub(crate) static DDB_TYPE: ValkeyType = ValkeyType::new(
    "xvddbpart",
    ENC_VER as i32,
    raw::RedisModuleTypeMethods {
        version: raw::REDISMODULE_TYPE_METHOD_VERSION as u64,
        rdb_load: Some(rdb_load),
        rdb_save: Some(rdb_save),
        aof_rewrite: Some(aof_rewrite),
        free: Some(free),
        digest: None,
        mem_usage: Some(mem_usage),
        aux_load: None,
        aux_save: None,
        aux_save2: None,
        aux_save_triggers: 0,
        free_effort: None,
        unlink: None,
        copy: None,
        defrag: Some(defrag),
        copy2: None,
        free_effort2: None,
        mem_usage2: None,
        unlink2: None,
    },
);

unsafe extern "C" fn free(value: *mut c_void) {
    drop(unsafe { Box::from_raw(value.cast::<Val>()) });
}

unsafe extern "C" fn mem_usage(value: *const c_void) -> usize {
    val_mem(unsafe { &*value.cast::<Val>() })
}

unsafe extern "C" fn rdb_save(rdb: *mut raw::RedisModuleIO, value: *mut c_void) {
    let v = unsafe { &*value.cast::<Val>() };
    raw::save_slice(rdb, &serialize_val(v));
}

unsafe extern "C" fn rdb_load(rdb: *mut raw::RedisModuleIO, encver: c_int) -> *mut c_void {
    if encver != i32::from(ENC_VER) {
        return std::ptr::null_mut();
    }
    let Ok(buf) = raw::load_string_buffer(rdb) else { return std::ptr::null_mut() };
    match deserialize_val(buf.as_ref()) {
        Ok(v) => Box::into_raw(Box::new(v)).cast::<c_void>(),
        Err(_) => std::ptr::null_mut(),
    }
}

/// AOF rewrite: one `DDB.LOADRAW <key> <serialized value>` per key.
unsafe extern "C" fn aof_rewrite(aof: *mut raw::RedisModuleIO, key: *mut raw::RedisModuleString, value: *mut c_void) {
    let v = unsafe { &*value.cast::<Val>() };
    let blob = serialize_val(v);
    unsafe {
        raw::RedisModule_EmitAOF.unwrap()(
            aof,
            c"DDB.LOADRAW".as_ptr(),
            c"sb".as_ptr(),
            key,
            blob.as_ptr().cast::<std::os::raw::c_char>(),
            blob.len(),
        );
    }
}

/// Defrag: moves the top-level allocation only. The BTreeMap nodes and item
/// buffers are Rust allocations (through ValkeyAlloc, so they are counted in
/// used_memory) that this callback does not relocate.
unsafe extern "C" fn defrag(ctx: *mut raw::RedisModuleDefragCtx, _key: *mut raw::RedisModuleString, value: *mut *mut c_void) -> i32 {
    let d = Defrag::new(ctx);
    let moved = unsafe { d.alloc(*value) };
    if !moved.is_null() {
        unsafe { *value = moved };
    }
    0
}

/// A binary-safe key name. `Context::create_string` goes through `CString::new`
/// and panics (aborting valkey-server) on a NUL byte, which encoded keys contain.
pub(crate) fn vs<T: AsRef<[u8]>>(ctx: &Context, b: T) -> ValkeyString {
    ValkeyString::create_from_slice(ctx.get_raw(), b.as_ref())
}

// ---------------- errors and replies ----------------

pub(crate) fn verr(msg: impl std::fmt::Display) -> ValkeyError {
    ValkeyError::String(format!("DDBV {msg}"))
}
pub(crate) fn perr(e: p::DecodeError) -> ValkeyError {
    ValkeyError::String(format!("DDBP {e}"))
}
fn bulk(b: Option<Vec<u8>>) -> ValkeyValue {
    b.map_or(ValkeyValue::Null, ValkeyValue::StringBuffer)
}

// ---------------- key store: opens each key once per command ----------------

struct Opened {
    key: ValkeyKeyWritable,
    /// Pointer into the key's value when it existed; else a pending new value.
    existing: Option<*mut Part>,
    pending: Option<Box<Part>>,
    space: String,
    pk_enc: Vec<u8>,
}

pub(crate) struct Store<'c> {
    ctx: &'c Context,
    prefix: String,
    dirs: bool,
    open: HashMap<Vec<u8>, Opened>,
    /// Module-native: (item count, size bytes) deltas per table state key.
    counters: HashMap<Vec<u8>, (i64, i64)>,
}

impl<'c> Store<'c> {
    pub(crate) fn new(ctx: &'c Context, prefix: &str, dirs: bool) -> Self {
        Self { ctx, prefix: prefix.to_owned(), dirs, open: HashMap::new(), counters: HashMap::new() }
    }

    fn part(&mut self, space: &str, pk_enc: &[u8]) -> ValkeyResult<&mut Part> {
        let name = p::partition_key(&self.prefix, space, pk_enc);
        if !self.open.contains_key(&name) {
            let key = self.ctx.open_key_writable(&vs(self.ctx, name.clone()))?;
            let existing = match key.get_value::<Val>(&DDB_TYPE)? {
                Some(Val::Part(pt)) => Some(pt as *mut Part),
                Some(_) => return Err(ValkeyError::WrongType),
                None => None,
            };
            let pending = if existing.is_none() { Some(Box::default()) } else { None };
            self.open.insert(name.clone(), Opened { key, existing, pending, space: space.to_owned(), pk_enc: pk_enc.to_vec() });
        }
        let o = self.open.get_mut(&name).expect("opened");
        Ok(match (o.existing, o.pending.as_mut()) {
            (Some(ptr), _) => unsafe { &mut *ptr },
            (None, Some(b)) => b,
            _ => unreachable!(),
        })
    }

    /// Persist new partitions, delete emptied ones, keep the scan directories.
    pub(crate) fn finish(self) -> ValkeyResult<u8> {
        let mut flags = 0u8;
        let mut dir_add: Vec<(String, Vec<u8>)> = Vec::new();
        let mut dir_del: Vec<(String, Vec<u8>)> = Vec::new();
        for (_, o) in self.open {
            match (o.existing, o.pending) {
                (Some(ptr), _) => {
                    if unsafe { &*ptr }.is_empty() {
                        o.key.delete()?;
                        flags |= 2;
                        dir_del.push((o.space, o.pk_enc));
                    }
                }
                (None, Some(b)) => {
                    if !b.is_empty() {
                        o.key.set_value(&DDB_TYPE, Val::Part(*b))?;
                        flags |= 1;
                        dir_add.push((o.space, o.pk_enc));
                    }
                }
                _ => {}
            }
        }
        if self.dirs {
            for (space, pk, add) in dir_add.into_iter().map(|(s, k)| (s, k, true)).chain(dir_del.into_iter().map(|(s, k)| (s, k, false))) {
                dir_update(self.ctx, &self.prefix, &space, &p::dir_member(&pk), add)?;
            }
        }
        native::flush_counters(self.ctx, self.counters)?;
        Ok(flags)
    }
}

fn dir_update(ctx: &Context, prefix: &str, space: &str, member: &[u8], add: bool) -> ValkeyResult<bool> {
    dir_update_key(ctx, &p::dir_key(prefix, space), member, add)
}

fn dir_update_key(ctx: &Context, dir: &[u8], member: &[u8], add: bool) -> ValkeyResult<bool> {
    let key = ctx.open_key_writable(&vs(ctx, dir))?;
    match key.get_value::<Val>(&DDB_TYPE)? {
        Some(Val::Dir(d)) => {
            let changed = if add { d.insert(member.to_vec()) } else { d.remove(member) };
            if d.is_empty() {
                key.delete()?;
            }
            Ok(changed)
        }
        Some(_) => Err(ValkeyError::WrongType),
        None if add => {
            key.set_value(&DDB_TYPE, Val::Dir(BTreeSet::from([member.to_vec()])))?;
            Ok(true)
        }
        None => Ok(false),
    }
}

// ---------------- schema helpers ----------------

fn ks(hash: &[String], range: &[String]) -> Vec<KeySchemaElement> {
    hash.iter()
        .map(|n| KeySchemaElement { attribute_name: n.clone(), key_type: KeyType::Hash })
        .chain(range.iter().map(|n| KeySchemaElement { attribute_name: n.clone(), key_type: KeyType::Range }))
        .collect()
}

fn attr_defs(s: &Schema) -> Vec<AttributeDefinition> {
    s.attr_defs
        .iter()
        .map(|a| AttributeDefinition {
            attribute_name: a.name.clone(),
            attribute_type: match a.ty {
                1 => ScalarAttributeType::N,
                2 => ScalarAttributeType::B,
                _ => ScalarAttributeType::S,
            },
        })
        .collect()
}

fn has_keys(item: &Item, idx: &IndexDef) -> bool {
    idx.hash.iter().chain(idx.range.iter()).all(|n| item.contains_key(n))
        && match &idx.proj {
            Proj::Vector { attr, .. } => item.contains_key(attr),
            _ => true,
        }
}

fn project(item: &Item, raw: &[u8], idx: &IndexDef, s: &Schema) -> Vec<u8> {
    let names: Vec<&String> = match &idx.proj {
        Proj::Vector { attr, all, keep } => return vector::entry(item, attr, *all, keep, idx, s),
        Proj::All => return raw.to_vec(),
        Proj::KeysOnly => s.hash.iter().chain(&s.range).chain(&idx.hash).chain(&idx.range).collect(),
        Proj::Include(extra) => s.hash.iter().chain(&s.range).chain(&idx.hash).chain(&idx.range).chain(extra).collect(),
    };
    let mut out = Item::new();
    for n in names {
        if let Some(v) = item.get(n) {
            out.insert(n.clone(), v.clone());
        }
    }
    p::encode_item(&out)
}

/// Apply the index changes for one base-item change (old -> new).
pub(crate) fn maintain_indexes(
    st: &mut Store<'_>,
    s: &Schema,
    pk_enc: &[u8],
    sk_enc: &[u8],
    old: Option<&Item>,
    new: Option<(&Item, &[u8])>,
) -> ValkeyResult<()> {
    for idx in &s.indexes {
        let old_k = old.filter(|o| has_keys(o, idx));
        let new_k = new.filter(|(n, _)| has_keys(n, idx));
        if old_k.is_none() && new_k.is_none() {
            continue;
        }
        if idx.lsi {
            let entry = |it: &Item| -> Vec<u8> {
                let mut k = p::key_tuple(it, &idx.range).unwrap_or_default();
                k.extend_from_slice(sk_enc);
                k
            };
            let pt = st.part(&s.table_id, pk_enc)?;
            let m = pt.lsi.entry(idx.name.clone()).or_default();
            if let Some(o) = old_k {
                m.remove(&entry(o));
            }
            if let Some((n, raw)) = new_k {
                m.insert(entry(n), project(n, raw, idx, s));
            }
            if m.is_empty() {
                pt.lsi.remove(&idx.name);
            }
        } else {
            if !s.in_command_dirs {
                return Err(ValkeyError::Str("DDBU GSI maintenance needs in-command index keys (standalone only)"));
            }
            let entry = |it: &Item| -> Option<(Vec<u8>, Vec<u8>)> {
                let ipk = p::key_tuple(it, &idx.hash)?;
                let mut k = p::key_tuple(it, &idx.range)?;
                k.extend_from_slice(pk_enc);
                k.extend_from_slice(sk_enc);
                Some((ipk, k))
            };
            if let Some((ipk, k)) = old_k.and_then(entry) {
                st.part(&idx.space, &ipk)?.items.remove(&k);
            }
            if let Some((n, raw)) = new_k
                && let Some((ipk, k)) = entry(n)
            {
                let v = project(n, raw, idx, s);
                st.part(&idx.space, &ipk)?.items.insert(k, v);
            }
        }
    }
    Ok(())
}

fn idx_refs(s: &Schema) -> Vec<(String, Vec<KeySchemaElement>)> {
    s.indexes.iter().map(|i| (i.name.clone(), ks(&i.hash, &i.range))).collect()
}


pub(crate) fn decode(b: &[u8]) -> ValkeyResult<Item> {
    p::decode_item(b).map_err(perr)
}

// ---------------- one write op (shared by single-item commands and DDB.TXN) ----------------

enum OpKind {
    Put { item_raw: Vec<u8> },
    Delete,
    Update { actions: Vec<UpdateAction> },
    Check,
}

struct Op {
    schema: Schema,
    key_item: Item,
    kind: OpKind,
    cond: Option<expression::Expr>,
    maps: ExpressionMaps,
    stream: Option<StreamSpec>,
    /// Module-native: the table state read for this op.
    state: Option<native::TableState>,
}

/// The stream record to append with the write (RFC-0003 5.1: one atomic unit).
/// Event id and time come from the client so a replica replaying the command
/// verbatim builds the identical record.
struct StreamSpec {
    /// Empty when the table state picks the shard (`resolve`).
    log_key: Vec<u8>,
    /// Module-native: shard and view type from the table state, sequence
    /// numbers carry the replication epoch.
    resolve: bool,
    view: StreamViewType,
    region: String,
    user_identity: Option<UserIdentity>,
    event_id: String,
    created_ms: u64,
    key_names: Vec<String>,
}

pub(crate) fn view_of(d: u8) -> StreamViewType {
    match d {
        0 => StreamViewType::KeysOnly,
        1 => StreamViewType::NewImage,
        2 => StreamViewType::OldImage,
        _ => StreamViewType::NewAndOldImages,
    }
}

/// Stream section: tag 0 none, 1 explicit log key and view type (hybrid
/// layouts), 2 resolved from the table state (module-native).
fn read_stream(r: &mut Rd<'_>) -> ValkeyResult<Option<StreamSpec>> {
    let tag = r.u8().map_err(perr)?;
    if tag == 0 {
        return Ok(None);
    }
    let resolve = tag == 2;
    let (log_key, view) = if resolve {
        (Vec::new(), StreamViewType::KeysOnly)
    } else {
        (r.bytes().map_err(perr)?.to_vec(), view_of(r.u8().map_err(perr)?))
    };
    let region = r.string().map_err(perr)?;
    let user_identity = if r.bool().map_err(perr)? {
        let identity_type = r.string().map_err(perr)?;
        Some(UserIdentity { identity_type, principal_id: r.string().map_err(perr)? })
    } else {
        None
    };
    let event_id = r.string().map_err(perr)?;
    let created_ms = r.varint().map_err(perr)?;
    let key_names = r.strings().map_err(perr)?;
    Ok(Some(StreamSpec { log_key, resolve, view, region, user_identity, event_id, created_ms, key_names }))
}

/// Append the record of one applied write to its shard log. `target`: the
/// resolved (log key, view, epoch) for a module-native write.
fn append_record(ctx: &Context, prefix: &str, sp: &StreamSpec, target: Option<(&[u8], StreamViewType, u64)>, old: Option<&Item>, new: Option<&Item>) -> ValkeyResult<()> {
    let (log_key, view, epoch) = match target {
        Some((k, v, e)) => (k, v, e),
        None => (sp.log_key.as_slice(), sp.view, 0),
    };
    let event_name = match (old, new) {
        (None, Some(_)) => StreamEventName::Insert,
        (Some(_), Some(_)) => StreamEventName::Modify,
        (Some(_), None) => StreamEventName::Remove,
        (None, None) => return Ok(()),
    };
    let source = new.or(old).expect("an image");
    let keys: Item = sp.key_names.iter().filter_map(|n| source.get(n).map(|v| (n.clone(), v.clone()))).collect();
    let new_image = matches!(view, StreamViewType::NewImage | StreamViewType::NewAndOldImages).then(|| new.cloned()).flatten();
    let old_image = matches!(view, StreamViewType::OldImage | StreamViewType::NewAndOldImages).then(|| old.cloned()).flatten();
    let key = ctx.open_key_writable(&vs(ctx, log_key))?;
    let created = match key.get_value::<Val>(&DDB_TYPE)? {
        Some(Val::Log(_)) => false,
        Some(_) => return Err(ValkeyError::WrongType),
        None => {
            key.set_value(&DDB_TYPE, Val::Log(Log::default()))?;
            true
        }
    };
    let Some(Val::Log(log)) = key.get_value::<Val>(&DDB_TYPE)? else { unreachable!() };
    let seq = if epoch == 0 {
        (log.last + 1).max(u128::from(sp.created_ms) * 1000)
    } else {
        // Epoch high, the shard's own counter low: a number minted after a
        // failover (higher epoch) sorts after every number minted before it,
        // even when the tail of the old primary's log was lost.
        (u128::from(epoch) << 64) | u128::from((log.last as u64).saturating_add(1))
    };
    log.last = seq;
    let rec = StreamRecord {
        event_id: sp.event_id.clone(),
        event_name,
        event_version: "1.1".to_owned(),
        event_source: "aws:dynamodb".to_owned(),
        aws_region: sp.region.clone(),
        dynamodb: StreamRecordData {
            approximate_creation_date_time: (sp.created_ms / 1000) as i64,
            keys,
            new_image,
            old_image,
            sequence_number: p::format_seq(seq),
            size_bytes: i64::try_from(item_size_bytes(source)).unwrap_or(i64::MAX),
            stream_view_type: view,
        },
        user_identity: sp.user_identity.clone(),
    };
    let json = serde_json::to_vec(&rec).map_err(|e| ValkeyError::String(format!("DDBP record json: {e}")))?;
    log.recs.insert(seq, (sp.created_ms, json));
    if created {
        if target.is_some() && p::table_slot() {
            let tid = std::str::from_utf8(p::key_tag(log_key).unwrap_or_default()).unwrap_or_default();
            dir_update_key(ctx, &p::streams_dir_key(prefix, tid), log_key, true)?;
        } else {
            dir_update(ctx, prefix, STREAMS_SPACE, log_key, true)?;
        }
    }
    Ok(())
}

/// The registry of shard logs (`xv:d:{__streams}`), for retention trimming.
const STREAMS_SPACE: &str = "__streams";

/// The planned outcome of an op, computed before anything is written.
struct Plan {
    pk_enc: Vec<u8>,
    sk_enc: Vec<u8>,
    old_raw: Option<Vec<u8>>,
    old: Option<Item>,
    /// None: delete. Some: the new raw item. Absent field (write=false): no write.
    new: Option<(Item, Vec<u8>)>,
    write: bool,
}

enum Planned {
    Ok(Plan),
    Ccf(Option<Vec<u8>>),
    /// A per-op validation fault inside DDB.TXN: (CancellationReason code, message).
    Fault(&'static str, String),
}

const VALIDATION_ERROR: &str = "ValidationError";
const KEY_TYPE_MISMATCH: &str = "ExtendDbKeyTypeMismatch";
const INDEX_KEY_EMPTY_ABORT: &str = "ExtendDbIndexKeyEmptyAbort";

fn read_op(r: &mut Rd<'_>) -> ValkeyResult<Op> {
    let schema = r.schema().map_err(perr)?;
    let tag = r.u8().map_err(perr)?;
    let raw = r.bytes().map_err(perr)?.to_vec();
    let key_item = decode(&raw)?;
    let kind = match tag {
        0 => OpKind::Put { item_raw: raw },
        1 => OpKind::Delete,
        2 => OpKind::Update { actions: r.actions().map_err(perr)? },
        3 => OpKind::Check,
        _ => return Err(perr(p::DecodeError("op tag"))),
    };
    let cond = r.opt_expr().map_err(perr)?;
    let maps = r.maps().map_err(perr)?;
    let stream = read_stream(r)?;
    Ok(Op { schema, key_item, kind, cond, maps, stream, state: None })
}

/// Add the GSIs in the table's registry that the client's schema lacks.
/// A write whose key info predates an UpdateTable that added a GSI would
/// otherwise skip that GSI after its backfill and leave a stale entry (found by
/// `test_gsi_added_under_concurrent_writes_matches_table`). Standalone only.
fn merge_registry(ctx: &Context, s: &mut Schema) -> ValkeyResult<()> {
    if !s.in_command_dirs {
        return Ok(());
    }
    let k = ctx.open_key(&vs(ctx, p::index_registry_key(&s.prefix, &s.table_id)));
    if let Some(Val::Part(reg)) = k.get_value::<Val>(&DDB_TYPE)? {
        for (name, def) in reg.items.iter() {
            if !s.indexes.iter().any(|i| i.name.as_bytes() == name.as_slice()) {
                s.indexes.push(Rd::new(def).index_def().map_err(perr)?);
            }
        }
    }
    Ok(())
}

/// Plan one op. `txn`: DDB.TXN semantics (validation faults become
/// cancellation reasons; a transacted Update is sized on the finished item).
/// `VectorIndexKeyInfo` of the table, from the schema's JSON (empty for no vector index).
fn vector_infos(s: &Schema) -> ValkeyResult<Vec<extenddb_core::types::VectorIndexKeyInfo>> {
    if s.vector_json.is_empty() {
        return Ok(Vec::new());
    }
    let v: Vec<serde_json::Value> = serde_json::from_str(&s.vector_json).map_err(|e| verr(format!("vector schema: {e}")))?;
    v.into_iter()
        .map(|x| {
            Ok(extenddb_core::types::VectorIndexKeyInfo {
                index_name: x["n"].as_str().unwrap_or_default().to_owned(),
                dimensions: x["d"].as_u64().unwrap_or(0) as u32,
                vector_attribute_name: x["a"].as_str().unwrap_or_default().to_owned(),
                search_schema: serde_json::from_value(x["s"].clone()).map_err(|e| verr(format!("vector schema: {e}")))?,
                projection: serde_json::from_value(x["p"].clone()).map_err(|e| verr(format!("vector schema: {e}")))?,
            })
        })
        .collect()
}

fn plan(st: &mut Store<'_>, op: &Op, txn: bool) -> ValkeyResult<Planned> {
    macro_rules! fault {
        ($code:expr, $r:expr) => {
            match $r {
                Ok(v) => v,
                Err(e) if txn => return Ok(Planned::Fault($code, e.to_string())),
                Err(e) => return Err(verr(e)),
            }
        };
    }
    let s = &op.schema;
    let pk_enc = p::key_tuple(&op.key_item, &s.hash).ok_or_else(|| verr("missing partition key"))?;
    let sk_enc = if s.range.is_empty() {
        Vec::new()
    } else {
        p::key_tuple(&op.key_item, &s.range).ok_or_else(|| verr("missing sort key"))?
    };
    let old_raw = st.part(&s.table_id, &pk_enc)?.items.get(&sk_enc).cloned();
    let need_old = s.state || op.cond.is_some() || op.stream.is_some() || !s.indexes.is_empty() || matches!(op.kind, OpKind::Update { .. });
    let old = match (&old_raw, need_old) {
        (Some(b), true) => Some(decode(b)?),
        _ => None,
    };
    let passed = match &op.cond {
        None => true,
        Some(c) => fault!(VALIDATION_ERROR, expression::evaluate_condition(c, old.as_ref().unwrap_or(&Item::new()), &op.maps)),
    };
    if !passed {
        return Ok(Planned::Ccf(old_raw));
    }
    let (new, write) = match &op.kind {
        OpKind::Check => (None, false),
        OpKind::Delete => (None, old_raw.is_some()),
        OpKind::Put { item_raw } => (Some((op.key_item.clone(), item_raw.clone())), true),
        OpKind::Update { actions } => {
            let mut item = old.clone().unwrap_or_else(|| op.key_item.clone());
            let defs = attr_defs(s);
            let vis = vector_infos(s)?;
            fault!(VALIDATION_ERROR, expression::apply_update_validated(actions, &mut item, &op.maps, &vis, &defs));
            if txn {
                fault!(VALIDATION_ERROR, validation::validate_transact_update_item_size(&item, s.max_item_bytes as usize));
            } else {
                validation::validate_update_item_size(&item, actions, &op.maps, s.max_item_bytes as usize).map_err(verr)?;
            }
            if !s.indexes.is_empty() {
                let owned = idx_refs(s);
                let refs: Vec<IndexKeyRef<'_>> = owned.iter().map(|(n, k)| IndexKeyRef { index_name: n, key_schema: k }).collect();
                fault!(KEY_TYPE_MISMATCH, validation::validate_index_key_types_after_update(&item, &refs, &defs));
                fault!(INDEX_KEY_EMPTY_ABORT, validation::validate_index_key_not_empty(&item, &refs, SecondaryIndexEmptyContext::UpdateExpression));
            }
            if old_raw.is_none() && expression::removes_only(actions) {
                (None, false)
            } else {
                let raw = p::encode_item(&item);
                (Some((item, raw)), true)
            }
        }
    };
    Ok(Planned::Ok(Plan { pk_enc, sk_enc, old_raw, old, new, write }))
}

fn apply(st: &mut Store<'_>, op: &Op, pl: &Plan) -> ValkeyResult<()> {
    let s = &op.schema;
    if !pl.write {
        return Ok(());
    }
    snap::before_write(&s.table_id, &pl.pk_enc, &pl.sk_enc, pl.old_raw.as_ref());
    if let Some(sp) = &op.stream {
        let (old, new) = (pl.old.as_ref(), pl.new.as_ref().map(|(i, _)| i));
        if sp.resolve {
            // No open stream in the table state: the stream was disabled after
            // the client read its key info; record nothing (as storage-sqlite).
            let image = new.or(old);
            if let (Some(ts), Some(img), Some(h)) = (&op.state, image, s.hash.first())
                && let Some((log, view)) = ts.shard_for(&s.prefix, img, h)
            {
                let epoch = u64::try_from(cat::epoch_for_write_tag(st.ctx, Some(s.table_id.as_bytes()))?).unwrap_or(0).max(1);
                append_record(st.ctx, &s.prefix, sp, Some((&log, view, epoch)), old, new)?;
            }
        } else {
            append_record(st.ctx, &s.prefix, sp, None, old, new)?;
        }
    }
    {
        let pt = st.part(&s.table_id, &pl.pk_enc)?;
        match &pl.new {
            Some((_, raw)) => {
                pt.items.insert(pl.sk_enc.clone(), raw.clone());
            }
            None => {
                pt.items.remove(&pl.sk_enc);
            }
        }
    }
    if !s.indexes.is_empty() {
        maintain_indexes(st, s, &pl.pk_enc, &pl.sk_enc, pl.old.as_ref(), pl.new.as_ref().map(|(i, r)| (i, r.as_slice())))?;
    }
    if let Some(ts) = &op.state {
        native::after_apply(st, ts, &pl.pk_enc, &pl.sk_enc, pl.old.as_ref(), pl.new.as_ref().map(|(i, _)| i))?;
    }
    Ok(())
}

/// `ddb.write` and `ddb.txn` are registered without `deny-oom` so deletes run
/// on a full instance (they free memory; a stream REMOVE record is the only
/// growth). A Put or Update is refused here with Valkey's own OOM text, which
/// the backend maps to LimitExceeded; a transaction only when every member is
/// a Delete or ConditionCheck.
fn refuse_if_oom(ctx: &Context, kinds: &[OpKind]) -> ValkeyResult<()> {
    refuse_if_oom_refs(ctx, &kinds.iter().collect::<Vec<_>>())
}

fn refuse_if_oom_refs(ctx: &Context, kinds: &[&OpKind]) -> ValkeyResult<()> {
    if cat::primary_write(ctx)
        && ctx.get_flags().contains(valkey_module::ContextFlags::OOM)
        && kinds.iter().any(|k| !matches!(k, OpKind::Delete | OpKind::Check))
    {
        return Err(ValkeyError::Str("OOM command not allowed when used memory > 'maxmemory'."));
    }
    Ok(())
}

pub(crate) fn payload(args: &[ValkeyString]) -> ValkeyResult<&[u8]> {
    args.last().map(ValkeyString::as_slice).ok_or(ValkeyError::WrongArity)
}

/// `DDB.WRITE <pkey> <payload>`: payload = op, flags (bit0 return old, bit1 return new).
/// Reply: `[status, old|nil, new|nil, partition flags]`, status `OK`, `CCF`, or `NOOP`.
fn ddb_write(ctx: &Context, args: Vec<ValkeyString>) -> ValkeyResult {
    if args.len() != 3 {
        return Err(ValkeyError::WrongArity);
    }
    let mut r = Rd::new(payload(&args)?);
    let mut op = read_op(&mut r)?;
    refuse_if_oom(ctx, std::slice::from_ref(&op.kind))?;
    op.state = native::resolve(ctx, &mut op.schema)?;
    if op.state.is_none() {
        merge_registry(ctx, &mut op.schema)?;
    }
    let flags = r.u8().map_err(perr)?;
    let mut st = Store::new(ctx, &op.schema.prefix, op.schema.in_command_dirs);
    let pl = match plan(&mut st, &op, false)? {
        Planned::Fault(_, m) => return Err(verr(m)),
        Planned::Ccf(old) => {
            st.finish()?;
            return Ok(ValkeyValue::Array(vec![ValkeyValue::SimpleStringStatic("CCF"), bulk(old), ValkeyValue::Null, 0i64.into()]));
        }
        Planned::Ok(pl) => pl,
    };
    apply(&mut st, &op, &pl)?;
    let pf = st.finish()?;
    if pl.write {
        ctx.replicate_verbatim();
    }
    let old = if flags & 1 != 0 { pl.old_raw } else { None };
    let new = if flags & 2 != 0 { pl.new.map(|(_, r)| r) } else { None };
    Ok(ValkeyValue::Array(vec![
        ValkeyValue::SimpleStringStatic(if pl.write { "OK" } else { "NOOP" }),
        bulk(old),
        bulk(new),
        i64::from(pf).into(),
    ]))
}

/// `DDB.TXN <key>... <payload>`: payload = n ops, each followed by its
/// return-on-CCF flag; then an optional idempotency token
/// (token key name is the last declared key, value = fingerprint).
/// All conditions are evaluated before anything is written.
/// Reply: `["OK"]`, `["CANCEL", [code, item|nil]...]`, `["REPLAY"]`, `["MISMATCH"]`.
fn ddb_txn(ctx: &Context, args: Vec<ValkeyString>) -> ValkeyResult {
    if args.len() < 3 {
        return Err(ValkeyError::WrongArity);
    }
    let mut r = Rd::new(payload(&args)?);
    let n = r.count().map_err(perr)?;
    let mut ops = Vec::with_capacity(n);
    for _ in 0..n {
        let mut op = read_op(&mut r)?;
        op.state = native::resolve(ctx, &mut op.schema)?;
        if op.state.is_none() {
            merge_registry(ctx, &mut op.schema)?;
        }
        let rv = r.bool().map_err(perr)?;
        ops.push((op, rv));
    }
    let kinds: Vec<&OpKind> = ops.iter().map(|(o, _)| &o.kind).collect();
    refuse_if_oom_refs(ctx, &kinds)?;
    let token = r.opt_bytes().map_err(perr)?.map(<[u8]>::to_vec);
    let ttl_ms = r.varint().map_err(perr)?;
    if let Some(fp) = &token {
        let tkey = &args[args.len() - 2];
        let k = ctx.open_key(tkey);
        if let Some(v) = k.read()? {
            return Ok(ValkeyValue::Array(vec![ValkeyValue::SimpleStringStatic(if v == fp.as_slice() { "REPLAY" } else { "MISMATCH" })]));
        }
    }
    let Some((first, _)) = ops.first() else { return Err(verr("empty transaction")) };
    let mut st = Store::new(ctx, &first.schema.prefix, first.schema.in_command_dirs);
    let mut plans = Vec::with_capacity(n);
    let mut failed = false;
    let mut reasons = Vec::with_capacity(n);
    for (op, rv) in &ops {
        match plan(&mut st, op, true)? {
            Planned::Ok(pl) => {
                reasons.push(ValkeyValue::Array(vec![ValkeyValue::SimpleStringStatic("None"), ValkeyValue::Null, ValkeyValue::Null]));
                plans.push(Some(pl));
            }
            Planned::Fault(code, msg) => {
                failed = true;
                reasons.push(ValkeyValue::Array(vec![ValkeyValue::SimpleStringStatic(code), ValkeyValue::Null, ValkeyValue::StringBuffer(msg.into_bytes())]));
                plans.push(None);
            }
            Planned::Ccf(old) => {
                failed = true;
                reasons.push(ValkeyValue::Array(vec![
                    ValkeyValue::SimpleStringStatic("ConditionalCheckFailed"),
                    if *rv { bulk(old) } else { ValkeyValue::Null },
                    ValkeyValue::Null,
                ]));
                plans.push(None);
            }
        }
    }
    if failed {
        st.finish()?;
        return Ok(ValkeyValue::Array(vec![ValkeyValue::SimpleStringStatic("CANCEL"), ValkeyValue::Array(reasons)]));
    }
    // Ops in one transaction touch distinct items (the engine refuses
    // duplicates), so plans made against the pre-transaction state stay valid.
    for ((op, _), pl) in ops.iter().zip(&plans) {
        apply(&mut st, op, pl.as_ref().expect("planned"))?;
    }
    st.finish()?;
    if let Some(fp) = token {
        let tkey = ctx.open_key_writable(&args[args.len() - 2])?;
        tkey.write(std::str::from_utf8(&fp).map_err(|_| verr("fingerprint utf8"))?)?;
        if ttl_ms > 0 {
            tkey.set_expire(std::time::Duration::from_millis(ttl_ms))?;
        }
    }
    ctx.replicate_verbatim();
    Ok(ValkeyValue::Array(vec![ValkeyValue::SimpleStringStatic("OK")]))
}

/// `DDB.GET <pkey> <sk_enc>` -> item bytes or nil.
fn ddb_get(ctx: &Context, args: Vec<ValkeyString>) -> ValkeyResult {
    if args.len() != 3 {
        return Err(ValkeyError::WrongArity);
    }
    let k = ctx.open_key(&args[1]);
    Ok(match k.get_value::<Val>(&DDB_TYPE)? {
        Some(Val::Part(pt)) => bulk(pt.items.get(args[2].as_slice()).cloned()),
        Some(_) => return Err(ValkeyError::WrongType),
        None => ValkeyValue::Null,
    })
}

/// `DDB.MGET <k1>..<kn> <payload: n sk_enc>` -> array of item|nil (one snapshot).
fn ddb_mget(ctx: &Context, args: Vec<ValkeyString>) -> ValkeyResult {
    if args.len() < 3 {
        return Err(ValkeyError::WrongArity);
    }
    let mut r = Rd::new(payload(&args)?);
    let n = r.count().map_err(perr)?;
    if n != args.len() - 2 {
        return Err(ValkeyError::WrongArity);
    }
    let mut out = Vec::with_capacity(n);
    for key in &args[1..=n] {
        let sk = r.bytes().map_err(perr)?;
        let k = ctx.open_key(key);
        out.push(match k.get_value::<Val>(&DDB_TYPE)? {
            Some(Val::Part(pt)) => bulk(pt.items.get(sk).cloned()),
            _ => ValkeyValue::Null,
        });
    }
    Ok(ValkeyValue::Array(out))
}

fn to_sb(b: &Bound) -> SB<&[u8]> {
    match b {
        Bound::Unbounded => SB::Unbounded,
        Bound::Incl(v) => SB::Included(v.as_slice()),
        Bound::Excl(v) => SB::Excluded(v.as_slice()),
    }
}

/// Bytes of items one Query or Scan reply carries at most: past this the
/// page ends early with `more` set (the client's LastEvaluatedKey is the
/// last item sent), so no reply grows with the table.
const MAX_PAGE_BYTES: usize = 8 << 20;

/// Collect up to `limit` entries of `m` in `[lo, hi]`, after `start`
/// (exclusive, in iteration order), stopping early once `*bytes` reaches
/// [`MAX_PAGE_BYTES`]. Returns more.
fn range_page(m: &Entries, lo: &Bound, hi: &Bound, forward: bool, limit: usize, start: Option<&[u8]>, out: &mut Vec<ValkeyValue>, bytes: &mut usize) -> bool {
    let (mut lo, mut hi) = (to_sb(lo), to_sb(hi));
    if let Some(s) = start {
        if forward {
            let tighter = match lo {
                SB::Unbounded => true,
                SB::Included(l) => s >= l,
                SB::Excluded(l) => s >= l,
            };
            if tighter {
                lo = SB::Excluded(s);
            }
        } else {
            let tighter = match hi {
                SB::Unbounded => true,
                SB::Included(h) => s <= h,
                SB::Excluded(h) => s <= h,
            };
            if tighter {
                hi = SB::Excluded(s);
            }
        }
    }
    // An empty or inverted range: BTreeMap::range panics on lo > hi.
    let empty = match (lo, hi) {
        (SB::Included(a) | SB::Excluded(a), SB::Included(b) | SB::Excluded(b)) => a > b || (a == b && !(matches!(lo, SB::Included(_)) && matches!(hi, SB::Included(_)))),
        _ => false,
    };
    if empty {
        return false;
    }
    let it = m.range((lo, hi));
    let mut n = 0usize;
    let push = |v: &Vec<u8>, out: &mut Vec<ValkeyValue>, bytes: &mut usize| {
        *bytes += p::item_text_len(v);
        out.push(ValkeyValue::StringBuffer(v.clone()));
    };
    if forward {
        for (_, v) in it {
            if n == limit || (*bytes >= MAX_PAGE_BYTES && out.len() > 1) {
                return true;
            }
            push(v, out, bytes);
            n += 1;
        }
    } else {
        for (_, v) in it.rev() {
            if n == limit || (*bytes >= MAX_PAGE_BYTES && out.len() > 1) {
                return true;
            }
            push(v, out, bytes);
            n += 1;
        }
    }
    false
}

/// `DDB.QUERY <pkey> <payload>`: lsi name (opt), lo, hi, forward, limit, start (opt).
/// Reply: `[more, item...]`.
fn ddb_query(ctx: &Context, args: Vec<ValkeyString>) -> ValkeyResult {
    if args.len() != 3 {
        return Err(ValkeyError::WrongArity);
    }
    let mut r = Rd::new(payload(&args)?);
    let lsi = r.opt_bytes().map_err(perr)?.map(|b| String::from_utf8_lossy(b).into_owned());
    let lo = r.bound().map_err(perr)?;
    let hi = r.bound().map_err(perr)?;
    let forward = r.bool().map_err(perr)?;
    let limit = r.varint().map_err(perr)? as usize;
    let start = r.opt_bytes().map_err(perr)?;
    let k = ctx.open_key(&args[1]);
    let mut out = vec![ValkeyValue::Integer(0)];
    let more = match k.get_value::<Val>(&DDB_TYPE)? {
        Some(Val::Part(pt)) => {
            let m = match &lsi {
                Some(n) => pt.lsi.get(n),
                None => Some(&pt.items),
            };
            let mut bytes = 0usize;
            m.is_some_and(|m| range_page(m, &lo, &hi, forward, limit, start, &mut out, &mut bytes))
        }
        Some(_) => return Err(ValkeyError::WrongType),
        None => false,
    };
    out[0] = ValkeyValue::Integer(i64::from(more));
    Ok(ValkeyValue::Array(out))
}

/// `DDB.SCAN <dirkey> <payload>`: prefix, space, lsi (opt), hash lo, hash hi (opt),
/// start member (opt), start entry (opt), limit. Walks the directory in hash
/// order and each partition in key order. Reply: `[more, item...]`.
/// Standalone only: the partitions live in other slots than the directory.
fn ddb_scan(ctx: &Context, args: Vec<ValkeyString>) -> ValkeyResult {
    if args.len() != 3 {
        return Err(ValkeyError::WrongArity);
    }
    let mut r = Rd::new(payload(&args)?);
    let prefix = r.string().map_err(perr)?;
    let space = r.string().map_err(perr)?;
    let lsi = r.opt_bytes().map_err(perr)?.map(|b| String::from_utf8_lossy(b).into_owned());
    let hlo = r.varint().map_err(perr)?;
    let hhi = if r.bool().map_err(perr)? { Some(r.varint().map_err(perr)?) } else { None };
    let start_member = r.opt_bytes().map_err(perr)?;
    let start_entry = r.opt_bytes().map_err(perr)?;
    let limit = r.varint().map_err(perr)? as usize;
    let dk = ctx.open_key(&args[1]);
    let mut out = vec![ValkeyValue::Integer(0)];
    let Some(Val::Dir(dir)) = dk.get_value::<Val>(&DDB_TYPE)? else { return Ok(ValkeyValue::Array(out)) };
    let lo_m = hlo.to_be_bytes().to_vec();
    let from: SB<&[u8]> = match start_member {
        Some(m) if m >= lo_m.as_slice() => SB::Included(m),
        _ => SB::Included(lo_m.as_slice()),
    };
    let hi_m = hhi.map(|h| h.to_be_bytes().to_vec());
    let to: SB<&[u8]> = hi_m.as_deref().map_or(SB::Unbounded, SB::Excluded);
    if let (SB::Included(a), SB::Excluded(b)) = (from, to)
        && a >= b
    {
        return Ok(ValkeyValue::Array(out));
    }
    let mut left = limit;
    let mut more = false;
    let mut bytes = 0usize;
    let mut it = dir.range::<[u8], _>((from, to)).peekable();
    while let Some(member) = it.next() {
        let pk_enc = &member[8..];
        let start = if Some(member.as_slice()) == start_member { start_entry } else { None };
        let pk = ctx.open_key(&vs(ctx, p::partition_key(&prefix, &space, pk_enc)));
        let Some(Val::Part(pt)) = pk.get_value::<Val>(&DDB_TYPE)? else { continue };
        let m = match &lsi {
            Some(n) => match pt.lsi.get(n) {
                Some(m) => m,
                None => continue,
            },
            None => &pt.items,
        };
        let before = out.len();
        if range_page(m, &Bound::Unbounded, &Bound::Unbounded, true, left, start, &mut out, &mut bytes) {
            more = true;
            break;
        }
        left -= out.len() - before;
        if left == 0 {
            // A partition is never empty, so a further member means more items.
            more = it.peek().is_some();
            break;
        }
    }
    out[0] = ValkeyValue::Integer(i64::from(more));
    Ok(ValkeyValue::Array(out))
}

/// `DDB.DIR <dirkey> <ADD|DEL> <member>`: directory upkeep for cluster mode,
/// where the directory and partitions are in different slots.
fn ddb_dir(ctx: &Context, args: Vec<ValkeyString>) -> ValkeyResult {
    if args.len() != 4 {
        return Err(ValkeyError::WrongArity);
    }
    let key = ctx.open_key_writable(&args[1])?;
    let add = args[2].as_slice().eq_ignore_ascii_case(b"ADD");
    let member = args[3].as_slice();
    let changed = match key.get_value::<Val>(&DDB_TYPE)? {
        Some(Val::Dir(d)) => {
            let c = if add { d.insert(member.to_vec()) } else { d.remove(member) };
            if d.is_empty() {
                key.delete()?;
            }
            c
        }
        Some(_) => return Err(ValkeyError::WrongType),
        None if add => {
            key.set_value(&DDB_TYPE, Val::Dir(BTreeSet::from([member.to_vec()])))?;
            true
        }
        None => false,
    };
    if changed {
        ctx.replicate_verbatim();
    }
    Ok(i64::from(changed).into())
}

/// `DDB.SREAD <logkey> <payload: after (opt u128: hi, lo varints), limit>` -> record JSONs in order.
fn ddb_sread(ctx: &Context, args: Vec<ValkeyString>) -> ValkeyResult {
    if args.len() != 3 {
        return Err(ValkeyError::WrongArity);
    }
    let mut r = Rd::new(payload(&args)?);
    let after = if r.bool().map_err(perr)? { Some(r.u128().map_err(perr)?) } else { None };
    let limit = r.varint().map_err(perr)? as usize;
    let k = ctx.open_key(&args[1]);
    let Some(Val::Log(log)) = k.get_value::<Val>(&DDB_TYPE)? else { return Ok(ValkeyValue::Array(vec![])) };
    let from = after.map_or(SB::Unbounded, SB::Excluded);
    Ok(ValkeyValue::Array(log.recs.range((from, SB::Unbounded)).take(limit).map(|(_, (_, j))| ValkeyValue::StringBuffer(j.clone())).collect()))
}

/// `DDB.SLAST <logkey>` -> the last sequence number (21 digits) or nil.
fn ddb_slast(ctx: &Context, args: Vec<ValkeyString>) -> ValkeyResult {
    if args.len() != 2 {
        return Err(ValkeyError::WrongArity);
    }
    let k = ctx.open_key(&args[1]);
    Ok(match k.get_value::<Val>(&DDB_TYPE)? {
        Some(Val::Log(l)) if l.last > 0 => ValkeyValue::BulkString(p::format_seq(l.last)),
        _ => ValkeyValue::Null,
    })
}

/// `DDB.SAPPEND <logkey> <prefix> <seq> <created ms> <record json>`: a record
/// built outside a data write (StreamEngine::write_stream_record).
fn ddb_sappend(ctx: &Context, args: Vec<ValkeyString>) -> ValkeyResult {
    if args.len() != 6 {
        return Err(ValkeyError::WrongArity);
    }
    let seq: u128 = p::parse_seq(&args[3].to_string_lossy()).ok_or_else(|| verr("sequence number"))?;
    let ms: u64 = args[4].to_string_lossy().parse().map_err(|_| verr("created ms"))?;
    let key = ctx.open_key_writable(&args[1])?;
    let created = match key.get_value::<Val>(&DDB_TYPE)? {
        Some(Val::Log(_)) => false,
        Some(_) => return Err(ValkeyError::WrongType),
        None => {
            key.set_value(&DDB_TYPE, Val::Log(Log::default()))?;
            true
        }
    };
    let Some(Val::Log(log)) = key.get_value::<Val>(&DDB_TYPE)? else { unreachable!() };
    log.last = log.last.max(seq);
    log.recs.insert(seq, (ms, args[5].as_slice().to_vec()));
    if created {
        dir_update(ctx, &args[2].to_string_lossy(), STREAMS_SPACE, args[1].as_slice(), true)?;
    }
    ctx.replicate_verbatim();
    Ok(ValkeyValue::SimpleStringStatic("OK"))
}

/// `DDB.STRIM <registry> <cutoff ms> [max]`: drop records created before the
/// cutoff from every shard log (retention). Logs stay, so sequence numbers
/// never regress. With `max`, at most `max` records go, each log trimmed from
/// its front up to its first record at or after the cutoff (records are in
/// sequence order, which follows creation time up to client clock skew), so
/// the command is bounded by `max` plus the number of logs.
fn ddb_strim(ctx: &Context, args: Vec<ValkeyString>) -> ValkeyResult {
    if args.len() != 3 && args.len() != 4 {
        return Err(ValkeyError::WrongArity);
    }
    let cutoff: u64 = args[2].to_string_lossy().parse().map_err(|_| verr("cutoff"))?;
    if args.len() == 4 {
        let mut left: usize = args[3].to_string_lossy().parse().map_err(|_| verr("max"))?;
        let logs: Vec<Vec<u8>> = match ctx.open_key(&args[1]).get_value::<Val>(&DDB_TYPE)? {
            Some(Val::Dir(d)) => d.iter().cloned().collect(),
            _ => Vec::new(),
        };
        let mut n = 0i64;
        for lk in logs {
            if left == 0 {
                break;
            }
            let k = ctx.open_key_writable(&vs(ctx, &lk))?;
            if let Some(Val::Log(l)) = k.get_value::<Val>(&DDB_TYPE)? {
                while left > 0 {
                    match l.recs.first_key_value() {
                        Some((s, (ms, _))) if *ms < cutoff => {
                            let s = *s;
                            l.recs.remove(&s);
                            left -= 1;
                            n += 1;
                        }
                        _ => break,
                    }
                }
            }
        }
        if n > 0 {
            ctx.replicate_verbatim();
        }
        return Ok(n.into());
    }
    let logs: Vec<Vec<u8>> = match ctx.open_key(&args[1]).get_value::<Val>(&DDB_TYPE)? {
        Some(Val::Dir(d)) => d.iter().cloned().collect(),
        _ => Vec::new(),
    };
    let mut n = 0i64;
    for lk in logs {
        let k = ctx.open_key_writable(&vs(ctx, &lk))?;
        if let Some(Val::Log(l)) = k.get_value::<Val>(&DDB_TYPE)? {
            let before = l.recs.len();
            l.recs.retain(|_, (ms, _)| *ms >= cutoff);
            n += (before - l.recs.len()) as i64;
        }
    }
    if n > 0 {
        ctx.replicate_verbatim();
    }
    Ok(n.into())
}

/// `DDB.BACKFILL <base dirkey> <schema>`: build the indexes listed in the
/// schema from every item of the table, in one command (UpdateTable adding a
/// GSI). Standalone only. Blocks the server for the table's size.
fn ddb_backfill(ctx: &Context, args: Vec<ValkeyString>) -> ValkeyResult {
    if args.len() != 3 {
        return Err(ValkeyError::WrongArity);
    }
    let s = Rd::new(payload(&args)?).schema().map_err(perr)?;
    {
        let rk = ctx.open_key_writable(&vs(ctx, p::index_registry_key(&s.prefix, &s.table_id)))?;
        let mut defs = Entries::default();
        if let Some(Val::Part(reg)) = rk.get_value::<Val>(&DDB_TYPE)? {
            for (k, v) in reg.items.iter() {
                defs.insert(k.clone(), v.clone());
            }
        }
        for i in s.indexes.iter().filter(|i| !i.lsi) {
            let mut b = Vec::new();
            p::put_index_def(&mut b, i);
            defs.insert(i.name.as_bytes().to_vec(), b);
        }
        rk.set_value(&DDB_TYPE, Val::Part(Part { items: defs, lsi: BTreeMap::new() }))?;
    }
    let members: Vec<Vec<u8>> = match ctx.open_key(&args[1]).get_value::<Val>(&DDB_TYPE)? {
        Some(Val::Dir(d)) => d.iter().cloned().collect(),
        _ => Vec::new(),
    };
    let mut st = Store::new(ctx, &s.prefix, true);
    let mut n = 0i64;
    for m in &members {
        let pk_enc = &m[8..];
        let items: Vec<(Vec<u8>, Vec<u8>)> = st.part(&s.table_id, pk_enc)?.items.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
        for (sk, raw) in items {
            let it = decode(&raw)?;
            maintain_indexes(&mut st, &s, pk_enc, &sk, None, Some((&it, &raw)))?;
            n += 1;
        }
    }
    st.finish()?;
    ctx.replicate_verbatim();
    Ok(n.into())
}

/// `DDB.DIRRANGE <dirkey> <payload: hash lo, hash hi (opt), start member (opt, inclusive), count>`
/// -> `[more, member...]`. Cluster-mode Scan and DeleteTable read the
/// directory with this, then visit each partition with its own command.
fn ddb_dirrange(ctx: &Context, args: Vec<ValkeyString>) -> ValkeyResult {
    if args.len() != 3 {
        return Err(ValkeyError::WrongArity);
    }
    let mut r = Rd::new(payload(&args)?);
    let hlo = r.varint().map_err(perr)?;
    let hhi = if r.bool().map_err(perr)? { Some(r.varint().map_err(perr)?) } else { None };
    let start = r.opt_bytes().map_err(perr)?;
    let count = r.varint().map_err(perr)? as usize;
    let k = ctx.open_key(&args[1]);
    let mut out = vec![ValkeyValue::Integer(0)];
    let Some(Val::Dir(dir)) = k.get_value::<Val>(&DDB_TYPE)? else { return Ok(ValkeyValue::Array(out)) };
    let lo_m = hlo.to_be_bytes().to_vec();
    let from: &[u8] = match start {
        Some(m) if m >= lo_m.as_slice() => m,
        _ => &lo_m,
    };
    let hi_m = hhi.map(|h| h.to_be_bytes().to_vec());
    let to: SB<&[u8]> = hi_m.as_deref().map_or(SB::Unbounded, SB::Excluded);
    if let SB::Excluded(b) = to
        && from >= b
    {
        return Ok(ValkeyValue::Array(out));
    }
    let mut it = dir.range::<[u8], _>((SB::Included(from), to));
    for m in it.by_ref().take(count) {
        out.push(ValkeyValue::StringBuffer(m.clone()));
    }
    out[0] = ValkeyValue::Integer(i64::from(it.next().is_some()));
    Ok(ValkeyValue::Array(out))
}

/// `DDB.IDXDEL <registry key> <index name>`: forget a GSI the table dropped.
fn ddb_idxdel(ctx: &Context, args: Vec<ValkeyString>) -> ValkeyResult {
    if args.len() != 3 {
        return Err(ValkeyError::WrongArity);
    }
    let k = ctx.open_key_writable(&args[1])?;
    let mut n = 0i64;
    if let Some(Val::Part(reg)) = k.get_value::<Val>(&DDB_TYPE)? {
        if reg.items.remove(args[2].as_slice()).is_some() {
            n = 1;
        }
        if reg.items.is_empty() {
            k.delete()?;
        }
    }
    if n > 0 {
        ctx.replicate_verbatim();
    }
    Ok(n.into())
}

/// `DDB.LOADRAW <key> <serialized>`: the AOF-rewrite form of a value.
fn ddb_loadraw(ctx: &Context, args: Vec<ValkeyString>) -> ValkeyResult {
    if args.len() != 3 {
        return Err(ValkeyError::WrongArity);
    }
    let v = deserialize_val(args[2].as_slice()).map_err(perr)?;
    let key = ctx.open_key_writable(&args[1])?;
    key.set_value(&DDB_TYPE, v)?;
    ctx.replicate_verbatim();
    Ok(ValkeyValue::SimpleStringStatic("OK"))
}

/// `DDB.DUMP <key>`: `[kind, n items, lsi entries]` for tests and docs.
fn ddb_info(ctx: &Context, args: Vec<ValkeyString>) -> ValkeyResult {
    if args.len() != 2 {
        return Err(ValkeyError::WrongArity);
    }
    let k = ctx.open_key(&args[1]);
    Ok(match k.get_value::<Val>(&DDB_TYPE)? {
        Some(Val::Part(pt)) => ValkeyValue::Array(vec![
            ValkeyValue::SimpleStringStatic("partition"),
            (pt.items.len() as i64).into(),
            (pt.lsi.values().map(Entries::len).sum::<usize>() as i64).into(),
            (val_mem(&Val::Part(Part::default())) as i64).into(),
        ]),
        Some(Val::Dir(d)) => ValkeyValue::Array(vec![ValkeyValue::SimpleStringStatic("directory"), (d.len() as i64).into()]),
        Some(Val::Log(l)) => ValkeyValue::Array(vec![ValkeyValue::SimpleStringStatic("stream-log"), (l.recs.len() as i64).into(), (l.last as i64).into()]),
        None => ValkeyValue::Null,
    })
}

/// `DDB.DROPSPACE <dirkey> <prefix> <space>`: delete every partition listed in
/// a directory, then the directory (DeleteTable). Standalone only.
fn ddb_dropspace(ctx: &Context, args: Vec<ValkeyString>) -> ValkeyResult {
    if args.len() != 4 {
        return Err(ValkeyError::WrongArity);
    }
    let prefix = args[2].to_string_lossy();
    let space = args[3].to_string_lossy();
    snap::drop_space(&space);
    let dk = ctx.open_key_writable(&args[1])?;
    let members: Vec<Vec<u8>> = match dk.get_value::<Val>(&DDB_TYPE)? {
        Some(Val::Dir(d)) => d.iter().cloned().collect(),
        Some(_) => return Err(ValkeyError::WrongType),
        None => Vec::new(),
    };
    for m in &members {
        let k = ctx.open_key_writable(&vs(ctx, p::partition_key(&prefix, &space, &m[8..])))?;
        k.delete()?;
    }
    dk.delete()?;
    ctx.replicate_verbatim();
    Ok((members.len() as i64).into())
}

// ---------------- entry points ----------------

/// Every command runs inside `catch_unwind`: a panic becomes the error
/// `DDBPANIC <message>` instead of unwinding into C (which aborts
/// valkey-server). A panic mid-command can leave that command's keys partly
/// written; every command checks before it writes, so the window is the
/// apply phase only.
fn guard(ctx: &Context, args: Vec<ValkeyString>, f: fn(&Context, Vec<ValkeyString>) -> ValkeyResult) -> ValkeyResult {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(ctx, args))) {
        Ok(r) => r,
        Err(e) => {
            let msg = e
                .downcast_ref::<&str>()
                .map(|s| (*s).to_owned())
                .or_else(|| e.downcast_ref::<String>().cloned())
                .unwrap_or_else(|| "unknown panic".into());
            ctx.log_warning(&format!("xvddb: command panicked: {msg}"));
            Err(ValkeyError::String(format!("DDBPANIC {msg}")))
        }
    }
}

macro_rules! guarded {
    ($($w:ident => $f:path,)*) => { $( fn $w(ctx: &Context, args: Vec<ValkeyString>) -> ValkeyResult { guard(ctx, args, $f) } )* };
}
guarded! {
    g_ddb_write => ddb_write,
    g_ddb_txn => ddb_txn,
    g_ddb_get => ddb_get,
    g_ddb_mget => ddb_mget,
    g_ddb_query => ddb_query,
    g_ddb_scan => ddb_scan,
    g_ddb_dir => ddb_dir,
    g_ddb_backfill => ddb_backfill,
    g_ddb_sread => ddb_sread,
    g_ddb_slast => ddb_slast,
    g_ddb_sappend => ddb_sappend,
    g_ddb_strim => ddb_strim,
    g_ddb_dirrange => ddb_dirrange,
    g_ddb_idxdel => ddb_idxdel,
    g_ddb_loadraw => ddb_loadraw,
    g_ddb_info => ddb_info,
    g_ddb_dropspace => ddb_dropspace,
    g_ddb_cx => cat::ddb_cx,
    g_ddb_cxf => cat::ddb_cxf,
    g_ddb_clist => cat::ddb_clist,
    g_ddb_cderef => cat::ddb_cderef,
    g_ddb_hello => cat::ddb_hello,
    g_ddb_debugpanic => ddb_debugpanic,
    g_ddb_snapopen => snap::ddb_snapopen,
    g_ddb_snapread => snap::ddb_snapread,
    g_ddb_snapclose => snap::ddb_snapclose,
    g_ddb_snapinfo => snap::ddb_snapinfo,
    g_ddb_bulkload => bulk::ddb_bulkload,
    g_ddb_bfstep => native::ddb_bfstep,
    g_ddb_ttlstep => native::ddb_ttlstep,
    g_ddb_ttldue => native::ddb_ttldue,
    g_ddb_dropstep => native::ddb_dropstep,
    g_ddb_sfirst => native::ddb_sfirst,
    g_ddb_sdrop => native::ddb_sdrop,
    g_ddb_vscan => vector::ddb_vscan,
}

static DEBUG_PANIC: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// `DDB.DEBUGPANIC`: panics on purpose (the injection test). Refused unless the
/// module was loaded with `debug-panic yes`.
fn ddb_debugpanic(_ctx: &Context, _args: Vec<ValkeyString>) -> ValkeyResult {
    if !DEBUG_PANIC.load(std::sync::atomic::Ordering::Relaxed) {
        return Err(verr("DDB.DEBUGPANIC is disabled (load the module with debug-panic yes)"));
    }
    panic!("injected by DDB.DEBUGPANIC");
}

fn init(ctx: &Context, args: &[ValkeyString]) -> valkey_module::Status {
    xv_ddb_proto::set_table_slot(ctx.get_flags().contains(valkey_module::ContextFlags::CLUSTER));
    // Atomic slot migration (CLUSTER MIGRATESLOTS): a table's keys arrive on the target through
    // `aof_rewrite` (`DDB.LOADRAW`) and then the source's replicated commands, all before the
    // target owns the slot. Nothing here reads a key the client could not have routed to this
    // node, and imported commands are REPLICATED (no epoch bump), so the module can opt in.
    // VALKEYMODULE_OPTIONS_HANDLE_ATOMIC_SLOT_MIGRATION (1 << 5); valkeymodule-rs 15ddf46 has no constant.
    unsafe { valkey_module::raw::RedisModule_SetModuleOptions.unwrap()(ctx.get_raw(), 1 << 5) };
    let a: Vec<String> = args.iter().map(|s| s.to_string_lossy().to_ascii_lowercase()).collect();
    if a.windows(2).any(|w| w[0] == "debug-panic" && w[1] == "yes") {
        DEBUG_PANIC.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    snap::configure(&a);
    // Tests: the server's environment can shrink the backfill step budget.
    if let Some(n) = std::env::var("XV_BFSTEP_BUDGET_US").ok().and_then(|v| v.parse().ok()) {
        native::BFSTEP_BUDGET_US.store(n, std::sync::atomic::Ordering::Relaxed);
    }
    valkey_module::Status::Ok
}

#[valkey_module_macros::role_changed_event_handler]
fn on_role_changed(_ctx: &Context, role: valkey_module::server_events::ServerRole) {
    if matches!(role, valkey_module::server_events::ServerRole::Primary) {
        cat::NEED_BUMP.store(true, std::sync::atomic::Ordering::SeqCst);
        if let Ok(mut g) = cat::BUMPED.lock() {
            *g = None;
        }
    }
}

valkey_module! {
    name: "xvddb",
    version: 2,
    allocator: (ValkeyAlloc, ValkeyAlloc),
    data_types: [DDB_TYPE],
    init: init,
    commands: [
        ["ddb.write", g_ddb_write, "write", 1, 1, 1],
        ["ddb.txn", g_ddb_txn, "write", 1, -2, 1],
        ["ddb.get", g_ddb_get, "readonly fast", 1, 1, 1],
        ["ddb.mget", g_ddb_mget, "readonly", 1, -2, 1],
        ["ddb.query", g_ddb_query, "readonly", 1, 1, 1],
        ["ddb.scan", g_ddb_scan, "readonly", 1, 1, 1],
        ["ddb.dir", g_ddb_dir, "write deny-oom", 1, 1, 1],
        ["ddb.backfill", g_ddb_backfill, "write deny-oom", 1, 1, 1],
        ["ddb.sread", g_ddb_sread, "readonly", 1, 1, 1],
        ["ddb.slast", g_ddb_slast, "readonly fast", 1, 1, 1],
        ["ddb.sappend", g_ddb_sappend, "write deny-oom", 1, 1, 1],
        ["ddb.strim", g_ddb_strim, "write", 1, 1, 1],
        ["ddb.dirrange", g_ddb_dirrange, "readonly", 1, 1, 1],
        ["ddb.idxdel", g_ddb_idxdel, "write", 1, 1, 1],
        ["ddb.loadraw", g_ddb_loadraw, "write deny-oom", 1, 1, 1],
        ["ddb.info", g_ddb_info, "readonly", 1, 1, 1],
        ["ddb.dropspace", g_ddb_dropspace, "write", 1, 1, 1],
        ["ddb.cx", g_ddb_cx, "write deny-oom", 0, 0, 0],
        ["ddb.cxf", g_ddb_cxf, "write", 0, 0, 0],
        ["ddb.clist", g_ddb_clist, "readonly", 1, 1, 1],
        ["ddb.cderef", g_ddb_cderef, "readonly fast", 1, 1, 1],
        ["ddb.hello", g_ddb_hello, "readonly fast", 0, 0, 0],
        ["ddb.debugpanic", g_ddb_debugpanic, "readonly", 0, 0, 0],
        ["ddb.snapopen", g_ddb_snapopen, "readonly", 1, 1, 1],
        ["ddb.snapread", g_ddb_snapread, "readonly", 1, 1, 1],
        ["ddb.snapclose", g_ddb_snapclose, "readonly fast", 0, 0, 0],
        ["ddb.snapinfo", g_ddb_snapinfo, "readonly", 0, 0, 0],
        ["ddb.bulkload", g_ddb_bulkload, "write deny-oom", 1, 1, 1],
        ["ddb.bfstep", g_ddb_bfstep, "write deny-oom", 1, 1, 1],
        ["ddb.ttlstep", g_ddb_ttlstep, "write deny-oom", 1, 1, 1],
        ["ddb.ttldue", g_ddb_ttldue, "readonly", 1, 1, 1],
        ["ddb.dropstep", g_ddb_dropstep, "write", 1, 1, 1],
        ["ddb.sfirst", g_ddb_sfirst, "readonly", 1, 1, 1],
        ["ddb.sdrop", g_ddb_sdrop, "write", 1, -1, 1],
        ["ddb.vscan", g_ddb_vscan, "readonly", 1, 1, 1],
    ],
}

#[allow(dead_code)]
fn _assert_types(_: &AttributeValue) {}

