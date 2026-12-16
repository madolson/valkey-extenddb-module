// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! Module-native engine support (`crates/storage-valkey/src/engine/`).
//!
//! A write whose schema has `state` set reads the table state hash
//! (`p::table_state_key`, in the catalog slot so `DDB.CX` writes it with the
//! table record):
//! * missing hash: the table is gone (deleted, or never created); refused
//!   with `DDBNF`, so a write carrying stale key info cannot resurrect
//!   partitions a background drop is removing.
//! * `g:<name>` fields are the table's GSIs: the write maintains exactly
//!   these, whatever GSI list the client's (possibly stale) key info had.
//! * `n`, `b`: item count and size bytes (`item_size_bytes`), kept by
//!   `HINCRBY` in the same command as the write (DescribeTable reads them).
//! * `ttl`: the TTL attribute while TTL is enabled; the write keeps the
//!   table's expiry index (`p::ttl_key`, score = the attribute's value).
//! * `sv`, `sh`: the open stream's view type and shard ids; the record goes
//!   to shard `crc32(pk) % shards` with a sequence number whose high 64 bits
//!   are the replication epoch.
//!
//! Background steps, each bounded by a batch size (no command visits a whole
//! table): `DDB.BFSTEP` (GSI backfill), `DDB.TTLSTEP` (expiry index fill),
//! `DDB.TTLDUE` (due items), `DDB.DROPSTEP` (drop a space), `DDB.SFIRST`
//! (AT_TIMESTAMP), `DDB.SDROP` (drop shard logs).

use std::collections::{BTreeSet, HashMap};
use std::ops::Bound as SB;

use extenddb_core::types::{item_size_bytes, AttributeValue, Item, StreamViewType};
use valkey_module::{Context, ValkeyError, ValkeyResult, ValkeyString, ValkeyValue};
use xv_ddb_proto::{self as p, IndexDef, Rd, Schema};

use crate::{decode, maintain_indexes, payload, perr, view_of, vs, Store, Val, DDB_TYPE};

#[derive(Debug, Clone, Default)]
pub struct TableState {
    pub key: Vec<u8>,
    pub ttl: Option<String>,
    pub stream: Option<(StreamViewType, Vec<String>)>,
    pub gsis: Vec<IndexDef>,
}

/// Run a command whose reply is an array of strings, as raw bytes
/// (`Context::call` converts strings with `to_string().unwrap()`, which
/// panics on the binary members these keys hold).
fn call_bytes(ctx: &Context, cmd: &str, args: &[&ValkeyString]) -> ValkeyResult<Vec<Vec<u8>>> {
    let opts = valkey_module::CallOptionsBuilder::new().build();
    let r: valkey_module::CallResult<'static> = ctx.call_ext::<_, valkey_module::CallResult<'static>>(cmd, &opts, args);
    let reply = r.map_err(|e| ValkeyError::String(format!("DDBV {cmd}: {e:?}")))?;
    let mut out = Vec::new();
    if let valkey_module::CallReply::Array(a) = reply {
        for el in a.iter() {
            match el {
                Ok(valkey_module::CallReply::String(s)) => out.push(s.as_bytes().to_vec()),
                Ok(valkey_module::CallReply::I64(i)) => out.push(i.to_i64().to_string().into_bytes()),
                _ => out.push(Vec::new()),
            }
        }
    }
    Ok(out)
}

fn hgetall(ctx: &Context, key: &[u8]) -> ValkeyResult<Option<Vec<(Vec<u8>, Vec<u8>)>>> {
    let a = call_bytes(ctx, "HGETALL", &[&vs(ctx, key)])?;
    if a.is_empty() {
        return Ok(None);
    }
    let mut out = Vec::with_capacity(a.len() / 2);
    let mut it = a.into_iter();
    while let (Some(k), Some(v)) = (it.next(), it.next()) {
        out.push((k, v));
    }
    Ok(Some(out))
}

pub fn load_state(ctx: &Context, prefix: &str, table_id: &str) -> ValkeyResult<Option<TableState>> {
    let key = p::table_state_key(prefix, table_id);
    let Some(fields) = hgetall(ctx, &key)? else { return Ok(None) };
    let mut st = TableState { key, ..Default::default() };
    let (mut sv, mut sh) = (None, None);
    for (f, v) in fields {
        match f.as_slice() {
            b"ttl" => st.ttl = Some(String::from_utf8_lossy(&v).into_owned()),
            b"sv" => sv = v.first().map(|d| d.wrapping_sub(b'0')),
            b"sh" => sh = Some(String::from_utf8_lossy(&v).split(',').filter(|x| !x.is_empty()).map(str::to_owned).collect::<Vec<_>>()),
            _ if f.starts_with(b"g:") => st.gsis.push(Rd::new(&v).index_def().map_err(perr)?),
            _ => {}
        }
    }
    if let (Some(v), Some(s)) = (sv, sh)
        && !s.is_empty()
    {
        st.stream = Some((view_of(v), s));
    }
    Ok(Some(st))
}

/// Resolve a module-native op's schema against its table state: refuse a
/// missing table, take the GSIs from the state.
pub fn resolve(ctx: &Context, s: &mut Schema) -> ValkeyResult<Option<TableState>> {
    if !s.state {
        return Ok(None);
    }
    let Some(st) = load_state(ctx, &s.prefix, &s.table_id)? else {
        return Err(ValkeyError::String(format!("DDBNF table {} does not exist", s.table_id)));
    };
    s.indexes.retain(|i| i.lsi);
    s.indexes.extend(st.gsis.iter().cloned());
    Ok(Some(st))
}

fn ttl_score(item: &Item, attr: &str) -> Option<String> {
    match item.get(attr) {
        Some(AttributeValue::N(n)) => n.parse::<f64>().ok().filter(|v| v.is_finite()).map(|_| n.clone()),
        _ => None,
    }
}

/// Counters and expiry index for one applied base-item change.
pub(crate) fn after_apply(st: &mut Store<'_>, ts: &TableState, pk_enc: &[u8], sk_enc: &[u8], old: Option<&Item>, new: Option<&Item>) -> ValkeyResult<()> {
    let size = |i: Option<&Item>| i.map_or(0i64, |i| i64::try_from(item_size_bytes(i)).unwrap_or(i64::MAX));
    let dn = i64::from(new.is_some()) - i64::from(old.is_some());
    let db = size(new) - size(old);
    let e = st.counters.entry(ts.key.clone()).or_insert((0, 0));
    e.0 += dn;
    e.1 += db;
    if let Some(attr) = &ts.ttl {
        let ctx = st.ctx;
        let zk = vs(ctx, p::ttl_key(&st.prefix, ts.key_table_id()));
        let m = vs(ctx, p::ttl_member(pk_enc, sk_enc));
        let old_s = old.and_then(|o| ttl_score(o, attr));
        let new_s = new.and_then(|n| ttl_score(n, attr));
        if old_s.is_some() && new_s.is_none() {
            ctx.call("ZREM", &[&zk, &m][..])?;
        }
        if let Some(sc) = new_s
            && old_s.as_deref() != Some(sc.as_str())
        {
            ctx.call("ZADD", &[&zk, &vs(ctx, sc), &m][..])?;
        }
    }
    Ok(())
}

impl TableState {
    fn key_table_id(&self) -> &str {
        p::state_key_table(&self.key)
    }

    /// The (log key, view) of the shard a record of `item` goes to.
    pub fn shard_for(&self, prefix: &str, item: &Item, hash_attr: &str) -> Option<(Vec<u8>, StreamViewType)> {
        let (view, shards) = self.stream.as_ref()?;
        let i = p::crc32(p::pk_string(item.get(hash_attr)).as_bytes()) as usize % shards.len();
        Some((p::log_key(prefix, &shards[i]), *view))
    }
}

/// Flush the counter deltas of a command.
pub fn flush_counters(ctx: &Context, counters: HashMap<Vec<u8>, (i64, i64)>) -> ValkeyResult<()> {
    for (k, (n, b)) in counters {
        let key = vs(ctx, &k);
        if n != 0 {
            ctx.call("HINCRBY", &[&key, &vs(ctx, b"n"), &vs(ctx, n.to_string())][..])?;
        }
        if b != 0 {
            ctx.call("HINCRBY", &[&key, &vs(ctx, b"b"), &vs(ctx, b.to_string())][..])?;
        }
    }
    Ok(())
}

// ---------------- bounded walks ----------------

/// A walk position: a directory member (inclusive) and, within that
/// partition, the last sort key visited (exclusive).
type Cursor = (Vec<u8>, Option<Vec<u8>>);

fn read_cursor(r: &mut Rd<'_>) -> ValkeyResult<Option<Cursor>> {
    Ok(match r.opt_bytes().map_err(perr)? {
        None => None,
        Some(m) => Some((m.to_vec(), r.opt_bytes().map_err(perr)?.map(<[u8]>::to_vec))),
    })
}

fn cursor_reply(next: Option<Cursor>, n: usize) -> ValkeyValue {
    let (done, m, sk) = match next {
        None => (1, ValkeyValue::Null, ValkeyValue::Null),
        Some((m, sk)) => (0, ValkeyValue::StringBuffer(m), sk.map_or(ValkeyValue::Null, ValkeyValue::StringBuffer)),
    };
    ValkeyValue::Array(vec![ValkeyValue::Integer(done), m, sk, ValkeyValue::Integer(n as i64)])
}

/// Up to `batch` base items of `space` from `cursor`, in directory then key
/// order: `(pk_enc, sk, raw)` and the position after them (None = done).
fn walk_items(ctx: &Context, dirkey: &ValkeyString, prefix: &str, space: &str, cursor: Option<Cursor>, batch: usize) -> ValkeyResult<(Vec<(Vec<u8>, Vec<u8>, Vec<u8>)>, Option<Cursor>)> {
    let members: Vec<Vec<u8>> = {
        let dk = ctx.open_key(dirkey);
        let Some(Val::Dir(dir)) = dk.get_value::<Val>(&DDB_TYPE)? else { return Ok((Vec::new(), None)) };
        let from: SB<&[u8]> = cursor.as_ref().map_or(SB::Unbounded, |c| SB::Included(c.0.as_slice()));
        dir.range::<[u8], _>((from, SB::Unbounded)).take(batch + 1).cloned().collect()
    };
    let mut out = Vec::new();
    let mut after = cursor.as_ref().and_then(|c| if Some(&c.0) == members.first() { c.1.clone() } else { None });
    let mut tail: Option<Vec<u8>> = None;
    for (i, m) in members.iter().enumerate() {
        if out.len() >= batch {
            return Ok((out, Some((m.clone(), None))));
        }
        let pk_enc = &m[8..];
        let pk = ctx.open_key(&vs(ctx, p::partition_key(prefix, space, pk_enc)));
        let Some(Val::Part(pt)) = pk.get_value::<Val>(&DDB_TYPE)? else {
            after = None;
            tail = None;
            continue;
        };
        let lo: SB<&[u8]> = after.as_deref().map_or(SB::Unbounded, SB::Excluded);
        let mut last = None;
        for (k, v) in pt.items.range((lo, SB::Unbounded)) {
            if out.len() >= batch {
                return Ok((out, Some((m.clone(), last))));
            }
            out.push((pk_enc.to_vec(), k.clone(), v.clone()));
            last = Some(k.clone());
        }
        tail = last.or(after.take());
        let _ = i;
    }
    // The member list stopped at batch + 1 members: the directory goes on after the last one,
    // so the walk is not done even when that member filled the batch exactly. (Without this, a
    // step whose cursor partition had nothing left returned done after `batch` more partitions.)
    if members.len() > batch
        && let Some(m) = members.last()
    {
        return Ok((out, Some((m.clone(), tail))));
    }
    Ok((out, None))
}

/// `DDB.BFSTEP <base dirkey> <payload: schema (the GSIs to build), cursor, batch>`:
/// add the entries of up to `batch` items to the GSIs in the schema.
/// Reply `[done, member|nil, sk|nil, n]`.
pub fn ddb_bfstep(ctx: &Context, args: Vec<ValkeyString>) -> ValkeyResult {
    if args.len() != 3 {
        return Err(ValkeyError::WrongArity);
    }
    let mut r = Rd::new(payload(&args)?);
    let mut s = r.schema().map_err(perr)?;
    let cursor = read_cursor(&mut r)?;
    let cursor_in = cursor.clone();
    let batch = (r.varint().map_err(perr)? as usize).max(1);
    s.indexes.retain(|i| !i.lsi);
    let (items, mut next) = walk_items(ctx, &args[1], &s.prefix, &s.table_id, cursor, batch)?;
    let mut st = Store::new(ctx, &s.prefix, true);
    // Time bound as well as the item bound: stop once BFSTEP_BUDGET has passed (at least one
    // item per step), so one step stays far under the 5 ms stall target whatever the item
    // sizes and projection. The cursor then points just after the last item indexed. A replica
    // replays the command verbatim, so the cut is part of the payload's reply, not recomputed:
    // the step replicates as the batch it actually did (`replicate` below), not verbatim.
    let t0 = std::time::Instant::now();
    let timed = crate::cat::primary_write(ctx);
    let mut done = 0usize;
    for (pk, sk, raw) in &items {
        let it = decode(raw)?;
        maintain_indexes(&mut st, &s, pk, sk, None, Some((&it, raw)))?;
        done += 1;
        if timed && done < items.len() && t0.elapsed() >= std::time::Duration::from_micros(BFSTEP_BUDGET_US.load(std::sync::atomic::Ordering::Relaxed)) {
            next = Some((p::dir_member(pk), Some(sk.clone())));
            break;
        }
    }
    st.finish()?;
    if done == items.len() {
        ctx.replicate_verbatim();
    } else {
        // Replicate the same command with the batch the primary actually did.
        let mut pl = Vec::new();
        p::put_schema(&mut pl, &s);
        put_cursor_bytes(&mut pl, cursor_in.as_ref());
        p::put_varint(&mut pl, done as u64);
        ctx.replicate("DDB.BFSTEP", &[&args[1], &ValkeyString::create_from_slice(ctx.get_raw(), &pl)][..]);
    }
    Ok(cursor_reply(next, done))
}

/// Longest a `DDB.BFSTEP` keeps indexing items, in microseconds (it stops after the item that
/// crosses it). Module argument `bfstep-budget-us` (default 1000).
pub static BFSTEP_BUDGET_US: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1000);

fn put_cursor_bytes(out: &mut Vec<u8>, c: Option<&Cursor>) {
    match c {
        None => p::put_opt_bytes(out, None),
        Some((m, sk)) => {
            p::put_opt_bytes(out, Some(m));
            p::put_opt_bytes(out, sk.as_deref());
        }
    }
}

/// `DDB.TTLSTEP <base dirkey> <payload: prefix, table_id, attr, cursor, batch>`:
/// add up to `batch` items to the table's expiry index.
pub fn ddb_ttlstep(ctx: &Context, args: Vec<ValkeyString>) -> ValkeyResult {
    if args.len() != 3 {
        return Err(ValkeyError::WrongArity);
    }
    let mut r = Rd::new(payload(&args)?);
    let prefix = r.string().map_err(perr)?;
    let table_id = r.string().map_err(perr)?;
    let attr = r.string().map_err(perr)?;
    let cursor = read_cursor(&mut r)?;
    let batch = (r.varint().map_err(perr)? as usize).max(1);
    let (items, next) = walk_items(ctx, &args[1], &prefix, &table_id, cursor, batch)?;
    let zk = vs(ctx, p::ttl_key(&prefix, &table_id));
    for (pk, sk, raw) in &items {
        if let Some(sc) = ttl_score(&decode(raw)?, &attr) {
            ctx.call("ZADD", &[&zk, &vs(ctx, sc), &vs(ctx, p::ttl_member(pk, sk))][..])?;
        }
    }
    ctx.replicate_verbatim();
    Ok(cursor_reply(next, items.len()))
}

/// `DDB.TTLDUE <ttlkey> <payload: prefix, table_id, now secs, limit>`: the
/// items whose expiry score is in `[1, now]`, lowest first, up to `limit`.
pub fn ddb_ttldue(ctx: &Context, args: Vec<ValkeyString>) -> ValkeyResult {
    if args.len() != 3 {
        return Err(ValkeyError::WrongArity);
    }
    let mut r = Rd::new(payload(&args)?);
    let prefix = r.string().map_err(perr)?;
    let table_id = r.string().map_err(perr)?;
    let now = r.varint().map_err(perr)?;
    let limit = r.varint().map_err(perr)?;
    let ms = call_bytes(
        ctx,
        "ZRANGE",
        &[&args[1], &vs(ctx, b"1"), &vs(ctx, now.to_string()), &vs(ctx, b"BYSCORE"), &vs(ctx, b"LIMIT"), &vs(ctx, b"0"), &vs(ctx, limit.to_string())],
    )?;
    let mut out = Vec::new();
    for mb in ms {
        let Some((pk, sk)) = p::split_ttl_member(&mb) else { continue };
        let k = ctx.open_key(&vs(ctx, p::partition_key(&prefix, &table_id, pk)));
        if let Some(Val::Part(pt)) = k.get_value::<Val>(&DDB_TYPE)?
            && let Some(raw) = pt.items.get(sk)
        {
            out.push(ValkeyValue::StringBuffer(raw.clone()));
        }
    }
    Ok(ValkeyValue::Array(out))
}

/// `DDB.DROPSTEP <dirkey> <payload: prefix, space, batch>`: remove up to
/// `batch` entries (items and LSI entries) of the space's first partitions,
/// deleting each partition and its directory member once empty.
/// Reply `[more, removed]`.
pub fn ddb_dropstep(ctx: &Context, args: Vec<ValkeyString>) -> ValkeyResult {
    if args.len() != 3 {
        return Err(ValkeyError::WrongArity);
    }
    let mut r = Rd::new(payload(&args)?);
    let prefix = r.string().map_err(perr)?;
    let space = r.string().map_err(perr)?;
    let batch = (r.varint().map_err(perr)? as usize).max(1);
    crate::snap::drop_space(&space);
    let dk = ctx.open_key_writable(&args[1])?;
    let mut left = batch;
    let mut removed = 0usize;
    let more = loop {
        let first = match dk.get_value::<Val>(&DDB_TYPE)? {
            Some(Val::Dir(d)) => match d.iter().next() {
                Some(m) => m.clone(),
                None => break false,
            },
            Some(_) => return Err(ValkeyError::WrongType),
            None => break false,
        };
        if left == 0 {
            break true;
        }
        let pk = ctx.open_key_writable(&vs(ctx, p::partition_key(&prefix, &space, &first[8..])))?;
        let empty = match pk.get_value::<Val>(&DDB_TYPE)? {
            Some(Val::Part(pt)) => {
                let ks: Vec<Vec<u8>> = pt.items.iter().take(left).map(|(k, _)| k.clone()).collect();
                for k in &ks {
                    pt.items.remove(k);
                }
                left -= ks.len();
                removed += ks.len();
                let names: Vec<String> = pt.lsi.keys().cloned().collect();
                for n in names {
                    if left == 0 {
                        break;
                    }
                    let m = pt.lsi.get_mut(&n).expect("lsi");
                    let ks: Vec<Vec<u8>> = m.iter().take(left).map(|(k, _)| k.clone()).collect();
                    for k in &ks {
                        m.remove(k);
                    }
                    left -= ks.len();
                    removed += ks.len();
                    if m.is_empty() {
                        pt.lsi.remove(&n);
                    }
                }
                pt.items.is_empty() && pt.lsi.is_empty()
            }
            _ => true,
        };
        if empty {
            pk.delete()?;
            if let Some(Val::Dir(d)) = dk.get_value::<Val>(&DDB_TYPE)? {
                d.remove(&first);
                if d.is_empty() {
                    dk.delete()?;
                    break false;
                }
            }
        }
    };
    ctx.replicate_verbatim();
    Ok(ValkeyValue::Array(vec![ValkeyValue::Integer(i64::from(more)), ValkeyValue::Integer(removed as i64)]))
}

/// `DDB.SFIRST <logkey> <at ms>`: the first record created at or after `at
/// ms` (its stored creation time), or nil. Linear in the shard's retained
/// records before the match.
pub fn ddb_sfirst(ctx: &Context, args: Vec<ValkeyString>) -> ValkeyResult {
    if args.len() != 3 {
        return Err(ValkeyError::WrongArity);
    }
    let at: i64 = args[2].to_string_lossy().parse().map_err(|_| crate::verr("at ms"))?;
    let k = ctx.open_key(&args[1]);
    let Some(Val::Log(log)) = k.get_value::<Val>(&DDB_TYPE)? else { return Ok(ValkeyValue::Null) };
    Ok(log
        .recs
        .iter()
        .find(|(_, (ms, _))| i64::try_from(*ms).unwrap_or(i64::MAX) >= at)
        .map_or(ValkeyValue::Null, |(s, _)| ValkeyValue::BulkString(p::format_seq(*s))))
}

/// `DDB.SDROP <registry> <logkey>...`: delete shard logs (a dropped table's)
/// and their registry members.
pub fn ddb_sdrop(ctx: &Context, args: Vec<ValkeyString>) -> ValkeyResult {
    if args.len() < 2 {
        return Err(ValkeyError::WrongArity);
    }
    let reg = ctx.open_key_writable(&args[1])?;
    let mut n = 0i64;
    for lk in &args[2..] {
        let k = ctx.open_key_writable(lk)?;
        if k.get_value::<Val>(&DDB_TYPE)?.is_some() {
            k.delete()?;
            n += 1;
        }
        if let Some(Val::Dir(d)) = reg.get_value::<Val>(&DDB_TYPE)? {
            d.remove(lk.as_slice());
            if d.is_empty() {
                reg.delete()?;
            }
        }
    }
    ctx.replicate_verbatim();
    Ok(n.into())
}

#[allow(dead_code)]
fn _t(_: BTreeSet<u8>) {}
