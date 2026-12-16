// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! [`ValkeyEngine`]: the `StorageEngine` the server sees.
//!
//! Each of the nine engine traits forwards to one field (see `delegate.rs`,
//! generated). A layout builds the engine by starting from the SQLite catalog
//! engine for every trait ([`ValkeyEngine::all_from`]) and replacing the
//! fields it implements on Valkey. Whatever a layout does not replace is
//! either served by SQLite (catalog state) or set to an explicit
//! `StorageError::Unsupported` stub (RFC-0002: unsupported features fail
//! loudly).

use std::sync::Arc;

use extenddb_storage::{
    BackupCatalog, DataEngine, LegacyBackupReader, MetadataEngine, RestoreEngine, SnapshotEngine,
    StorageEngine, StreamEngine, TableEngine, WorkerStore,
};

pub struct ValkeyEngine {
    pub table: Arc<dyn TableEngine>,
    pub data: Arc<dyn DataEngine>,
    pub metadata: Arc<dyn MetadataEngine>,
    pub stream: Arc<dyn StreamEngine>,
    pub worker: Arc<dyn WorkerStore>,
    pub backup: Arc<dyn BackupCatalog>,
    pub legacy_backup: Arc<dyn LegacyBackupReader>,
    pub restore: Arc<dyn RestoreEngine>,
    pub snapshot: Arc<dyn SnapshotEngine>,
    /// Runtime hooks a layout adds beside SQLite's (its background tasks).
    pub extra_hooks: Option<Box<dyn extenddb_storage::hooks::ServerRuntimeHooks>>,
}

impl ValkeyEngine {
    /// Every trait served by one engine (the SQLite catalog engine).
    pub fn all_from(e: Arc<dyn StorageEngine>) -> Self {
        Self {
            table: e.clone(),
            data: e.clone(),
            metadata: e.clone(),
            stream: e.clone(),
            worker: e.clone(),
            backup: e.clone(),
            legacy_backup: e.clone(),
            restore: e.clone(),
            snapshot: e,
            extra_hooks: None,
        }
    }
}
