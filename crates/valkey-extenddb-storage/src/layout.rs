// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! The layout selector: `[storage.valkey] layout = "<name>"`.
//!
//! Built on main:
//! * `unsupported` (default): catalog, tables, metadata, streams, backups on
//!   SQLite; every DataEngine method returns `StorageError::Unsupported`.
//!   Connects to Valkey at startup and logs its version and modules.
//! * `passthrough`: everything on SQLite, including items. No Valkey. Proves
//!   the hybrid wiring and the harness; it is not a Valkey design.
//!
//! An option branch adds `src/layouts/<option>.rs` with
//! `pub async fn build(ctx: LayoutContext) -> Result<ValkeyEngine, BackendError>`
//! and one match arm below. Nothing else in this crate needs to change.

use std::sync::Arc;

use extenddb_core::expression::{Expr, ExpressionMaps, KeyCondition, UpdateAction};
use extenddb_core::types::{Item, TableKeyInfo};
use extenddb_storage::error::StorageError;
use extenddb_storage::server_components::BackendError;
use extenddb_storage::{
    DataEngine, IdempotencyKey, ItemPairResult, QueryResult, StorageEngine, StreamCapture,
    TransactGetOp, TransactWriteOp,
};
use futures::future::BoxFuture;

use crate::client::ValkeyClient;
use crate::config::ValkeyConfig;
use crate::engine::ValkeyEngine;
use crate::keys::KeyCodec;

/// Layouts this build knows.
pub const LAYOUTS: &[&str] = &["unsupported", "passthrough", "rust-module", "native-engine"];

/// What a layout gets to build its engine.
pub struct LayoutContext {
    /// The SQLite engine on the catalog file: serves every trait a layout keeps there.
    pub catalog_engine: Arc<dyn StorageEngine>,
    pub config: ValkeyConfig,
    pub region: String,
    /// The SQLite catalog store (settings), for layouts that read settings.
    pub catalog_store: Option<Arc<dyn extenddb_storage::CatalogStore>>,
}

impl LayoutContext {
    pub async fn connect(&self) -> Result<ValkeyClient, BackendError> {
        ValkeyClient::connect(&self.config.valkey).await.map_err(|e| BackendError::ConnectionFailed {
            backend: "valkey".into(),
            details: format!("{}: {e}", self.config.valkey.url.split('@').next_back().unwrap_or("")),
        })
    }
    pub fn codec(&self) -> KeyCodec {
        KeyCodec::new(&self.config.valkey.key_prefix)
    }
}

pub async fn build(ctx: LayoutContext) -> Result<ValkeyEngine, BackendError> {
    match ctx.config.valkey.layout.as_str() {
        "passthrough" => Ok(ValkeyEngine::all_from(ctx.catalog_engine)),
        "rust-module" => crate::layouts::rust_module::build(ctx).await,
        "native-engine" => crate::layouts::native_engine::build(ctx).await,
        "unsupported" => {
            let client = ctx.connect().await?;
            let facts = client
                .server_facts()
                .await
                .map_err(|e| BackendError::InitializationFailed(format!("valkey INFO/MODULE LIST: {e}")))?;
            tracing::info!(valkey_version = %facts.valkey_version, modules = ?facts.modules, cluster = client.cluster,
                "valkey connected (layout unsupported: data operations are not implemented)");
            let mut e = ValkeyEngine::all_from(ctx.catalog_engine);
            e.data = Arc::new(UnsupportedData { layout: "unsupported" });
            Ok(e)
        }
        other => Err(BackendError::InitializationFailed(format!(
            "unknown [storage.valkey] layout {other:?}; this build has: {}",
            LAYOUTS.join(", ")
        ))),
    }
}

/// DataEngine whose every method fails with `StorageError::Unsupported`.
pub struct UnsupportedData {
    pub layout: &'static str,
}

impl UnsupportedData {
    fn err<T: Send + 'static>(&self, op: &str) -> BoxFuture<'static, Result<T, StorageError>> {
        let msg = format!("{op} is not supported by the Valkey layout '{}'", self.layout);
        Box::pin(async move { Err(StorageError::Unsupported(msg)) })
    }
}

impl DataEngine for UnsupportedData {
    fn put_item(&self, _: &TableKeyInfo, _: Item, _: bool, _: Option<&Expr>, _: &ExpressionMaps, _: Option<&StreamCapture>) -> BoxFuture<'_, Result<Option<Item>, StorageError>> {
        self.err("PutItem")
    }
    fn get_item(&self, _: &TableKeyInfo, _: &Item) -> BoxFuture<'_, Result<Option<Item>, StorageError>> {
        self.err("GetItem")
    }
    fn delete_item(&self, _: &TableKeyInfo, _: &Item, _: bool, _: Option<&Expr>, _: &ExpressionMaps, _: Option<&StreamCapture>) -> BoxFuture<'_, Result<Option<Item>, StorageError>> {
        self.err("DeleteItem")
    }
    fn update_item(&self, _: &TableKeyInfo, _: &Item, _: &[UpdateAction], _: bool, _: bool, _: Option<&Expr>, _: &ExpressionMaps, _: Option<&StreamCapture>) -> BoxFuture<'_, ItemPairResult> {
        self.err("UpdateItem")
    }
    fn query(&self, _: &TableKeyInfo, _: &KeyCondition, _: &ExpressionMaps, _: bool, _: Option<i64>, _: Option<&Item>, _: Option<&str>) -> BoxFuture<'_, QueryResult> {
        self.err("Query")
    }
    fn scan(&self, _: &TableKeyInfo, _: Option<i64>, _: Option<&Item>, _: Option<i64>, _: Option<i64>, _: Option<&str>) -> BoxFuture<'_, QueryResult> {
        self.err("Scan")
    }
    fn scan_key_in_segment(&self, _: &TableKeyInfo, _: &Item, _: i64, _: i64, _: Option<&str>) -> BoxFuture<'_, Result<bool, StorageError>> {
        self.err("Scan (segment)")
    }
    fn transact_get_items(&self, _: &[TransactGetOp<'_>]) -> BoxFuture<'_, Result<Vec<Option<Item>>, StorageError>> {
        self.err("TransactGetItems")
    }
    fn transact_write_items(&self, _: &[TransactWriteOp<'_>], _: Option<IdempotencyKey<'_>>) -> BoxFuture<'_, Result<(), StorageError>> {
        self.err("TransactWriteItems")
    }
    fn cleanup_expired_idempotency_tokens(&self, _: i64) -> BoxFuture<'_, Result<u64, StorageError>> {
        // Called by a background worker: nothing to clean, not an error.
        Box::pin(async { Ok(0) })
    }
}
