// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! Client side of the catalog substrate (`DDB.CX`, `DDB.CLIST`; module side in
//! `crates/xv-ddb-module/src/cat.rs`).
//!
//! Every catalog key lives under one hash tag, `<prefix>:c:{c}:`, so the whole
//! catalog is one slot: every `DDB.CX` is atomic over any catalog keys, in
//! cluster mode too (one node holds the catalog; it is small).
//!
//! Records are Valkey hashes. Convention: field `d` holds the record's JSON,
//! field `v` its version (`$VER`, minted by the module: `<epoch>.<seq>`).
//! Listings are lex-ordered sorted sets (score 0) of member names; a listing
//! is one `DDB.CLIST` (members plus each member's hash).
//!
//! Key namespaces (each owner documents its keys in its own module):
//! * `iam:`   accounts, users, groups, roles, policies, keys, sessions (catalog/)
//! * `set:`   settings, `met:` metrics, `rl:` rate limits, `mig:` migrations ledger and lock,
//!   `srv:` serving registrations
//! * `tbl:`   table metadata, indexes, streams shards, TTL, tags (engine/)
//! * `bk:`    backups, restore jobs, claims (backup/)
//!
//! A write is a [`Tx`]: preconditions, then ops. A failed precondition is
//! [`CatError::Cond`] with its index, and nothing was written. With a catalog
//! barrier configured, the same round trip carries `WAITAOF`.

use std::collections::HashMap;

use redis::Value;

use crate::client::ValkeyClient;
use crate::config::CatalogSync;

/// Wire version this crate speaks (module `cat::WIRE`).
pub const WIRE: i64 = 3;

#[derive(Debug)]
pub enum CatError {
    /// Precondition `i` failed; nothing was written.
    Cond(usize),
    /// The write applied but the durability barrier did not confirm it in time.
    NotDurable(String),
    Valkey(String),
}

impl std::fmt::Display for CatError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Cond(i) => write!(f, "catalog precondition {i} failed"),
            Self::NotDurable(m) => write!(f, "catalog write not confirmed durable: {m}"),
            Self::Valkey(m) => write!(f, "valkey: {m}"),
        }
    }
}
impl std::error::Error for CatError {}

impl From<redis::RedisError> for CatError {
    fn from(e: redis::RedisError) -> Self {
        // redis-rs splits `XVCOND <i>` into code and detail; its Display is
        // `"XVCOND": <i>`, so read the parts, not the text.
        if e.code() == Some("XVCOND")
            && let Some(i) = e.detail().and_then(|d| d.trim().parse().ok())
        {
            return Self::Cond(i);
        }
        let s = e.to_string();
        if let Some(pos) = s.find("XVCOND ") {
            let n: String = s[pos + 7..].chars().take_while(char::is_ascii_digit).collect();
            if let Ok(i) = n.parse() {
                return Self::Cond(i);
            }
        }
        Self::Valkey(s)
    }
}

pub type CatResult<T> = Result<T, CatError>;

/// Catalog handle: the client, the catalog key prefix and the barrier.
#[derive(Clone)]
pub struct Cat {
    pub client: ValkeyClient,
    /// `<prefix>:c:{c}:`
    pub base: String,
    pub sync: CatalogSync,
    pub sync_timeout_ms: u64,
}

pub type Rec = HashMap<String, String>;

impl Cat {
    pub fn new(client: ValkeyClient, key_prefix: &str, sync: CatalogSync, sync_timeout_ms: u64) -> Self {
        Self { client, base: format!("{key_prefix}:c:{{c}}:"), sync, sync_timeout_ms }
    }

    /// `<base><parts joined by ':'>`.
    pub fn key(&self, parts: &[&str]) -> String {
        let mut k = self.base.clone();
        k.push_str(&parts.join(":"));
        k
    }

    pub fn tx(&self) -> Tx {
        Tx::default()
    }

    /// HGETALL; `None` when the key does not exist.
    pub async fn get(&self, key: &str) -> CatResult<Option<Rec>> {
        let m: Rec = self.client.query(redis::cmd("HGETALL").arg(key)).await?;
        Ok(if m.is_empty() { None } else { Some(m) })
    }

    /// HGETALL of many keys in one pipeline (one round trip).
    pub async fn get_many(&self, keys: &[String]) -> CatResult<Vec<Option<Rec>>> {
        if keys.is_empty() {
            return Ok(Vec::new());
        }
        let mut p = redis::pipe();
        for k in keys {
            p.cmd("HGETALL").arg(k);
        }
        let v: Vec<Rec> = self.client.pipe(&p).await?;
        Ok(v.into_iter().map(|m| if m.is_empty() { None } else { Some(m) }).collect())
    }

    /// Field `d` of a record, parsed as JSON.
    pub async fn get_json<T: serde::de::DeserializeOwned>(&self, key: &str) -> CatResult<Option<(T, String)>> {
        let Some(r) = self.get(key).await? else { return Ok(None) };
        Ok(Some(parse_rec(&r)?))
    }

    /// Members of a lex sorted set in `[min, max]` (ZRANGE BYLEX syntax:
    /// `-`, `+`, `[x`, `(x`), each with the hash at `<rec_prefix><member>`.
    pub async fn list(&self, zkey: &str, rec_prefix: &str, min: &str, max: &str, limit: i64) -> CatResult<Vec<(String, Rec)>> {
        let v: Value = self
            .client
            .query(redis::cmd("DDB.CLIST").arg(zkey).arg(rec_prefix).arg(min).arg(max).arg(limit))
            .await?;
        let mut out = Vec::new();
        if let Value::Array(rows) = v {
            for row in rows {
                if let Value::Array(mut pair) = row
                    && pair.len() == 2
                {
                    let rec = pair.pop().unwrap_or(Value::Nil);
                    let m: String = redis::from_redis_value(pair.pop().unwrap_or(Value::Nil))?;
                    let r: Rec = redis::from_redis_value(rec)?;
                    out.push((m, r));
                }
            }
        }
        Ok(out)
    }

    /// Every member of a lex sorted set.
    pub async fn members(&self, zkey: &str) -> CatResult<Vec<String>> {
        Ok(self.client.query(redis::cmd("ZRANGE").arg(zkey).arg("-").arg("+").arg("BYLEX")).await?)
    }

    /// Run a write. Preconditions first (all-or-nothing), then the ops, then the
    /// catalog barrier in the same pipeline.
    ///
    /// Cluster layout: ops on keys outside the catalog slot (a table's state
    /// hash and expiry index, in the table's own slot: `p::table_slot`) cannot
    /// share the catalog's `DDB.CX`. They run as a second `DDB.CX` on the
    /// table's slot: after the catalog write commits (default), or before it
    /// ([`Tx::side_first`], CreateTable: the state hash must exist before the
    /// record that names the table does; an orphan state hash of a table id
    /// that never committed is never read). Conditions are catalog keys only.
    pub async fn run(&self, mut tx: Tx) -> CatResult<TxOut> {
        if self.client.cluster {
            let side = tx.take_foreign(&self.base);
            if !side.ops.is_empty() {
                if tx.side_first {
                    self.run_one(side).await?;
                    let undo = tx.undo.take();
                    let r = self.run_one(tx).await;
                    if r.is_err()
                        && let Some(u) = undo
                    {
                        let _ = self.run_one(*u).await;
                    }
                    return r;
                }
                let out = self.run_one(tx).await?;
                let mut last = None;
                for _ in 0..3 {
                    match self.run_one(side.clone()).await {
                        Ok(_) => return Ok(out),
                        Err(e) => last = Some(e),
                    }
                }
                return Err(last.unwrap_or_else(|| CatError::Valkey("table state write failed".into())));
            }
        }
        self.run_one(tx).await
    }

    async fn run_one(&self, tx: Tx) -> CatResult<TxOut> {
        let route: Vec<u8> = tx.conds.first().and_then(|(_, a)| a.get(1)).or_else(|| tx.ops.first().and_then(|a| a.get(1))).cloned().unwrap_or_default();
        let mut c = redis::cmd(if tx.frees { "DDB.CXF" } else { "DDB.CX" });
        c.arg(WIRE).arg(tx.conds.len());
        for (expect, args) in &tx.conds {
            c.arg(expect.as_bytes()).arg(args.len());
            for a in args {
                c.arg(a.as_slice());
            }
        }
        c.arg(tx.ops.len());
        for args in &tx.ops {
            c.arg(args.len());
            for a in args {
                c.arg(a.as_slice());
            }
        }
        let barrier = match self.sync {
            _ if tx.ops.is_empty() || tx.no_barrier => None,
            CatalogSync::None | CatalogSync::Auto => None,
            CatalogSync::Waitaof => Some(0),
            CatalogSync::Replica => Some(1),
        };
        let Some(nrep) = barrier else {
            let v: Value = self.client.query_at(&c, &route).await?;
            return Ok(TxOut::from_value(v));
        };
        // Replica: WAIT 1 (a replica holds the write in memory) then WAITAOF 1 0 (local fsync).
        // Not WAITAOF 1 1: a replica answers GETACK before its own fsync and reports the fsync
        // only in its next once-a-second REPLCONF ACK, so WAITAOF 1 1 costs ~1 s per write even
        // under appendfsync always (results/options/module-native/durability/failover-*.txt).
        let t = self.sync_timeout_ms;
        let mut p = redis::pipe();
        // Each reply as a value: a failed precondition is the first reply's
        // ServerError, read below, not a pipeline failure.
        p.ignore_errors();
        p.add_command(c);
        if nrep > 0 {
            p.cmd("WAIT").arg(nrep).arg(t);
        }
        p.cmd("WAITAOF").arg(1).arg(0).arg(t);
        let mut r: Vec<Value> = self.client.pipe_at(&p, &route).await?;
        if r.len() != if nrep > 0 { 3 } else { 2 } {
            return Err(CatError::Valkey("short pipeline reply".into()));
        }
        let v = r.remove(0);
        if let Value::ServerError(e) = &v {
            return Err(redis::RedisError::from(e.clone()).into());
        }
        if nrep > 0 {
            let got: i64 = redis::from_redis_value(r.remove(0)).unwrap_or(0);
            if got < nrep {
                return Err(CatError::NotDurable(format!("WAIT {nrep} {t} answered {got}")));
            }
        }
        let acks: Vec<i64> = redis::from_redis_value(r.remove(0)).unwrap_or_default();
        if acks.first().copied().unwrap_or(0) < 1 {
            return Err(CatError::NotDurable(format!("WAITAOF 1 0 {t} answered {acks:?}")));
        }
        Ok(TxOut::from_value(v))
    }
}

/// `(parsed d, version v)` of a record.
pub fn parse_rec<T: serde::de::DeserializeOwned>(r: &Rec) -> CatResult<(T, String)> {
    let d = r.get("d").ok_or_else(|| CatError::Valkey("record has no d field".into()))?;
    let t = serde_json::from_str(d).map_err(|e| CatError::Valkey(format!("record JSON: {e}")))?;
    Ok((t, r.get("v").cloned().unwrap_or_default()))
}

/// What a successful `DDB.CX` returned: the version it minted and each op's reply.
#[derive(Debug, Default)]
pub struct TxOut {
    pub version: Option<String>,
    pub replies: Vec<Value>,
}

impl TxOut {
    fn from_value(v: Value) -> Self {
        let Value::Array(mut a) = v else { return Self::default() };
        if a.is_empty() {
            return Self::default();
        }
        let first = a.remove(0);
        Self { version: redis::from_redis_value::<Option<String>>(first).ok().flatten(), replies: a }
    }
}

/// A conditional catalog write. Builders take `impl AsRef<[u8]>`.
#[derive(Default, Debug, Clone)]
pub struct Tx {
    conds: Vec<(String, Vec<Vec<u8>>)>,
    ops: Vec<Vec<Vec<u8>>>,
    no_barrier: bool,
    frees: bool,
    /// Cluster layout: run the ops outside the catalog slot first ([`Cat::run`]).
    side_first: bool,
    /// Cluster layout, with `side_first`: run when the catalog write fails.
    undo: Option<Box<Tx>>,
}

fn args<A: AsRef<[u8]>>(cmd: &str, a: &[A]) -> Vec<Vec<u8>> {
    let mut v = vec![cmd.as_bytes().to_vec()];
    v.extend(a.iter().map(|x| x.as_ref().to_vec()));
    v
}

impl Tx {
    /// Raw condition: run `cmd args` (read-only, from the module's allowlist)
    /// and compare with `expect` (`1`, `0`, `nil`, `notnil`, `=<bytes>`, `<=N`, `>=N`).
    pub fn cond<A: AsRef<[u8]>>(&mut self, expect: &str, cmd: &str, a: &[A]) -> &mut Self {
        self.conds.push((expect.into(), args(cmd, a)));
        self
    }
    /// Raw op (from the module's allowlist). `$VER` and `$NOWMS` are substituted.
    pub fn op<A: AsRef<[u8]>>(&mut self, cmd: &str, a: &[A]) -> &mut Self {
        self.ops.push(args(cmd, a));
        self
    }
    /// Index of the next condition (to map `CatError::Cond(i)` back to a cause).
    pub fn next_cond(&self) -> usize {
        self.conds.len()
    }
    /// This write frees memory (a delete, a revocation): send it as `DDB.CXF`, which runs on a
    /// full instance (at most 1024 ops).
    pub fn frees(&mut self) -> &mut Self {
        self.frees = true;
        self
    }
    /// Skip the durability barrier (metrics, failed-login counters, ...).
    pub fn no_barrier(&mut self) -> &mut Self {
        self.no_barrier = true;
        self
    }

    pub fn exists(&mut self, key: &str) -> &mut Self {
        self.cond("1", "EXISTS", &[key])
    }
    pub fn not_exists(&mut self, key: &str) -> &mut Self {
        self.cond("0", "EXISTS", &[key])
    }
    /// Sorted set (or set) `key` is empty or missing.
    pub fn zempty(&mut self, key: &str) -> &mut Self {
        self.cond("0", "ZCARD", &[key])
    }
    pub fn sempty(&mut self, key: &str) -> &mut Self {
        self.cond("0", "SCARD", &[key])
    }
    pub fn version_is(&mut self, key: &str, v: &str) -> &mut Self {
        let e = format!("={v}");
        self.cond(&e, "HGET", &[key, "v"])
    }
    pub fn zmember(&mut self, key: &str, m: &str) -> &mut Self {
        self.cond("notnil", "ZSCORE", &[key, m])
    }
    pub fn not_zmember(&mut self, key: &str, m: &str) -> &mut Self {
        self.cond("nil", "ZSCORE", &[key, m])
    }

    /// Replace record `key` with `d` (JSON) and a fresh version.
    pub fn put_json<T: serde::Serialize>(&mut self, key: &str, d: &T) -> &mut Self {
        let j = serde_json::to_string(d).unwrap_or_else(|_| "null".into());
        self.op("DEL", &[key]);
        self.op("HSET", &[key, "d", j.as_str(), "v", "$VER"])
    }
    pub fn hset(&mut self, key: &str, fields: &[(&str, &str)]) -> &mut Self {
        let mut a: Vec<&str> = vec![key];
        for (f, v) in fields {
            a.push(f);
            a.push(v);
        }
        self.op("HSET", &a)
    }
    pub fn del(&mut self, key: &str) -> &mut Self {
        self.op("DEL", &[key])
    }
    pub fn zadd(&mut self, key: &str, member: &str) -> &mut Self {
        self.op("ZADD", &[key, "0", member])
    }
    pub fn zrem(&mut self, key: &str, member: &str) -> &mut Self {
        self.op("ZREM", &[key, member])
    }
    pub fn pexpire(&mut self, key: &str, ms: i64) -> &mut Self {
        let m = ms.to_string();
        self.op("PEXPIRE", &[key, m.as_str()])
    }
    pub fn is_empty(&self) -> bool {
        self.ops.is_empty()
    }
    /// Cluster layout: write the keys outside the catalog slot before the
    /// catalog keys, and run `undo` if the catalog write then fails.
    pub fn side_first(&mut self, undo: Tx) -> &mut Self {
        self.side_first = true;
        self.undo = Some(Box::new(undo));
        self
    }
    /// Move the ops whose key is outside `base` (the catalog prefix) into a new Tx.
    fn take_foreign(&mut self, base: &str) -> Tx {
        let (mine, other): (Vec<_>, Vec<_>) = std::mem::take(&mut self.ops).into_iter().partition(|a| a.get(1).is_some_and(|k| k.starts_with(base.as_bytes())));
        self.ops = mine;
        Tx { ops: other, no_barrier: self.no_barrier, frees: self.frees, ..Default::default() }
    }
    /// Append `other`'s conditions and ops after this one's (its condition
    /// `i` becomes `self.next_cond() + i`).
    pub fn absorb(&mut self, other: Tx) -> &mut Self {
        self.conds.extend(other.conds);
        self.ops.extend(other.ops);
        self.no_barrier |= other.no_barrier;
        self.frees |= other.frees;
        if other.side_first {
            self.side_first = true;
            self.undo = other.undo;
        }
        self
    }
}

impl From<redis::ParsingError> for CatError {
    fn from(e: redis::ParsingError) -> Self {
        Self::Valkey(format!("reply: {e}"))
    }
}
