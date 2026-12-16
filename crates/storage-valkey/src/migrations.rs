// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! Catalog migrations on the shared runner (ADR-0023), the migration lock
//! and the serving registrations.
//!
//! Keys (all in the catalog slot):
//! * `mig:ledger`: hash, migration id -> ledger row JSON. `catalog_version`
//!   is the `set` field of that name, as the other backends' settings row.
//! * `mig:lock`: hash {t token, owner, host, pid, taken_at}, `PEXPIRE` = the
//!   lease (60 s), renewed every 15 s by its holder only (`t` precondition).
//! * `srv:<token>`: hash {command, host, pid, release, registered_at},
//!   `PEXPIRE` 45 s, renewed every 5 s; `srvs`: zset of tokens.
//!
//! A registration is taken by one `DDB.CX` that requires `mig:lock` to be
//! absent, and the lock by one that requires it absent; the lock holder
//! then waits for every live `srv:` key to end. So no server registers
//! while a migration holds the lock, and no migration runs past its wait
//! while a server is registered, with no window between the check and the
//! write (MongoDB's protocol, where Valkey's key expiry is the lease clock).
//!
//! The registry's ids on a fresh Valkey catalog (this backend has released
//! nothing, so `RELEASED` is empty and every checksum is the body's
//! fingerprint or the reason's hash):
//!
//! | id | here | why |
//! |---|---|---|
//! | 1 baseline | code, no-op | schemaless: keys appear with their first write |
//! | 2 resource_tag_condition_keys | code, shared body | rewrites stored policies; a fresh catalog has none |
//! | 3, 4, 5, 7, 8, 9, 11 | not applicable | reasons in [`migration`] |
//! | 6 backup_catalog_index | code, real | writes `catalog_id` if absent (the key ring's AAD needs it); backup keys need no index |
//! | 10 account_metrics | not applicable | metrics are keyed by account from the start |
//! | 12 unique_access_key_ids | not applicable | an access key's id is its key (`ak:<id>`) |

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use extenddb_storage::hooks::{Reregistration, ServerRuntimeHooks, ServingRegistrar, WorkerContext};
use extenddb_storage::management_store::{ManagementStore, SettingsStore};
use extenddb_storage::migrations::m0002_resource_tag_condition_keys::{self, ResourceTagConditionKeys};
use extenddb_storage::migrations::{
    CatalogMigrations, CatalogStatus, CatalogTraces, CodeBody, Done, HasManagementStore, HeldLock, Kind, LedgerRow,
    Listed, LockedStores, Migration, MigrationBackend, MigrationError, MigrationId, Released, RunKind, RunReport,
    Runner, Step, StoreBody, StoreKind, StoreRef, Target,
};
use tokio::sync::watch;
use tokio::task::JoinHandle;

use crate::cat::{Cat, CatError};
use crate::catalog::ValkeyCatalog;

pub const SERVE_COMMAND: &str = "extenddb serve";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);

/// Lease and registration timings (MongoDB's production values).
#[derive(Debug, Clone, Copy)]
pub struct Timing {
    pub lease: Duration,
    pub renew_every: Duration,
    pub margin: Duration,
    pub registration: Duration,
    pub registration_deadline: Duration,
    pub registration_renew_every: Duration,
    pub registration_retry_every: Duration,
    pub retry_every: Duration,
}

impl Timing {
    pub const PRODUCTION: Self = Self {
        lease: Duration::from_secs(60),
        renew_every: Duration::from_secs(15),
        margin: Duration::from_secs(25),
        registration: Duration::from_secs(45),
        registration_deadline: Duration::from_secs(30),
        registration_renew_every: Duration::from_secs(5),
        registration_retry_every: Duration::from_secs(1),
        retry_every: Duration::from_millis(500),
    };
}

fn ms(d: Duration) -> i64 {
    i64::try_from(d.as_millis()).unwrap_or(i64::MAX)
}

fn store_err(what: &str, e: impl std::fmt::Display) -> MigrationError {
    MigrationError::store(what, e)
}

fn host_name() -> String {
    std::fs::read_to_string("/proc/sys/kernel/hostname")
        .ok()
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
        .or_else(|| std::env::var("HOSTNAME").ok())
        .unwrap_or_else(|| "an unknown host".to_owned())
}

fn token() -> String {
    uuid::Uuid::new_v4().simple().to_string()
}

async fn timed<T>(what: &str, f: impl std::future::Future<Output = Result<T, CatError>>) -> Result<T, MigrationError> {
    match tokio::time::timeout(REQUEST_TIMEOUT, f).await {
        Ok(Ok(v)) => Ok(v),
        Ok(Err(e)) => Err(store_err(what, e)),
        Err(_) => Err(MigrationError::Store(format!("{what}: no answer in {} s", REQUEST_TIMEOUT.as_secs()))),
    }
}

/// Connect to the deployment a migration target names.
pub async fn connect_target(location: &str) -> Result<Cat, MigrationError> {
    let cfg = crate::config::ValkeySection::from_location(location).map_err(MigrationError::Refused)?;
    let (client, _) = crate::startup::connect(&cfg).await.map_err(|e| store_err("connect to Valkey", e))?;
    Ok(Cat::new(client, &cfg.key_prefix, cfg.effective_sync(), cfg.catalog_sync_timeout_ms))
}

async fn describe_lock(cat: &Cat) -> String {
    match cat.get(&cat.key(&["mig", "lock"])).await {
        Ok(Some(r)) => format!(
            "another migration (owner {} pid {} on {}, taken {})",
            r.get("owner").map_or("unknown", String::as_str),
            r.get("pid").map_or("unknown", String::as_str),
            r.get("host").map_or("an unknown host", String::as_str),
            r.get("taken_at").map_or("unknown", String::as_str),
        ),
        _ => "another migration".to_owned(),
    }
}

// ── Migration lock ─────────────────────────────────────────────────────

pub struct MigrationLock {
    cat: Cat,
    token: String,
    renewal: JoinHandle<()>,
    /// Set when a renewal found the lock gone or the lease ran out.
    lost: Arc<AtomicBool>,
    renewed: Arc<Mutex<Instant>>,
    timing: Timing,
}

impl MigrationLock {
    pub async fn acquire(cat: &Cat, owner: &str, timeout: Duration, timing: Timing) -> Result<Self, MigrationError> {
        let started = Instant::now();
        let key = cat.key(&["mig", "lock"]);
        let tok = token();
        let pid = std::process::id().to_string();
        let host = host_name();
        let taken = crate::catalog::format_ts(time::OffsetDateTime::now_utc());
        loop {
            let mut tx = cat.tx();
            tx.not_exists(&key);
            tx.hset(&key, &[("t", &tok), ("owner", owner), ("pid", &pid), ("host", &host), ("taken_at", &taken)]);
            tx.pexpire(&key, ms(timing.lease));
            let sent = Instant::now();
            match tokio::time::timeout(REQUEST_TIMEOUT, cat.run(tx)).await {
                Ok(Ok(_)) => {
                    let lost = Arc::new(AtomicBool::new(false));
                    let renewed = Arc::new(Mutex::new(sent));
                    let renewal = spawn_lock_renewal(cat.clone(), key, tok.clone(), timing, lost.clone(), renewed.clone());
                    return Ok(Self { cat: cat.clone(), token: tok, renewal, lost, renewed, timing });
                }
                Ok(Err(CatError::Cond(_))) => {}
                Ok(Err(e)) => return Err(store_err("take the migration lock", e)),
                Err(_) => return Err(MigrationError::Store("take the migration lock: no answer".into())),
            }
            if started.elapsed() >= timeout {
                return Err(MigrationError::Locked(format!(
                    "{} held the migration lock for the whole {} s lock timeout; nothing was changed. Run \
                     the command again once it finishes, or with a longer --lock-timeout",
                    describe_lock(cat).await,
                    timeout.as_secs()
                )));
            }
            tokio::time::sleep(timing.retry_every).await;
        }
    }

    /// Refuse to act once the lease may have ended.
    pub fn check(&self) -> Result<(), MigrationError> {
        let age = self.renewed.lock().unwrap_or_else(PoisonError::into_inner).elapsed();
        if self.lost.load(Ordering::Acquire) || age >= self.timing.lease.saturating_sub(self.timing.margin) {
            return Err(MigrationError::Locked(
                "this process lost the migration lock (its lease was not renewed); nothing more was written".into(),
            ));
        }
        Ok(())
    }

    pub fn token(&self) -> &str {
        &self.token
    }

    /// Wait for every live serving registration to end.
    pub async fn wait_for_servers(&self, timeout: Duration) -> Result<(), MigrationError> {
        let started = Instant::now();
        loop {
            self.check()?;
            let live = live_registrations(&self.cat).await?;
            if live.is_empty() {
                return Ok(());
            }
            if started.elapsed() >= timeout {
                return Err(MigrationError::Locked(format!(
                    "a server is serving this catalog: {}; migrate --yes waited {} s for it to stop and \
                     changed nothing. Stop every server that uses the catalog, then run the command again",
                    live.join(", "),
                    timeout.as_secs()
                )));
            }
            tokio::time::sleep(self.timing.retry_every).await;
        }
    }

    pub async fn release(&self) {
        self.renewal.abort();
        let key = self.cat.key(&["mig", "lock"]);
        let mut tx = self.cat.tx();
        tx.cond(&format!("={}", self.token), "HGET", &[key.as_str(), "t"]).del(&key);
        let _ = tokio::time::timeout(REQUEST_TIMEOUT, self.cat.run(tx)).await;
    }
}

impl Drop for MigrationLock {
    fn drop(&mut self) {
        self.renewal.abort();
    }
}

fn spawn_lock_renewal(
    cat: Cat,
    key: String,
    tok: String,
    timing: Timing,
    lost: Arc<AtomicBool>,
    renewed: Arc<Mutex<Instant>>,
) -> JoinHandle<()> {
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(timing.renew_every).await;
            let mut tx = cat.tx();
            tx.no_barrier().cond(&format!("={tok}"), "HGET", &[key.as_str(), "t"]).pexpire(&key, ms(timing.lease));
            let sent = Instant::now();
            match tokio::time::timeout(timing.renew_every, cat.run(tx)).await {
                Ok(Ok(_)) => *renewed.lock().unwrap_or_else(PoisonError::into_inner) = sent,
                Ok(Err(CatError::Cond(_))) => {
                    lost.store(true, Ordering::Release);
                    return;
                }
                _ => {}
            }
        }
    })
}

/// Live registrations, each described; index entries whose key expired are pruned.
pub async fn live_registrations(cat: &Cat) -> Result<Vec<String>, MigrationError> {
    let index = cat.key(&["srvs"]);
    let toks = timed("read the serving registrations", cat.members(&index)).await?;
    let keys: Vec<String> = toks.iter().map(|t| cat.key(&["srv", t])).collect();
    let recs = timed("read the serving registrations", cat.get_many(&keys)).await?;
    let mut live = Vec::new();
    for ((t, k), r) in toks.iter().zip(&keys).zip(recs) {
        match r {
            Some(r) => live.push(format!(
                "{}, pid {} on {} (release {}, registered {})",
                r.get("command").map_or(SERVE_COMMAND, String::as_str),
                r.get("pid").map_or("unknown", String::as_str),
                r.get("host").map_or("an unknown host", String::as_str),
                r.get("release").map_or("unknown", String::as_str),
                r.get("registered_at").map_or("unknown", String::as_str),
            )),
            None => {
                let mut tx = cat.tx();
                tx.no_barrier().not_exists(k).zrem(&index, t);
                let _ = cat.run(tx).await;
            }
        }
    }
    Ok(live)
}

// ── Serving registrations ──────────────────────────────────────────────

pub struct ServingRegistration {
    cat: Cat,
    token: String,
    renewal: JoinHandle<()>,
    lost: watch::Receiver<Option<String>>,
    released: AtomicBool,
}

impl ServingRegistration {
    /// One `DDB.CX`: no migration lock, then the registration. A held lock
    /// is [`MigrationError::Locked`] (exit 6) and nothing is written.
    pub async fn register_as(cat: &Cat, release: &str, command: &str, timing: Timing) -> Result<Self, MigrationError> {
        let tok = token();
        let key = cat.key(&["srv", &tok]);
        let pid = std::process::id().to_string();
        let host = host_name();
        let at = crate::catalog::format_ts(time::OffsetDateTime::now_utc());
        let mut tx = cat.tx();
        tx.not_exists(&cat.key(&["mig", "lock"]));
        tx.hset(&key, &[("command", command), ("host", &host), ("pid", &pid), ("release", release), ("registered_at", &at)]);
        tx.pexpire(&key, ms(timing.registration));
        tx.zadd(&cat.key(&["srvs"]), &tok);
        let sent = Instant::now();
        match tokio::time::timeout(REQUEST_TIMEOUT, cat.run(tx)).await {
            Ok(Ok(_)) => {}
            Ok(Err(CatError::Cond(_))) => {
                let then = if command == SERVE_COMMAND {
                    ", so the server does not start; start it again once the migration finishes"
                } else {
                    ""
                };
                return Err(MigrationError::Locked(format!(
                    "{} holds the migration lock on this catalog{then}",
                    describe_lock(cat).await
                )));
            }
            Ok(Err(e)) => return Err(store_err("register this server", e)),
            Err(_) => return Err(MigrationError::Store("register this server: no answer".into())),
        }
        let (txw, lost) = watch::channel(None);
        let renewal = spawn_registration_renewal(cat.clone(), key, timing, sent, txw);
        Ok(Self { cat: cat.clone(), token: tok, renewal, lost, released: AtomicBool::new(false) })
    }

    #[must_use]
    pub fn lost(&self) -> watch::Receiver<Option<String>> {
        self.lost.clone()
    }

    pub async fn release(&self) {
        self.released.store(true, Ordering::Release);
        self.renewal.abort();
        let _ = tokio::time::timeout(REQUEST_TIMEOUT, unregister(&self.cat, &self.token)).await;
    }
}

async fn unregister(cat: &Cat, tok: &str) {
    let mut tx = cat.tx();
    tx.del(&cat.key(&["srv", tok])).zrem(&cat.key(&["srvs"]), tok);
    let _ = cat.run(tx).await;
}

impl Drop for ServingRegistration {
    fn drop(&mut self) {
        self.renewal.abort();
        if self.released.load(Ordering::Acquire) {
            return;
        }
        let Ok(rt) = tokio::runtime::Handle::try_current() else { return };
        let (cat, tok) = (self.cat.clone(), self.token.clone());
        rt.spawn(async move {
            let _ = tokio::time::timeout(REQUEST_TIMEOUT, unregister(&cat, &tok)).await;
        });
    }
}

fn spawn_registration_renewal(
    cat: Cat,
    key: String,
    timing: Timing,
    registered: Instant,
    lost: watch::Sender<Option<String>>,
) -> JoinHandle<()> {
    tokio::spawn(async move {
        let mut renewed = registered;
        let mut wait = timing.registration_renew_every;
        let left = |r: Instant| timing.registration_deadline.saturating_sub(r.elapsed());
        loop {
            tokio::time::sleep(wait.min(left(renewed))).await;
            let sent = Instant::now();
            let mut tx = cat.tx();
            tx.no_barrier().exists(&key).pexpire(&key, ms(timing.registration));
            let bound = REQUEST_TIMEOUT.min(timing.registration_renew_every).min(left(renewed));
            let reason = match tokio::time::timeout(bound, cat.run(tx)).await {
                Ok(Ok(_)) => {
                    renewed = sent;
                    wait = timing.registration_renew_every;
                    continue;
                }
                Ok(Err(CatError::Cond(_))) => "this server's registration (srv: key) was deleted or expired".to_owned(),
                _ if renewed.elapsed() < timing.registration_deadline => {
                    wait = timing.registration_retry_every;
                    continue;
                }
                Ok(Err(e)) => format!("this server could not renew its registration for {} s ({e})", renewed.elapsed().as_secs()),
                Err(_) => format!("this server could not renew its registration for {} s (no answer)", renewed.elapsed().as_secs()),
            };
            let _ = lost.send(Some(reason));
            return;
        }
    })
}

/// The server's registrar: the registration it holds now, and what it
/// started on.
pub struct ServerRegistration {
    cat: Cat,
    release: String,
    command: &'static str,
    timing: Timing,
    started: CatalogStatus,
    current: Mutex<Arc<ServingRegistration>>,
}

impl ServerRegistration {
    #[must_use]
    pub fn started(&self) -> &CatalogStatus {
        &self.started
    }
    fn current(&self) -> Arc<ServingRegistration> {
        self.current.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }
}

#[async_trait]
impl ServingRegistrar for ServerRegistration {
    async fn lost(&self) -> String {
        let mut lost = self.current().lost();
        loop {
            if let Some(reason) = lost.borrow_and_update().clone() {
                return reason;
            }
            if lost.changed().await.is_err() {
                std::future::pending::<()>().await;
            }
        }
    }

    async fn register_again(&self) -> Reregistration {
        let reg = match ServingRegistration::register_as(&self.cat, &self.release, self.command, self.timing).await {
            Ok(r) => r,
            Err(MigrationError::Locked(why)) => return Reregistration::Refused(why),
            Err(e) => return Reregistration::Unavailable(e.to_string()),
        };
        let status = match catalog_status(&self.cat).await {
            Ok(s) => s,
            Err(e) => {
                reg.release().await;
                return Reregistration::Unavailable(format!("the catalog's status could not be read: {e}"));
            }
        };
        if status != self.started {
            reg.release().await;
            return Reregistration::Refused(format!(
                "the catalog's status changed while the server held no registration (when it started: {}; now: \
                 {status}); start the server again to serve the catalog as it is now",
                self.started
            ));
        }
        *self.current.lock().unwrap_or_else(PoisonError::into_inner) = Arc::new(reg);
        Reregistration::Registered
    }

    async fn release(&self) {
        self.current().release().await;
    }
}

/// Runtime hooks with no workers whose registrar is the registration.
pub struct RegistrationHooks(pub Arc<ServerRegistration>);

#[async_trait]
impl ServerRuntimeHooks for RegistrationHooks {
    async fn spawn_workers(&self, _ctx: &WorkerContext) -> Vec<JoinHandle<()>> {
        Vec::new()
    }
    fn backend_info(&self) -> Option<String> {
        Some("valkey".to_owned())
    }
    fn serving_registrar(&self) -> Option<Arc<dyn ServingRegistrar>> {
        Some(self.0.clone() as Arc<dyn ServingRegistrar>)
    }
}

/// Register as a server (or as `command`), then read the catalog's status:
/// only `Current` and `AheadCompatible` serve; anything else releases the
/// registration and is returned.
pub async fn register_and_check_as(
    cat: &Cat,
    release: &str,
    command: &'static str,
    timing: Timing,
) -> Result<ServerRegistration, MigrationError> {
    let reg = ServingRegistration::register_as(cat, release, command, timing).await?;
    let status = match catalog_status(cat).await {
        Ok(s) => s,
        Err(e) => {
            reg.release().await;
            return Err(e);
        }
    };
    match status {
        CatalogStatus::Current { .. } => {}
        CatalogStatus::AheadCompatible { .. } => tracing::warn!(
            "{status}; serving it, because a binary may serve migrations it does not know when every one of them is additive"
        ),
        status => {
            reg.release().await;
            return Err(MigrationError::Status(status));
        }
    }
    Ok(ServerRegistration {
        cat: cat.clone(),
        release: release.to_owned(),
        command,
        timing,
        started: status,
        current: Mutex::new(Arc::new(reg)),
    })
}

// ── The runner's backend ───────────────────────────────────────────────

/// The stores the migration bodies run on.
pub struct ValkeyStores {
    pub catalog: ValkeyCatalog,
}

impl HasManagementStore for ValkeyStores {
    fn management_store(&self) -> &dyn ManagementStore {
        &self.catalog
    }
}

impl LockedStores for ValkeyStores {
    fn management(&self) -> &dyn ManagementStore {
        &self.catalog
    }
    fn settings(&self) -> &dyn SettingsStore {
        &self.catalog
    }
}

struct Baseline;

#[async_trait]
impl CodeBody<ValkeyStores> for Baseline {
    fn fingerprint(&self) -> &'static str {
        "0001_baseline/valkey/1"
    }
    async fn detect(&self, _: &ValkeyStores) -> Result<Vec<String>, MigrationError> {
        Ok(Vec::new())
    }
    async fn run(&self, _: &ValkeyStores) -> Result<Done, MigrationError> {
        Ok(Done::default())
    }
}

struct CatalogId;

#[async_trait]
impl CodeBody<ValkeyStores> for CatalogId {
    fn fingerprint(&self) -> &'static str {
        "0006_backup_catalog_index/valkey/1"
    }
    async fn detect(&self, _: &ValkeyStores) -> Result<Vec<String>, MigrationError> {
        Ok(Vec::new())
    }
    async fn run(&self, s: &ValkeyStores) -> Result<Done, MigrationError> {
        let cat = &s.catalog.cat;
        let mut tx = cat.tx();
        let id = uuid::Uuid::new_v4().to_string();
        tx.op("HSETNX", &[cat.key(&["set"]).as_str(), extenddb_storage::secret_keys::CATALOG_ID_SETTING, &id]);
        let out = timed("write the catalog id", cat.run(tx)).await?;
        let written = matches!(out.replies.first(), Some(redis::Value::Int(1)));
        Ok(Done { notes: if written { vec!["wrote settings.catalog_id".to_owned()] } else { Vec::new() } })
    }
}

/// The registry's ids on this backend (table in the module docs).
#[must_use]
pub fn migration(id: MigrationId) -> Migration<ValkeyStores> {
    let breaking = |bodies, convergent| Migration::Applies { kind: Kind::Breaking, convergent, bodies };
    match id {
        MigrationId::Baseline => breaking(vec![StoreBody::code(StoreKind::Catalog, &Baseline, "valkey baseline: no schema")], true),
        MigrationId::ResourceTagConditionKeys => breaking(
            vec![StoreBody::code(StoreKind::Catalog, &ResourceTagConditionKeys, m0002_resource_tag_condition_keys::SOURCE)],
            false,
        ),
        MigrationId::SortKeyDefinitions => Migration::NotApplicable(
            "the Valkey backend stores a table's description whole, so no UpdateTable of a release before the #259 fix wrote it",
        ),
        MigrationId::IndexTableBaseKey => Migration::NotApplicable("the Valkey backend has no index tables"),
        MigrationId::DropContinuousBackups => Migration::NotApplicable("no Valkey catalog had a continuous_backups table"),
        MigrationId::BackupCatalogIndex => {
            breaking(vec![StoreBody::code(StoreKind::Catalog, &CatalogId, "valkey: write settings.catalog_id")], true)
        }
        MigrationId::StreamPending => Migration::NotApplicable(
            "a Valkey write draws its stream sequence number inside the command that writes the item, so a shard's records appear in number order",
        ),
        MigrationId::RestoreProgress => Migration::NotApplicable("the restore_progress table is PostgreSQL's data database's"),
        MigrationId::WarmThroughput => {
            Migration::NotApplicable("Valkey catalog records are JSON, so a warm_throughput field needs no schema change")
        }
        MigrationId::AccountMetrics => Migration::NotApplicable("Valkey metrics are keyed by account from the first release"),
        MigrationId::AttributeNameEscape => {
            Migration::NotApplicable("Valkey strings carry their length, so an attribute name can hold U+0000")
        }
        MigrationId::UniqueAccessKeyIds => Migration::NotApplicable("an access key's id is its key (ak:<id>), so it is unique"),
    }
}

const RELEASED: &[Released] = &[];

pub struct ValkeyMigrations {
    stores: ValkeyStores,
    lock: Option<Arc<MigrationLock>>,
}

impl ValkeyMigrations {
    pub fn new(cat: Cat, lock: Option<Arc<MigrationLock>>) -> Self {
        Self { stores: ValkeyStores { catalog: ValkeyCatalog::new(cat) }, lock }
    }
    fn cat(&self) -> &Cat {
        &self.stores.catalog.cat
    }
    fn ledger(&self) -> String {
        self.cat().key(&["mig", "ledger"])
    }
}

fn row_json(r: &LedgerRow) -> String {
    serde_json::json!({
        "id": r.id, "name": r.name, "kind": r.kind.as_str(), "checksum": r.checksum,
        "outcome": r.outcome.as_str(), "notes": r.notes, "applied_at": r.applied_at, "applied_by": r.applied_by,
    })
    .to_string()
}

#[async_trait]
impl MigrationBackend for ValkeyMigrations {
    type Stores = ValkeyStores;

    fn backend_name(&self) -> &'static str {
        "valkey"
    }
    fn migration(&self, id: MigrationId) -> Migration<ValkeyStores> {
        migration(id)
    }
    fn released(&self) -> &'static [Released] {
        RELEASED
    }
    fn stores(&self) -> &ValkeyStores {
        &self.stores
    }

    async fn store_names(&self, kind: StoreKind) -> Result<Vec<String>, MigrationError> {
        Ok(match kind {
            StoreKind::Catalog => vec![self.cat().base.clone()],
            _ => Vec::new(),
        })
    }

    async fn read_ledger(&self, store: &StoreRef) -> Result<Vec<LedgerRow>, MigrationError> {
        let rows: std::collections::HashMap<String, String> =
            timed("read the ledger", async { Ok(self.cat().client.query(redis::cmd("HGETALL").arg(self.ledger())).await?) }).await?;
        let mut out = Vec::new();
        for (_, j) in rows {
            let v: serde_json::Value = serde_json::from_str(&j).map_err(|e| store_err("a ledger row is not JSON", e))?;
            let s = |k: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or_default().to_owned();
            out.push(LedgerRow::from_columns(
                Some(&store.name),
                (v.get("id").and_then(serde_json::Value::as_i64).unwrap_or(-1), s("name"), s("kind"), s("checksum"), s("outcome"), s("notes"), s("applied_at"), s("applied_by")),
            )?);
        }
        out.sort_by_key(|r| r.id);
        Ok(out)
    }

    async fn read_traces(&self) -> Result<CatalogTraces, MigrationError> {
        let rows = self.stores.catalog.list_settings().await.map_err(|e| store_err("read the settings", e.message()))?;
        Ok(CatalogTraces::from_settings(&rows))
    }

    async fn catalog_is_empty(&self) -> Result<bool, MigrationError> {
        let cat = self.cat();
        let mut p = redis::pipe();
        p.cmd("ZCARD").arg(cat.key(&["accts"])).cmd("ZCARD").arg(cat.key(&["sesss"]));
        let (a, s): (i64, i64) = timed("read the catalog", async { Ok(cat.client.pipe(&p).await?) }).await?;
        Ok(a == 0 && s == 0)
    }

    async fn before_first_write(&self, _from: Option<u32>, _to: u32) -> Result<Vec<String>, MigrationError> {
        Ok(Vec::new())
    }

    async fn apply(
        &self,
        _store: &StoreRef,
        id: MigrationId,
        step: Step<'_, ValkeyStores>,
        row: Option<LedgerRow>,
        catalog_version: Option<u32>,
    ) -> Result<Done, MigrationError> {
        if let Some(l) = &self.lock {
            l.check()?;
        }
        let done = match step {
            Step::Code(body) => body.run(&self.stores).await?,
            Step::Record => Done::default(),
            Step::File { name, .. } => {
                return Err(MigrationError::Store(format!("migration {id}: the Valkey backend has no file body {name}")));
            }
        };
        let cat = self.cat();
        let mut tx = cat.tx();
        let lock_key = cat.key(&["mig", "lock"]);
        if let Some(l) = &self.lock {
            tx.cond(&format!("={}", l.token()), "HGET", &[lock_key.as_str(), "t"]);
        }
        if let Some(mut row) = row {
            row.notes = done.notes.join("\n");
            row.applied_at = crate::catalog::format_ts(time::OffsetDateTime::now_utc());
            tx.op("HSET", &[self.ledger(), row.id.to_string(), row_json(&row)]);
        }
        if let Some(v) = catalog_version {
            tx.op("HSET", &[cat.key(&["set"]), "catalog_version".into(), v.to_string()]);
        }
        if !tx.is_empty() {
            match timed("record the migration", cat.run(tx)).await {
                Err(MigrationError::Store(m)) if m.contains("precondition") => {
                    return Err(MigrationError::Locked("the migration lock was lost before the ledger row was written".into()));
                }
                r => {
                    r?;
                }
            }
        }
        Ok(done)
    }

    async fn write_catalog_version(&self, version: u32) -> Result<(), MigrationError> {
        let cat = self.cat();
        let mut tx = cat.tx();
        tx.op("HSET", &[cat.key(&["set"]), "catalog_version".into(), version.to_string()]);
        timed("write catalog_version", cat.run(tx)).await.map(|_| ())
    }

    async fn delete_ledger_row(&self, _store: &StoreRef, id: u32) -> Result<(), MigrationError> {
        let cat = self.cat();
        let mut tx = cat.tx();
        tx.op("HDEL", &[self.ledger(), id.to_string()]);
        timed("delete a ledger row", cat.run(tx)).await.map(|_| ())
    }
}

pub async fn catalog_status(cat: &Cat) -> Result<CatalogStatus, MigrationError> {
    Runner::new(&ValkeyMigrations::new(cat.clone(), None), "").status().await
}

// ── CatalogMigrations ──────────────────────────────────────────────────

pub struct ValkeyCatalogMigrations;

struct Held {
    lock: Arc<MigrationLock>,
    cat: Cat,
}

fn held(lock: &HeldLock) -> Result<&Held, MigrationError> {
    lock.get::<Held>()
        .ok_or_else(|| MigrationError::Refused("the migration lock was not taken by the Valkey backend".into()))
}

#[async_trait]
impl CatalogMigrations for ValkeyCatalogMigrations {
    fn listed(&self, id: MigrationId) -> Listed {
        Listed::of(&migration(id))
    }

    fn backup_advice(&self, target: &Target) -> String {
        let prefix = crate::config::ValkeySection::from_location(&target.location).map(|c| c.key_prefix).unwrap_or_default();
        format!(
            "back up the Valkey server's dataset (BGSAVE and copy the RDB, or copy the AOF directory): the catalog and \
             the data are its keys under the prefix {prefix}:"
        )
    }

    async fn status(&self, target: &Target) -> Result<CatalogStatus, MigrationError> {
        catalog_status(&connect_target(&target.location).await?).await
    }

    async fn catalog_ledger(&self, target: &Target) -> Result<Vec<LedgerRow>, MigrationError> {
        let cat = connect_target(&target.location).await?;
        Runner::new(&ValkeyMigrations::new(cat, None), "").catalog_ledger().await
    }

    /// `init` (a target with `data_connection`) takes the lock on an empty
    /// prefix; every other command is refused on a prefix that holds no
    /// catalog before anything is written.
    async fn lock(&self, target: &Target, timeout: Duration) -> Result<HeldLock, MigrationError> {
        let cat = connect_target(&target.location).await?;
        if target.data_connection.is_none() {
            let initialized = Runner::new(&ValkeyMigrations::new(cat.clone(), None), "").initialized().await?;
            if !initialized {
                return Err(MigrationError::Status(CatalogStatus::Uninitialized));
            }
        }
        let started = Instant::now();
        let lock = MigrationLock::acquire(&cat, "extenddb", timeout, Timing::PRODUCTION).await?;
        if let Err(e) = lock.wait_for_servers(timeout.saturating_sub(started.elapsed())).await {
            lock.release().await;
            return Err(e);
        }
        Ok(HeldLock::new(target.location.clone(), Held { lock: Arc::new(lock), cat }))
    }

    async fn run(&self, lock: &HeldLock, release: &str, kind: RunKind) -> Result<RunReport, MigrationError> {
        let h = held(lock)?;
        let m = ValkeyMigrations::new(h.cat.clone(), Some(h.lock.clone()));
        let runner = Runner::new(&m, release);
        match kind {
            RunKind::Create | RunKind::Migrate => runner.migrate().await,
            RunKind::Reconverge => runner.reconverge().await,
        }
    }

    async fn forget(&self, lock: &HeldLock, id: u32) -> Result<(), MigrationError> {
        let h = held(lock)?;
        Runner::new(&ValkeyMigrations::new(h.cat.clone(), Some(h.lock.clone())), "").forget(id).await
    }

    async fn release(&self, lock: HeldLock) {
        if let Ok(h) = held(&lock) {
            h.lock.release().await;
        }
    }

    async fn locked_stores(&self, lock: &HeldLock, _data_connection: Option<&str>) -> Result<Box<dyn LockedStores>, MigrationError> {
        let h = held(lock)?;
        h.lock.check()?;
        Ok(Box::new(ValkeyStores { catalog: ValkeyCatalog::new(h.cat.clone()) }))
    }
}
