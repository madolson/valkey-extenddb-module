// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! Snapshot sessions: a point-in-time read of one table's base items that
//! never runs a command longer than one bounded page.
//!
//! `DDB.SNAPOPEN` opens a session on a space (a table id) and, in the same
//! command, reads the table's catalog record, so the definition and the items
//! are fixed at one instant (standalone: one command on the main thread). The
//! reader then pages with `DDB.SNAPREAD`, walking the scan directory in
//! member order (hash order) and each partition in sort-key order, up to a
//! row and a byte bound per call. The session keeps the reader's cursor, the
//! last position `(directory member, sort key)` it returned or skipped.
//!
//! Copy-on-write per item: every base-item write (`apply` in `lib.rs`, the
//! one place `DDB.WRITE` and `DDB.TXN` change an item) calls
//! [`before_write`] first. For each open session on that space whose cursor
//! has not passed the item, the first write saves the item's pre-image (or
//! "absent", for an item that did not exist at the open) in the session.
//! The reader merges the live partitions with the saved images in position
//! order and the saved image wins, so it returns the table as of the open:
//! a deleted item is returned from its image, an inserted one is skipped,
//! an overwritten one is returned at its pre-open value, each exactly once.
//! Images behind the cursor are freed as the reader passes them.
//!
//! Cost: a write while no session is open pays one atomic load. With a
//! session open, one FNV hash and one B-tree probe per session on the space,
//! and the first write to an unread item copies that one item. Memory is the
//! images of items written ahead of the cursor, bounded by
//! `snapshot-max-bytes` (the session is then ended and the reader gets
//! `DDBEXPIRED`).
//!
//! Sessions live in the primary's memory only; a restart, a failover or
//! `snapshot-idle-ms` without a read ends them (the reader gets
//! `DDBEXPIRED` and starts over, as the trait allows). `DDB.DROPSPACE` of the
//! space ends them too. Writes that bypass `apply` (an operator's `DEL` of a
//! partition key, `DDB.LOADRAW`) are not seen.
//!
//! Module arguments: `snapshot-idle-ms` (default 300000),
//! `snapshot-max-bytes` (default 1 GiB per session), `snapshot-max-sessions`
//! (default 32; `DDB.SNAPOPEN` answers `DDBLIMIT` past it).

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Bound as SB;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use valkey_module::{Context, ValkeyError, ValkeyResult, ValkeyString, ValkeyValue};
use xv_ddb_proto as p;

use super::{vs, Val, DDB_TYPE};

/// `(directory member, encoded sort key)`: the reader's order.
type Pos = (Vec<u8>, Vec<u8>);

struct Session {
    space: String,
    prefix: String,
    cursor: Option<Pos>,
    saved: BTreeMap<Pos, Option<Vec<u8>>>,
    saved_bytes: usize,
    saved_total: u64,
    last_used: Instant,
    dead: Option<&'static str>,
}

struct Registry {
    next: u64,
    by_id: BTreeMap<u64, Session>,
}

static REG: Mutex<Registry> = Mutex::new(Registry { next: 1, by_id: BTreeMap::new() });
/// Sessions open (the write path's fast check).
static OPEN: AtomicUsize = AtomicUsize::new(0);
static IDLE_MS: AtomicU64 = AtomicU64::new(300_000);
static MAX_BYTES: AtomicU64 = AtomicU64::new(1 << 30);
static MAX_SESSIONS: AtomicU64 = AtomicU64::new(32);

/// Read the module's `snapshot-*` load arguments (lower-cased name, value).
pub fn configure(args: &[String]) {
    for w in args.windows(2) {
        let Ok(n) = w[1].parse::<u64>() else { continue };
        match w[0].as_str() {
            "snapshot-idle-ms" => IDLE_MS.store(n, Ordering::Relaxed),
            "snapshot-max-bytes" => MAX_BYTES.store(n, Ordering::Relaxed),
            "snapshot-max-sessions" => MAX_SESSIONS.store(n, Ordering::Relaxed),
            "bfstep-budget-us" => crate::native::BFSTEP_BUDGET_US.store(n, Ordering::Relaxed),
            _ => {}
        }
    }
}

/// Partitions one `DDB.SNAPREAD` opens, at most (measured: about 1.7 us
/// each, so a page of a hash-only table stays near half a millisecond).
const PARTS_PER_PAGE: usize = 256;

fn lock() -> MutexGuard<'static, Registry> {
    REG.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn reap(r: &mut Registry) {
    let idle = Duration::from_millis(IDLE_MS.load(Ordering::Relaxed));
    r.by_id.retain(|_, s| s.last_used.elapsed() < idle);
    OPEN.store(r.by_id.len(), Ordering::Relaxed);
}

fn entry_bytes(pos: &Pos, v: Option<&Vec<u8>>) -> usize {
    pos.0.len() + pos.1.len() + v.map_or(0, Vec::len) + 96
}

/// Called before a base item of `space` changes, with its current bytes
/// (`None`: the item does not exist yet).
pub fn before_write(space: &str, pk_enc: &[u8], sk_enc: &[u8], old: Option<&Vec<u8>>) {
    if OPEN.load(Ordering::Relaxed) == 0 {
        return;
    }
    let mut r = lock();
    let max = usize::try_from(MAX_BYTES.load(Ordering::Relaxed)).unwrap_or(usize::MAX);
    let mut pos: Option<Pos> = None;
    for s in r.by_id.values_mut() {
        if s.dead.is_some() || s.space != space {
            continue;
        }
        let at = pos.get_or_insert_with(|| (p::dir_member(pk_enc), sk_enc.to_vec()));
        if s.cursor.as_ref().is_some_and(|c| &*at <= c) || s.saved.contains_key(at) {
            continue;
        }
        s.saved_bytes += entry_bytes(at, old);
        s.saved.insert(at.clone(), old.cloned());
        s.saved_total += 1;
        if s.saved_bytes > max {
            s.dead = Some("its copy-on-write images passed snapshot-max-bytes");
            s.saved = BTreeMap::new();
            s.saved_bytes = 0;
        }
    }
}

/// The space is being dropped (DeleteTable): end its sessions.
pub fn drop_space(space: &str) {
    if OPEN.load(Ordering::Relaxed) == 0 {
        return;
    }
    for s in lock().by_id.values_mut().filter(|s| s.space == space) {
        s.dead = Some("the table was deleted");
        s.saved = BTreeMap::new();
        s.saved_bytes = 0;
    }
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
        .unwrap_or(0)
}

fn int_arg(a: &ValkeyString) -> ValkeyResult<u64> {
    a.parse_integer().ok().and_then(|n| u64::try_from(n).ok()).ok_or(ValkeyError::Str("DDBV bad integer"))
}

/// `DDB.SNAPOPEN <dirkey> <prefix> <space> <record key>`: open a session on
/// `space` and read the HGETALL of the table's catalog record in the same
/// command. Reply: `[session id, server ms, [field, value, ...]]`.
pub fn ddb_snapopen(ctx: &Context, args: Vec<ValkeyString>) -> ValkeyResult {
    if args.len() != 5 {
        return Err(ValkeyError::WrongArity);
    }
    let mut r = lock();
    reap(&mut r);
    let max = MAX_SESSIONS.load(Ordering::Relaxed);
    if r.by_id.len() as u64 >= max {
        return Err(ValkeyError::String(format!("DDBLIMIT {max} snapshot sessions are open (snapshot-max-sessions)")));
    }
    // Cluster layout: no record key (it is in another slot; the client reads it around the open).
    let rec = if args[4].as_slice().is_empty() { ValkeyValue::Array(vec![]) } else { ctx.call("HGETALL", &[&args[4]])? };
    let id = r.next;
    r.next += 1;
    r.by_id.insert(
        id,
        Session {
            space: args[3].to_string_lossy(),
            prefix: args[2].to_string_lossy(),
            cursor: None,
            saved: BTreeMap::new(),
            saved_bytes: 0,
            saved_total: 0,
            last_used: Instant::now(),
            dead: None,
        },
    );
    OPEN.store(r.by_id.len(), Ordering::Relaxed);
    Ok(ValkeyValue::Array(vec![ValkeyValue::Integer(i64::try_from(id).unwrap_or(i64::MAX)), now_ms().into(), rec]))
}

struct Page {
    limit: usize,
    max_bytes: usize,
    visit_cap: usize,
    n: usize,
    bytes: usize,
    visited: usize,
    /// Partitions opened (a key lookup each): bounded too, so a page of a
    /// hash-only table is not a thousand lookups.
    parts: usize,
    last: Option<Pos>,
    out: Vec<ValkeyValue>,
}

impl Page {
    fn full(&self) -> bool {
        self.n >= self.limit || self.bytes >= self.max_bytes || self.visited >= self.visit_cap || self.parts >= PARTS_PER_PAGE
    }
    fn take(&mut self, pos: Pos, v: Option<&Vec<u8>>) {
        self.visited += 1;
        if let Some(v) = v {
            self.n += 1;
            self.bytes += xv_ddb_proto::item_text_len(v);
            self.out.push(ValkeyValue::StringBuffer(v.clone()));
        }
        self.last = Some(pos);
    }
}

/// `DDB.SNAPREAD <dirkey> <session id> <rows> <bytes>`: the next page of the
/// session: at most `rows` items and [`PARTS_PER_PAGE`] partitions, ending
/// after the item that takes the page to `bytes` or past it. Reply: `[done, item...]`. `DDBEXPIRED <why>` when
/// the session is gone.
pub fn ddb_snapread(ctx: &Context, args: Vec<ValkeyString>) -> ValkeyResult {
    if args.len() != 5 {
        return Err(ValkeyError::WrongArity);
    }
    let id = int_arg(&args[2])?;
    let limit = usize::try_from(int_arg(&args[3])?).unwrap_or(usize::MAX).max(1);
    let max_bytes = usize::try_from(int_arg(&args[4])?).unwrap_or(usize::MAX).max(1);
    let mut r = lock();
    reap(&mut r);
    let expired = || {
        ValkeyError::String(format!(
            "DDBEXPIRED snapshot session {id} is gone (idle past snapshot-idle-ms, closed, or the server restarted or failed over)"
        ))
    };
    let Some(s) = r.by_id.get_mut(&id) else { return Err(expired()) };
    if let Some(why) = s.dead {
        r.by_id.remove(&id);
        OPEN.store(r.by_id.len(), Ordering::Relaxed);
        return Err(ValkeyError::String(format!("DDBEXPIRED snapshot session {id} ended: {why}")));
    }
    s.last_used = Instant::now();
    let mut pg = Page { limit, max_bytes, visit_cap: limit.saturating_mul(4).saturating_add(64), parts: 0, n: 0, bytes: 0, visited: 0, last: None, out: vec![ValkeyValue::Integer(0)] };
    let dk = ctx.open_key(&args[1]);
    let dir: Option<&BTreeSet<Vec<u8>>> = match dk.get_value::<Val>(&DDB_TYPE)? {
        Some(Val::Dir(d)) => Some(d),
        Some(_) => return Err(ValkeyError::WrongType),
        None => None,
    };
    let exhausted = {
        let sr: &Session = s;
        let mut saved = match &sr.cursor {
            Some(c) => sr.saved.range::<Pos, _>((SB::Excluded(c), SB::Unbounded)),
            None => sr.saved.range::<Pos, _>(..),
        }
        .peekable();
        'outer: {
            if let Some(dir) = dir {
                let from: SB<&[u8]> = match &sr.cursor {
                    Some(c) => SB::Included(c.0.as_slice()),
                    None => SB::Unbounded,
                };
                for member in dir.range::<[u8], _>((from, SB::Unbounded)) {
                    while let Some(((m, _), _)) = saved.peek()
                        && m.as_slice() < member.as_slice()
                    {
                        let (pos, v) = saved.next().expect("peeked");
                        pg.take(pos.clone(), v.as_ref());
                        if pg.full() {
                            break 'outer false;
                        }
                    }
                    let pk = ctx.open_key(&vs(ctx, p::partition_key(&sr.prefix, &sr.space, &member[8..])));
                    pg.parts += 1;
                    let Some(Val::Part(pt)) = pk.get_value::<Val>(&DDB_TYPE)? else { continue };
                    let lo: SB<&[u8]> = match &sr.cursor {
                        Some(c) if c.0 == *member => SB::Excluded(c.1.as_slice()),
                        _ => SB::Unbounded,
                    };
                    for (sk, v) in pt.items.range((lo, SB::Unbounded)) {
                        while let Some(((m, k), _)) = saved.peek()
                            && m == member
                            && k.as_slice() < sk.as_slice()
                        {
                            let (pos, sv) = saved.next().expect("peeked");
                            pg.take(pos.clone(), sv.as_ref());
                            if pg.full() {
                                break 'outer false;
                            }
                        }
                        if let Some(((m, k), _)) = saved.peek()
                            && m == member
                            && k == sk
                        {
                            let (pos, sv) = saved.next().expect("peeked");
                            pg.take(pos.clone(), sv.as_ref());
                        } else {
                            pg.take((member.clone(), sk.clone()), Some(v));
                        }
                        if pg.full() {
                            break 'outer false;
                        }
                    }
                }
            }
            for (pos, v) in saved.by_ref() {
                pg.take(pos.clone(), v.as_ref());
                if pg.full() {
                    break 'outer false;
                }
            }
            true
        }
    };
    let s = r.by_id.get_mut(&id).expect("session");
    if let Some(last) = pg.last.take() {
        let mut rest = s.saved.split_off(&last);
        if let Some(v) = rest.remove(&last) {
            s.saved_bytes = s.saved_bytes.saturating_sub(entry_bytes(&last, v.as_ref()));
        }
        for (k, v) in &s.saved {
            s.saved_bytes = s.saved_bytes.saturating_sub(entry_bytes(k, v.as_ref()));
        }
        s.saved = rest;
        s.cursor = Some(last);
    }
    if exhausted {
        // The reader has everything: the session ends with this page.
        r.by_id.remove(&id);
        OPEN.store(r.by_id.len(), Ordering::Relaxed);
    }
    pg.out[0] = ValkeyValue::Integer(i64::from(exhausted));
    Ok(ValkeyValue::Array(pg.out))
}

/// `DDB.SNAPCLOSE <session id>` -> 1 when it was open.
pub fn ddb_snapclose(_ctx: &Context, args: Vec<ValkeyString>) -> ValkeyResult {
    if args.len() != 2 {
        return Err(ValkeyError::WrongArity);
    }
    let id = int_arg(&args[1])?;
    let mut r = lock();
    let n = i64::from(r.by_id.remove(&id).is_some());
    OPEN.store(r.by_id.len(), Ordering::Relaxed);
    Ok(n.into())
}

/// `DDB.SNAPINFO`: `[[id, space, saved images, saved bytes, images ever
/// saved, ended reason|nil, idle ms], ...]`, for tests and operators.
pub fn ddb_snapinfo(_ctx: &Context, args: Vec<ValkeyString>) -> ValkeyResult {
    if args.len() != 1 {
        return Err(ValkeyError::WrongArity);
    }
    let mut r = lock();
    reap(&mut r);
    Ok(ValkeyValue::Array(
        r.by_id
            .iter()
            .map(|(id, s)| {
                ValkeyValue::Array(vec![
                    ValkeyValue::Integer(i64::try_from(*id).unwrap_or(i64::MAX)),
                    ValkeyValue::BulkString(s.space.clone()),
                    ValkeyValue::Integer(s.saved.len() as i64),
                    ValkeyValue::Integer(s.saved_bytes as i64),
                    ValkeyValue::Integer(i64::try_from(s.saved_total).unwrap_or(i64::MAX)),
                    s.dead.map_or(ValkeyValue::Null, ValkeyValue::SimpleStringStatic),
                    ValkeyValue::Integer(i64::try_from(s.last_used.elapsed().as_millis()).unwrap_or(i64::MAX)),
                ])
            })
            .collect(),
    ))
}
