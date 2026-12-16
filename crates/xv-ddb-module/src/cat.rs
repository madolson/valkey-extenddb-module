// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! Catalog substrate: generic, atomic, conditional multi-key writes over plain
//! Valkey types, plus the replication epoch and the wire handshake.
//!
//! The catalog (accounts, IAM, credentials, settings, table metadata, backup
//! jobs) needs no DynamoDB semantics, only "check these preconditions, then
//! apply these writes, atomically, in one round trip". `DDB.CX` is that:
//!
//! ```text
//! DDB.CX <wire> <ncond> (<expect> <argc> <cmd> <arg>...)* <nops> (<argc> <cmd> <arg>...)*
//! ```
//!
//! Every condition is a read-only command whose reply is compared with
//! `expect`: an integer (`1`, `0`, ...), `nil`, `notnil`, `=<bytes>` (string
//! equality), `<=N` or `>=N` (integer bounds). The first failing condition
//! aborts the command with `XVCOND <index>` and nothing is written. Then the
//! ops run in order; an argument equal to `$VER` is replaced by a fresh
//! version `<epoch>.<seq>` (zero-padded, so versions compare as strings),
//! `$NOWMS` by the server's clock. Each op is replicated as executed (not the
//! `DDB.CX` itself), so replicas and the AOF see concrete values; Valkey wraps
//! them in MULTI/EXEC.
//!
//! Commands allowed in conditions and ops are fixed lists: an op can only fail
//! on a wrong type, which cannot happen for keys this backend alone writes,
//! or on OOM, which `deny-oom` refuses before the first op. Ops are therefore
//! all-or-nothing in practice (Leeroy B3); this is argued, not enforced.
//!
//! Epoch: `xvddb:epoch`, bumped (INCR, replicated) by the first write after
//! the module loads or the node becomes a primary. A version minted after a
//! failover or a crash-restart can never equal one minted before it, even if
//! the tail of the old primary's history was lost (no ABA on versions).

use std::sync::atomic::{AtomicBool, Ordering};

use valkey_module::{Context, ContextFlags, ValkeyError, ValkeyResult, ValkeyString, ValkeyValue};
use xv_ddb_proto as p;

/// Wire version of the module-native protocol. ExtendDB refuses to start on a
/// mismatch (`DDB.HELLO`).
pub const WIRE: i64 = 3;
/// Oldest wire version this module still accepts. Rolling upgrade rule: module N accepts
/// [N-1, N], so a replica upgraded first applies the old primary's replicated commands, and
/// old ExtendDB instances keep working until they are restarted on the new version.
pub const WIRE_MIN: i64 = 3;

pub const EPOCH_KEY: &str = "xvddb:epoch";
pub const SEQ_KEY: &str = "xvddb:seq";

/// Set at load and on promotion; cleared by the first primary write.
pub static NEED_BUMP: AtomicBool = AtomicBool::new(true);

const COND_CMDS: &[&str] = &[
    "EXISTS", "SISMEMBER", "SCARD", "ZCARD", "ZSCORE", "HGET", "HEXISTS", "HLEN", "GET", "TYPE", "ZLEXCOUNT",
];
const OP_CMDS: &[&str] = &[
    "HSET", "HDEL", "DEL", "UNLINK", "SADD", "SREM", "ZADD", "ZREM", "SET", "INCRBY", "HINCRBY", "PEXPIRE", "PEXPIREAT",
    "PERSIST", "RPUSH", "LTRIM", "ZREMRANGEBYSCORE", "ZREMRANGEBYLEX", "HSETNX", "HINCRBYFLOAT",
];

fn s(ctx: &Context, b: &[u8]) -> ValkeyString {
    ValkeyString::create_from_slice(ctx.get_raw(), b)
}

pub(crate) fn primary_write(ctx: &Context) -> bool {
    let f = ctx.get_flags();
    !f.contains(ContextFlags::REPLICATED) && !f.contains(ContextFlags::LOADING) && !f.contains(ContextFlags::SLAVE)
}

fn int_of(v: &ValkeyValue) -> Option<i64> {
    match v {
        ValkeyValue::Integer(i) => Some(*i),
        ValkeyValue::BulkString(s) | ValkeyValue::SimpleString(s) => s.parse().ok(),
        ValkeyValue::StringBuffer(b) => std::str::from_utf8(b).ok()?.parse().ok(),
        ValkeyValue::BulkValkeyString(s) => s.try_as_str().ok()?.parse().ok(),
        _ => None,
    }
}

pub(crate) fn bytes_of(v: &ValkeyValue) -> Option<Vec<u8>> {
    match v {
        ValkeyValue::BulkString(s) | ValkeyValue::SimpleString(s) => Some(s.as_bytes().to_vec()),
        ValkeyValue::SimpleStringStatic(s) => Some(s.as_bytes().to_vec()),
        ValkeyValue::StringBuffer(b) => Some(b.clone()),
        ValkeyValue::BulkValkeyString(s) => Some(s.as_slice().to_vec()),
        ValkeyValue::Integer(i) => Some(i.to_string().into_bytes()),
        _ => None,
    }
}

/// Current epoch; on the first primary write after load or promotion, bump it
/// first (the INCR is replicated ahead of whatever the caller replicates).
pub fn epoch_for_write(ctx: &Context) -> ValkeyResult<i64> {
    if primary_write(ctx) && NEED_BUMP.swap(false, Ordering::SeqCst) {
        let k = s(ctx, EPOCH_KEY.as_bytes());
        let v = ctx.call("INCR", &[&k])?;
        ctx.replicate("INCR", &[&k]);
        return int_of(&v).ok_or(ValkeyError::Str("DDBV epoch is not an integer"));
    }
    current_epoch(ctx)
}

/// Hash tags whose epoch this primary has bumped since load or promotion
/// (cluster layout: one epoch per slot tag, `p::epoch_keys`).
pub static BUMPED: std::sync::Mutex<Option<std::collections::HashSet<Vec<u8>>>> = std::sync::Mutex::new(None);

/// [`epoch_for_write`] for the keys of one hash tag. Standalone (`tag` None
/// or the layout off): the global epoch. Cluster layout: the tag's own epoch
/// key, bumped by the first primary write to that tag after load or
/// promotion, so a table moved to a new primary (failover, slot migration)
/// mints numbers above every number minted before.
pub fn epoch_for_write_tag(ctx: &Context, tag: Option<&[u8]>) -> ValkeyResult<i64> {
    let Some(tag) = tag.filter(|_| p::table_slot()) else { return epoch_for_write(ctx) };
    let (ek, _) = p::epoch_keys(std::str::from_utf8(tag).ok());
    let k = s(ctx, &ek);
    if primary_write(ctx) {
        let fresh = BUMPED.lock().map(|mut g| g.get_or_insert_with(Default::default).insert(tag.to_vec())).unwrap_or(false);
        if fresh {
            let v = ctx.call("INCR", &[&k])?;
            ctx.replicate("INCR", &[&k]);
            return int_of(&v).ok_or(ValkeyError::Str("DDBV epoch is not an integer"));
        }
    }
    match ctx.call("GET", &[&k])? {
        ValkeyValue::Null => Ok(0),
        v => int_of(&v).ok_or(ValkeyError::Str("DDBV epoch is not an integer")),
    }
}

pub fn current_epoch(ctx: &Context) -> ValkeyResult<i64> {
    let k = s(ctx, EPOCH_KEY.as_bytes());
    match ctx.call("GET", &[&k])? {
        ValkeyValue::Null => Ok(0),
        v => int_of(&v).ok_or(ValkeyError::Str("DDBV epoch is not an integer")),
    }
}

fn expect_ok(expect: &[u8], v: &ValkeyValue) -> bool {
    match expect {
        b"nil" => matches!(v, ValkeyValue::Null),
        b"notnil" => !matches!(v, ValkeyValue::Null),
        _ if expect.first() == Some(&b'=') => bytes_of(v).as_deref() == Some(&expect[1..]),
        _ if expect.starts_with(b"<=") || expect.starts_with(b">=") => {
            let Some(n) = std::str::from_utf8(&expect[2..]).ok().and_then(|t| t.parse::<i64>().ok()) else { return false };
            let got = match v {
                ValkeyValue::Null => 0,
                v => match int_of(v) {
                    Some(i) => i,
                    None => return false,
                },
            };
            if expect[0] == b'<' { got <= n } else { got >= n }
        }
        _ => {
            let Some(n) = std::str::from_utf8(expect).ok().and_then(|t| t.parse::<i64>().ok()) else { return false };
            int_of(v) == Some(n)
        }
    }
}

struct Cursor<'a> {
    a: &'a [ValkeyString],
    i: usize,
}
impl<'a> Cursor<'a> {
    fn next(&mut self) -> ValkeyResult<&'a ValkeyString> {
        let v = self.a.get(self.i).ok_or(ValkeyError::WrongArity)?;
        self.i += 1;
        Ok(v)
    }
    fn int(&mut self) -> ValkeyResult<usize> {
        self.next()?.parse_integer().ok().and_then(|n| usize::try_from(n).ok()).ok_or(ValkeyError::Str("DDBV bad count"))
    }
    fn cmd(&mut self) -> ValkeyResult<(String, Vec<&'a ValkeyString>)> {
        let argc = self.int()?;
        if argc == 0 {
            return Err(ValkeyError::Str("DDBV empty command"));
        }
        let name = self.next()?.try_as_str()?.to_ascii_uppercase();
        let mut args = Vec::with_capacity(argc - 1);
        for _ in 1..argc {
            args.push(self.next()?);
        }
        Ok((name, args))
    }
}

pub fn check_wire(v: &ValkeyString) -> ValkeyResult<()> {
    if !v.parse_integer().is_ok_and(|w| (WIRE_MIN..=WIRE).contains(&w)) {
        return Err(ValkeyError::String(format!("DDBWIRE module wire versions {WIRE_MIN}..={WIRE}, client sent {v}")));
    }
    Ok(())
}

/// `DDB.CX`: see the module docs.
/// Reply: `[version, reply of op 1, ...]`; error `XVCOND <i>` when condition `i` fails.
/// `DDB.CXF`: `DDB.CX` for writes that free memory (deletes, revocations, a table's DELETING
/// mark). Registered without `deny-oom`, so it runs on a full instance; capped at 1024 ops so a
/// caller cannot use it to grow a full instance by much.
pub fn ddb_cxf(ctx: &Context, args: Vec<ValkeyString>) -> ValkeyResult {
    cx(ctx, args, Some(1024))
}

pub fn ddb_cx(ctx: &Context, args: Vec<ValkeyString>) -> ValkeyResult {
    cx(ctx, args, None)
}

fn cx(ctx: &Context, args: Vec<ValkeyString>, max_ops: Option<usize>) -> ValkeyResult {
    let mut c = Cursor { a: &args, i: 1 };
    check_wire(c.next()?)?;
    let ncond = c.int()?;
    let mut conds = Vec::with_capacity(ncond);
    for _ in 0..ncond {
        let expect = c.next()?.as_slice().to_vec();
        let (name, a) = c.cmd()?;
        if !COND_CMDS.contains(&name.as_str()) {
            return Err(ValkeyError::String(format!("DDBV condition command {name} not allowed")));
        }
        conds.push((expect, name, a));
    }
    let nops = c.int()?;
    if max_ops.is_some_and(|m| nops > m) {
        return Err(ValkeyError::String(format!("DDBV DDB.CXF takes at most {} ops", max_ops.unwrap_or(0))));
    }
    let mut ops = Vec::with_capacity(nops);
    for _ in 0..nops {
        let (name, a) = c.cmd()?;
        if !OP_CMDS.contains(&name.as_str()) {
            return Err(ValkeyError::String(format!("DDBV op command {name} not allowed")));
        }
        ops.push((name, a));
    }
    if c.i != args.len() {
        return Err(ValkeyError::WrongArity);
    }
    for (i, (expect, name, a)) in conds.iter().enumerate() {
        let v = ctx.call(name, a.as_slice())?;
        if !expect_ok(expect, &v) {
            return Err(ValkeyError::String(format!("XVCOND {i}")));
        }
    }
    if ops.is_empty() {
        return Ok(ValkeyValue::Array(vec![ValkeyValue::Null]));
    }
    // Cluster layout: the version counter of the ops' own slot.
    let tag = ops[0].1.first().and_then(|k| p::key_tag(k.as_slice())).map(<[u8]>::to_vec);
    let epoch = epoch_for_write_tag(ctx, tag.as_deref())?;
    let seqk = s(ctx, &p::epoch_keys(tag.as_deref().and_then(|t| std::str::from_utf8(t).ok())).1);
    let seq = int_of(&ctx.call("INCR", &[&seqk])?).unwrap_or(0);
    ctx.replicate("INCR", &[&seqk]);
    let ver = format!("{epoch:06}.{seq:012}");
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0).to_string();
    let mut out = vec![ValkeyValue::BulkString(ver.clone())];
    for (name, a) in &ops {
        let owned: Vec<ValkeyString> = a
            .iter()
            .map(|x| match x.as_slice() {
                b"$VER" => s(ctx, ver.as_bytes()),
                b"$NOWMS" => s(ctx, now.as_bytes()),
                o => s(ctx, o),
            })
            .collect();
        let refs: Vec<&ValkeyString> = owned.iter().collect();
        let r = ctx.call(name, refs.as_slice())?;
        ctx.replicate(name, refs.as_slice());
        out.push(r);
    }
    Ok(ValkeyValue::Array(out))
}

/// `DDB.CLIST <zset> <record prefix> <min> <max> <limit>`: members of a
/// lex-ordered sorted set in `[min, max]` (ZRANGE BYLEX syntax), each with the
/// HGETALL of `<record prefix><member>`. One round trip for a listing.
/// Reply: `[[member, [field, value, ...]], ...]`.
pub fn ddb_clist(ctx: &Context, args: Vec<ValkeyString>) -> ValkeyResult {
    if args.len() != 6 {
        return Err(ValkeyError::WrongArity);
    }
    let zero = s(ctx, b"0");
    let lim = &args[5];
    let bylex = s(ctx, b"BYLEX");
    let limit_kw = s(ctx, b"LIMIT");
    let members = ctx.call("ZRANGE", &[&args[1], &args[3], &args[4], &bylex, &limit_kw, &zero, lim])?;
    let ValkeyValue::Array(ms) = members else { return Ok(ValkeyValue::Array(vec![])) };
    let mut out = Vec::with_capacity(ms.len());
    for m in ms {
        let Some(mb) = bytes_of(&m) else { continue };
        let mut k = args[2].as_slice().to_vec();
        k.extend_from_slice(&mb);
        let rec = ctx.call("HGETALL", &[&s(ctx, &k)])?;
        out.push(ValkeyValue::Array(vec![ValkeyValue::StringBuffer(mb), rec]));
    }
    Ok(ValkeyValue::Array(out))
}

/// `DDB.CDEREF <pointer hash> <record prefix> <field>...`: the HGETALL of
/// `<record prefix>` + the pointer's fields joined by `:` (empty array when the pointer
/// or a field is missing). One round trip for a lookup through an index record
/// (`tblid:<id>` -> `tbl:<account>:<name>`), where two HGETALLs were two.
pub fn ddb_cderef(ctx: &Context, args: Vec<ValkeyString>) -> ValkeyResult {
    if args.len() < 4 {
        return Err(ValkeyError::WrongArity);
    }
    let mut k = args[2].as_slice().to_vec();
    for (i, f) in args[3..].iter().enumerate() {
        let Some(v) = bytes_of(&ctx.call("HGET", &[&args[1], f])?) else { return Ok(ValkeyValue::Array(vec![])) };
        if i > 0 {
            k.push(b':');
        }
        k.extend_from_slice(&v);
    }
    ctx.call("HGETALL", &[&s(ctx, &k)])
}

/// `DDB.HELLO <wire>`: `[wire, module version, epoch, role, oldest accepted wire, cluster layout 0/1]`; error `DDBWIRE`
/// on a mismatch.
pub fn ddb_hello(ctx: &Context, args: Vec<ValkeyString>) -> ValkeyResult {
    if args.len() != 2 {
        return Err(ValkeyError::WrongArity);
    }
    check_wire(&args[1])?;
    let role = if ctx.get_flags().contains(ContextFlags::SLAVE) { "replica" } else { "primary" };
    Ok(ValkeyValue::Array(vec![
        WIRE.into(),
        ValkeyValue::BulkString(env!("CARGO_PKG_VERSION").into()),
        current_epoch(ctx)?.into(),
        ValkeyValue::SimpleStringStatic(role),
        WIRE_MIN.into(),
        i64::from(p::table_slot()).into(),
    ]))
}
