// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! Settings, metrics, rate limits, admins and password hashes, and the
//! entry point that assembles the catalog half of `ServerComponents`.

use std::collections::BTreeMap;
use std::sync::Arc;

use extenddb_storage::management_store::{
    AdminEntry, AdminStore, MetricsFilter, MetricsRow, MetricsStore, OpError, OpResult, PasswordHashStore,
    RateLimitStore, SettingsStore,
};
use extenddb_storage::server_components::{BackendError, ServerComponentsOptions, load_secret_keys};
use futures::future::BoxFuture;
use time::OffsetDateTime;

use super::{BATCH, ValkeyCatalog, cat_err, d, d_str, db_error, now_ts, parse_ts};
use crate::cat::{Cat, CatError};

// ── Settings ───────────────────────────────────────────────────────────

impl ValkeyCatalog {
    pub(crate) fn settings_key(&self) -> String {
        self.k(&["set"])
    }
}

impl SettingsStore for ValkeyCatalog {
    fn get_setting(&self, key: &str) -> BoxFuture<'_, OpResult<Option<String>>> {
        let key = key.to_owned();
        Box::pin(async move { self.hget(&self.settings_key(), &key, "get_setting").await })
    }

    fn set_setting(&self, key: &str, value: &str) -> BoxFuture<'_, OpResult<()>> {
        let (key, value) = (key.to_owned(), value.to_owned());
        Box::pin(async move {
            let mut tx = self.cat.tx();
            tx.op("HSET", &[self.settings_key().as_str(), &key, &value]);
            self.run(tx, "set_setting", |_| db_error()).await
        })
    }

    /// One `DDB.CX`: the field must hold `expected`, then it is set.
    fn replace_setting(&self, key: &str, expected: &str, value: &str) -> BoxFuture<'_, OpResult<bool>> {
        let (key, expected, value) = (key.to_owned(), expected.to_owned(), value.to_owned());
        Box::pin(async move {
            let sk = self.settings_key();
            let mut tx = self.cat.tx();
            tx.cond(&format!("={expected}"), "HGET", &[sk.as_str(), &key]);
            tx.op("HSET", &[sk.as_str(), &key, &value]);
            match self.cat.run(tx).await {
                Ok(_) => Ok(true),
                Err(CatError::Cond(_)) => Ok(false),
                Err(e) => Err(cat_err("replace_setting", e)),
            }
        })
    }

    fn list_settings(&self) -> BoxFuture<'_, OpResult<Vec<(String, String)>>> {
        Box::pin(async move { self.hgetall(&self.settings_key(), "list_settings").await })
    }
}

// ── Metrics ────────────────────────────────────────────────────────────

/// A bucket's member in `mets` and its key suffix: unix ms, 13 digits, so
/// lex order is time order.
fn bucket_id(t: OffsetDateTime) -> String {
    format!("{:013}", (t.unix_timestamp_nanos() / 1_000_000).max(0))
}

fn row_field(r: &MetricsRow) -> String {
    [
        r.account_id.as_deref().unwrap_or(""),
        r.metric.as_str(),
        r.table_name.as_deref().unwrap_or(""),
        r.index_name.as_deref().unwrap_or(""),
        r.operation.as_deref().unwrap_or(""),
    ]
    .join("\u{1f}")
}

fn parse_stats(s: &str) -> Option<(f64, i64, f64, f64)> {
    let mut it = s.split(' ');
    Some((it.next()?.parse().ok()?, it.next()?.parse().ok()?, it.next()?.parse().ok()?, it.next()?.parse().ok()?))
}

impl MetricsStore for ValkeyCatalog {
    /// Per bucket, one optimistic read-merge-write (`v` precondition,
    /// retried): sums and counts add, min and max fold, as SQLite's upsert.
    /// Not behind the catalog barrier.
    fn insert_metrics(&self, rows: &[MetricsRow]) -> BoxFuture<'_, OpResult<()>> {
        let rows = rows.to_vec();
        Box::pin(async move {
            let mut by_bucket: BTreeMap<String, Vec<MetricsRow>> = BTreeMap::new();
            for r in rows {
                by_bucket.entry(bucket_id(r.bucket)).or_default().push(r);
            }
            let index = self.k(&["mets"]);
            for (b, rows) in by_bucket {
                let key = self.k(&["met", &b]);
                let mut done = false;
                for _ in 0..8 {
                    let cur = match self.cat.get(&key).await {
                        Ok(c) => c.unwrap_or_default(),
                        Err(e) => {
                            tracing::warn!("insert_metrics read failed: {e}");
                            break;
                        }
                    };
                    let mut merged: BTreeMap<String, (f64, i64, f64, f64)> = BTreeMap::new();
                    for r in &rows {
                        let f = row_field(r);
                        let base = merged
                            .get(&f)
                            .copied()
                            .or_else(|| cur.get(&f).and_then(|s| parse_stats(s)))
                            .unwrap_or((0.0, 0, f64::INFINITY, f64::NEG_INFINITY));
                        merged.insert(f, (base.0 + r.sum, base.1 + r.count, base.2.min(r.min), base.3.max(r.max)));
                    }
                    let mut tx = self.cat.tx();
                    tx.no_barrier();
                    match cur.get("v") {
                        Some(v) => tx.version_is(&key, v),
                        None => tx.not_exists(&key),
                    };
                    let vals: Vec<(String, String)> =
                        merged.iter().map(|(f, s)| (f.clone(), format!("{} {} {} {}", s.0, s.1, s.2, s.3))).collect();
                    let mut a: Vec<&str> = vec![key.as_str()];
                    for (f, v) in &vals {
                        a.push(f);
                        a.push(v);
                    }
                    a.push("v");
                    a.push("$VER");
                    tx.op("HSET", &a);
                    tx.zadd(&index, &b);
                    match self.cat.run(tx).await {
                        Ok(_) => {
                            done = true;
                            break;
                        }
                        Err(CatError::Cond(_)) => continue,
                        Err(e) => {
                            tracing::warn!("insert_metrics row failed: {e}");
                            break;
                        }
                    }
                }
                if !done {
                    tracing::warn!("insert_metrics: bucket {b} not written");
                }
            }
            Ok(())
        })
    }

    fn query_metrics(
        &self,
        start: OffsetDateTime,
        end: OffsetDateTime,
        filter: &MetricsFilter,
    ) -> BoxFuture<'_, OpResult<Vec<MetricsRow>>> {
        let filter = filter.clone();
        Box::pin(async move {
            let (lo, hi) = (bucket_id(start), bucket_id(end));
            if lo > hi {
                return Ok(Vec::new());
            }
            let buckets: Vec<String> = self
                .cat
                .client
                .query(redis::cmd("ZRANGE").arg(self.k(&["mets"])).arg(format!("[{lo}")).arg(format!("[{hi}")).arg("BYLEX"))
                .await
                .map_err(|e| OpError::Internal(format!("query_metrics: {e}")))?;
            let keys: Vec<String> = buckets.iter().map(|b| self.k(&["met", b])).collect();
            let recs = self.cat.get_many(&keys).await.map_err(|e| OpError::Internal(format!("query_metrics: {e}")))?;
            let mut out = Vec::new();
            for (b, rec) in buckets.iter().zip(recs) {
                let Some(rec) = rec else { continue };
                let Ok(ms) = b.parse::<i128>() else { continue };
                let Ok(bucket) = OffsetDateTime::from_unix_timestamp_nanos(ms * 1_000_000) else { continue };
                let mut fields: Vec<_> = rec.into_iter().filter(|(f, _)| f != "v").collect();
                fields.sort();
                for (f, s) in fields {
                    let parts: Vec<&str> = f.split('\u{1f}').collect();
                    let [acct, metric, table, index, op] = parts.as_slice() else { continue };
                    let Some((sum, count, min, max)) = parse_stats(&s) else { continue };
                    let opt = |x: &str| (!x.is_empty()).then(|| x.to_owned());
                    if filter.account_id().is_some_and(|a| a != *acct)
                        || filter.table_name().is_some_and(|t| t != *table)
                        || filter.metric().is_some_and(|m| m != *metric)
                    {
                        continue;
                    }
                    out.push(MetricsRow {
                        bucket,
                        account_id: opt(acct),
                        metric: (*metric).to_owned(),
                        table_name: opt(table),
                        index_name: opt(index),
                        operation: opt(op),
                        sum,
                        count,
                        min,
                        max,
                    });
                }
            }
            Ok(out)
        })
    }

    /// Deletes the buckets older than the retention, a batch of buckets per command.
    fn prune_metrics(&self, retention: std::time::Duration) -> BoxFuture<'_, OpResult<()>> {
        Box::pin(async move {
            let cutoff = OffsetDateTime::now_utc() - time::Duration::seconds(i64::try_from(retention.as_secs()).unwrap_or(i64::MAX));
            let cut = bucket_id(cutoff);
            let index = self.k(&["mets"]);
            loop {
                let old: Vec<String> = self
                    .cat
                    .client
                    .query(redis::cmd("ZRANGE").arg(&index).arg("-").arg(format!("({cut}")).arg("BYLEX").arg("LIMIT").arg(0).arg(BATCH))
                    .await
                    .map_err(|e| OpError::Internal(format!("prune_metrics: {e}")))?;
                if old.is_empty() {
                    return Ok(());
                }
                let mut tx = self.cat.tx();
                tx.no_barrier();
                for b in &old {
                    tx.op("UNLINK", &[self.k(&["met", b])]);
                    tx.zrem(&index, b);
                }
                self.cat.run(tx).await.map_err(|e| OpError::Internal(format!("prune_metrics: {e}")))?;
            }
        })
    }
}

// ── Rate limits ────────────────────────────────────────────────────────

fn now_ms() -> i64 {
    i64::try_from(OffsetDateTime::now_utc().unix_timestamp_nanos() / 1_000_000).unwrap_or(i64::MAX)
}

/// `(ms, nonce, rest)` of a failed-login member `<ms>:<nonce>:<rest>`.
fn split_member(m: &str) -> Option<(&str, &str, &str)> {
    let mut it = m.splitn(3, ':');
    Some((it.next()?, it.next()?, it.next()?))
}

impl ValkeyCatalog {
    fn lf_principal(&self, p: &str) -> String {
        self.k(&["lf", "p", p])
    }
    fn lf_ip(&self, ip: &str) -> String {
        self.k(&["lf", "ip", ip])
    }

    /// Delete every failed login recorded under `principal`, a batch per
    /// command, then its index entry.
    pub(crate) async fn clear_failures(&self, principal: &str) -> OpResult<()> {
        let pk = self.lf_principal(principal);
        let mut ips = std::collections::BTreeSet::new();
        loop {
            let ms: Vec<String> = self
                .cat
                .client
                .query(redis::cmd("ZRANGE").arg(&pk).arg(0).arg(BATCH as i64 - 1))
                .await
                .map_err(|e| cat_err("delete login history", e.into()))?;
            if ms.is_empty() {
                break;
            }
            let mut tx = self.cat.tx();
            for m in &ms {
                tx.zrem(&pk, m);
                if let Some((t, n, ip)) = split_member(m)
                    && !ip.is_empty()
                {
                    tx.zrem(&self.lf_ip(ip), &format!("{t}:{n}:{principal}"));
                    ips.insert(ip.to_owned());
                }
            }
            self.run(tx, "delete login history", |_| db_error()).await?;
        }
        let mut drop_index = vec![(pk, self.k(&["lfps"]), principal.to_owned())];
        drop_index.extend(ips.into_iter().map(|ip| (self.lf_ip(&ip), self.k(&["lfips"]), ip)));
        for (key, index, member) in drop_index {
            let mut tx = self.cat.tx();
            tx.zempty(&key).zrem(&index, &member);
            match self.cat.run(tx).await {
                Ok(_) | Err(CatError::Cond(_)) => {}
                Err(e) => return Err(cat_err("delete login history", e)),
            }
        }
        Ok(())
    }

    /// [`Self::clear_failures`] for every principal `<prefix>...`.
    pub(crate) async fn clear_failures_prefix(&self, prefix: &str) -> OpResult<()> {
        let index = self.k(&["lfps"]);
        let mut lo = b"[".to_vec();
        lo.extend_from_slice(prefix.as_bytes());
        let mut hi = lo.clone();
        hi.push(0xff);
        loop {
            let ps: Vec<String> = self
                .cat
                .client
                .query(redis::cmd("ZRANGE").arg(&index).arg(&lo).arg(&hi).arg("BYLEX").arg("LIMIT").arg(0).arg(BATCH))
                .await
                .map_err(|e| cat_err("delete account login history", e.into()))?;
            if ps.is_empty() {
                return Ok(());
            }
            for p in ps {
                self.clear_failures(&p).await?;
            }
        }
    }

    async fn trim_index(&self, index: &str, key_of: impl Fn(&str) -> String, cutoff: i64) -> Result<(), CatError> {
        let mut after = "-".to_owned();
        loop {
            let names: Vec<String> = self
                .cat
                .client
                .query(redis::cmd("ZRANGE").arg(index).arg(&after).arg("+").arg("BYLEX").arg("LIMIT").arg(0).arg(BATCH))
                .await?;
            let Some(last) = names.last() else { return Ok(()) };
            after = format!("({last}");
            let mut tx = self.cat.tx();
            tx.no_barrier();
            for n in &names {
                tx.op("ZREMRANGEBYSCORE", &[key_of(n), "-inf".into(), format!("({cutoff}")]);
            }
            self.cat.run(tx).await?;
            let mut p = redis::pipe();
            for n in &names {
                p.cmd("ZCARD").arg(key_of(n));
            }
            let cards: Vec<i64> = self.cat.client.pipe(&p).await?;
            for (n, c) in names.iter().zip(cards) {
                if c == 0 {
                    let mut tx = self.cat.tx();
                    tx.no_barrier().zempty(&key_of(n)).zrem(index, n);
                    match self.cat.run(tx).await {
                        Ok(_) | Err(CatError::Cond(_)) => {}
                        Err(e) => return Err(e),
                    }
                }
            }
        }
    }
}

impl RateLimitStore for ValkeyCatalog {
    fn count_principal_failures(&self, principal: &str, source_ip: &str, window_seconds: i64) -> BoxFuture<'_, OpResult<i64>> {
        let (principal, source_ip) = (principal.to_owned(), source_ip.to_owned());
        Box::pin(async move {
            let cutoff = now_ms() - window_seconds.saturating_mul(1000);
            let ms: Vec<String> = self
                .cat
                .client
                .query(redis::cmd("ZRANGE").arg(self.lf_principal(&principal)).arg(format!("({cutoff}")).arg("+inf").arg("BYSCORE"))
                .await
                .map_err(|e| OpError::Internal(format!("count_principal_failures: {e}")))?;
            Ok(ms.iter().filter(|m| split_member(m).is_some_and(|(_, _, ip)| ip == source_ip)).count() as i64)
        })
    }

    fn count_ip_failures(&self, source_ip: &str, window_seconds: i64) -> BoxFuture<'_, OpResult<i64>> {
        let source_ip = source_ip.to_owned();
        Box::pin(async move {
            let cutoff = now_ms() - window_seconds.saturating_mul(1000);
            self.cat
                .client
                .query(redis::cmd("ZCOUNT").arg(self.lf_ip(&source_ip)).arg(format!("({cutoff}")).arg("+inf"))
                .await
                .map_err(|e| OpError::Internal(format!("count_ip_failures: {e}")))
        })
    }

    /// Not behind the catalog barrier.
    fn record_failed_login(&self, principal: &str, source_ip: Option<&str>) -> BoxFuture<'_, ()> {
        let (principal, source_ip) = (principal.to_owned(), source_ip.map(str::to_owned));
        Box::pin(async move {
            let ms = now_ms();
            let nonce: u64 = rand::random();
            let score = ms.to_string();
            let ip = source_ip.clone().unwrap_or_default();
            let mut tx = self.cat.tx();
            tx.no_barrier();
            tx.op("ZADD", &[self.lf_principal(&principal), score.clone(), format!("{ms:013}:{nonce:016x}:{ip}")]);
            tx.zadd(&self.k(&["lfps"]), &principal);
            if let Some(ip) = &source_ip {
                tx.op("ZADD", &[self.lf_ip(ip), score, format!("{ms:013}:{nonce:016x}:{principal}")]);
                tx.zadd(&self.k(&["lfips"]), ip);
            }
            if let Err(e) = self.cat.run(tx).await {
                tracing::error!("record_failed_login: {e}");
            }
        })
    }

    /// Trims every principal's and address's failures, a batch of keys per command.
    fn cleanup_old_attempts(&self, max_age_seconds: i64) -> BoxFuture<'_, ()> {
        Box::pin(async move {
            let cutoff = now_ms() - max_age_seconds.saturating_mul(1000);
            if let Err(e) = self.trim_index(&self.k(&["lfps"]), |p| self.lf_principal(p), cutoff).await {
                tracing::error!("cleanup_old_attempts: {e}");
            }
            if let Err(e) = self.trim_index(&self.k(&["lfips"]), |ip| self.lf_ip(ip), cutoff).await {
                tracing::error!("cleanup_old_attempts: {e}");
            }
        })
    }
}

// ── Admins and password hashes ─────────────────────────────────────────

impl ValkeyCatalog {
    fn adm(&self, name: &str) -> String {
        self.k(&["adm", name])
    }
}

impl AdminStore for ValkeyCatalog {
    fn create_admin(&self, admin_name: &str, password_hash: &str) -> BoxFuture<'_, OpResult<()>> {
        let (name, hash) = (admin_name.to_owned(), password_hash.to_owned());
        Box::pin(async move {
            let key = self.adm(&name);
            let dj = serde_json::json!({ "created_at": now_ts() }).to_string();
            let mut tx = self.cat.tx();
            tx.not_exists(&key);
            tx.hset(&key, &[("d", &dj), ("p", &hash), ("v", "$VER")]);
            tx.zadd(&self.k(&["adms"]), &name);
            self.run(tx, "create_admin", |_| OpError::AlreadyExists("Admin user already exists".to_owned())).await
        })
    }

    fn list_admins(&self) -> BoxFuture<'_, OpResult<Vec<AdminEntry>>> {
        Box::pin(async move {
            let rows = self
                .cat
                .list(&self.k(&["adms"]), &self.adm(""), "-", "+", -1)
                .await
                .map_err(|e| cat_err("list_admins", e))?;
            rows.into_iter()
                .filter(|(_, r)| !r.is_empty())
                .map(|(admin_name, r)| Ok(AdminEntry { admin_name, created_at: parse_ts(&d_str(&d(&r), "created_at"))? }))
                .collect()
        })
    }

    fn delete_admin(&self, admin_name: &str) -> BoxFuture<'_, OpResult<()>> {
        let name = admin_name.to_owned();
        Box::pin(async move {
            let key = self.adm(&name);
            let mut tx = self.cat.tx();
            tx.exists(&key).del(&key).zrem(&self.k(&["adms"]), &name);
            self.run(tx, "delete_admin", |_| OpError::NotFound("Admin user not found".to_owned())).await
        })
    }

    fn change_admin_password(&self, admin_name: &str, password_hash: &str) -> BoxFuture<'_, OpResult<()>> {
        let (name, hash) = (admin_name.to_owned(), password_hash.to_owned());
        Box::pin(async move {
            let key = self.adm(&name);
            let mut tx = self.cat.tx();
            tx.exists(&key).hset(&key, &[("p", &hash), ("v", "$VER")]);
            self.run(tx, "change_admin_password", |_| OpError::NotFound("Admin user not found".to_owned())).await
        })
    }

    fn verify_admin_password(&self, admin_name: &str, password: &str) -> BoxFuture<'_, OpResult<Option<bool>>> {
        let (name, password) = (admin_name.to_owned(), password.to_owned());
        Box::pin(async move {
            let Some(hash) = self.hget(&self.adm(&name), "p", "verify_admin_password").await? else {
                return Ok(None);
            };
            Ok(Some(extenddb_storage::password::verify_password(password, hash).await?))
        })
    }
}

impl PasswordHashStore for ValkeyCatalog {
    fn get_admin_password_hash(&self, admin_name: &str) -> BoxFuture<'_, OpResult<Option<String>>> {
        let name = admin_name.to_owned();
        Box::pin(async move { self.hget(&self.adm(&name), "p", "get_admin_password_hash").await })
    }

    fn get_user_password_hash(&self, account_id: &str, user_name: &str) -> BoxFuture<'_, OpResult<Option<String>>> {
        let (a, u) = (account_id.to_owned(), user_name.to_owned());
        Box::pin(async move { self.hget(&self.k(&["usr", &a, &u]), "p", "get_user_password_hash").await })
    }
}

// ── Assembly ───────────────────────────────────────────────────────────

/// What `catalog_components` hands the lead's `server_components` factory.
pub struct CatalogParts {
    /// The connection and the catalog prefix, for the engine to share.
    pub cat: Cat,
    pub catalog_store: Arc<dyn extenddb_storage::CatalogStore>,
    pub credential_store: Arc<dyn extenddb_auth::CredentialStore>,
    /// The serving registration. Return it from the runtime hooks'
    /// `serving_registrar()`, and call `ServingRegistrar::release` if
    /// building the rest of the components fails.
    pub registration: Arc<crate::migrations::ServerRegistration>,
    /// Runtime hooks with no workers and the registration as registrar, for
    /// a composition with no hooks of its own.
    pub runtime_hooks: Option<Box<dyn extenddb_storage::hooks::ServerRuntimeHooks>>,
}

/// Connect, register as a server of the catalog (refused while a migration
/// holds the lock), check that the catalog is current, load the secret keys
/// per `options.key_source`, and build the catalog and credential stores.
/// `bootstrap_if_uninitialized` is not honored (as MongoDB): an
/// uninitialized catalog is refused with the `init` guidance.
pub async fn catalog_components(
    cfg: &crate::config::ValkeySection,
    region: &str,
    mut options: ServerComponentsOptions,
) -> Result<CatalogParts, BackendError> {
    let _ = region;
    let (client, _hello) = crate::startup::connect(cfg)
        .await
        .map_err(|details| BackendError::ConnectionFailed { backend: "valkey".into(), details })?;
    let cat = Cat::new(client, &cfg.key_prefix, cfg.effective_sync(), cfg.catalog_sync_timeout_ms);
    let registration = crate::migrations::register_and_check_as(
        &cat,
        options.release,
        options.command.unwrap_or(crate::migrations::SERVE_COMMAND),
        crate::migrations::Timing::PRODUCTION,
    )
    .await
    .map_err(BackendError::Catalog)?;
    let registration = Arc::new(registration);
    let built = async {
        let store = ValkeyCatalog::new(cat.clone());
        let keys = load_secret_keys(&store, std::mem::take(&mut options.key_source)).await?;
        let catalog_store = Arc::new(store.with_secret_keys(keys.clone())) as Arc<dyn extenddb_storage::CatalogStore>;
        let credential_store =
            Arc::new(crate::credential::ValkeyCredentialStore::new(cat.clone(), keys)) as Arc<dyn extenddb_auth::CredentialStore>;
        Ok::<_, BackendError>((catalog_store, credential_store))
    }
    .await;
    let (catalog_store, credential_store) = match built {
        Ok(v) => v,
        Err(e) => {
            extenddb_storage::hooks::ServingRegistrar::release(registration.as_ref()).await;
            return Err(e);
        }
    };
    let runtime_hooks = Some(Box::new(crate::migrations::RegistrationHooks(registration.clone()))
        as Box<dyn extenddb_storage::hooks::ServerRuntimeHooks>);
    Ok(CatalogParts { cat, catalog_store, credential_store, registration, runtime_hooks })
}

/// The `Backend` fields the catalog side provides; the lead's `backend()`
/// adds `name` and `server_components`.
pub struct BackendCatalogParts {
    pub bootstrapper: extenddb_storage::bootstrapper::BootstrapperFactory,
    pub storage_config: extenddb_storage::config::StorageConfigDeserializer,
    pub operations: &'static dyn extenddb_storage::operations::OperationsEngine,
    pub settings_store: extenddb_storage::settings_store::SettingsStoreFactory,
    pub management_store: extenddb_storage::management_store_factory::ManagementStoreFactory,
    pub diagnostics_store: extenddb_storage::diagnostics_store::DiagnosticsStoreFactory,
    pub catalog_migrations: &'static dyn extenddb_storage::migrations::CatalogMigrations,
}

/// Open a catalog store on a location string (`connection_config()`), with
/// no secret keys (the factories' stores; `serve` builds its own).
pub async fn open_location(location: &str) -> Result<ValkeyCatalog, String> {
    let cfg = crate::config::ValkeySection::from_location(location)?;
    let (client, _) = crate::startup::connect(&cfg).await?;
    Ok(ValkeyCatalog::new(Cat::new(client, &cfg.key_prefix, cfg.effective_sync(), cfg.catalog_sync_timeout_ms)))
}

#[must_use]
pub fn backend_catalog_parts() -> BackendCatalogParts {
    use extenddb_storage::diagnostics_store::DiagnosticsStoreError;
    use extenddb_storage::management_store_factory::ManagementStoreError;
    use extenddb_storage::settings_store::SettingsStoreError;
    BackendCatalogParts {
        bootstrapper: crate::bootstrap::factory,
        storage_config: crate::config::deserialize_config,
        operations: &crate::operations::ValkeyOperations,
        settings_store: |loc| {
            let loc = loc.to_owned();
            Box::pin(async move {
                let s = open_location(&loc).await.map_err(SettingsStoreError::ConnectionFailed)?;
                Ok(Box::new(s) as Box<dyn SettingsStore>)
            })
        },
        management_store: |loc| {
            let loc = loc.to_owned();
            Box::pin(async move {
                let s = open_location(&loc).await.map_err(ManagementStoreError::ConnectionFailed)?;
                Ok(Box::new(s) as Box<dyn extenddb_storage::management_store::ManagementStore>)
            })
        },
        diagnostics_store: |loc| {
            let loc = loc.to_owned();
            Box::pin(async move {
                let s = open_location(&loc).await.map_err(DiagnosticsStoreError::ConnectionFailed)?;
                Ok(Box::new(s) as Box<dyn extenddb_storage::diagnostics::DiagnosticsStore>)
            })
        },
        catalog_migrations: &crate::migrations::ValkeyCatalogMigrations,
    }
}
