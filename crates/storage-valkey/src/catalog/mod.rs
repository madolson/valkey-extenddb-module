// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! The catalog: [`ValkeyCatalog`] implements `CatalogStore` (management,
//! admin, password hashes, settings, metrics, rate limits, authorization)
//! over the catalog substrate (`DDB.CX`, `DDB.CLIST`, one slot).
//!
//! Semantics mirror storage-sqlite at 5252eda (error variants and messages,
//! list order, ARNs, timestamps). Key layout, all under `Cat::key`:
//!
//! | key | type | holds |
//! |---|---|---|
//! | `acct:<id>` | hash | `d` {account_name, created_at}, `v` |
//! | `accts` | zset | account ids |
//! | `acctname:<name>` | hash | `a` = id (account names are unique) |
//! | `usr:<a>:<u>` | hash | `d` {user_arn, created_at}, `p` password hash (absent = none), `v` |
//! | `usrs:<a>` | zset | user names |
//! | `utag:<a>:<u>`, `rtag:<a>:<r>` | hash | tag key -> value |
//! | `ugrp:<a>:<u>` | zset | the user's groups |
//! | `uak:<a>:<u>` | zset | the user's access key ids |
//! | `ak:<id>` | hash | `d` {account_id, user_name, is_active, created_at}, `a`, `u`, `s` = base64 ciphertext, `v` |
//! | `aks` | zset | every access key id (secret page order) |
//! | `grp:<a>:<g>`, `grps:<a>`, `gmem:<a>:<g>` | hash, zset, zset | group record, names, members |
//! | `role:<a>:<r>`, `roles:<a>` | hash, zset | `d` {role_arn, trust_policy, created_at} |
//! | `rsess:<a>:<r>` | zset | the role's session tokens |
//! | `sess:<token>` | hash | `d` {access_key_id, account_id, role_name, session_name, session_tags, session_policy, expires_at, created_at}, `s`, `v` |
//! | `sesss` | zset | every session token |
//! | `sessak:<akid>` | hash | `t` = token |
//! | `sessname:<a>:<r>:<name>` | hash | `t` = the newest token of that session name |
//! | `pol:<a>:<type>:<name>` | hash | policy name -> {"d": document text, "c": created_at} |
//! | `bnd:<a>:<type>:<name>` | hash | `d` = boundary document text, `v` |
//! | `pprin:<a>` | zset | `<type>:<name>` of every principal that has a `pol:` or `bnd:` key |
//! | `adm:<name>`, `adms` | hash, zset | `d` {created_at}, `p` hash |
//! | `set` | hash | settings |
//! | `met:<bucket ms, 13 digits>`, `mets` | hash, zset | metrics of a minute bucket |
//! | `lf:p:<principal>`, `lf:ip:<ip>` | zset | failed logins, score = ms |
//! | `lfps`, `lfips` | zset | principals and addresses that have failures |
//!
//! Mutable values (password hashes, access key secrets, the `t` pointers)
//! are fields of their own, so every update is one `DDB.CX` with its
//! preconditions and no read-modify-write. Settings, policies and tags are
//! hash fields, written with field-level conditions. No caching: every read
//! goes to Valkey.

mod authz;
mod iam;
mod stores;

pub use stores::catalog_components;
pub use stores::{CatalogParts, backend_catalog_parts, BackendCatalogParts};

use std::sync::Arc;

use extenddb_storage::management_store::{OpError, OpResult};
use extenddb_storage::secret_keys::SecretKeys;
use time::OffsetDateTime;

use crate::cat::{Cat, CatError, Rec, Tx};

/// Children a cascade removes per `DDB.CX` (each batch its own command, so
/// no command's work grows with the number of children).
pub const BATCH: usize = 100;

/// The catalog store.
#[derive(Clone)]
pub struct ValkeyCatalog {
    pub cat: Cat,
    keys: Option<Arc<SecretKeys>>,
}

impl ValkeyCatalog {
    pub fn new(cat: Cat) -> Self {
        Self { cat, keys: None }
    }
    #[must_use]
    pub fn with_secret_keys(mut self, keys: Option<Arc<SecretKeys>>) -> Self {
        self.keys = keys;
        self
    }
    pub fn keys_arc(&self) -> Option<Arc<SecretKeys>> {
        self.keys.clone()
    }
    pub(crate) fn k(&self, parts: &[&str]) -> String {
        self.cat.key(parts)
    }
    /// Run `tx`; `CatError::Cond(i)` goes to `on_cond(i)`.
    pub(crate) async fn run(&self, tx: Tx, what: &str, on_cond: impl Fn(usize) -> OpError) -> OpResult<()> {
        match self.cat.run(tx).await {
            Ok(_) => Ok(()),
            Err(CatError::Cond(i)) => Err(on_cond(i)),
            Err(e) => Err(cat_err(what, e)),
        }
    }
    pub(crate) async fn get(&self, key: &str, what: &str) -> OpResult<Option<Rec>> {
        self.cat.get(key).await.map_err(|e| cat_err(what, e))
    }
    pub(crate) async fn members(&self, zkey: &str, what: &str) -> OpResult<Vec<String>> {
        self.cat.members(zkey).await.map_err(|e| cat_err(what, e))
    }
    /// Up to `n` members of `zkey` from the start.
    pub(crate) async fn first_members(&self, zkey: &str, n: usize, what: &str) -> OpResult<Vec<String>> {
        self.cat
            .client
            .query(redis::cmd("ZRANGE").arg(zkey).arg("-").arg("+").arg("BYLEX").arg("LIMIT").arg(0).arg(n))
            .await
            .map_err(|e| cat_err(what, e.into()))
    }
    pub(crate) async fn exists(&self, key: &str, what: &str) -> OpResult<bool> {
        let n: i64 = self.cat.client.query(redis::cmd("EXISTS").arg(key)).await.map_err(|e| cat_err(what, e.into()))?;
        Ok(n == 1)
    }
    pub(crate) async fn hgetall(&self, key: &str, what: &str) -> OpResult<Vec<(String, String)>> {
        let mut v: Vec<(String, String)> = self
            .cat
            .client
            .query::<std::collections::HashMap<String, String>>(redis::cmd("HGETALL").arg(key))
            .await
            .map_err(|e| cat_err(what, e.into()))?
            .into_iter()
            .collect();
        v.sort();
        Ok(v)
    }
    pub(crate) async fn hget(&self, key: &str, field: &str, what: &str) -> OpResult<Option<String>> {
        self.cat.client.query(redis::cmd("HGET").arg(key).arg(field)).await.map_err(|e| cat_err(what, e.into()))
    }
}

impl extenddb_storage::CatalogStore for ValkeyCatalog {
    fn secret_keys(&self) -> Option<&SecretKeys> {
        self.keys.as_deref()
    }
}

/// A substrate error as the stores report it: logged, and `Internal` with
/// the message SQLite gives (`Database error`) plus the cause.
pub(crate) fn cat_err(what: &str, e: CatError) -> OpError {
    tracing::error!("{what}: {e}");
    OpError::Internal(format!("Database error: {what}: {e}"))
}

pub(crate) fn db_error() -> OpError {
    OpError::Internal("Database error".to_owned())
}

/// The catalog's timestamp, as SQLite's `strftime('%Y-%m-%dT%H:%M:%fZ','now')`
/// writes it (UTC, milliseconds).
pub(crate) fn now_ts() -> String {
    format_ts(OffsetDateTime::now_utc())
}

pub(crate) fn format_ts(t: OffsetDateTime) -> String {
    let t = t.to_offset(time::UtcOffset::UTC);
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:03}Z",
        t.year(),
        u8::from(t.month()),
        t.day(),
        t.hour(),
        t.minute(),
        t.second(),
        t.millisecond()
    )
}

pub(crate) fn parse_ts(s: &str) -> OpResult<OffsetDateTime> {
    OffsetDateTime::parse(s, &time::format_description::well_known::Rfc3339)
        .map_err(|e| OpError::Internal(format!("parse created_at: {e}")))
}

pub(crate) fn rfc3339(s: &str) -> Option<String> {
    OffsetDateTime::parse(s, &time::format_description::well_known::Rfc3339)
        .ok()
        .and_then(|t| t.format(&time::format_description::well_known::Rfc3339).ok())
}

/// Field `d` of a record as a JSON object.
pub(crate) fn d(r: &Rec) -> serde_json::Map<String, serde_json::Value> {
    r.get("d").and_then(|s| serde_json::from_str(s).ok()).unwrap_or_default()
}

pub(crate) fn d_str(m: &serde_json::Map<String, serde_json::Value>, k: &str) -> String {
    m.get(k).and_then(|v| v.as_str()).unwrap_or_default().to_owned()
}

pub(crate) fn d_opt(m: &serde_json::Map<String, serde_json::Value>, k: &str) -> Option<String> {
    m.get(k).and_then(|v| v.as_str()).map(str::to_owned)
}
