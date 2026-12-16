// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! Draft `backend()`: the native engine (`engine/`) and the catalog
//! (`catalog/`), registered as `valkey`. The lead owns the final version.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use async_trait::async_trait;
use extenddb_storage::Backend;
use extenddb_storage::config::StorageConfig;
use extenddb_storage::hooks::{ServerRuntimeHooks, ServingRegistrar, WorkerContext};
use extenddb_storage::server_components::{BackendError, ServerComponents, ServerComponentsOptions};

use crate::config::ValkeyConfig;

/// The engine's workers and the catalog's serving registration.
struct Hooks {
    engine: crate::engine::worker::NativeHooks,
    registration: Arc<crate::migrations::ServerRegistration>,
}

#[async_trait]
impl ServerRuntimeHooks for Hooks {
    async fn spawn_workers(&self, ctx: &WorkerContext) -> Vec<tokio::task::JoinHandle<()>> {
        self.engine.spawn_workers(ctx).await
    }
    fn backend_info(&self) -> Option<String> {
        self.engine.backend_info()
    }
    fn serving_registrar(&self) -> Option<Arc<dyn ServingRegistrar>> {
        Some(self.registration.clone() as Arc<dyn ServingRegistrar>)
    }
}

type ComponentsFuture = Pin<Box<dyn Future<Output = Result<ServerComponents, BackendError>> + Send>>;

fn server_components(config: &(dyn StorageConfig + 'static), region: &str, options: ServerComponentsOptions) -> ComponentsFuture {
    let cfg = config.as_any().downcast_ref::<ValkeyConfig>().map(|c| c.valkey.clone());
    let region = region.to_owned();
    Box::pin(async move {
        let cfg = cfg.ok_or_else(|| BackendError::InitializationFailed("the valkey backend got a config that is not [storage.valkey]".into()))?;
        // Register and check the catalog before the engine writes anything.
        let parts = crate::catalog::catalog_components(&cfg, &region, options).await?;
        let engine = match crate::engine::build_engine(&cfg, &region).await {
            Ok(e) => e,
            Err(e) => {
                ServingRegistrar::release(parts.registration.as_ref()).await;
                return Err(e);
            }
        };
        let hooks = Hooks { engine: engine.hooks(), registration: parts.registration.clone() };
        Ok(ServerComponents {
            engine: Arc::new(engine),
            catalog_store: parts.catalog_store,
            credential_store: parts.credential_store,
            runtime_hooks: Some(Box::new(hooks)),
        })
    })
}

#[must_use]
pub fn backend() -> Backend {
    let p = crate::catalog::backend_catalog_parts();
    Backend {
        name: "valkey",
        bootstrapper: p.bootstrapper,
        storage_config: p.storage_config,
        operations: p.operations,
        settings_store: p.settings_store,
        management_store: p.management_store,
        diagnostics_store: p.diagnostics_store,
        server_components,
        catalog_migrations: p.catalog_migrations,
    }
}
