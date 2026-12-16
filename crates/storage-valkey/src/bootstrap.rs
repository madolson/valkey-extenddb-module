// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! `init`, `destroy`: the bootstrapper. `migrate` is the shared runner over
//! `migrations.rs`.
//!
//! The deployment comes from `[storage.valkey]` of the config file when it
//! exists, else the defaults; then `EXTENDDB__STORAGE__VALKEY__URL` (what
//! `serve` reads) or `VALKEY_EXTENDDB_URL` replaces the URL, and
//! `VALKEY_EXTENDDB_KEY_PREFIX` the prefix. The generated section never
//! carries the password: the URL is written redacted, and `serve` gets the
//! password through the environment.

use std::future::Future;
use std::pin::Pin;

use async_trait::async_trait;
use extenddb_storage::bootstrapper::{AdminBootstrapResult, Bootstrapper, helpers};
use extenddb_storage::error::StorageError;
use extenddb_storage::management_store::{ManagementStore, OpError, OpResult, SettingsStore};
use extenddb_storage::secret_keys::CATALOG_KEY_SETTING;

use crate::cat::{Cat, CatError};
use crate::catalog::ValkeyCatalog;
use crate::config::ValkeySection;

pub struct ValkeyBootstrapper {
    cfg: ValkeySection,
    store: ValkeyCatalog,
}

type BootstrapperFuture = Pin<Box<dyn Future<Output = Result<Box<dyn Bootstrapper>, StorageError>> + Send>>;

/// The section `init` and `destroy` act on.
pub fn section_for(config_path: &str) -> Result<ValkeySection, StorageError> {
    let mut cfg = match std::fs::read_to_string(config_path) {
        Ok(text) => {
            let v: toml::Table =
                toml::from_str(&text).map_err(|e| StorageError::Internal(format!("parse config {config_path}: {e}")))?;
            let t = v.get("storage").and_then(|s| s.get("valkey")).and_then(|s| s.as_table()).cloned().unwrap_or_default();
            t.try_into().map_err(|e: toml::de::Error| StorageError::Internal(format!("[storage.valkey]: {e}")))?
        }
        Err(_) => ValkeySection::from_location("").map_err(StorageError::Internal)?,
    };
    if let Some(url) = std::env::var("EXTENDDB__STORAGE__VALKEY__URL").ok().or_else(|| std::env::var("VALKEY_EXTENDDB_URL").ok()) {
        if url.contains('#') {
            // A whole location string (`ValkeySection::location`).
            cfg = ValkeySection::from_location(&url).map_err(StorageError::Internal)?;
        } else {
            cfg.url = url;
        }
    }
    if let Ok(p) = std::env::var("VALKEY_EXTENDDB_KEY_PREFIX") {
        cfg.key_prefix = p;
    }
    Ok(cfg)
}

pub fn factory(config_path: String, _cli_args: Vec<String>) -> BootstrapperFuture {
    Box::pin(async move {
        let cfg = section_for(&config_path)?;
        let (client, _) = crate::startup::connect(&cfg).await.map_err(StorageError::Internal)?;
        let store = ValkeyCatalog::new(Cat::new(client, &cfg.key_prefix, cfg.effective_sync(), cfg.catalog_sync_timeout_ms));
        Ok(Box::new(ValkeyBootstrapper { cfg, store }) as Box<dyn Bootstrapper>)
    })
}

fn ce(what: &str) -> impl Fn(CatError) -> OpError + '_ {
    move |e| OpError::Internal(format!("{what}: {e}"))
}

impl ValkeyBootstrapper {
    fn cat(&self) -> &Cat {
        &self.store.cat
    }

    /// `SCAN MATCH <prefix>:*` and `UNLINK` a batch at a time.
    async fn unlink_prefix(&self) -> OpResult<u64> {
        let mut pat = String::new();
        for c in self.cfg.key_prefix.chars() {
            if matches!(c, '*' | '?' | '[' | ']' | '\\') {
                pat.push('\\');
            }
            pat.push(c);
        }
        pat.push_str(":*");
        let mut cursor: u64 = 0;
        let mut n = 0u64;
        loop {
            let (next, keys): (u64, Vec<Vec<u8>>) = self
                .cat()
                .client
                .query(redis::cmd("SCAN").arg(cursor).arg("MATCH").arg(&pat).arg("COUNT").arg(1000))
                .await
                .map_err(|e| OpError::Internal(format!("destroy: SCAN: {e}")))?;
            for chunk in keys.chunks(500) {
                let mut c = redis::cmd("UNLINK");
                for k in chunk {
                    c.arg(k.as_slice());
                }
                let d: u64 = self.cat().client.query(&c).await.map_err(|e| OpError::Internal(format!("destroy: UNLINK: {e}")))?;
                n += d;
            }
            if next == 0 {
                return Ok(n);
            }
            cursor = next;
        }
    }
}

#[async_trait]
impl Bootstrapper for ValkeyBootstrapper {
    async fn ensure_app_user(&self) -> OpResult<()> {
        Ok(())
    }
    async fn grant_app_role_to_admin(&self) -> OpResult<()> {
        Ok(())
    }
    /// Nothing to create: `init` refuses an initialized prefix through the
    /// catalog's status.
    async fn create_catalog_db(&self) -> OpResult<()> {
        Ok(())
    }
    async fn create_data_db(&self) -> OpResult<()> {
        Ok(())
    }

    async fn record_data_connection(&self) -> OpResult<()> {
        self.store.set_setting("data_database_name", &format!("valkey:{}", self.cfg.key_prefix)).await
    }

    async fn bootstrap_encryption_key(&self) -> OpResult<()> {
        if self.store.get_setting(CATALOG_KEY_SETTING).await?.is_some() {
            return Ok(());
        }
        let key = helpers::generate_encryption_key().map_err(OpError::Internal)?;
        let mut tx = self.cat().tx();
        tx.op("HSETNX", &[self.store.settings_key().as_str(), CATALOG_KEY_SETTING, &key]);
        self.cat().run(tx).await.map(|_| ()).map_err(ce("store encryption key"))
    }

    async fn bootstrap_default_account(&self) -> OpResult<()> {
        let first: Vec<String> = self
            .cat()
            .client
            .query(redis::cmd("ZRANGE").arg(self.cat().key(&["accts"])).arg(0).arg(0))
            .await
            .map_err(|e| OpError::Internal(format!("check accounts: {e}")))?;
        let id = match first.into_iter().next() {
            Some(id) => id,
            None => {
                let id = helpers::generate_account_id();
                match self.store.create_account(&id, "default").await {
                    Ok(()) | Err(OpError::AlreadyExists(_)) => {}
                    Err(e) => return Err(OpError::Internal(format!("create default account: {}", e.message()))),
                }
                id
            }
        };
        let mut tx = self.cat().tx();
        tx.op("HSETNX", &[self.store.settings_key().as_str(), "default_account_id", &id]);
        self.cat().run(tx).await.map(|_| ()).map_err(ce("record default account id"))
    }

    async fn bootstrap_admin_user(&self, env_user: Option<&str>, env_password: Option<&str>) -> OpResult<AdminBootstrapResult> {
        use extenddb_storage::management_store::AdminStore;
        let username = env_user.filter(|s| !s.is_empty()).unwrap_or("admin").to_owned();
        if self.store.exists(&self.cat().key(&["adm", &username]), "check admin user").await? {
            return Ok(AdminBootstrapResult { username, generated_password: None, already_existed: true, from_env: env_user.is_some() });
        }
        let (password, from_env) = match env_password.filter(|s| !s.is_empty()) {
            Some(p) => (p.to_owned(), true),
            None => (helpers::generate_random_password(), false),
        };
        let hash = helpers::hash_password_async(password.clone()).await?;
        self.store.create_admin(&username, &hash).await.map_err(|e| OpError::Internal(format!("create admin user: {}", e.message())))?;
        Ok(AdminBootstrapResult {
            username,
            generated_password: if from_env { None } else { Some(password) },
            already_existed: false,
            from_env,
        })
    }

    async fn has_admin_user(&self) -> OpResult<bool> {
        let n: i64 = self
            .cat()
            .client
            .query(redis::cmd("ZCARD").arg(self.cat().key(&["adms"])))
            .await
            .map_err(|e| OpError::Internal(format!("check admin users: {e}")))?;
        Ok(n > 0)
    }

    async fn list_table_names(&self) -> OpResult<Vec<String>> {
        let accounts = self.cat().members(&self.cat().key(&["accts"])).await.unwrap_or_default();
        let mut names = Vec::new();
        for a in accounts {
            names.extend(self.cat().members(&crate::meta::tables_index(self.cat(), &a)).await.unwrap_or_default());
        }
        names.sort();
        Ok(names)
    }

    async fn get_data_db_name(&self) -> OpResult<Option<String>> {
        Ok(self.store.get_setting("data_database_name").await.unwrap_or(None))
    }

    /// Refused while a server or a migration holds the catalog; then every
    /// key under `<key_prefix>:` is unlinked, a SCAN batch at a time. The
    /// module's own `xvddb:epoch` and `xvddb:seq` stay (versions must never
    /// repeat). Standalone only: in cluster mode SCAN reaches one node.
    async fn drop_databases(&self, _data_db: &str) -> OpResult<()> {
        if self.cfg.cluster {
            return Err(OpError::Validation("destroy on a Valkey cluster is not supported; FLUSHALL each node".into()));
        }
        let live = crate::migrations::live_registrations(self.cat()).await.map_err(|e| OpError::Internal(e.to_string()))?;
        if !live.is_empty() {
            return Err(OpError::Internal(format!(
                "destroy needs exclusive use of the catalog and another extenddb process serves it: {}",
                live.join(", ")
            )));
        }
        if self.store.exists(&self.cat().key(&["mig", "lock"]), "destroy").await? {
            return Err(OpError::Internal("destroy needs exclusive use of the catalog and a migration holds its lock".into()));
        }
        let n = self.unlink_prefix().await?;
        tracing::info!("destroy: unlinked {n} keys under {}:", self.cfg.key_prefix);
        Ok(())
    }

    fn catalog_database_name(&self) -> String {
        format!("{}:", self.cfg.key_prefix)
    }

    fn endpoint_info(&self) -> String {
        format!("valkey:{} prefix {}", self.cfg.redacted_url(), self.cfg.key_prefix)
    }

    fn catalog_connection_url(&self) -> String {
        self.cfg.location()
    }

    /// `data_connection` set marks the target as `init`'s (the lock may be
    /// taken on an empty prefix), as MongoDB's bootstrapper does.
    fn init_target(&self) -> extenddb_storage::migrations::Target {
        extenddb_storage::migrations::Target {
            data_connection: Some(crate::config::redact_url(&self.cfg.location())),
            ..extenddb_storage::migrations::Target::at(self.cfg.location())
        }
    }

    fn generate_backend_config_section(&self) -> String {
        let url = self.cfg.redacted_url();
        let note = if self.cfg.url.contains('@') {
            "# The URL's password is not written here: set EXTENDDB__STORAGE__VALKEY__URL in serve's environment.\n"
        } else {
            ""
        };
        format!(
            "[storage.valkey]\n\
             {note}url = \"{url}\"\n\
             key_prefix = \"{}\"\n\
             # cluster = false\n\
             # connections = {}\n\
             # command_timeout_ms = {}\n\
             profile = \"{}\"\n\
             catalog_sync = \"{}\"\n\
             # catalog_sync_timeout_ms = {}",
            self.cfg.key_prefix,
            self.cfg.connections,
            self.cfg.command_timeout_ms,
            self.cfg.profile.as_str(),
            self.cfg.catalog_sync.as_str(),
            self.cfg.catalog_sync_timeout_ms,
        )
    }
}
