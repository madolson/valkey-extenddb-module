// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! [`LegacyBackupReader`] with nothing to read.
//!
//! The in-catalog format is the one earlier releases of each in-tree backend
//! wrote (PostgreSQL, SQLite, MongoDB and Cassandra each keep a frozen copy
//! of their own reader for the backups they wrote, e.g.
//! `storage-mongodb/src/backup_engine.rs:1381`). This backend never wrote
//! one, so a deployment holds no in-catalog backup: every lookup answers
//! "not found" or empty, the reconciler's legacy duties find nothing, and
//! `backup migrate-legacy` has nothing to migrate. `create`, the CreateBackup
//! path the engine takes when no `[backup.store]` is configured
//! (`crates/engine/src/backup.rs:336`), refuses: backups of this backend go
//! to a backup store only.

use extenddb_core::types::{BackupDescription, BackupDetails, BackupSummary, TableDescription};
use extenddb_storage::backup_catalog::{
    AbandonedLegacyBackup, BackupRow, BackupStatus, JobPermit, LegacyBackupItems, LegacyBackupKey, LegacyBackupReader, Replaced,
    backup_not_found,
};
use extenddb_storage::backup_definition::{BackupRestoreSource, RestoreRequest};
use extenddb_storage::error::StorageError;
use futures::future::BoxFuture;

use super::BackupParts;

impl LegacyBackupReader for BackupParts {
    fn create(&self, _account_id: &str, _table_name: &str, _backup_name: &str, _permit: JobPermit) -> BoxFuture<'_, Result<BackupDetails, StorageError>> {
        Box::pin(async {
            Err(StorageError::Unsupported(
                "The Valkey backend writes backups to a backup store only; configure [backup.store]".into(),
            ))
        })
    }
    fn describe(&self, _account_id: &str, backup_arn: &str) -> BoxFuture<'_, Result<BackupDescription, StorageError>> {
        let e = backup_not_found(backup_arn);
        Box::pin(async move { Err(e) })
    }
    fn list(&self, _account_id: &str, _table_name: Option<&str>) -> BoxFuture<'_, Result<Vec<BackupSummary>, StorageError>> {
        Box::pin(async { Ok(Vec::new()) })
    }
    fn delete(&self, _account_id: &str, backup_arn: &str) -> BoxFuture<'_, Result<BackupDescription, StorageError>> {
        let e = backup_not_found(backup_arn);
        Box::pin(async move { Err(e) })
    }
    fn restore_source(&self, _account_id: &str, backup_arn: &str) -> BoxFuture<'_, Result<BackupRestoreSource, StorageError>> {
        let e = backup_not_found(backup_arn);
        Box::pin(async move { Err(e) })
    }
    fn restore(&self, _account_id: &str, request: RestoreRequest, _permit: JobPermit) -> BoxFuture<'_, Result<TableDescription, StorageError>> {
        let e = backup_not_found(&request.backup_arn);
        Box::pin(async move { Err(e) })
    }
    fn abandoned_creating_backups(&self, _stale_after: std::time::Duration) -> BoxFuture<'_, Result<Vec<AbandonedLegacyBackup>, StorageError>> {
        Box::pin(async { Ok(Vec::new()) })
    }
    fn list_all(&self) -> BoxFuture<'_, Result<Vec<LegacyBackupKey>, StorageError>> {
        Box::pin(async { Ok(Vec::new()) })
    }
    fn list_deleted(&self) -> BoxFuture<'_, Result<Vec<LegacyBackupKey>, StorageError>> {
        Box::pin(async { Ok(Vec::new()) })
    }
    fn holder_status<'a>(&'a self, _account_id: &'a str, _backup_arn: &'a str) -> BoxFuture<'a, Result<Option<BackupStatus>, StorageError>> {
        Box::pin(async { Ok(None) })
    }
    fn remove_deleted<'a>(&'a self, _account_id: &'a str, _backup_arn: &'a str) -> BoxFuture<'a, Result<bool, StorageError>> {
        Box::pin(async { Ok(false) })
    }
    fn items(&self, _account_id: &str, backup_arn: &str) -> BoxFuture<'_, Result<LegacyBackupItems, StorageError>> {
        let e = backup_not_found(backup_arn);
        Box::pin(async move { Err(e) })
    }
    fn replace_with_index_row<'a>(&'a self, row: &'a BackupRow) -> BoxFuture<'a, Result<Replaced, StorageError>> {
        Box::pin(async move { Ok(Replaced::NotAvailable(format!("no in-catalog backup {} (this backend never wrote one)", row.backup_arn))) })
    }
}
