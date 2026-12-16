// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! [`RestoreEngine`] on `DDB.BULKLOAD` (`crates/xv-ddb-module/src/bulk.rs`).
//!
//! A file is sent in batches of at most [`BATCH_ITEMS`] items or
//! [`BATCH_BYTES`] encoded bytes, each one `DDB.BULKLOAD`: the fence on the
//! job record's generation, the duplicate check, the items with their index
//! entries and the record's progress (`fi`, `ia`, `cnt`) in one command. A
//! batch is bounded so no command stalls the server for long; a job that
//! dies leaves no item its record does not account for, so a resume starts
//! after `ia` and `BulkLoadFile::reapplying` only matters if the engine
//! passes it (items already present are then skipped).
//!
//! `finish_restore` is one `DDB.CX`: the record RUNNING to DONE under the
//! generation, the table record (version-checked, CREATING) to ACTIVE with
//! every GSI ACTIVE, and the in-use entry removed. ItemCount and
//! TableSizeBytes are the engine's exact counters, which `DDB.BULKLOAD`
//! kept (the manifest's `item_count` and `size_bytes` are not written).
//! `count_restore_target` reads `cnt`. The target has no data DDL (a
//! partition is created by its first item), so `restore_target_ready` is
//! true for every CREATING target with a job record.

use extenddb_core::types::{Item, TableStatus};
use extenddb_storage::backup_catalog::{JobClaim, JobStatus, RestoreTargetKey};
use extenddb_storage::error::StorageError;
use extenddb_storage::restore_engine::{BulkLoadFile, Finished, RestoreEngine};
use futures::future::BoxFuture;
use futures::stream::BoxStream;
use futures::StreamExt;
use xv_ddb_proto as p;

use super::catalog::JobDoc;
use super::BackupParts;
use crate::cat::CatError;
use crate::errors::{map_cat, map_redis};
use crate::meta::{table_key, TableRecord};

/// Items per `DDB.BULKLOAD`.
pub const BATCH_ITEMS: usize = 250;
/// Encoded item bytes per `DDB.BULKLOAD` (a batch closes at the item that
/// passes it).
pub const BATCH_BYTES: usize = 1024 * 1024;

fn bulk_err(e: redis::RedisError, table: &str, generation: u64) -> StorageError {
    match e.code() {
        Some("DDBFENCE") => StorageError::Internal(format!("claim lost: the job record of {table} is not RUNNING under generation {generation}")),
        Some("DDBDUP") => StorageError::Validation("holds a primary key the target already has (the backup holds a key twice)".into()),
        _ => map_redis(e),
    }
}

impl BackupParts {
    /// The target's record, when `key` is a CREATING restore target.
    async fn target(&self, key: &RestoreTargetKey) -> Result<(TableRecord, String), StorageError> {
        match self.table(&key.account_id, &key.table_name).await? {
            Some((rec, v)) if rec.table_id == key.table_id && rec.desc.table_status == TableStatus::Creating => Ok((rec, v)),
            _ => Err(StorageError::TableNotFound(format!("{} is not a CREATING restore target with table id {}", key.table_name, key.table_id))),
        }
    }

    #[allow(clippy::too_many_arguments)]
    async fn send_batch(&self, jk: &str, prefix: &[u8], file: &BulkLoadFile, before: u64, batch: &[Vec<u8>], table: &str, generation: u64) -> Result<(), StorageError> {
        let mut pl = prefix.to_vec();
        p::put_varint(&mut pl, u64::from(file.file_index));
        p::put_varint(&mut pl, before);
        p::put_bool(&mut pl, file.reapplying);
        p::put_varint(&mut pl, batch.len() as u64);
        for b in batch {
            p::put_bytes(&mut pl, b);
        }
        let Some(sh) = self.shadow_of(jk) else {
            let _: (i64, i64) = self.client.query(redis::cmd("DDB.BULKLOAD").arg(jk).arg(pl)).await.map_err(|e| bulk_err(e, table, generation))?;
            return Ok(());
        };
        // Cluster layout: the batch is fenced by the shadow (same slot as the target table),
        // then the progress is written to the job record, fenced by the generation again. A crash
        // between the two leaves the record behind the data; resuming reapplies the batch with
        // `reapplying`, which skips the items already there.
        let (inserted, _skipped): (i64, i64) = self.client.query(redis::cmd("DDB.BULKLOAD").arg(&sh).arg(pl)).await.map_err(|e| bulk_err(e, table, generation))?;
        let (fi, ia, n) = (file.file_index.to_string(), (before + batch.len() as u64).to_string(), inserted.to_string());
        let mut tx = self.cat.tx();
        tx.cond(&format!("={generation}"), "HGET", &[jk, "gen"]);
        tx.cond("=RUNNING", "HGET", &[jk, "st"]);
        tx.hset(jk, &[("fi", fi.as_str()), ("ia", ia.as_str())]);
        tx.op("HINCRBY", &[jk, "cnt", n.as_str()]);
        match self.cat.run(tx).await {
            Ok(_) => Ok(()),
            Err(crate::cat::CatError::Cond(_)) => Err(StorageError::Internal(format!("claim lost: the job record of {table} is not RUNNING under generation {generation}"))),
            Err(e) => Err(crate::errors::map_cat(e)),
        }
    }

    async fn bulk_load_impl(&self, target: &RestoreTargetKey, claim: &dyn JobClaim, file: BulkLoadFile, mut items: BoxStream<'_, Result<Item, StorageError>>) -> Result<u64, StorageError> {
        let (rec, _) = self.target(target).await?;
        let schema = self.tables.schema(&rec)?;
        let generation = claim.generation();
        let jk = self.bk(&["rj", &target.table_id]);
        let mut prefix = Vec::new();
        p::put_schema(&mut prefix, &schema);
        p::put_bytes(&mut prefix, generation.to_string().as_bytes());
        let mut applied = 0u64;
        let mut batch: Vec<Vec<u8>> = Vec::with_capacity(BATCH_ITEMS);
        let mut bytes = 0usize;
        while let Some(it) = items.next().await {
            let enc = p::encode_item(&it?);
            bytes += enc.len();
            batch.push(enc);
            if batch.len() >= BATCH_ITEMS || bytes >= BATCH_BYTES {
                self.send_batch(&jk, &prefix, &file, file.start_at + applied, &batch, &target.table_name, generation).await?;
                applied += batch.len() as u64;
                batch.clear();
                bytes = 0;
            }
        }
        if !batch.is_empty() {
            self.send_batch(&jk, &prefix, &file, file.start_at + applied, &batch, &target.table_name, generation).await?;
            applied += batch.len() as u64;
        }
        Ok(applied)
    }

    async fn finish_impl(&self, target: &RestoreTargetKey, claim: &dyn JobClaim, _item_count: u64, _size_bytes: u64) -> Result<Finished, StorageError> {
        let not_matched = || {
            Finished::NotMatched(format!(
                "the job record of {} is not RUNNING under generation {}, or the table is not a CREATING restore target",
                target.table_name,
                claim.generation()
            ))
        };
        let Ok((mut rec, v)) = self.target(target).await else { return Ok(not_matched()) };
        let jk = self.bk(&["rj", &target.table_id]);
        let Some(j) = self.cat.get(&jk).await.map_err(map_cat)? else { return Ok(not_matched()) };
        let d: JobDoc = serde_json::from_str(j.get("d").map(String::as_str).unwrap_or("{}")).map_err(|e| StorageError::Internal(e.to_string()))?;
        rec.desc.table_status = TableStatus::Active;
        for g in rec.desc.global_secondary_indexes.iter_mut().flatten() {
            g.index_status = "ACTIVE".into();
        }
        crate::engine::vector::activate_with_table(&mut rec);
        if let Some(rs) = rec.desc.restore_summary.as_mut() {
            rs.restore_in_progress = false;
        }
        let g = format!("={}", claim.generation());
        let mut tx = self.cat.tx();
        tx.cond(&g, "HGET", &[jk.as_str(), "gen"]);
        tx.cond("=RUNNING", "HGET", &[jk.as_str(), "st"]);
        tx.version_is(&table_key(&self.cat, &target.account_id, &target.table_name), &v);
        self.tables.activate_ops(&mut tx, &rec);
        tx.hset(&jk, &[("st", JobStatus::Done.as_str()), ("ca", "$NOWMS"), ("v", "$VER")]);
        self.mirror_job(&mut tx, &jk, &[("st", JobStatus::Done.as_str())]);
        tx.zrem(&self.bk(&["u", &d.backup_id]), &target.table_id);
        match self.cat.run(tx).await {
            Ok(_) => Ok(Finished::Active),
            Err(CatError::Cond(_)) => Ok(not_matched()),
            Err(e) => Err(map_cat(e)),
        }
    }
}

impl RestoreEngine for BackupParts {
    fn bulk_load<'a>(&'a self, target: &'a RestoreTargetKey, claim: &'a dyn JobClaim, file: BulkLoadFile, items: BoxStream<'a, Result<Item, StorageError>>) -> BoxFuture<'a, Result<u64, StorageError>> {
        Box::pin(self.bulk_load_impl(target, claim, file, items))
    }

    fn finish_restore<'a>(&'a self, target: &'a RestoreTargetKey, claim: &'a dyn JobClaim, item_count: u64, size_bytes: u64) -> BoxFuture<'a, Result<Finished, StorageError>> {
        Box::pin(self.finish_impl(target, claim, item_count, size_bytes))
    }

    fn count_restore_target<'a>(&'a self, key: &'a RestoreTargetKey) -> BoxFuture<'a, Result<u64, StorageError>> {
        Box::pin(async move {
            self.target(key).await?;
            let r = self.cat.get(&self.bk(&["rj", &key.table_id])).await.map_err(map_cat)?;
            Ok(r.and_then(|r| r.get("cnt").and_then(|c| c.parse().ok())).unwrap_or(0))
        })
    }

    fn restore_target_ready<'a>(&'a self, key: &'a RestoreTargetKey) -> BoxFuture<'a, Result<bool, StorageError>> {
        Box::pin(async move {
            self.target(key).await?;
            Ok(self.cat.get(&self.bk(&["rj", &key.table_id])).await.map_err(map_cat)?.is_some())
        })
    }
}
