// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! valkey-extenddb-storage: a Valkey storage backend for ExtendDB.
//!
//! Hybrid by construction: the catalog (accounts, IAM, credentials, settings,
//! table metadata) stays on storage-sqlite; the data plane is a Valkey
//! layout chosen by `[storage.valkey] layout`. [`backend`] is what a thin bin
//! hands to `extenddb_storage::set_backend`.
//!
//! * [`config`]: the `[storage.valkey]` section.
//! * [`client`]: the Valkey client (redis-rs) and why.
//! * [`keys`]: collision-free key names and order-preserving S/N/B encodings.
//! * [`engine`], [`layout`]: the StorageEngine and the layout selector.

pub mod bootstrap;
pub mod client;
pub mod config;
mod delegate;
pub mod engine;
pub mod keys;
pub mod layout;
pub mod layouts;

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use extenddb_storage::Backend;
use extenddb_storage::config::StorageConfig;
use extenddb_storage::server_components::{BackendError, ServerComponents, ServerComponentsOptions};

/// The backend: SQLite's catalog-side factories, Valkey's config, bootstrapper
/// and server components.
pub fn backend() -> Backend {
    let sq = extenddb_storage_sqlite::backend();
    Backend {
        name: "valkey",
        bootstrapper: bootstrap::factory,
        storage_config: config::deserialize_config,
        operations: sq.operations,
        settings_store: sq.settings_store,
        management_store: sq.management_store,
        diagnostics_store: sq.diagnostics_store,
        server_components,
        catalog_migrations: sq.catalog_migrations,
    }
}

fn server_components(
    config: &(dyn StorageConfig + 'static),
    region: &str,
    options: ServerComponentsOptions,
) -> Pin<Box<dyn Future<Output = Result<ServerComponents, BackendError>> + Send>> {
    let vc = config.as_any().downcast_ref::<config::ValkeyConfig>().cloned();
    let region = region.to_owned();
    let sqlite = extenddb_storage_sqlite::backend().server_components;
    Box::pin(async move {
        let vc = vc.ok_or_else(|| BackendError::InitializationFailed("storage config is not a [storage.valkey] section".into()))?;
        let mut comps = sqlite(&*vc.catalog, &region, options).await?;
        let mut engine = layout::build(layout::LayoutContext {
            catalog_engine: comps.engine.clone(),
            config: vc,
            region,
            catalog_store: Some(comps.catalog_store.clone()),
        })
        .await?;
        if let Some(extra) = engine.extra_hooks.take() {
            comps.runtime_hooks = Some(Box::new(BothHooks { first: comps.runtime_hooks.take(), second: extra }));
        }
        comps.engine = Arc::new(engine);
        Ok(comps)
    })
}

/// SQLite's runtime hooks (catalog workers) and a layout's.
struct BothHooks {
    first: Option<Box<dyn extenddb_storage::hooks::ServerRuntimeHooks>>,
    second: Box<dyn extenddb_storage::hooks::ServerRuntimeHooks>,
}

#[async_trait::async_trait]
impl extenddb_storage::hooks::ServerRuntimeHooks for BothHooks {
    async fn spawn_workers(&self, ctx: &extenddb_storage::hooks::WorkerContext) -> Vec<tokio::task::JoinHandle<()>> {
        let mut v = match &self.first {
            Some(f) => f.spawn_workers(ctx).await,
            None => Vec::new(),
        };
        v.extend(self.second.spawn_workers(ctx).await);
        v
    }
    fn backend_info(&self) -> Option<String> {
        self.second.backend_info().or_else(|| self.first.as_ref().and_then(|f| f.backend_info()))
    }
    fn serving_registrar(&self) -> Option<Arc<dyn extenddb_storage::hooks::ServingRegistrar>> {
        self.first.as_ref().and_then(|f| f.serving_registrar())
    }
}
