// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! Backups and restores: [`BackupCatalog`], [`LegacyBackupReader`],
//! [`RestoreEngine`] and [`SnapshotEngine`], all on the `xvddb` module.
//!
//! Catalog keys (catalog slot, `Cat::key(&["bk", ...])`):
//!
//! | Key | Type | Holds |
//! |---|---|---|
//! | `bk:cid` | hash | `id`: the catalog id (written once, `HSETNX`) |
//! | `bk:r:<backup_id>` | hash | a backup row: `d` JSON ([`catalog::RowDoc`]), `v` version, and the fields conditions read: `st` status, `gen` owner generation, `hb` heartbeat ms (server clock) |
//! | `bk:ids` | lex zset | every backup id (ids sort by creation ms) |
//! | `bk:a:<account>` | lex zset | the account's backup ids |
//! | `bk:u:<backup_id>` | lex zset | table ids of the CREATING restore targets reading the backup (the in-use rule) |
//! | `bk:rj:<table_id>` | hash | a restore job record: `d` JSON, `st`, `gen`, `hb`, `fi` file index, `ia` items of it applied, `cnt` items the target holds |
//! | `bk:rjs` | lex zset | table ids with a job record |
//! | `bk:m` | hash | the maintenance claim: `gen`, `hb`, `holder` |
//!
//! A member of `bk:u:<id>` exists exactly while its target is a CREATING
//! restore target: the registration adds it, the ACTIVE flip and the target's
//! removal take it out in the same `DDB.CX`. DeleteBackup's AVAILABLE to
//! DELETING write is conditioned on the set being empty, so the in-use rule
//! and the status change are one atomic step, as the trait requires.
//!
//! Every stale test is on the server's clock: the client reads `TIME`, then
//! conditions the write on `hb <= now - stale` (`DDB.CX` `<=N`).
//!
//! Snapshot and restore are standalone only (`Unsupported` in cluster mode):
//! the snapshot's open reads the catalog record and opens the session in one
//! command, and a restore batch writes items and the job record's progress
//! in one command.

pub mod catalog;
pub mod legacy;
pub mod restore;
pub mod snapshot;

use std::sync::Arc;

use extenddb_core::types::{CreateTableInput, TableDescription};
use extenddb_storage::error::StorageError;
use extenddb_storage::{BackupCatalog, LegacyBackupReader, RestoreEngine, SnapshotEngine};
use futures::future::BoxFuture;
use xv_ddb_proto::Schema;

use crate::cat::{Cat, Tx};
use crate::client::ValkeyClient;
use crate::engine::table::{key_info, removal_ops, NativeTable};
use crate::engine::Core;
use crate::errors::map_redis;
use crate::meta::{table_key, TableRecord};

/// What the backup parts need from the table engine, which owns table
/// records and the data layout. [`NativeTables`] is the engine's.
pub trait EngineTables: Send + Sync {
    /// The module schema of a table (for `DDB.BULKLOAD`).
    fn schema(&self, rec: &TableRecord) -> Result<Schema, StorageError>;
    /// The storage-level description, as `describe_table` reports it.
    fn describe<'a>(&'a self, rec: &'a TableRecord) -> BoxFuture<'a, Result<TableDescription, StorageError>>;
    /// A restore target's CREATING record (no scheduled transition) and the
    /// write that creates it, not run; its condition 0 is "the name is free".
    fn plan_restore_target<'a>(&'a self, account_id: &'a str, input: CreateTableInput) -> BoxFuture<'a, Result<(TableRecord, Tx), StorageError>>;
    /// Add the writes that store `rec`, which the caller flipped ACTIVE.
    fn activate_ops(&self, tx: &mut Tx, rec: &TableRecord);
    /// Add the writes that remove `rec` and queue its data for dropping.
    fn remove_ops(&self, tx: &mut Tx, rec: &TableRecord);
    /// After a removal committed (wake the background drop).
    fn removed(&self);
}

/// [`EngineTables`] on the engine's [`Core`].
pub struct NativeTables(pub Arc<Core>);

impl EngineTables for NativeTables {
    fn schema(&self, rec: &TableRecord) -> Result<Schema, StorageError> {
        let mut s = self.0.schema(&key_info(rec)?)?;
        s.state = true;
        Ok(s)
    }
    fn describe<'a>(&'a self, rec: &'a TableRecord) -> BoxFuture<'a, Result<TableDescription, StorageError>> {
        Box::pin(self.0.describe(rec))
    }
    fn plan_restore_target<'a>(&'a self, account_id: &'a str, input: CreateTableInput) -> BoxFuture<'a, Result<(TableRecord, Tx), StorageError>> {
        Box::pin(async move { NativeTable(self.0.clone()).plan_create(account_id, input, true).await })
    }
    fn activate_ops(&self, tx: &mut Tx, rec: &TableRecord) {
        tx.put_json(&table_key(&self.0.cat, &rec.account_id, &rec.table_name), rec);
    }
    fn remove_ops(&self, tx: &mut Tx, rec: &TableRecord) {
        removal_ops(&self.0, tx, rec);
    }
    fn removed(&self) {
        self.0.notify.notify_one();
    }
}

/// Everything the four traits share.
#[derive(Clone)]
pub struct BackupParts {
    pub cat: Cat,
    pub client: ValkeyClient,
    /// The data key prefix (`Schema::prefix`).
    pub data_prefix: String,
    pub tables: Arc<dyn EngineTables>,
}

pub type Parts = (Arc<dyn BackupCatalog>, Arc<dyn LegacyBackupReader>, Arc<dyn RestoreEngine>, Arc<dyn SnapshotEngine>);

/// The four backup traits over one shared state, for [`crate::engine::NativeEngine`]
/// to delegate to.
pub fn backup_parts(core: Arc<Core>) -> Parts {
    let b = Arc::new(BackupParts::new(core));
    (b.clone(), b.clone(), b.clone(), b)
}

impl BackupParts {
    pub fn new(core: Arc<Core>) -> Self {
        Self { cat: core.cat.clone(), client: core.client.clone(), data_prefix: core.prefix.clone(), tables: Arc::new(NativeTables(core)) }
    }

    pub(crate) fn bk(&self, parts: &[&str]) -> String {
        let mut v = vec!["bk"];
        v.extend_from_slice(parts);
        self.cat.key(&v)
    }

    /// The server's clock, ms.
    pub(crate) async fn server_ms(&self) -> Result<i64, StorageError> {
        let (s, us): (i64, i64) = self.client.query(&redis::cmd("TIME")).await.map_err(map_redis)?;
        Ok(s * 1000 + us / 1000)
    }

    /// Cluster layout: the restore job's shadow in the target table's slot, for a job record
    /// key `...:rj:<table_id>` (`p::restore_shadow_key`).
    pub(crate) fn shadow_of(&self, jk: &str) -> Option<String> {
        if !self.client.cluster {
            return None;
        }
        let (_, tid) = jk.rsplit_once(":rj:")?;
        Some(String::from_utf8_lossy(&xv_ddb_proto::restore_shadow_key(&self.data_prefix, tid)).into_owned())
    }

    /// Cluster layout: mirror a restore job record's `st` and `gen` into its shadow, in the
    /// same `Tx` (`Cat::run` writes it right after the catalog write commits).
    pub(crate) fn mirror_job(&self, tx: &mut crate::cat::Tx, jk: &str, fields: &[(&str, &str)]) {
        let Some(sh) = self.shadow_of(jk) else { return };
        let f: Vec<(&str, &str)> = fields.iter().copied().filter(|(k, _)| matches!(*k, "st" | "gen")).collect();
        if !f.is_empty() {
            tx.hset(&sh, &f);
        }
    }

    #[allow(dead_code)]
    pub(crate) fn refuse_cluster(&self, what: &str) -> Result<(), StorageError> {
        if self.client.cluster {
            return Err(StorageError::Unsupported(format!("{what} is not supported by the Valkey backend in cluster mode")));
        }
        Ok(())
    }

    /// `(record, version)` of a table.
    pub async fn table(&self, account_id: &str, table_name: &str) -> Result<Option<(TableRecord, String)>, StorageError> {
        self.cat.get_json::<TableRecord>(&table_key(&self.cat, account_id, table_name)).await.map_err(crate::errors::map_cat)
    }
}
