// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! `init`, `destroy`, `migrate`: storage-sqlite's bootstrapper on the catalog
//! file, with the generated config section rewritten to `[storage.valkey]`.
//!
//! `init --sqlite-path <file>` names the catalog file (the flag already
//! exists in ExtendDB's CLI, so no ExtendDB change is needed). The Valkey half
//! of the section comes from `VALKEY_EXTENDDB_URL` and `VALKEY_EXTENDDB_LAYOUT`
//! at init time; a URL with credentials is never written to the file.

use std::future::Future;
use std::pin::Pin;

use async_trait::async_trait;
use extenddb_storage::bootstrapper::{AdminBootstrapResult, Bootstrapper};
use extenddb_storage::error::StorageError;
use extenddb_storage::management_store::OpResult;

pub struct ValkeyBootstrapper {
    inner: Box<dyn Bootstrapper>,
}

/// `[storage.valkey] catalog_path` of an existing config file, if any.
fn catalog_path_from(config_path: &str) -> Option<String> {
    let text = std::fs::read_to_string(config_path).ok()?;
    let v: toml::Value = toml::from_str(&text).ok()?;
    v.get("storage")?.get("valkey")?.get("catalog_path")?.as_str().map(str::to_owned)
}

type BootstrapperFuture = Pin<Box<dyn Future<Output = Result<Box<dyn Bootstrapper>, StorageError>> + Send>>;

pub fn factory(config_path: String, mut cli_args: Vec<String>) -> BootstrapperFuture {
    let sqlite = extenddb_storage_sqlite::backend().bootstrapper;
    Box::pin(async move {
        if !cli_args.iter().any(|a| a == "--sqlite-path" || a.starts_with("--sqlite-path="))
            && let Some(p) = catalog_path_from(&config_path)
        {
            cli_args.push("--sqlite-path".into());
            cli_args.push(p);
        }
        let inner = sqlite(config_path, cli_args).await?;
        Ok(Box::new(ValkeyBootstrapper { inner }) as Box<dyn Bootstrapper>)
    })
}

#[async_trait]
impl Bootstrapper for ValkeyBootstrapper {
    async fn ensure_app_user(&self) -> OpResult<()> {
        self.inner.ensure_app_user().await
    }
    async fn grant_app_role_to_admin(&self) -> OpResult<()> {
        self.inner.grant_app_role_to_admin().await
    }
    async fn create_catalog_db(&self) -> OpResult<()> {
        self.inner.create_catalog_db().await
    }
    async fn create_data_db(&self) -> OpResult<()> {
        self.inner.create_data_db().await
    }
    async fn record_data_connection(&self) -> OpResult<()> {
        self.inner.record_data_connection().await
    }
    async fn bootstrap_encryption_key(&self) -> OpResult<()> {
        self.inner.bootstrap_encryption_key().await
    }
    async fn bootstrap_default_account(&self) -> OpResult<()> {
        self.inner.bootstrap_default_account().await
    }
    async fn bootstrap_admin_user(&self, u: Option<&str>, p: Option<&str>) -> OpResult<AdminBootstrapResult> {
        self.inner.bootstrap_admin_user(u, p).await
    }
    async fn has_admin_user(&self) -> OpResult<bool> {
        self.inner.has_admin_user().await
    }
    async fn list_table_names(&self) -> OpResult<Vec<String>> {
        self.inner.list_table_names().await
    }
    async fn get_data_db_name(&self) -> OpResult<Option<String>> {
        self.inner.get_data_db_name().await
    }
    /// Drops the SQLite catalog only. Valkey keys under `key_prefix` are left
    /// in place (proposed: a layout-aware `destroy`).
    async fn drop_databases(&self, data_db: &str) -> OpResult<()> {
        self.inner.drop_databases(data_db).await
    }
    fn catalog_database_name(&self) -> String {
        self.inner.catalog_database_name()
    }
    fn endpoint_info(&self) -> String {
        self.inner.endpoint_info()
    }
    fn catalog_connection_url(&self) -> String {
        self.inner.catalog_connection_url()
    }
    fn init_target(&self) -> extenddb_storage::migrations::Target {
        self.inner.init_target()
    }
    fn hold(&self, lock: &extenddb_storage::migrations::HeldLock) {
        self.inner.hold(lock)
    }
    fn generate_backend_config_section(&self) -> String {
        let sqlite = self.inner.generate_backend_config_section();
        let path = sqlite
            .lines()
            .find_map(|l| l.trim().strip_prefix("path = "))
            .unwrap_or("\"extenddb.sqlite\"")
            .to_owned();
        let url = std::env::var("VALKEY_EXTENDDB_URL").unwrap_or_else(|_| "redis://127.0.0.1:6379".into());
        let url_line = if url.contains('@') {
            "# url carries credentials: set EXTENDDB__STORAGE__VALKEY__URL in the environment\nurl = \"redis://127.0.0.1:6379\"".to_owned()
        } else {
            format!("url = \"{url}\"")
        };
        let layout = std::env::var("VALKEY_EXTENDDB_LAYOUT").unwrap_or_else(|_| "unsupported".into());
        format!(
            "[storage.valkey]\n\
             # SQLite catalog: accounts, IAM, settings, table metadata.\n\
             catalog_path = {path}\n\
             # catalog_pool_size = 10\n\
             # Valkey data plane.\n\
             {url_line}\n\
             # cluster = false\n\
             # cluster_urls = []\n\
             layout = \"{layout}\"\n\
             # key_prefix = \"xv\"\n\
             # connections = 4\n\
             # command_timeout_ms = 1000"
        )
    }
}
