// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! [`BackupCatalog`], [`JobClaim`] and [`MaintenanceClaim`] on the catalog
//! substrate. Keys are in the module doc of `backup/`.
//!
//! A row is born owned: `claim_backup` is one `DDB.CX` conditioned on the
//! row's key not existing that writes the row with a fresh generation and
//! `hb = $NOWMS`. Every job write is conditioned on `gen`; a heartbeat whose
//! condition fails is [`Heartbeat::Lost`]. A takeover is conditioned on the
//! status, on the generation it read and on `hb <= now - stale` with `now`
//! from `TIME`, so two takers order and the second finds the first's
//! generation. Rows hold their immutable part as JSON in `d` and every field
//! a write changes as its own hash field, so a heartbeat is one `HSET`.
//!
//! Listings read the id sets in pages of [`PAGE`] with `DDB.CLIST` and
//! filter here: the catalog holds backups, not items, and every listing the
//! trait asks for filters on columns no single set orders by.

use std::time::Duration;

use extenddb_core::backup_format::BackupArn;
use extenddb_core::types::{CreateTableInput, RestoreSummary, TableStatus};
use extenddb_storage::backup_catalog::{
    BackupCatalog, BackupKey, BackupRow, BackupStatus, DeleteStart, ForgetRow, Heartbeat, JobClaim, JobRow, JobStatus, MaintenanceClaim,
    RestoreJobRow, RestoreKind, RestoreRegistered, RestoreRegistrationRow, RestoreTargetKey, StaleClock, StatusFields, StoreIdentity, StoreKind,
    StoreRootCount, TimeBounds, WriteOutcome, backup_in_use, backup_not_found, new_generation,
};
use extenddb_storage::error::StorageError;
use futures::future::BoxFuture;
use futures::stream::BoxStream;
use futures::StreamExt;
use serde::{Deserialize, Serialize};

use super::BackupParts;
use crate::cat::{CatError, Rec, Tx};
use crate::errors::map_cat;
use crate::meta::{table_id_key, table_key};

/// Members per `DDB.CLIST` page.
pub const PAGE: i64 = 500;

/// The immutable part of a backup row (`d`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RowDoc {
    pub backup_id: String,
    pub account_id: String,
    pub table_name: String,
    pub backup_arn: String,
    pub backup_name: String,
    pub created_at: f64,
}

/// The immutable part of a restore job record (`d`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobDoc {
    pub account_id: String,
    pub table_name: String,
    pub table_id: String,
    pub source_backup_arn: String,
    pub backup_id: String,
    pub kind: String,
    pub store: Option<(String, String, String)>,
}

fn ms_secs(ms: i64) -> f64 {
    ms as f64 / 1000.0
}
fn secs_ms(s: f64) -> i64 {
    (s * 1000.0).round() as i64
}
fn f_i64(r: &Rec, f: &str) -> Option<i64> {
    r.get(f).and_then(|v| v.parse().ok())
}
fn f_u64(r: &Rec, f: &str) -> u64 {
    r.get(f).and_then(|v| v.parse().ok()).unwrap_or(0)
}
fn internal(m: impl std::fmt::Display) -> StorageError {
    StorageError::Internal(m.to_string())
}

fn row_from(r: &Rec) -> Result<BackupRow, StorageError> {
    let d: RowDoc = serde_json::from_str(r.get("d").ok_or_else(|| internal("backup row has no d"))?).map_err(internal)?;
    let kind = r.get("sk").map(String::as_str).unwrap_or_default();
    Ok(BackupRow {
        backup_id: d.backup_id,
        account_id: d.account_id,
        table_name: d.table_name,
        backup_arn: d.backup_arn.clone(),
        backup_name: d.backup_name,
        status: BackupStatus::parse(r.get("st").map(String::as_str).unwrap_or_default())?,
        store: StoreIdentity {
            store_kind: StoreKind::parse(kind).ok_or_else(|| internal(format!("backup {} carries an unknown store kind {kind:?}", d.backup_arn)))?,
            store_root: r.get("sr").cloned().unwrap_or_default(),
            store_id: r.get("si").cloned().unwrap_or_default(),
        },
        size_bytes: f_i64(r, "sb").unwrap_or(0),
        item_count: f_i64(r, "ic").unwrap_or(0),
        created_at: d.created_at,
        completed_at: f_i64(r, "ca").map(ms_secs),
        failure_reason: r.get("fr").cloned(),
        source_table_details_json: r.get("src").map(|s| serde_json::from_str(s)).transpose().map_err(internal)?.unwrap_or(serde_json::Value::Null),
        owner_generation: f_u64(r, "gen"),
        heartbeat_at: f_i64(r, "hb").map_or(0.0, ms_secs),
    })
}

fn job_from(r: &Rec) -> Result<RestoreJobRow, StorageError> {
    let d: JobDoc = serde_json::from_str(r.get("d").ok_or_else(|| internal("restore job has no d"))?).map_err(internal)?;
    let store = match &d.store {
        Some((k, root, id)) => Some(StoreIdentity {
            store_kind: StoreKind::parse(k).ok_or_else(|| internal(format!("restore job carries an unknown store kind {k:?}")))?,
            store_root: root.clone(),
            store_id: id.clone(),
        }),
        None => None,
    };
    Ok(RestoreJobRow {
        target: RestoreTargetKey { account_id: d.account_id, table_name: d.table_name, table_id: d.table_id },
        source_backup_arn: d.source_backup_arn,
        kind: RestoreKind::parse(&d.kind)?,
        status: JobStatus::parse(r.get("st").map(String::as_str).unwrap_or_default())?,
        owner_generation: f_u64(r, "gen"),
        heartbeat_at: f_i64(r, "hb").map_or(0.0, ms_secs),
        store,
        spool_host: r.get("sp").cloned(),
        file_index: r.get("fi").and_then(|v| v.parse().ok()),
        items_applied: r.get("ia").and_then(|v| v.parse().ok()),
        failure_reason: r.get("fr").cloned(),
        completed_at: f_i64(r, "ca").map(ms_secs),
    })
}

fn sort_rows(v: &mut [BackupRow]) {
    v.sort_by(|a, b| a.created_at.total_cmp(&b.created_at).then_with(|| a.backup_arn.as_bytes().cmp(b.backup_arn.as_bytes())));
}

fn stream_of<'a, T: Send + 'a>(r: Result<Vec<T>, StorageError>) -> BoxStream<'a, Result<T, StorageError>> {
    match r {
        Ok(v) => Box::pin(futures::stream::iter(v.into_iter().map(Ok))),
        Err(e) => Box::pin(futures::stream::iter(std::iter::once(Err(e)))),
    }
}

/// Outcome of a conditional write: applied, a condition failed, or an error.
enum Wrote {
    Yes,
    Cond(usize),
}

impl BackupParts {
    fn row_key(&self, id: &str) -> String {
        self.bk(&["r", id])
    }
    fn job_key(&self, table_id: &str) -> String {
        self.bk(&["rj", table_id])
    }

    async fn run(&self, tx: Tx) -> Result<Wrote, StorageError> {
        match self.cat.run(tx).await {
            Ok(_) => Ok(Wrote::Yes),
            Err(CatError::Cond(i)) => Ok(Wrote::Cond(i)),
            Err(e) => Err(map_cat(e)),
        }
    }

    async fn get(&self, key: &str) -> Result<Option<Rec>, StorageError> {
        self.cat.get(key).await.map_err(map_cat)
    }

    /// Every record listed in `zkey`, in member order.
    async fn list_all(&self, zkey: &str, rec_prefix: &str) -> Result<Vec<Rec>, StorageError> {
        let mut out = Vec::new();
        let mut min = "-".to_owned();
        loop {
            let page = self.cat.list(zkey, rec_prefix, &min, "+", PAGE).await.map_err(map_cat)?;
            let n = page.len();
            if let Some((m, _)) = page.last() {
                min = format!("({m}");
            }
            out.extend(page.into_iter().map(|(_, r)| r).filter(|r| !r.is_empty()));
            if (n as i64) < PAGE {
                return Ok(out);
            }
        }
    }

    async fn all_rows(&self) -> Result<Vec<BackupRow>, StorageError> {
        let v = self.list_all(&self.bk(&["ids"]), &self.bk(&["r", ""])).await?;
        let mut rows = v.iter().map(row_from).collect::<Result<Vec<_>, _>>()?;
        sort_rows(&mut rows);
        Ok(rows)
    }

    async fn all_jobs(&self) -> Result<Vec<RestoreJobRow>, StorageError> {
        let v = self.list_all(&self.bk(&["rjs"]), &self.bk(&["rj", ""])).await?;
        v.iter().map(job_from).collect()
    }

    /// The row of `key`, when its account and ARN match.
    async fn row_of(&self, key: &BackupKey) -> Result<Option<(BackupRow, Rec)>, StorageError> {
        let Some(r) = self.get(&self.row_key(&key.backup_id)).await? else { return Ok(None) };
        let row = row_from(&r)?;
        Ok((row.account_id == key.account_id && row.backup_arn == key.backup_arn).then_some((row, r)))
    }

    /// The name of a CREATING restore target reading backup `id`.
    async fn in_use_by(&self, id: &str) -> Result<Option<String>, StorageError> {
        for tid in self.cat.members(&self.bk(&["u", id])).await.map_err(map_cat)? {
            let Some(t) = self.get(&table_id_key(&self.cat, &tid)).await? else { continue };
            let (Some(a), Some(n)) = (t.get("a"), t.get("n")) else { continue };
            if let Some((rec, _)) = self.table(a, n).await?
                && rec.table_id == tid
                && rec.desc.table_status == TableStatus::Creating
            {
                return Ok(Some(n.clone()));
            }
        }
        Ok(None)
    }

    fn row_ops(&self, tx: &mut Tx, row: &BackupRow, generation: u64) {
        let key = self.row_key(&row.backup_id);
        let d = RowDoc {
            backup_id: row.backup_id.clone(),
            account_id: row.account_id.clone(),
            table_name: row.table_name.clone(),
            backup_arn: row.backup_arn.clone(),
            backup_name: row.backup_name.clone(),
            created_at: row.created_at,
        };
        let dj = serde_json::to_string(&d).unwrap_or_default();
        let src = row.source_table_details_json.to_string();
        let (g, sb, ic) = (generation.to_string(), row.size_bytes.to_string(), row.item_count.to_string());
        tx.hset(
            &key,
            &[
                ("d", dj.as_str()),
                ("v", "$VER"),
                ("st", row.status.as_str()),
                ("gen", g.as_str()),
                ("hb", "$NOWMS"),
                ("sk", row.store.store_kind.as_str()),
                ("sr", row.store.store_root.as_str()),
                ("si", row.store.store_id.as_str()),
                ("sb", sb.as_str()),
                ("ic", ic.as_str()),
                ("src", src.as_str()),
            ],
        );
        if let Some(fr) = &row.failure_reason {
            tx.hset(&key, &[("fr", fr.as_str())]);
        }
        tx.zadd(&self.bk(&["ids"]), &row.backup_id);
        tx.zadd(&self.bk(&["a", &row.account_id]), &row.backup_id);
    }

    fn remove_row_ops(&self, tx: &mut Tx, row: &BackupRow) {
        tx.del(&self.row_key(&row.backup_id));
        tx.zrem(&self.bk(&["ids"]), &row.backup_id);
        tx.zrem(&self.bk(&["a", &row.account_id]), &row.backup_id);
    }

    async fn claim_restore_impl(&self, account_id: &str, input: CreateTableInput, reg: &RestoreRegistrationRow) -> Result<RestoreRegistered, StorageError> {
        let arn = &reg.backup.backup_arn;
        let id = &reg.backup.backup_id;
        match self.row_of(&reg.backup).await? {
            Some((row, _)) if row.status == BackupStatus::Available => {}
            _ => return Err(backup_not_found(arn)),
        }
        let (mut rec, create) = self.tables.plan_restore_target(account_id, input).await?;
        rec.desc.restore_summary = Some(RestoreSummary {
            source_backup_arn: Some(arn.clone()),
            source_table_arn: Some(reg.source_table_arn.clone()),
            restore_date_time: reg.restore_date_time,
            restore_in_progress: true,
        });
        let tkey = table_key(&self.cat, account_id, &rec.table_name);
        let jk = self.job_key(&rec.table_id);
        let ukey = self.bk(&["u", id]);
        // Conditions in the order the refusals rank: the backup AVAILABLE
        // (0), not in use (1), then the engine's "name is free" (2).
        let mut tx = self.cat.tx();
        tx.cond("=AVAILABLE", "HGET", &[self.row_key(id).as_str(), "st"]);
        tx.zempty(&ukey);
        tx.absorb(create);
        // The engine's write stored the record without the summary.
        tx.put_json(&tkey, &rec);
        let d = JobDoc {
            account_id: account_id.to_owned(),
            table_name: rec.table_name.clone(),
            table_id: rec.table_id.clone(),
            source_backup_arn: arn.clone(),
            backup_id: id.clone(),
            kind: RestoreKind::Manifest.as_str().to_owned(),
            store: Some((reg.store.store_kind.as_str().to_owned(), reg.store.store_root.clone(), reg.store.store_id.clone())),
        };
        let dj = serde_json::to_string(&d).unwrap_or_default();
        let g = reg.owner_generation.to_string();
        tx.del(&jk);
        tx.hset(&jk, &[("d", dj.as_str()), ("v", "$VER"), ("st", JobStatus::Running.as_str()), ("gen", g.as_str()), ("hb", "$NOWMS"), ("cnt", "0")]);
        if let Some(sh) = self.shadow_of(&jk) {
            tx.del(&sh);
        }
        self.mirror_job(&mut tx, &jk, &[("st", JobStatus::Running.as_str()), ("gen", g.as_str())]);
        if let Some(sp) = &reg.spool_host {
            tx.hset(&jk, &[("sp", sp.as_str())]);
        }
        tx.zadd(&self.bk(&["rjs"]), &rec.table_id);
        tx.zadd(&ukey, &rec.table_id);
        match self.run(tx).await? {
            Wrote::Yes => {}
            Wrote::Cond(0) => return Err(backup_not_found(arn)),
            Wrote::Cond(1) => {
                let name = self.in_use_by(id).await?.unwrap_or_default();
                return Err(backup_in_use(&name, arn));
            }
            Wrote::Cond(_) => {
                let name = rec.table_name.clone();
                return Err(match self.table(account_id, &name).await? {
                    Some((t, _)) if t.desc.table_status == TableStatus::Creating && t.desc.restore_summary.is_some() => StorageError::TableBeingRestored {
                        table_name: name,
                        backup_arn: t.desc.restore_summary.and_then(|s| s.source_backup_arn).unwrap_or_default(),
                    },
                    _ => StorageError::TableAlreadyExists(name),
                });
            }
        }
        let desc = self.tables.describe(&rec).await?;
        let claim = HashClaim { parts: self.clone(), key: jk, generation: reg.owner_generation, restore: true };
        Ok((desc, Box::new(claim)))
    }

    async fn remove_target(&self, key: &RestoreTargetKey) -> Result<bool, StorageError> {
        let Some((rec, v)) = self.table(&key.account_id, &key.table_name).await? else { return Ok(false) };
        if rec.table_id != key.table_id || rec.desc.table_status != TableStatus::Creating {
            return Ok(false);
        }
        let jk = self.job_key(&key.table_id);
        let Some(j) = self.get(&jk).await? else { return Ok(false) };
        let job = job_from(&j)?;
        let d: JobDoc = serde_json::from_str(j.get("d").map(String::as_str).unwrap_or("{}")).map_err(internal)?;
        let _ = job;
        let mut tx = self.cat.tx();
        tx.version_is(&table_key(&self.cat, &key.account_id, &key.table_name), &v);
        tx.exists(&jk);
        self.tables.remove_ops(&mut tx, &rec);
        tx.del(&jk);
        tx.zrem(&self.bk(&["rjs"]), &key.table_id);
        tx.zrem(&self.bk(&["u", &d.backup_id]), &key.table_id);
        match self.run(tx).await? {
            Wrote::Yes => {
                self.tables.removed();
                Ok(true)
            }
            Wrote::Cond(_) => Ok(false),
        }
    }
}

/// A job's claim on a backup row or a restore job record.
pub struct HashClaim {
    pub(crate) parts: BackupParts,
    pub(crate) key: String,
    pub(crate) generation: u64,
    /// A restore job record (ignores the row-only status fields).
    pub(crate) restore: bool,
}

impl JobClaim for HashClaim {
    fn generation(&self) -> u64 {
        self.generation
    }

    fn heartbeat(&self) -> BoxFuture<'_, Result<Heartbeat, StorageError>> {
        Box::pin(async move {
            let g = format!("={}", self.generation);
            let mut tx = self.parts.cat.tx();
            tx.cond(&g, "HGET", &[self.key.as_str(), "gen"]);
            tx.hset(&self.key, &[("hb", "$NOWMS")]);
            Ok(match self.parts.run(tx).await? {
                Wrote::Yes => Heartbeat::Confirmed,
                Wrote::Cond(_) => Heartbeat::Lost,
            })
        })
    }

    fn set_status<'a>(&'a self, from: JobStatus, to: JobStatus, fields: &'a StatusFields) -> BoxFuture<'a, Result<WriteOutcome, StorageError>> {
        Box::pin(async move {
            let g = format!("={}", self.generation);
            let f = format!("={}", from.as_str());
            let mut tx = self.parts.cat.tx();
            tx.cond(&g, "HGET", &[self.key.as_str(), "gen"]);
            tx.cond(&f, "HGET", &[self.key.as_str(), "st"]);
            tx.hset(&self.key, &[("st", to.as_str()), ("v", "$VER")]);
            if self.restore {
                self.parts.mirror_job(&mut tx, &self.key, &[("st", to.as_str())]);
            }
            if !self.restore {
                if let Some(n) = fields.size_bytes {
                    tx.hset(&self.key, &[("sb", n.to_string().as_str())]);
                }
                if let Some(n) = fields.item_count {
                    tx.hset(&self.key, &[("ic", n.to_string().as_str())]);
                }
                if let Some(s) = &fields.source_table_details_json {
                    tx.hset(&self.key, &[("src", s.to_string().as_str())]);
                }
            }
            if let Some(r) = &fields.failure_reason {
                tx.hset(&self.key, &[("fr", r.as_str())]);
            }
            if fields.completed {
                tx.hset(&self.key, &[("ca", "$NOWMS")]);
            }
            match self.parts.cat.run(tx).await {
                Ok(_) => Ok(WriteOutcome::Matched),
                Err(CatError::Cond(_)) => Ok(WriteOutcome::NotMatched),
                Err(e) => match map_cat(e) {
                    StorageError::Transient(_) => Ok(WriteOutcome::Unknown),
                    e => Err(e),
                },
            }
        })
    }

    fn read(&self) -> BoxFuture<'_, Result<JobRow, StorageError>> {
        Box::pin(async move {
            let r = self.parts.get(&self.key).await?.ok_or_else(|| internal(format!("job record {} is gone", self.key)))?;
            Ok(JobRow {
                status: JobStatus::parse(r.get("st").map(String::as_str).unwrap_or_default())?,
                owner_generation: f_u64(&r, "gen"),
                heartbeat_at: f_i64(&r, "hb").map_or(0.0, ms_secs),
                failure_reason: r.get("fr").cloned(),
            })
        })
    }
}

/// The holder's handle on `bk:m`.
pub struct MaintClaim {
    parts: BackupParts,
    generation: u64,
}

impl MaintenanceClaim for MaintClaim {
    fn generation(&self) -> u64 {
        self.generation
    }
    fn heartbeat(&self) -> BoxFuture<'_, Result<Heartbeat, StorageError>> {
        Box::pin(async move {
            let key = self.parts.bk(&["m"]);
            let g = format!("={}", self.generation);
            let mut tx = self.parts.cat.tx();
            tx.cond(&g, "HGET", &[key.as_str(), "gen"]);
            tx.hset(&key, &[("hb", "$NOWMS")]);
            Ok(match self.parts.run(tx).await? {
                Wrote::Yes => Heartbeat::Confirmed,
                Wrote::Cond(_) => Heartbeat::Lost,
            })
        })
    }
    fn release(&self) -> BoxFuture<'_, Result<(), StorageError>> {
        Box::pin(async move {
            let key = self.parts.bk(&["m"]);
            let g = format!("={}", self.generation);
            let mut tx = self.parts.cat.tx();
            tx.cond(&g, "HGET", &[key.as_str(), "gen"]);
            tx.del(&key);
            self.parts.run(tx).await?;
            Ok(())
        })
    }
}

impl BackupCatalog for BackupParts {
    fn catalog_id(&self) -> BoxFuture<'_, Result<String, StorageError>> {
        Box::pin(async move {
            let key = self.bk(&["cid"]);
            if let Some(id) = self.get(&key).await?.and_then(|r| r.get("id").cloned()) {
                return Ok(id);
            }
            let id = uuid::Uuid::new_v4().to_string();
            let mut tx = self.cat.tx();
            tx.op("HSETNX", &[key.as_str(), "id", id.as_str()]);
            self.run(tx).await?;
            self.get(&key).await?.and_then(|r| r.get("id").cloned()).ok_or_else(|| internal("catalog id not written"))
        })
    }

    fn claim_backup<'a>(&'a self, row: &'a BackupRow) -> BoxFuture<'a, Result<Box<dyn JobClaim>, StorageError>> {
        Box::pin(async move {
            let generation = new_generation();
            let key = self.row_key(&row.backup_id);
            let mut tx = self.cat.tx();
            tx.not_exists(&key);
            let mut r = row.clone();
            r.status = BackupStatus::Creating;
            self.row_ops(&mut tx, &r, generation);
            match self.run(tx).await? {
                Wrote::Yes => Ok(Box::new(HashClaim { parts: self.clone(), key, generation, restore: false }) as Box<dyn JobClaim>),
                Wrote::Cond(_) => Err(StorageError::AlreadyExists(format!("backup {} already exists", row.backup_arn))),
            }
        })
    }

    fn insert_backup_row<'a>(&'a self, row: &'a BackupRow) -> BoxFuture<'a, Result<bool, StorageError>> {
        Box::pin(async move {
            let key = self.row_key(&row.backup_id);
            let mut tx = self.cat.tx();
            tx.not_exists(&key);
            self.row_ops(&mut tx, row, extenddb_storage::backup_catalog::UNOWNED_GENERATION);
            tx.hset(&key, &[("ca", "$NOWMS")]);
            Ok(matches!(self.run(tx).await?, Wrote::Yes))
        })
    }

    fn list_backup_rows<'a>(&'a self, status: Option<BackupStatus>, store: &'a StoreIdentity) -> BoxStream<'a, Result<BackupRow, StorageError>> {
        Box::pin(futures::stream::once(async move {
            self.all_rows().await.map(|v| v.into_iter().filter(|r| &r.store == store && status.is_none_or(|s| r.status == s)).collect::<Vec<_>>())
        }).flat_map(stream_of))
    }

    fn list_backup_rows_by_root<'a>(&'a self, store_kind: StoreKind, store_root: &'a str, status: Option<BackupStatus>) -> BoxStream<'a, Result<BackupRow, StorageError>> {
        Box::pin(futures::stream::once(async move {
            self.all_rows().await.map(|v| {
                v.into_iter()
                    .filter(|r| r.store.store_kind == store_kind && r.store.store_root == store_root && status.is_none_or(|s| r.status == s))
                    .collect::<Vec<_>>()
            })
        }).flat_map(stream_of))
    }

    fn newest_available_backup_row<'a>(&'a self, store: &'a StoreIdentity) -> BoxFuture<'a, Result<Option<BackupRow>, StorageError>> {
        Box::pin(async move { Ok(self.all_rows().await?.into_iter().rfind(|r| &r.store == store && r.status == BackupStatus::Available)) })
    }

    fn list_account_backup_rows<'a>(&'a self, account_id: &'a str, table_name: Option<&'a str>, bounds: &'a TimeBounds) -> BoxStream<'a, Result<BackupRow, StorageError>> {
        Box::pin(futures::stream::once(async move {
            let v = self.list_all(&self.bk(&["a", account_id]), &self.bk(&["r", ""])).await?;
            let mut rows = v.iter().map(row_from).collect::<Result<Vec<_>, _>>()?;
            rows.retain(|r| r.account_id == account_id && table_name.is_none_or(|t| r.table_name == t) && bounds.contains(r.created_at));
            sort_rows(&mut rows);
            Ok(rows)
        }).flat_map(stream_of))
    }

    fn read_backup_row<'a>(&'a self, arn: &'a BackupArn) -> BoxFuture<'a, Result<Option<BackupRow>, StorageError>> {
        Box::pin(async move {
            let Some(r) = self.get(&self.row_key(arn.backup_id())).await? else { return Ok(None) };
            let row = row_from(&r)?;
            Ok((row.account_id == arn.account_id() && row.table_name == arn.table_name() && row.backup_arn == arn.to_arn_string()).then_some(row))
        })
    }

    fn row_holding_backup_id<'a>(&'a self, backup_id: &'a str) -> BoxFuture<'a, Result<Option<BackupRow>, StorageError>> {
        Box::pin(async move { self.get(&self.row_key(backup_id)).await?.as_ref().map(row_from).transpose() })
    }

    fn start_backup_delete<'a>(&'a self, key: &'a BackupKey) -> BoxFuture<'a, Result<DeleteStart, StorageError>> {
        Box::pin(async move {
            let Some((row, _)) = self.row_of(key).await? else { return Err(backup_not_found(&key.backup_arn)) };
            if row.status != BackupStatus::Available {
                return Ok(DeleteStart::Status(row.status));
            }
            let rk = self.row_key(&key.backup_id);
            let mut tx = self.cat.tx();
            tx.cond("=AVAILABLE", "HGET", &[rk.as_str(), "st"]);
            tx.zempty(&self.bk(&["u", &key.backup_id]));
            tx.hset(&rk, &[("st", BackupStatus::Deleting.as_str()), ("v", "$VER")]);
            match self.run(tx).await? {
                Wrote::Yes => Ok(DeleteStart::Deleting),
                Wrote::Cond(1) => Ok(DeleteStart::InUse(self.in_use_by(&key.backup_id).await?.unwrap_or_default())),
                Wrote::Cond(_) => match self.row_of(key).await? {
                    Some((r, _)) => Ok(DeleteStart::Status(r.status)),
                    None => Err(backup_not_found(&key.backup_arn)),
                },
            }
        })
    }

    fn set_backup_deleted<'a>(&'a self, key: &'a BackupKey) -> BoxFuture<'a, Result<bool, StorageError>> {
        Box::pin(async move {
            if self.row_of(key).await?.is_none() {
                return Ok(false);
            }
            let rk = self.row_key(&key.backup_id);
            let mut tx = self.cat.tx();
            tx.cond("=DELETING", "HGET", &[rk.as_str(), "st"]);
            tx.hset(&rk, &[("st", BackupStatus::Deleted.as_str()), ("ca", "$NOWMS"), ("v", "$VER")]);
            Ok(matches!(self.run(tx).await?, Wrote::Yes))
        })
    }

    fn remove_backup_row<'a>(&'a self, key: &'a BackupKey, store_kind: StoreKind, store_root: &'a str) -> BoxFuture<'a, Result<bool, StorageError>> {
        Box::pin(async move {
            let Some((row, r)) = self.row_of(key).await? else { return Ok(false) };
            if !matches!(row.status, BackupStatus::Deleted | BackupStatus::Failed) || row.store.store_kind != store_kind || row.store.store_root != store_root {
                return Ok(false);
            }
            let rk = self.row_key(&key.backup_id);
            let mut tx = self.cat.tx();
            tx.version_is(&rk, r.get("v").map(String::as_str).unwrap_or_default());
            self.remove_row_ops(&mut tx, &row);
            Ok(matches!(self.run(tx).await?, Wrote::Yes))
        })
    }

    fn forget_available_backup_row<'a>(&'a self, key: &'a BackupKey) -> BoxFuture<'a, Result<ForgetRow, StorageError>> {
        Box::pin(async move {
            let Some((row, _)) = self.row_of(key).await? else { return Err(backup_not_found(&key.backup_arn)) };
            if row.status != BackupStatus::Available {
                return Ok(ForgetRow::Status(row.status));
            }
            let rk = self.row_key(&key.backup_id);
            let mut tx = self.cat.tx();
            tx.cond("=AVAILABLE", "HGET", &[rk.as_str(), "st"]);
            tx.zempty(&self.bk(&["u", &key.backup_id]));
            self.remove_row_ops(&mut tx, &row);
            match self.run(tx).await? {
                Wrote::Yes => Ok(ForgetRow::Removed),
                Wrote::Cond(1) => Ok(ForgetRow::InUse(self.in_use_by(&key.backup_id).await?.unwrap_or_default())),
                Wrote::Cond(_) => match self.row_of(key).await? {
                    Some((r, _)) => Ok(ForgetRow::Status(r.status)),
                    None => Err(backup_not_found(&key.backup_arn)),
                },
            }
        })
    }

    fn rewrite_store<'a>(&'a self, from_kind: StoreKind, from_root: &'a str, keys: &'a [BackupKey], to: &'a StoreIdentity) -> BoxFuture<'a, Result<u64, StorageError>> {
        Box::pin(async move {
            let mut n = 0;
            for key in keys {
                let Some((row, r)) = self.row_of(key).await? else { continue };
                if row.store.store_kind != from_kind || row.store.store_root != from_root || row.status == BackupStatus::Creating {
                    continue;
                }
                let rk = self.row_key(&key.backup_id);
                let mut tx = self.cat.tx();
                tx.version_is(&rk, r.get("v").map(String::as_str).unwrap_or_default());
                tx.hset(&rk, &[("sk", to.store_kind.as_str()), ("sr", to.store_root.as_str()), ("si", to.store_id.as_str()), ("v", "$VER")]);
                if matches!(self.run(tx).await?, Wrote::Yes) {
                    n += 1;
                }
            }
            Ok(n)
        })
    }

    fn remove_dead_creating_backup_row<'a>(&'a self, key: &'a BackupKey, stale_after: Duration) -> BoxFuture<'a, Result<bool, StorageError>> {
        Box::pin(async move {
            let Some((row, _)) = self.row_of(key).await? else { return Ok(false) };
            if row.status != BackupStatus::Creating {
                return Ok(false);
            }
            let cutoff = format!("<={}", self.server_ms().await? - stale_after.as_millis() as i64);
            let rk = self.row_key(&key.backup_id);
            let mut tx = self.cat.tx();
            tx.cond("=CREATING", "HGET", &[rk.as_str(), "st"]);
            tx.cond(&cutoff, "HGET", &[rk.as_str(), "hb"]);
            self.remove_row_ops(&mut tx, &row);
            Ok(matches!(self.run(tx).await?, Wrote::Yes))
        })
    }

    fn claim_dead_backup<'a>(&'a self, key: &'a BackupKey, stale_after: Duration) -> BoxFuture<'a, Result<Option<Box<dyn JobClaim>>, StorageError>> {
        Box::pin(async move {
            let Some((row, _)) = self.row_of(key).await? else { return Ok(None) };
            if row.status != BackupStatus::Creating {
                return Ok(None);
            }
            let cutoff = format!("<={}", self.server_ms().await? - stale_after.as_millis() as i64);
            let generation = new_generation();
            let rk = self.row_key(&key.backup_id);
            let (old, new) = (format!("={}", row.owner_generation), generation.to_string());
            let mut tx = self.cat.tx();
            tx.cond("=CREATING", "HGET", &[rk.as_str(), "st"]);
            tx.cond(&old, "HGET", &[rk.as_str(), "gen"]);
            tx.cond(&cutoff, "HGET", &[rk.as_str(), "hb"]);
            tx.hset(&rk, &[("gen", new.as_str())]);
            Ok(match self.run(tx).await? {
                Wrote::Yes => Some(Box::new(HashClaim { parts: self.clone(), key: rk, generation, restore: false }) as Box<dyn JobClaim>),
                Wrote::Cond(_) => None,
            })
        })
    }

    fn list_backup_rows_older_than<'a>(&'a self, status: BackupStatus, store: &'a StoreIdentity, clock: StaleClock, age: Duration) -> BoxStream<'a, Result<BackupRow, StorageError>> {
        Box::pin(futures::stream::once(async move {
            let cutoff = ms_secs(self.server_ms().await? - age.as_millis() as i64);
            Ok(self
                .all_rows()
                .await?
                .into_iter()
                .filter(|r| {
                    &r.store == store
                        && r.status == status
                        && match clock {
                            StaleClock::Heartbeat => r.heartbeat_at <= cutoff,
                            StaleClock::Completed => r.completed_at.is_some_and(|c| c <= cutoff),
                        }
                })
                .collect::<Vec<_>>())
        }).flat_map(stream_of))
    }

    fn backup_in_use<'a>(&'a self, key: &'a BackupKey) -> BoxFuture<'a, Result<Option<String>, StorageError>> {
        Box::pin(async move { self.in_use_by(&key.backup_id).await })
    }

    fn remove_restore_target<'a>(&'a self, key: &'a RestoreTargetKey) -> BoxFuture<'a, Result<bool, StorageError>> {
        Box::pin(self.remove_target(key))
    }

    fn list_dead_restore_jobs(&self, stale_after: Duration) -> BoxFuture<'_, Result<Vec<RestoreJobRow>, StorageError>> {
        Box::pin(async move {
            let cutoff = ms_secs(self.server_ms().await? - stale_after.as_millis() as i64);
            let mut out = Vec::new();
            for j in self.all_jobs().await? {
                match j.status {
                    JobStatus::Running if j.heartbeat_at <= cutoff => out.push(j),
                    JobStatus::Failed if j.completed_at.unwrap_or(j.heartbeat_at) <= cutoff => {
                        if let Some((rec, _)) = self.table(&j.target.account_id, &j.target.table_name).await?
                            && rec.table_id == j.target.table_id
                            && rec.desc.table_status == TableStatus::Creating
                        {
                            out.push(j);
                        }
                    }
                    _ => {}
                }
            }
            Ok(out)
        })
    }

    fn list_running_restore_jobs(&self) -> BoxFuture<'_, Result<Vec<RestoreJobRow>, StorageError>> {
        Box::pin(async move { Ok(self.all_jobs().await?.into_iter().filter(|j| j.status == JobStatus::Running).collect()) })
    }

    fn fail_restore_job<'a>(&'a self, key: &'a RestoreTargetKey, owner_generation: u64, heartbeat_at: f64, reason: &'a str) -> BoxFuture<'a, Result<bool, StorageError>> {
        Box::pin(async move {
            let jk = self.job_key(&key.table_id);
            let (g, hb, new) = (format!("={owner_generation}"), format!("={}", secs_ms(heartbeat_at)), new_generation().to_string());
            let mut tx = self.cat.tx();
            tx.cond("=RUNNING", "HGET", &[jk.as_str(), "st"]);
            tx.cond(&g, "HGET", &[jk.as_str(), "gen"]);
            tx.cond(&hb, "HGET", &[jk.as_str(), "hb"]);
            tx.hset(&jk, &[("st", JobStatus::Failed.as_str()), ("fr", reason), ("gen", new.as_str()), ("ca", "$NOWMS"), ("v", "$VER")]);
            self.mirror_job(&mut tx, &jk, &[("st", JobStatus::Failed.as_str()), ("gen", new.as_str())]);
            Ok(matches!(self.run(tx).await?, Wrote::Yes))
        })
    }

    fn claim_restore<'a>(&'a self, account_id: &'a str, input: CreateTableInput, registration: &'a RestoreRegistrationRow) -> BoxFuture<'a, Result<RestoreRegistered, StorageError>> {
        Box::pin(async move {
            self.claim_restore_impl(account_id, input, registration).await
        })
    }

    fn claim_restore_dead<'a>(&'a self, key: &'a RestoreTargetKey, stale_after: Duration, spool_host: Option<&'a str>) -> BoxFuture<'a, Result<Option<Box<dyn JobClaim>>, StorageError>> {
        Box::pin(async move {
            let jk = self.job_key(&key.table_id);
            let Some(r) = self.get(&jk).await? else { return Ok(None) };
            let j = job_from(&r)?;
            if j.status != JobStatus::Running || j.kind != RestoreKind::Manifest || j.target != *key {
                return Ok(None);
            }
            let cutoff = format!("<={}", self.server_ms().await? - stale_after.as_millis() as i64);
            let generation = new_generation();
            let (old, new) = (format!("={}", j.owner_generation), generation.to_string());
            let mut tx = self.cat.tx();
            tx.cond("=RUNNING", "HGET", &[jk.as_str(), "st"]);
            tx.cond(&old, "HGET", &[jk.as_str(), "gen"]);
            tx.cond(&cutoff, "HGET", &[jk.as_str(), "hb"]);
            tx.hset(&jk, &[("gen", new.as_str()), ("hb", "$NOWMS")]);
            self.mirror_job(&mut tx, &jk, &[("gen", new.as_str())]);
            match spool_host {
                Some(h) => tx.hset(&jk, &[("sp", h)]),
                None => tx.op("HDEL", &[jk.as_str(), "sp"]),
            };
            Ok(match self.run(tx).await? {
                Wrote::Yes => Some(Box::new(HashClaim { parts: self.clone(), key: jk, generation, restore: true }) as Box<dyn JobClaim>),
                Wrote::Cond(_) => None,
            })
        })
    }

    fn read_restore_job<'a>(&'a self, key: &'a RestoreTargetKey) -> BoxFuture<'a, Result<Option<RestoreJobRow>, StorageError>> {
        Box::pin(async move {
            let Some(r) = self.get(&self.job_key(&key.table_id)).await? else { return Ok(None) };
            let j = job_from(&r)?;
            Ok((j.target == *key).then_some(j))
        })
    }

    fn list_restore_jobs<'a>(&'a self, status: Option<JobStatus>) -> BoxFuture<'a, Result<Vec<RestoreJobRow>, StorageError>> {
        Box::pin(async move { Ok(self.all_jobs().await?.into_iter().filter(|j| status.is_none_or(|s| j.status == s)).collect()) })
    }

    fn read_store_ids<'a>(&'a self, store_kind: StoreKind, store_root: &'a str) -> BoxFuture<'a, Result<Vec<String>, StorageError>> {
        Box::pin(async move {
            let mut ids: Vec<String> = self
                .all_rows()
                .await?
                .into_iter()
                .filter(|r| r.store.store_kind == store_kind && r.store.store_root == store_root)
                .map(|r| r.store.store_id)
                .collect();
            ids.sort();
            ids.dedup();
            Ok(ids)
        })
    }

    fn summarize_store_roots(&self) -> BoxFuture<'_, Result<Vec<StoreRootCount>, StorageError>> {
        Box::pin(async move { Ok(StoreRootCount::tally(self.all_rows().await?.into_iter().map(|r| (r.store, r.status)))) })
    }

    fn maintenance_claim<'a>(&'a self, holder: &'a str, stale_after: Duration) -> BoxFuture<'a, Result<Box<dyn MaintenanceClaim>, StorageError>> {
        Box::pin(async move {
            let key = self.bk(&["m"]);
            let generation = new_generation();
            let g = generation.to_string();
            let fields = [("gen", g.as_str()), ("hb", "$NOWMS"), ("holder", holder)];
            let mut tx = self.cat.tx();
            tx.not_exists(&key);
            tx.hset(&key, &fields);
            if let Wrote::Cond(_) = self.run(tx).await? {
                let cutoff = format!("<={}", self.server_ms().await? - stale_after.as_millis() as i64);
                let mut tx = self.cat.tx();
                tx.cond(&cutoff, "HGET", &[key.as_str(), "hb"]);
                tx.del(&key);
                tx.hset(&key, &fields);
                if let Wrote::Cond(_) = self.run(tx).await? {
                    let who = self.get(&key).await?.and_then(|r| r.get("holder").cloned()).unwrap_or_default();
                    return Err(StorageError::AlreadyExists(format!("the backup maintenance claim is held by {who}")));
                }
            }
            Ok(Box::new(MaintClaim { parts: self.clone(), generation }) as Box<dyn MaintenanceClaim>)
        })
    }

    fn check_maintenance_claim(&self, stale_after: Duration) -> BoxFuture<'_, Result<bool, StorageError>> {
        Box::pin(async move {
            let Some(hb) = self.get(&self.bk(&["m"])).await?.and_then(|r| f_i64(&r, "hb")) else { return Ok(false) };
            Ok(self.server_ms().await? - hb < stale_after.as_millis() as i64)
        })
    }
}
