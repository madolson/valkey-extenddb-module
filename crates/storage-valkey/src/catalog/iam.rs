// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! `ManagementStore`: accounts, users, groups, roles, policies, boundaries,
//! access keys, sessions and the encryption-key commands' row access.
//!
//! Cascades (extenddb docs/manuals/12-extending-extenddb-storage.md:396):
//! children are deleted first, in batches of [`BATCH`], each batch its own
//! `DDB.CX`; the owner is deleted last by a `DDB.CX` whose preconditions
//! require its child indexes to be empty, so a child added while the
//! cascade ran sends it round again and a failure part way leaves the owner
//! with fewer children, never a child without its owner.
//!
//! | operation | bounded, atomic in the owner's `DDB.CX` | unbounded, batches of [`BATCH`] first |
//! |---|---|---|
//! | `delete_user` | record, `usrs` entry, tags, inline policies, boundary, `pprin` entry; requires `uak` and `ugrp` empty | access keys (`ak:`, `aks`, `uak`), memberships (`gmem`, `ugrp`), failed logins (`lf:`) |
//! | `delete_group` | record, `grps` entry, inline policies, `pprin` entry; requires `gmem` empty | memberships |
//! | `delete_role` | record, `roles` entry, tags, inline policies, boundary, `pprin` entry; requires `rsess` empty | sessions (`sess:`, `sesss`, `rsess`, `sessak:`, then each `sessname:` pointer if it still names the session) |
//! | `delete_account` | record, `accts` entry, `acctname:`; requires `tbls:<a>` empty (`HasDependents`) and `usrs`, `grps`, `roles`, `pprin` empty | every user, group and role (each its own cascade), orphan policies and boundaries (`pprin`), failed logins of `<a>/...` |
//! | `create_user` / `_group` / `_role` | the insert, and in the same `DDB.CX` after its preconditions: UNLINK of policies, boundary and tags left under the name | failed logins of the name (after the insert) |
//! | `delete_sessions`, `delete_secrets` | one batch per command | |
//!
//! `delete_account` checks `tbls:<a>` before it starts (SQLite's order:
//! `NotFound`, then `HasDependents`) and again in its final command.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as B64;
use extenddb_storage::management_store::{
    AccessKeyCreated, AccountDetail, GroupDetail, GroupListEntry, ManagementStore, OpError, OpResult, RoleDetail,
    RoleListEntry, SecretPage, SecretWrite, SessionPolicyEntry, StoredDocument, StoredSecretRow, UserDetail,
    UserListEntry,
};
use extenddb_storage::secret_keys::{SecretRow, SecretTable, require_keys};
use futures::future::BoxFuture;
use serde_json::json;
use time::OffsetDateTime;

use super::{BATCH, ValkeyCatalog, cat_err, d, d_opt, d_str, db_error, format_ts, now_ts, parse_ts};
use crate::cat::{CatError, Rec};

/// How many times a cascade's final command is retried after a child
/// appeared while it ran.
const ROUNDS: usize = 16;

fn not_found(m: &str) -> OpError {
    OpError::NotFound(m.to_owned())
}

fn check_type(principal_type: &str, allowed: &[&str]) -> OpResult<()> {
    if allowed.contains(&principal_type) {
        Ok(())
    } else {
        tracing::error!("principal_type {principal_type:?} is not one of {allowed:?}");
        Err(db_error())
    }
}

fn parse_json(s: &str, ctx: &str) -> OpResult<serde_json::Value> {
    serde_json::from_str(s).map_err(|e| OpError::Internal(format!("{ctx} parse json: {e}")))
}

fn generate(prefix: &str, charset: &[u8], n: usize) -> String {
    use rand::Rng;
    let mut rng = rand::rng();
    let s: String = (0..n).map(|_| charset[rng.random_range(0..charset.len())] as char).collect();
    format!("{prefix}{s}")
}

fn generate_access_key_id() -> String {
    generate("AKIAEXTENDDB", b"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789", 8)
}

fn generate_secret_key() -> String {
    generate("extenddb", b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/", 32)
}

impl ValkeyCatalog {
    pub(crate) fn acct(&self, a: &str) -> String {
        self.k(&["acct", a])
    }
    pub(crate) fn usr(&self, a: &str, u: &str) -> String {
        self.k(&["usr", a, u])
    }
    pub(crate) fn grp(&self, a: &str, g: &str) -> String {
        self.k(&["grp", a, g])
    }
    pub(crate) fn role(&self, a: &str, r: &str) -> String {
        self.k(&["role", a, r])
    }
    pub(crate) fn pol(&self, a: &str, t: &str, n: &str) -> String {
        self.k(&["pol", a, t, n])
    }
    pub(crate) fn bnd(&self, a: &str, t: &str, n: &str) -> String {
        self.k(&["bnd", a, t, n])
    }
    pub(crate) fn pprin(&self, a: &str) -> String {
        self.k(&["pprin", a])
    }
    pub(crate) fn ak(&self, id: &str) -> String {
        self.k(&["ak", id])
    }
    pub(crate) fn sess(&self, t: &str) -> String {
        self.k(&["sess", t])
    }

    /// Up to [`BATCH`] members after `after` (all from the start when
    /// empty); `None` when there are none.
    async fn members_after(&self, zkey: &str, after: &str, what: &str) -> OpResult<Option<Vec<String>>> {
        let lo = if after.is_empty() { "-".to_owned() } else { format!("({after}") };
        let v: Vec<String> = self
            .cat
            .client
            .query(redis::cmd("ZRANGE").arg(zkey).arg(lo).arg("+").arg("BYLEX").arg("LIMIT").arg(0).arg(BATCH))
            .await
            .map_err(|e| cat_err(what, e.into()))?;
        Ok((!v.is_empty()).then_some(v))
    }

    async fn names(&self, zkey: &str, what: &str) -> OpResult<Vec<String>> {
        self.members(zkey, what).await
    }

    /// Policy names of a principal, sorted.
    pub(crate) async fn policy_names(&self, a: &str, t: &str, n: &str) -> OpResult<Vec<String>> {
        Ok(self.hgetall(&self.pol(a, t, n), "policy names").await?.into_iter().map(|(k, _)| k).collect())
    }

    /// `(policy name, document text)` of a principal, sorted by name.
    pub(crate) async fn policy_texts(&self, a: &str, t: &str, n: &str) -> OpResult<Vec<(String, String, String)>> {
        Ok(self
            .hgetall(&self.pol(a, t, n), "policies")
            .await?
            .into_iter()
            .map(|(name, v)| {
                let m: serde_json::Map<String, serde_json::Value> = serde_json::from_str(&v).unwrap_or_default();
                (name, d_str(&m, "d"), d_str(&m, "c"))
            })
            .collect())
    }

    // ── Cascades ───────────────────────────────────────────────────────

    pub(crate) async fn delete_user_cascade(&self, a: &str, u: &str) -> OpResult<()> {
        let key = self.usr(a, u);
        if !self.exists(&key, "delete_user").await? {
            return Err(not_found("IAM user not found"));
        }
        let (uak, ugrp) = (self.k(&["uak", a, u]), self.k(&["ugrp", a, u]));
        for _ in 0..ROUNDS {
            loop {
                let keys = self.first_members(&uak, BATCH, "delete_user keys").await?;
                if keys.is_empty() {
                    break;
                }
                let mut tx = self.cat.tx();
                tx.frees();
                for id in &keys {
                    tx.del(&self.ak(id)).zrem(&self.k(&["aks"]), id).zrem(&uak, id);
                }
                self.run(tx, "delete_user keys", |_| db_error()).await?;
            }
            loop {
                let groups = self.first_members(&ugrp, BATCH, "delete_user groups").await?;
                if groups.is_empty() {
                    break;
                }
                let mut tx = self.cat.tx();
                tx.frees();
                for g in &groups {
                    tx.zrem(&self.k(&["gmem", a, g]), u).zrem(&ugrp, g);
                }
                self.run(tx, "delete_user groups", |_| db_error()).await?;
            }
            self.clear_failures(&format!("{a}/{u}")).await?;
            let mut tx = self.cat.tx();
            tx.frees();
            tx.exists(&key).zempty(&uak).zempty(&ugrp);
            tx.op("UNLINK", &[key.as_str()]).zrem(&self.k(&["usrs", a]), u);
            tx.op("UNLINK", &[self.k(&["utag", a, u]), self.pol(a, "user", u), self.bnd(a, "user", u)]);
            tx.zrem(&self.pprin(a), &format!("user:{u}"));
            match self.cat.run(tx).await {
                Ok(_) => return Ok(()),
                Err(CatError::Cond(0)) => return Err(not_found("IAM user not found")),
                Err(CatError::Cond(_)) => continue,
                Err(e) => return Err(cat_err("delete_user", e)),
            }
        }
        Err(OpError::Internal("delete_user: children kept appearing; try again".into()))
    }

    pub(crate) async fn delete_group_cascade(&self, a: &str, g: &str) -> OpResult<()> {
        let key = self.grp(a, g);
        if !self.exists(&key, "delete_group").await? {
            return Err(not_found("IAM group not found"));
        }
        let gmem = self.k(&["gmem", a, g]);
        for _ in 0..ROUNDS {
            loop {
                let users = self.first_members(&gmem, BATCH, "delete_group members").await?;
                if users.is_empty() {
                    break;
                }
                let mut tx = self.cat.tx();
                tx.frees();
                for u in &users {
                    tx.zrem(&self.k(&["ugrp", a, u]), g).zrem(&gmem, u);
                }
                self.run(tx, "delete_group members", |_| db_error()).await?;
            }
            let mut tx = self.cat.tx();
            tx.frees();
            tx.exists(&key).zempty(&gmem);
            tx.op("UNLINK", &[key.clone(), self.pol(a, "group", g), self.bnd(a, "group", g)]);
            tx.zrem(&self.k(&["grps", a]), g).zrem(&self.pprin(a), &format!("group:{g}"));
            match self.cat.run(tx).await {
                Ok(_) => return Ok(()),
                Err(CatError::Cond(0)) => return Err(not_found("IAM group not found")),
                Err(CatError::Cond(_)) => continue,
                Err(e) => return Err(cat_err("delete_group", e)),
            }
        }
        Err(OpError::Internal("delete_group: members kept appearing; try again".into()))
    }

    /// Delete sessions (records, indexes, pointers) by token.
    async fn delete_sessions(&self, tokens: &[String]) -> OpResult<()> {
        let keys: Vec<String> = tokens.iter().map(|t| self.sess(t)).collect();
        let recs = self.cat.get_many(&keys).await.map_err(|e| cat_err("delete sessions", e))?;
        let mut tx = self.cat.tx();
        tx.frees();
        let mut pointers = Vec::new();
        for (t, r) in tokens.iter().zip(recs) {
            tx.del(&self.sess(t)).zrem(&self.k(&["sesss"]), t);
            if let Some(r) = r {
                let m = d(&r);
                let (a, role, name, akid) =
                    (d_str(&m, "account_id"), d_str(&m, "role_name"), d_str(&m, "session_name"), d_str(&m, "access_key_id"));
                tx.zrem(&self.k(&["rsess", &a, &role]), t);
                tx.del(&self.k(&["sessak", &akid]));
                pointers.push((self.k(&["sessname", &a, &role, &name]), t.clone()));
            }
        }
        self.run(tx, "delete sessions", |_| db_error()).await?;
        for (p, t) in pointers {
            let mut tx = self.cat.tx();
            tx.frees();
            tx.cond(&format!("={t}"), "HGET", &[p.as_str(), "t"]).del(&p);
            match self.cat.run(tx).await {
                Ok(_) | Err(CatError::Cond(_)) => {}
                Err(e) => return Err(cat_err("delete session pointer", e)),
            }
        }
        Ok(())
    }

    pub(crate) async fn delete_role_cascade(&self, a: &str, r: &str) -> OpResult<()> {
        let key = self.role(a, r);
        if !self.exists(&key, "delete_role").await? {
            return Err(not_found("IAM role not found"));
        }
        let rsess = self.k(&["rsess", a, r]);
        for _ in 0..ROUNDS {
            loop {
                let tokens = self.first_members(&rsess, BATCH, "delete_role sessions").await?;
                if tokens.is_empty() {
                    break;
                }
                self.delete_sessions(&tokens).await?;
            }
            let mut tx = self.cat.tx();
            tx.frees();
            tx.exists(&key).zempty(&rsess);
            tx.op("UNLINK", &[key.clone(), self.k(&["rtag", a, r]), self.pol(a, "role", r), self.bnd(a, "role", r)]);
            tx.zrem(&self.k(&["roles", a]), r).zrem(&self.pprin(a), &format!("role:{r}"));
            match self.cat.run(tx).await {
                Ok(_) => return Ok(()),
                Err(CatError::Cond(0)) => return Err(not_found("IAM role not found")),
                Err(CatError::Cond(_)) => continue,
                Err(e) => return Err(cat_err("delete_role", e)),
            }
        }
        Err(OpError::Internal("delete_role: sessions kept appearing; try again".into()))
    }

    async fn delete_account_impl(&self, a: &str) -> OpResult<()> {
        let key = self.acct(a);
        let Some(rec) = self.get(&key, "delete_account check").await? else {
            return Err(not_found("Account not found"));
        };
        let tbls = crate::meta::tables_index(&self.cat, a);
        let has_tables = || {
            OpError::HasDependents("Cannot delete account with existing tables. Delete all tables first.".to_owned())
        };
        let n: i64 =
            self.cat.client.query(redis::cmd("ZCARD").arg(&tbls)).await.map_err(|e| cat_err("delete_account", e.into()))?;
        if n > 0 {
            return Err(has_tables());
        }
        let name = d_str(&d(&rec), "account_name");
        let (usrs, grps, roles, pprin) =
            (self.k(&["usrs", a]), self.k(&["grps", a]), self.k(&["roles", a]), self.pprin(a));
        let gone = |r: OpResult<()>| match r {
            Err(OpError::NotFound(_)) => Ok(()),
            r => r,
        };
        for _ in 0..ROUNDS {
            let mut after = String::new();
            while let Some(us) = self.members_after(&usrs, &after, "delete_account users").await? {
                for u in &us {
                    gone(self.delete_user_cascade(a, u).await)?;
                }
                after = us.last().cloned().unwrap_or_default();
            }
            let mut after = String::new();
            while let Some(gs) = self.members_after(&grps, &after, "delete_account groups").await? {
                for g in &gs {
                    gone(self.delete_group_cascade(a, g).await)?;
                }
                after = gs.last().cloned().unwrap_or_default();
            }
            let mut after = String::new();
            while let Some(rs) = self.members_after(&roles, &after, "delete_account roles").await? {
                for r in &rs {
                    gone(self.delete_role_cascade(a, r).await)?;
                }
                after = rs.last().cloned().unwrap_or_default();
            }
            loop {
                let ps = self.first_members(&pprin, BATCH, "delete_account policies").await?;
                if ps.is_empty() {
                    break;
                }
                let mut tx = self.cat.tx();
                tx.frees();
                for p in &ps {
                    let (t, n) = p.split_once(':').unwrap_or(("", p));
                    tx.op("UNLINK", &[self.pol(a, t, n), self.bnd(a, t, n)]).zrem(&pprin, p);
                }
                self.run(tx, "delete_account policies", |_| db_error()).await?;
            }
            self.clear_failures_prefix(&format!("{a}/")).await?;
            let mut tx = self.cat.tx();
            tx.frees();
            tx.exists(&key).zempty(&tbls).zempty(&usrs).zempty(&grps).zempty(&roles).zempty(&pprin);
            tx.del(&key).zrem(&self.k(&["accts"]), a);
            tx.del(&self.k(&["acctname", &name]));
            match self.cat.run(tx).await {
                Ok(_) => return Ok(()),
                Err(CatError::Cond(0)) => return Err(not_found("Account not found")),
                Err(CatError::Cond(1)) => return Err(has_tables()),
                Err(CatError::Cond(_)) => continue,
                Err(e) => return Err(cat_err("delete_account", e)),
            }
        }
        Err(OpError::Internal("delete_account: principals kept appearing; try again".into()))
    }

    // ── Listings ───────────────────────────────────────────────────────

    async fn accounts(&self) -> OpResult<Vec<(String, Rec)>> {
        Ok(self
            .cat
            .list(&self.k(&["accts"]), &self.acct(""), "-", "+", -1)
            .await
            .map_err(|e| cat_err("list accounts", e))?
            .into_iter()
            .filter(|(_, r)| !r.is_empty())
            .collect())
    }

    async fn principals(&self, index: &str, prefix: &str, what: &str) -> OpResult<Vec<(String, Rec)>> {
        Ok(self
            .cat
            .list(index, prefix, "-", "+", -1)
            .await
            .map_err(|e| cat_err(what, e))?
            .into_iter()
            .filter(|(_, r)| !r.is_empty())
            .collect())
    }

    async fn access_keys(&self, a: &str, u: &str) -> OpResult<Vec<(String, bool, OffsetDateTime)>> {
        let ids = self.names(&self.k(&["uak", a, u]), "list_access_keys").await?;
        let keys: Vec<String> = ids.iter().map(|i| self.ak(i)).collect();
        let recs = self.cat.get_many(&keys).await.map_err(|e| cat_err("list_access_keys", e))?;
        let mut out = Vec::new();
        for (id, r) in ids.into_iter().zip(recs) {
            let Some(r) = r else { continue };
            let m = d(&r);
            out.push((id, m.get("is_active").and_then(|v| v.as_bool()).unwrap_or(true), parse_ts(&d_str(&m, "created_at"))?));
        }
        out.sort_by(|x, y| x.2.cmp(&y.2).then_with(|| x.0.cmp(&y.0)));
        Ok(out)
    }

    async fn put_access_key(&self, a: &str, u: &str, id: &str, secret: &str, importing: bool) -> OpResult<()> {
        let keys = require_keys(self.secret_keys_ref())?;
        let enc = keys
            .encrypt(&SecretRow::access_key(id, a, u), secret)
            .map_err(|e| OpError::Internal(format!("encrypt secret: {e}")))?;
        let akk = self.ak(id);
        let dj = json!({"account_id": a, "user_name": u, "is_active": true, "created_at": now_ts()}).to_string();
        let mut tx = self.cat.tx();
        tx.not_exists(&akk).exists(&self.usr(a, u));
        tx.hset(&akk, &[("d", &dj), ("a", a), ("u", u), ("s", &B64.encode(enc)), ("v", "$VER")]);
        tx.zadd(&self.k(&["aks"]), id).zadd(&self.k(&["uak", a, u]), id);
        self.run(tx, "create_access_key", |i| match (i, importing) {
            (0, true) => OpError::AlreadyExists("Access key ID already exists".to_owned()),
            (0, false) => db_error(),
            _ => not_found("IAM user not found"),
        })
        .await
    }

    fn secret_keys_ref(&self) -> Option<&extenddb_storage::secret_keys::SecretKeys> {
        extenddb_storage::CatalogStore::secret_keys(self)
    }

    async fn set_boundary(&self, a: &str, t: &str, n: &str, doc: &serde_json::Value) -> OpResult<()> {
        check_type(t, &["user", "role"])?;
        let text = serde_json::to_string(doc).map_err(|e| OpError::Internal(format!("serialize boundary: {e}")))?;
        let mut tx = self.cat.tx();
        tx.exists(&self.acct(a));
        tx.hset(&self.bnd(a, t, n), &[("d", &text), ("v", "$VER")]);
        tx.zadd(&self.pprin(a), &format!("{t}:{n}"));
        self.run(tx, "set_boundary", |_| db_error()).await
    }

    async fn get_boundary(&self, a: &str, t: &str, n: &str) -> OpResult<Option<serde_json::Value>> {
        self.hget(&self.bnd(a, t, n), "d", "get_boundary")
            .await?
            .map(|s| serde_json::from_str(&s).map_err(|e| OpError::Internal(format!("parse boundary: {e}"))))
            .transpose()
    }

    async fn delete_boundary(&self, a: &str, t: &str, n: &str) -> OpResult<()> {
        let mut tx = self.cat.tx();
        tx.frees();
        tx.del(&self.bnd(a, t, n));
        self.run(tx, "delete_boundary", |_| db_error()).await
    }

    async fn tag(&self, owner: &str, tags_key: &str, tags: &[(String, String)], missing: &str) -> OpResult<()> {
        if tags.is_empty() {
            return Ok(());
        }
        let mut a: Vec<&str> = vec![tags_key];
        for (k, v) in tags {
            a.push(k);
            a.push(v);
        }
        let mut tx = self.cat.tx();
        tx.exists(owner).op("HSET", &a);
        self.run(tx, "tag", |_| not_found(missing)).await
    }

    async fn untag(&self, tags_key: &str, keys: &[String]) -> OpResult<()> {
        if keys.is_empty() {
            return Ok(());
        }
        let mut a: Vec<&str> = vec![tags_key];
        a.extend(keys.iter().map(String::as_str));
        let mut tx = self.cat.tx();
        tx.op("HDEL", &a);
        self.run(tx, "untag", |_| db_error()).await
    }

    fn page_bounds(page: Option<&str>) -> String {
        page.map_or_else(|| "-".to_owned(), |p| format!("({p}"))
    }
}

macro_rules! own {
    ($($v:ident),*) => { $(let $v = $v.to_owned();)* };
}

impl ManagementStore for ValkeyCatalog {
    // ── Accounts ───────────────────────────────────────────────────

    fn create_account(&self, account_id: &str, account_name: &str) -> BoxFuture<'_, OpResult<()>> {
        own!(account_id, account_name);
        Box::pin(async move {
            let key = self.acct(&account_id);
            let nk = self.k(&["acctname", &account_name]);
            let dj = json!({"account_name": account_name, "created_at": now_ts()}).to_string();
            let mut tx = self.cat.tx();
            tx.not_exists(&key).not_exists(&nk);
            tx.hset(&key, &[("d", &dj), ("v", "$VER")]).zadd(&self.k(&["accts"]), &account_id);
            tx.hset(&nk, &[("a", &account_id), ("v", "$VER")]);
            self.run(tx, "create_account", |_| OpError::AlreadyExists("Account already exists".to_owned())).await
        })
    }

    fn delete_account(&self, account_id: &str) -> BoxFuture<'_, OpResult<()>> {
        own!(account_id);
        Box::pin(async move { self.delete_account_impl(&account_id).await })
    }

    fn list_all_accounts(&self) -> BoxFuture<'_, OpResult<Vec<(String, String)>>> {
        Box::pin(async move {
            Ok(self.accounts().await?.into_iter().map(|(id, r)| (id, d_str(&d(&r), "account_name"))).collect())
        })
    }

    fn default_account_id(&self) -> BoxFuture<'_, OpResult<Option<String>>> {
        Box::pin(async move { self.hget(&self.settings_key(), "default_account_id", "default_account_id").await })
    }

    fn list_all_accounts_full(&self) -> BoxFuture<'_, OpResult<Vec<(String, String, OffsetDateTime)>>> {
        Box::pin(async move {
            self.accounts()
                .await?
                .into_iter()
                .map(|(id, r)| {
                    let m = d(&r);
                    Ok((id, d_str(&m, "account_name"), parse_ts(&d_str(&m, "created_at"))?))
                })
                .collect()
        })
    }

    fn list_accounts_for(&self, account_id: &str) -> BoxFuture<'_, OpResult<Vec<(String, String)>>> {
        own!(account_id);
        Box::pin(async move {
            Ok(self
                .get(&self.acct(&account_id), "list_accounts_for")
                .await?
                .map(|r| vec![(account_id.clone(), d_str(&d(&r), "account_name"))])
                .unwrap_or_default())
        })
    }

    fn get_account_detail(&self, account_id: &str) -> BoxFuture<'_, OpResult<Option<AccountDetail>>> {
        own!(account_id);
        Box::pin(async move {
            let Some(r) = self.get(&self.acct(&account_id), "get_account_detail").await? else { return Ok(None) };
            Ok(Some(AccountDetail {
                account_name: d_str(&d(&r), "account_name"),
                users: self.names(&self.k(&["usrs", &account_id]), "get_account_detail users").await?,
                groups: self.names(&self.k(&["grps", &account_id]), "get_account_detail groups").await?,
                roles: self.names(&self.k(&["roles", &account_id]), "get_account_detail roles").await?,
            }))
        })
    }

    fn dashboard_counts(&self) -> BoxFuture<'_, OpResult<(i64, i64)>> {
        Box::pin(async move {
            let mut p = redis::pipe();
            p.cmd("ZCARD").arg(self.k(&["accts"])).cmd("ZCARD").arg(self.k(&["adms"]));
            let (a, b): (i64, i64) = self.cat.client.pipe(&p).await.map_err(|e| cat_err("dashboard_counts", e.into()))?;
            Ok((a, b))
        })
    }

    // ── Users ──────────────────────────────────────────────────────

    fn create_user(&self, account_id: &str, user_name: &str, password_hash: Option<&str>) -> BoxFuture<'_, OpResult<()>> {
        own!(account_id, user_name);
        let password_hash = password_hash.map(str::to_owned);
        Box::pin(async move {
            let (a, u) = (account_id.as_str(), user_name.as_str());
            let arn = format!("arn:aws:iam::{a}:user/{u}");
            let self_service = json!({
                "Version": "2012-10-17",
                "Statement": [{
                    "Effect": "Allow",
                    "Action": ["iam:CreateAccessKey", "iam:DeleteAccessKey", "iam:ListAccessKeys", "iam:ChangePassword"],
                    "Resource": &arn,
                }]
            })
            .to_string();
            let ts = now_ts();
            let key = self.usr(a, u);
            let dj = json!({"user_arn": arn, "created_at": ts}).to_string();
            let pk = self.pol(a, "user", u);
            let mut tx = self.cat.tx();
            tx.exists(&self.acct(a)).not_exists(&key);
            match &password_hash {
                Some(h) => tx.hset(&key, &[("d", &dj), ("p", h), ("v", "$VER")]),
                None => tx.hset(&key, &[("d", &dj), ("v", "$VER")]),
            };
            tx.zadd(&self.k(&["usrs", a]), u);
            // What an older delete left under the name, after the insert's
            // preconditions passed (a refused create touches nothing).
            tx.op("UNLINK", &[pk.clone(), self.bnd(a, "user", u), self.k(&["utag", a, u])]);
            let pv = json!({"d": self_service, "c": ts}).to_string();
            tx.op("HSET", &[pk.as_str(), "SelfServicePolicy", &pv]);
            tx.zadd(&self.pprin(a), &format!("user:{u}"));
            self.run(tx, "create_user", |i| {
                if i == 0 { not_found("Account not found") } else { OpError::AlreadyExists("IAM user already exists".to_owned()) }
            })
            .await?;
            self.clear_failures(&format!("{a}/{u}")).await
        })
    }

    fn delete_user(&self, account_id: &str, user_name: &str) -> BoxFuture<'_, OpResult<()>> {
        own!(account_id, user_name);
        Box::pin(async move { self.delete_user_cascade(&account_id, &user_name).await })
    }

    fn list_users(&self, account_id: &str) -> BoxFuture<'_, OpResult<Vec<UserListEntry>>> {
        own!(account_id);
        Box::pin(async move {
            let rows = self.principals(&self.k(&["usrs", &account_id]), &self.usr(&account_id, ""), "list_users").await?;
            rows.into_iter()
                .map(|(u, r)| {
                    let m = d(&r);
                    Ok((account_id.clone(), u, d_str(&m, "user_arn"), r.contains_key("p"), parse_ts(&d_str(&m, "created_at"))?))
                })
                .collect()
        })
    }

    fn get_user_detail(&self, account_id: &str, user_name: &str) -> BoxFuture<'_, OpResult<Option<UserDetail>>> {
        own!(account_id, user_name);
        Box::pin(async move {
            let (a, u) = (account_id.as_str(), user_name.as_str());
            if !self.exists(&self.usr(a, u), "get_user_detail exists").await? {
                return Ok(None);
            }
            Ok(Some(UserDetail {
                keys: self.access_keys(a, u).await?.into_iter().map(|(id, act, _)| (id, act)).collect(),
                policies: self.policy_names(a, "user", u).await?,
                tags: self.hgetall(&self.k(&["utag", a, u]), "get_user_detail tags").await?,
                groups: self.names(&self.k(&["ugrp", a, u]), "get_user_detail groups").await?,
            }))
        })
    }

    fn verify_iam_user_password(&self, account_id: &str, user_name: &str, password: &str) -> BoxFuture<'_, OpResult<bool>> {
        own!(account_id, user_name, password);
        Box::pin(async move {
            let hash = self.hget(&self.usr(&account_id, &user_name), "p", "verify_iam_user_password").await?;
            extenddb_storage::password::verify_stored_password(password, hash).await
        })
    }

    fn change_user_password(&self, account_id: &str, user_name: &str, password_hash: &str) -> BoxFuture<'_, OpResult<()>> {
        own!(account_id, user_name, password_hash);
        Box::pin(async move {
            let key = self.usr(&account_id, &user_name);
            let mut tx = self.cat.tx();
            tx.exists(&key).hset(&key, &[("p", &password_hash), ("v", "$VER")]);
            self.run(tx, "change_user_password", |_| not_found("IAM user not found")).await
        })
    }

    fn tag_user(&self, account_id: &str, user_name: &str, tags: &[(String, String)]) -> BoxFuture<'_, OpResult<()>> {
        own!(account_id, user_name);
        let tags = tags.to_vec();
        Box::pin(async move {
            let (a, u) = (account_id.as_str(), user_name.as_str());
            self.tag(&self.usr(a, u), &self.k(&["utag", a, u]), &tags, "IAM user not found").await
        })
    }

    fn untag_user(&self, account_id: &str, user_name: &str, tag_keys: &[String]) -> BoxFuture<'_, OpResult<()>> {
        own!(account_id, user_name);
        let keys = tag_keys.to_vec();
        Box::pin(async move { self.untag(&self.k(&["utag", &account_id, &user_name]), &keys).await })
    }

    fn list_user_tags(&self, account_id: &str, user_name: &str) -> BoxFuture<'_, OpResult<Vec<(String, String)>>> {
        own!(account_id, user_name);
        Box::pin(async move { self.hgetall(&self.k(&["utag", &account_id, &user_name]), "list_user_tags").await })
    }

    // ── Groups ─────────────────────────────────────────────────────

    fn create_group(&self, account_id: &str, group_name: &str) -> BoxFuture<'_, OpResult<()>> {
        own!(account_id, group_name);
        Box::pin(async move {
            let (a, g) = (account_id.as_str(), group_name.as_str());
            let key = self.grp(a, g);
            let dj = json!({"group_arn": format!("arn:aws:iam::{a}:group/{g}"), "created_at": now_ts()}).to_string();
            let mut tx = self.cat.tx();
            tx.exists(&self.acct(a)).not_exists(&key);
            tx.hset(&key, &[("d", &dj), ("v", "$VER")]).zadd(&self.k(&["grps", a]), g);
            tx.op("UNLINK", &[self.pol(a, "group", g), self.bnd(a, "group", g), self.k(&["gmem", a, g])]);
            tx.zrem(&self.pprin(a), &format!("group:{g}"));
            self.run(tx, "create_group", |i| {
                if i == 0 { not_found("Account not found") } else { OpError::AlreadyExists("IAM group already exists".to_owned()) }
            })
            .await
        })
    }

    fn delete_group(&self, account_id: &str, group_name: &str) -> BoxFuture<'_, OpResult<()>> {
        own!(account_id, group_name);
        Box::pin(async move { self.delete_group_cascade(&account_id, &group_name).await })
    }

    fn list_groups(&self, account_id: &str) -> BoxFuture<'_, OpResult<Vec<GroupListEntry>>> {
        own!(account_id);
        Box::pin(async move {
            let rows = self.principals(&self.k(&["grps", &account_id]), &self.grp(&account_id, ""), "list_groups").await?;
            rows.into_iter()
                .map(|(g, r)| {
                    let m = d(&r);
                    Ok((account_id.clone(), g, d_str(&m, "group_arn"), parse_ts(&d_str(&m, "created_at"))?))
                })
                .collect()
        })
    }

    fn get_group_detail(&self, account_id: &str, group_name: &str) -> BoxFuture<'_, OpResult<Option<GroupDetail>>> {
        own!(account_id, group_name);
        Box::pin(async move {
            let (a, g) = (account_id.as_str(), group_name.as_str());
            if !self.exists(&self.grp(a, g), "get_group_detail exists").await? {
                return Ok(None);
            }
            Ok(Some(GroupDetail {
                members: self.names(&self.k(&["gmem", a, g]), "get_group_detail members").await?,
                policies: self.policy_names(a, "group", g).await?,
                all_users: self.names(&self.k(&["usrs", a]), "get_group_detail all_users").await?,
            }))
        })
    }

    fn add_group_member(&self, account_id: &str, group_name: &str, user_name: &str) -> BoxFuture<'_, OpResult<()>> {
        own!(account_id, group_name, user_name);
        Box::pin(async move {
            let (a, g, u) = (account_id.as_str(), group_name.as_str(), user_name.as_str());
            let gmem = self.k(&["gmem", a, g]);
            let mut tx = self.cat.tx();
            tx.not_zmember(&gmem, u).exists(&self.grp(a, g)).exists(&self.usr(a, u));
            tx.zadd(&gmem, u).zadd(&self.k(&["ugrp", a, u]), g);
            self.run(tx, "add_group_member", |i| {
                if i == 0 {
                    OpError::AlreadyExists("User is already a member of this group".to_owned())
                } else {
                    not_found("Group or user not found")
                }
            })
            .await
        })
    }

    fn remove_group_member(&self, account_id: &str, group_name: &str, user_name: &str) -> BoxFuture<'_, OpResult<()>> {
        own!(account_id, group_name, user_name);
        Box::pin(async move {
            let (a, g, u) = (account_id.as_str(), group_name.as_str(), user_name.as_str());
            let gmem = self.k(&["gmem", a, g]);
            let mut tx = self.cat.tx();
            tx.frees();
            tx.zmember(&gmem, u).zrem(&gmem, u).zrem(&self.k(&["ugrp", a, u]), g);
            self.run(tx, "remove_group_member", |_| not_found("Membership not found")).await
        })
    }

    // ── Roles ──────────────────────────────────────────────────────

    fn create_role(&self, account_id: &str, role_name: &str, trust_policy: &serde_json::Value) -> BoxFuture<'_, OpResult<()>> {
        own!(account_id, role_name);
        let trust = trust_policy.clone();
        Box::pin(async move {
            let (a, r) = (account_id.as_str(), role_name.as_str());
            let trust =
                serde_json::to_string(&trust).map_err(|e| OpError::Internal(format!("serialize trust policy: {e}")))?;
            let key = self.role(a, r);
            let dj =
                json!({"role_arn": format!("arn:aws:iam::{a}:role/{r}"), "trust_policy": trust, "created_at": now_ts()})
                    .to_string();
            let mut tx = self.cat.tx();
            tx.exists(&self.acct(a)).not_exists(&key);
            tx.hset(&key, &[("d", &dj), ("v", "$VER")]).zadd(&self.k(&["roles", a]), r);
            tx.op("UNLINK", &[self.pol(a, "role", r), self.bnd(a, "role", r), self.k(&["rtag", a, r])]);
            tx.zrem(&self.pprin(a), &format!("role:{r}"));
            self.run(tx, "create_role", |i| {
                if i == 0 { not_found("Account not found") } else { OpError::AlreadyExists("IAM role already exists".to_owned()) }
            })
            .await
        })
    }

    fn delete_role(&self, account_id: &str, role_name: &str) -> BoxFuture<'_, OpResult<()>> {
        own!(account_id, role_name);
        Box::pin(async move { self.delete_role_cascade(&account_id, &role_name).await })
    }

    fn list_roles(&self, account_id: &str) -> BoxFuture<'_, OpResult<Vec<RoleListEntry>>> {
        own!(account_id);
        Box::pin(async move {
            let rows = self.principals(&self.k(&["roles", &account_id]), &self.role(&account_id, ""), "list_roles").await?;
            rows.into_iter()
                .map(|(r, rec)| {
                    let m = d(&rec);
                    Ok((
                        account_id.clone(),
                        r,
                        d_str(&m, "role_arn"),
                        parse_json(&d_str(&m, "trust_policy"), "list_roles trust_policy")?,
                        parse_ts(&d_str(&m, "created_at"))?,
                    ))
                })
                .collect()
        })
    }

    fn get_role_detail(&self, account_id: &str, role_name: &str) -> BoxFuture<'_, OpResult<Option<RoleDetail>>> {
        own!(account_id, role_name);
        Box::pin(async move {
            let (a, r) = (account_id.as_str(), role_name.as_str());
            let Some(rec) = self.get(&self.role(a, r), "get_role_detail").await? else { return Ok(None) };
            Ok(Some(RoleDetail {
                trust_policy: parse_json(&d_str(&d(&rec), "trust_policy"), "get_role_detail trust_policy")?,
                policies: self.policy_names(a, "role", r).await?,
                tags: self.hgetall(&self.k(&["rtag", a, r]), "get_role_detail tags").await?,
            }))
        })
    }

    fn get_role_trust_policy(&self, account_id: &str, role_name: &str) -> BoxFuture<'_, OpResult<Option<serde_json::Value>>> {
        own!(account_id, role_name);
        Box::pin(async move {
            self.get(&self.role(&account_id, &role_name), "get_role_trust_policy")
                .await?
                .map(|rec| parse_json(&d_str(&d(&rec), "trust_policy"), "get_role_trust_policy"))
                .transpose()
        })
    }

    fn tag_role(&self, account_id: &str, role_name: &str, tags: &[(String, String)]) -> BoxFuture<'_, OpResult<()>> {
        own!(account_id, role_name);
        let tags = tags.to_vec();
        Box::pin(async move {
            let (a, r) = (account_id.as_str(), role_name.as_str());
            self.tag(&self.role(a, r), &self.k(&["rtag", a, r]), &tags, "IAM role not found").await
        })
    }

    fn untag_role(&self, account_id: &str, role_name: &str, tag_keys: &[String]) -> BoxFuture<'_, OpResult<()>> {
        own!(account_id, role_name);
        let keys = tag_keys.to_vec();
        Box::pin(async move { self.untag(&self.k(&["rtag", &account_id, &role_name]), &keys).await })
    }

    fn list_role_tags(&self, account_id: &str, role_name: &str) -> BoxFuture<'_, OpResult<Vec<(String, String)>>> {
        own!(account_id, role_name);
        Box::pin(async move { self.hgetall(&self.k(&["rtag", &account_id, &role_name]), "list_role_tags").await })
    }

    // ── Policies ───────────────────────────────────────────────────

    /// Upsert keeping the first `created_at`, as SQLite's `ON CONFLICT DO
    /// UPDATE SET policy_document`: the field must still hold what was read.
    fn put_policy(
        &self,
        account_id: &str,
        principal_type: &str,
        principal_name: &str,
        policy_name: &str,
        document: &serde_json::Value,
    ) -> BoxFuture<'_, OpResult<()>> {
        own!(account_id, principal_type, principal_name, policy_name);
        let document = document.clone();
        Box::pin(async move {
            check_type(&principal_type, &["user", "group", "role"])?;
            let text = serde_json::to_string(&document).map_err(|e| OpError::Internal(format!("serialize policy: {e}")))?;
            let pk = self.pol(&account_id, &principal_type, &principal_name);
            for _ in 0..8 {
                let cur = self.hget(&pk, &policy_name, "put_policy").await?;
                let created = cur
                    .as_deref()
                    .and_then(|c| serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(c).ok())
                    .and_then(|m| d_opt(&m, "c"))
                    .unwrap_or_else(now_ts);
                let val = json!({"d": text, "c": created}).to_string();
                let mut tx = self.cat.tx();
                tx.exists(&self.acct(&account_id));
                match &cur {
                    Some(c) => tx.cond(&format!("={c}"), "HGET", &[pk.as_str(), &policy_name]),
                    None => tx.cond("0", "HEXISTS", &[pk.as_str(), &policy_name]),
                };
                tx.op("HSET", &[pk.as_str(), &policy_name, &val]);
                tx.zadd(&self.pprin(&account_id), &format!("{principal_type}:{principal_name}"));
                match self.cat.run(tx).await {
                    Ok(_) => return Ok(()),
                    Err(CatError::Cond(0)) => return Err(db_error()),
                    Err(CatError::Cond(_)) => continue,
                    Err(e) => return Err(cat_err("put_policy", e)),
                }
            }
            Err(OpError::Internal("put_policy: concurrent writers; try again".into()))
        })
    }

    fn delete_policy(&self, account_id: &str, principal_type: &str, principal_name: &str, policy_name: &str) -> BoxFuture<'_, OpResult<()>> {
        own!(account_id, principal_type, principal_name, policy_name);
        Box::pin(async move {
            let pk = self.pol(&account_id, &principal_type, &principal_name);
            let mut tx = self.cat.tx();
            tx.frees();
            tx.cond("1", "HEXISTS", &[pk.as_str(), &policy_name]).op("HDEL", &[pk.as_str(), &policy_name]);
            self.run(tx, "delete_policy", |_| not_found("Policy not found")).await
        })
    }

    fn list_policies(
        &self,
        account_id: &str,
        principal_type: &str,
        principal_name: &str,
    ) -> BoxFuture<'_, OpResult<Vec<(String, serde_json::Value, OffsetDateTime)>>> {
        own!(account_id, principal_type, principal_name);
        Box::pin(async move {
            self.policy_texts(&account_id, &principal_type, &principal_name)
                .await?
                .into_iter()
                .map(|(n, doc, c)| {
                    Ok((
                        n,
                        serde_json::from_str(&doc).map_err(|e| OpError::Internal(format!("parse policy doc: {e}")))?,
                        parse_ts(&c)?,
                    ))
                })
                .collect()
        })
    }

    fn list_policy_documents(
        &self,
        account_id: &str,
        principal_type: &str,
        principal_name: &str,
    ) -> BoxFuture<'_, OpResult<Vec<(String, StoredDocument)>>> {
        own!(account_id, principal_type, principal_name);
        Box::pin(async move {
            Ok(self
                .policy_texts(&account_id, &principal_type, &principal_name)
                .await?
                .into_iter()
                .map(|(n, doc, _)| (n, serde_json::from_str(&doc).map_err(|e| e.to_string())))
                .collect())
        })
    }

    // ── Permissions boundaries ─────────────────────────────────────

    fn set_user_boundary(&self, account_id: &str, user_name: &str, document: &serde_json::Value) -> BoxFuture<'_, OpResult<()>> {
        own!(account_id, user_name);
        let doc = document.clone();
        Box::pin(async move { self.set_boundary(&account_id, "user", &user_name, &doc).await })
    }

    fn get_user_boundary(&self, account_id: &str, user_name: &str) -> BoxFuture<'_, OpResult<Option<serde_json::Value>>> {
        own!(account_id, user_name);
        Box::pin(async move { self.get_boundary(&account_id, "user", &user_name).await })
    }

    fn delete_user_boundary(&self, account_id: &str, user_name: &str) -> BoxFuture<'_, OpResult<()>> {
        own!(account_id, user_name);
        Box::pin(async move { self.delete_boundary(&account_id, "user", &user_name).await })
    }

    fn set_role_boundary(&self, account_id: &str, role_name: &str, document: &serde_json::Value) -> BoxFuture<'_, OpResult<()>> {
        own!(account_id, role_name);
        let doc = document.clone();
        Box::pin(async move { self.set_boundary(&account_id, "role", &role_name, &doc).await })
    }

    fn get_role_boundary(&self, account_id: &str, role_name: &str) -> BoxFuture<'_, OpResult<Option<serde_json::Value>>> {
        own!(account_id, role_name);
        Box::pin(async move { self.get_boundary(&account_id, "role", &role_name).await })
    }

    fn delete_role_boundary(&self, account_id: &str, role_name: &str) -> BoxFuture<'_, OpResult<()>> {
        own!(account_id, role_name);
        Box::pin(async move { self.delete_boundary(&account_id, "role", &role_name).await })
    }

    fn boundary_document(&self, account_id: &str, principal_type: &str, principal_name: &str) -> BoxFuture<'_, OpResult<Option<StoredDocument>>> {
        own!(account_id, principal_type, principal_name);
        Box::pin(async move {
            Ok(self
                .hget(&self.bnd(&account_id, &principal_type, &principal_name), "d", "boundary_document")
                .await?
                .map(|s| serde_json::from_str(&s).map_err(|e| e.to_string())))
        })
    }

    // ── Access keys ────────────────────────────────────────────────

    fn create_access_key(&self, account_id: &str, user_name: &str) -> BoxFuture<'_, OpResult<AccessKeyCreated>> {
        own!(account_id, user_name);
        Box::pin(async move {
            require_keys(self.secret_keys_ref())?;
            let (access_key_id, secret_access_key) = (generate_access_key_id(), generate_secret_key());
            self.put_access_key(&account_id, &user_name, &access_key_id, &secret_access_key, false).await?;
            Ok(AccessKeyCreated { access_key_id, secret_access_key })
        })
    }

    fn delete_access_key(&self, account_id: &str, user_name: &str, key_id: &str) -> BoxFuture<'_, OpResult<()>> {
        own!(account_id, user_name, key_id);
        Box::pin(async move {
            let akk = self.ak(&key_id);
            let mut tx = self.cat.tx();
            tx.frees();
            tx.cond(&format!("={account_id}"), "HGET", &[akk.as_str(), "a"]);
            tx.cond(&format!("={user_name}"), "HGET", &[akk.as_str(), "u"]);
            tx.del(&akk).zrem(&self.k(&["aks"]), &key_id).zrem(&self.k(&["uak", &account_id, &user_name]), &key_id);
            self.run(tx, "delete_access_key", |_| not_found("Access key not found")).await
        })
    }

    fn list_access_keys(&self, account_id: &str, user_name: &str) -> BoxFuture<'_, OpResult<Vec<(String, bool, OffsetDateTime)>>> {
        own!(account_id, user_name);
        Box::pin(async move { self.access_keys(&account_id, &user_name).await })
    }

    fn import_access_key(&self, account_id: &str, user_name: &str, access_key_id: &str, secret_access_key: &str) -> BoxFuture<'_, OpResult<()>> {
        own!(account_id, user_name, access_key_id, secret_access_key);
        Box::pin(async move {
            self.put_access_key(&account_id, &user_name, &access_key_id, &secret_access_key, true).await
        })
    }

    // ── Sessions ───────────────────────────────────────────────────

    #[allow(clippy::too_many_arguments)]
    fn store_session(
        &self,
        session_token: &str,
        access_key_id: &str,
        secret_key_encrypted: &[u8],
        account_id: &str,
        role_name: &str,
        session_name: &str,
        session_tags: &Option<serde_json::Value>,
        session_policy: &Option<serde_json::Value>,
        expires_at: OffsetDateTime,
    ) -> BoxFuture<'_, OpResult<()>> {
        own!(session_token, access_key_id, account_id, role_name, session_name);
        let enc = B64.encode(secret_key_encrypted);
        let tags = session_tags.as_ref().map(ToString::to_string);
        let policy = session_policy.as_ref().map(ToString::to_string);
        Box::pin(async move {
            require_keys(self.secret_keys_ref())?;
            let (t, a, r) = (session_token.as_str(), account_id.as_str(), role_name.as_str());
            let key = self.sess(t);
            let dj = json!({
                "access_key_id": access_key_id, "account_id": a, "role_name": r, "session_name": session_name,
                "expires_at": format_ts(expires_at), "created_at": now_ts(),
            })
            .to_string();
            let sak = self.k(&["sessak", &access_key_id]);
            let mut tx = self.cat.tx();
            tx.exists(&self.role(a, r)).not_exists(&key).not_exists(&sak);
            let mut f: Vec<(&str, &str)> = vec![("d", &dj), ("s", &enc), ("v", "$VER")];
            if let Some(tg) = &tags {
                f.push(("tags", tg));
            }
            if let Some(p) = &policy {
                f.push(("pol", p));
            }
            tx.hset(&key, &f);
            tx.zadd(&self.k(&["sesss"]), t).zadd(&self.k(&["rsess", a, r]), t);
            tx.hset(&sak, &[("t", t)]);
            tx.hset(&self.k(&["sessname", a, r, &session_name]), &[("t", t)]);
            self.run(tx, "store_session", |_| db_error()).await
        })
    }

    fn list_session_policies(&self) -> BoxFuture<'_, OpResult<Vec<SessionPolicyEntry>>> {
        Box::pin(async move {
            let rows = self
                .cat
                .list(&self.k(&["sesss"]), &self.sess(""), "-", "+", -1)
                .await
                .map_err(|e| cat_err("list_session_policies", e))?;
            let mut out = Vec::new();
            for (session_token, r) in rows {
                let Some(text) = r.get("pol") else { continue };
                let m = d(&r);
                let (account_id, role_name, session_name) =
                    (d_str(&m, "account_id"), d_str(&m, "role_name"), d_str(&m, "session_name"));
                match serde_json::from_str::<serde_json::Value>(text) {
                    Ok(policy) => out.push(SessionPolicyEntry { session_token, account_id, role_name, session_name, policy }),
                    Err(_) => tracing::warn!(
                        account_id = %account_id, role_name = %role_name, session_name = %session_name,
                        "stored session policy does not parse; skipped by the resource-tag migration"
                    ),
                }
            }
            Ok(out)
        })
    }

    fn update_session_policy(&self, session_token: &str, document: &serde_json::Value) -> BoxFuture<'_, OpResult<()>> {
        own!(session_token);
        let doc = document.to_string();
        Box::pin(async move {
            let key = self.sess(&session_token);
            let mut tx = self.cat.tx();
            tx.exists(&key).hset(&key, &[("pol", &doc), ("v", "$VER")]);
            match self.cat.run(tx).await {
                Ok(_) | Err(CatError::Cond(_)) => Ok(()),
                Err(e) => Err(cat_err("update_session_policy", e)),
            }
        })
    }

    fn fetch_caller_tags(&self, account_id: &str, resource: &str) -> BoxFuture<'_, OpResult<Vec<(String, String)>>> {
        own!(account_id, resource);
        Box::pin(async move {
            if let Some(u) = resource.strip_prefix("user/") {
                return self.hgetall(&self.k(&["utag", &account_id, u]), "fetch_caller_tags (user)").await;
            }
            let role = resource
                .strip_prefix("assumed-role/")
                .or_else(|| resource.strip_prefix("role/"))
                .map(|rest| rest.split('/').next().unwrap_or(rest));
            match role {
                Some("") | None => Ok(Vec::new()),
                Some(r) => self.hgetall(&self.k(&["rtag", &account_id, r]), "fetch_caller_tags (role)").await,
            }
        })
    }

    // ── Encryption-key commands ────────────────────────────────────

    fn read_secret_page(&self, table: SecretTable, page: Option<&str>, page_size: usize) -> BoxFuture<'_, OpResult<SecretPage>> {
        let page = page.map(str::to_owned);
        Box::pin(async move {
            let what = "read_secret_page";
            let (index, prefix) = match table {
                SecretTable::AccessKeys => (self.k(&["aks"]), self.ak("")),
                SecretTable::IamSessions => (self.k(&["sesss"]), self.sess("")),
            };
            let limit = i64::try_from(page_size).unwrap_or(i64::MAX);
            let listed = self
                .cat
                .list(&index, &prefix, &Self::page_bounds(page.as_deref()), "+", limit)
                .await
                .map_err(|e| OpError::Internal(format!("{what}: {e}")))?;
            let mut rows = Vec::new();
            for (key, r) in &listed {
                if r.is_empty() {
                    continue;
                }
                let m = d(r);
                let secret = B64
                    .decode(r.get("s").map_or("", String::as_str))
                    .map_err(|e| OpError::Internal(format!("{what}: the secret of {key} is not base64: {e}")))?;
                let created_at = parse_ts(&d_str(&m, "created_at")).ok();
                rows.push(match table {
                    SecretTable::AccessKeys => StoredSecretRow {
                        table,
                        key: key.clone(),
                        access_key_id: key.clone(),
                        account_id: d_str(&m, "account_id"),
                        principal_name: d_str(&m, "user_name"),
                        session_name: None,
                        expires_at: None,
                        created_at,
                        secret_key_encrypted: secret,
                        write_timestamp: None,
                    },
                    SecretTable::IamSessions => {
                        let id = d_str(&m, "access_key_id");
                        let expires = parse_ts(&d_str(&m, "expires_at")).map_err(|e| {
                            OpError::Internal(format!("{what}: the expires_at of session {id} does not parse: {}", e.message()))
                        })?;
                        StoredSecretRow {
                            table,
                            key: key.clone(),
                            access_key_id: id,
                            account_id: d_str(&m, "account_id"),
                            principal_name: d_str(&m, "role_name"),
                            session_name: Some(d_str(&m, "session_name")),
                            expires_at: Some(expires.unix_timestamp()),
                            created_at,
                            secret_key_encrypted: secret,
                            write_timestamp: None,
                        }
                    }
                });
            }
            // The cursor is the last key read, even past a record that was gone.
            let next = (listed.len() == page_size).then(|| listed.last().map(|(k, _)| k.clone())).flatten();
            Ok(SecretPage { rows, next })
        })
    }

    /// One `DDB.CX` per row, each requiring the row to exist (a row that is
    /// gone stays gone).
    fn write_secrets(&self, table: SecretTable, rows: &[SecretWrite]) -> BoxFuture<'_, OpResult<()>> {
        let rows = rows.to_vec();
        Box::pin(async move {
            for row in rows {
                let key = match table {
                    SecretTable::AccessKeys => self.ak(&row.key),
                    SecretTable::IamSessions => self.sess(&row.key),
                };
                let enc = B64.encode(&row.secret_key_encrypted);
                let mut tx = self.cat.tx();
                tx.exists(&key).hset(&key, &[("s", &enc), ("v", "$VER")]);
                match self.cat.run(tx).await {
                    Ok(_) | Err(CatError::Cond(_)) => {}
                    Err(e) => return Err(OpError::Internal(format!("write_secrets: {e}"))),
                }
            }
            Ok(())
        })
    }

    fn delete_secrets(&self, table: SecretTable, keys: &[String]) -> BoxFuture<'_, OpResult<()>> {
        let keys = keys.to_vec();
        Box::pin(async move {
            for chunk in keys.chunks(BATCH) {
                match table {
                    SecretTable::IamSessions => self.delete_sessions(chunk).await?,
                    SecretTable::AccessKeys => {
                        let rk: Vec<String> = chunk.iter().map(|k| self.ak(k)).collect();
                        let recs = self.cat.get_many(&rk).await.map_err(|e| cat_err("delete_secrets", e))?;
                        let mut tx = self.cat.tx();
                        tx.frees();
                        for (id, r) in chunk.iter().zip(recs) {
                            tx.del(&self.ak(id)).zrem(&self.k(&["aks"]), id);
                            if let Some(r) = r {
                                let (a, u) = (r.get("a").cloned().unwrap_or_default(), r.get("u").cloned().unwrap_or_default());
                                tx.zrem(&self.k(&["uak", &a, &u]), id);
                            }
                        }
                        self.run(tx, "delete_secrets", |_| db_error()).await?;
                    }
                }
            }
            Ok(())
        })
    }

    /// Rewrite the AOF (`BGREWRITEAOF`, then wait for it) so that the
    /// replaced and deleted secrets the old file still holds are gone from
    /// this server's disk. With AOF off there is nothing to rewrite. RDB
    /// snapshots and replicas' files are the operator's (as SQLite's backups).
    fn erase_free_space(&self) -> BoxFuture<'_, OpResult<()>> {
        Box::pin(async move {
            let what = "erase_free_space";
            let info = |s: &str, f: &str| {
                s.lines().find_map(|l| l.strip_prefix(f).and_then(|r| r.strip_prefix(':'))).map(|v| v.trim().to_owned())
            };
            let persistence = || async {
                self.cat
                    .client
                    .query::<String>(redis::cmd("INFO").arg("persistence"))
                    .await
                    .map_err(|e| OpError::Internal(format!("{what}: INFO persistence: {e}")))
            };
            if info(&persistence().await?, "aof_enabled").as_deref() != Some("1") {
                return Ok(());
            }
            let started = std::time::Instant::now();
            loop {
                match self.cat.client.query::<String>(&redis::cmd("BGREWRITEAOF")).await {
                    Ok(_) => break,
                    // A rewrite already running started before our writes: wait and ask again.
                    Err(e) if started.elapsed() < std::time::Duration::from_secs(120) => {
                        tracing::debug!("{what}: BGREWRITEAOF: {e}; retrying");
                        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
                    }
                    Err(e) => return Err(OpError::Internal(format!("{what}: BGREWRITEAOF: {e}"))),
                }
            }
            loop {
                tokio::time::sleep(std::time::Duration::from_millis(100)).await;
                let p = persistence().await?;
                let busy = info(&p, "aof_rewrite_in_progress").as_deref() == Some("1")
                    || info(&p, "aof_rewrite_scheduled").as_deref() == Some("1");
                if !busy {
                    return match info(&p, "aof_last_bgrewrite_status").as_deref() {
                        Some("ok") => Ok(()),
                        other => Err(OpError::Internal(format!("{what}: the AOF rewrite ended with status {other:?}"))),
                    };
                }
                if started.elapsed() > std::time::Duration::from_secs(600) {
                    return Err(OpError::Internal(format!("{what}: the AOF rewrite did not finish in 600 s")));
                }
            }
        })
    }

    fn delete_setting(&self, key: &str) -> BoxFuture<'_, OpResult<()>> {
        own!(key);
        Box::pin(async move {
            let mut tx = self.cat.tx();
            tx.frees();
            tx.op("HDEL", &[self.settings_key().as_str(), &key]);
            self.run(tx, "delete_setting", |_| db_error()).await
        })
    }
}
