// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! WorkerStore and the background task.
//!
//! One task per server ([`NativeHooks::spawn_workers`]) does every piece of
//! deferred work, each step bounded:
//! * `tbljob` tables: the CREATING -> ACTIVE and DELETING -> removed
//!   transitions (`control_plane_delay_seconds`), and GSI backfills: one
//!   `DDB.BFSTEP` of [`BACKFILL_BATCH`] items per CREATING GSI per pass, the
//!   cursor saved in the record, ACTIVE when the walk ends (RFC-0003 2.4).
//! * `drops`: data of deleted tables and GSIs, [`DROP_BATCH`] entries per
//!   `DDB.DROPSTEP`.
//! * TTL sweep every `XV_TTL_SWEEP_SECS` (default 60, storage-sqlite's
//!   interval): due entries from each table's expiry index, deleted with the
//!   TTL condition and the service identity (storage-sqlite's `workers.rs`),
//!   recording `TimeToLiveDeletedItemCount`.
//! * Stream retention every 5 minutes, 24 hours (storage-sqlite's
//!   `RETENTION_HOURS`), bounded `DDB.STRIM` batches.
//!
//! Several servers on one Valkey each run the task; every step is idempotent
//! and every record write is version-checked, so they only repeat work.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use extenddb_core::expression::{CompareOp, Expr, ExpressionMaps, PathElement};
use extenddb_core::metrics::MetricsCollector;
use extenddb_core::types::{AttributeValue, Item, TableStatus, UserIdentity};
use extenddb_storage::error::StorageError;
use extenddb_storage::hooks::{CancellationToken, ServerRuntimeHooks, WorkerContext};
use extenddb_storage::management_store::SettingsStore;
use extenddb_storage::{DataEngine, StreamCapture, WorkerStore};
use futures::future::BoxFuture;
use xv_ddb_proto as p;

use super::data::NativeData;
use super::meta::{parse_cursor_reply, put_cursor};
use super::table::{gsi_def_bytes, index_id, key_info, removal_ops, split_member};
use super::{now_ms, Core};
use crate::cat::CatError;
use crate::errors::map_cat;
use crate::meta::{DropJob, TableRecord};

/// Items per GSI backfill step.
pub const BACKFILL_BATCH: u64 = 256;
/// Entries per drop step.
pub const DROP_BATCH: u64 = 512;
/// Due items read per TTL batch, as storage-sqlite's `TTL_BATCH`.
const TTL_BATCH: u64 = 100;
const STREAM_RETENTION_HOURS: i64 = 24;
const TRIM_EVERY: Duration = Duration::from_secs(300);

pub struct NativeWorker(pub Arc<Core>);

impl WorkerStore for NativeWorker {
    fn process_control_plane_transitions(&self) -> BoxFuture<'_, Result<Vec<(String, &'static str)>, StorageError>> {
        Box::pin(async move { Ok(self.0.step_tables().await?.0) })
    }
}

impl Core {
    /// One pass over `tbljob`: transitions that are due, one backfill step per
    /// building GSI. Returns the transitions and whether work remains.
    pub async fn step_tables(&self) -> Result<(Vec<(String, &'static str)>, bool), StorageError> {
        let zk = self.cat.key(&["tbljob"]);
        let members = self.cat.members(&zk).await.map_err(map_cat)?;
        let mut out = Vec::new();
        let mut busy = false;
        for m in members {
            let Some((a, n)) = split_member(&m) else { continue };
            match self.step_table(a, n).await {
                Ok((t, more)) => {
                    out.extend(t);
                    busy |= more;
                }
                Err(e) => {
                    busy = true;
                    tracing::warn!(table = n, error = %e, "module-native: background table step failed");
                }
            }
        }
        Ok((out, busy))
    }

    async fn step_table(&self, a: &str, n: &str) -> Result<(Vec<(String, &'static str)>, bool), StorageError> {
        let zk = self.cat.key(&["tbljob"]);
        let m = super::table::member(a, n);
        let Some((mut rec, ver)) = self.load(a, n).await? else {
            let mut tx = self.cat.tx();
            tx.zrem(&zk, &m);
            self.cat.run(tx).await.map_err(map_cat)?;
            return Ok((vec![], false));
        };
        let now = now_ms();
        let key = self.tbl_key(a, n);
        let mut tx = self.cat.tx();
        tx.version_is(&key, &ver);
        let due = rec.transition_at_ms.is_some_and(|t| t <= now);
        let mut transitions = Vec::new();
        match rec.desc.table_status {
            TableStatus::Deleting if due => {
                tx.frees();
                removal_ops(self, &mut tx, &rec);
                transitions.push((n.to_owned(), "DELETING → deleted"));
                return self.commit_step(tx, transitions, false).await;
            }
            TableStatus::Creating if due => {
                rec.desc.table_status = TableStatus::Active;
                rec.transition_at_ms = None;
                super::vector::activate_with_table(&mut rec);
                transitions.push((n.to_owned(), "CREATING → active"));
            }
            _ => {}
        }
        let mut progressed = !transitions.is_empty();
        if rec.desc.table_status == TableStatus::Active {
            let building: Vec<String> = rec.desc.global_secondary_indexes.iter().flatten().filter(|g| g.index_status == "CREATING").map(|g| g.index_name.clone()).collect();
            for name in building {
                let done = self.backfill_step(&mut rec, &name).await?;
                progressed = true;
                if done && let Some(g) = rec.desc.global_secondary_indexes.as_mut().and_then(|gs| gs.iter_mut().find(|g| g.index_name == name)) {
                    g.index_status = "ACTIVE".to_owned();
                }
            }
        }
        let pending = rec.transition_at_ms.is_some() && matches!(rec.desc.table_status, TableStatus::Creating | TableStatus::Deleting)
            || rec.desc.global_secondary_indexes.iter().flatten().any(|g| g.index_status == "CREATING");
        if !pending {
            tx.zrem(&zk, &m);
        }
        if progressed {
            tx.put_json(&key, &rec);
        } else if pending {
            // Waiting for a transition time: nothing to write.
            return Ok((transitions, true));
        }
        self.commit_step(tx, transitions, pending).await
    }

    async fn commit_step(&self, tx: crate::cat::Tx, t: Vec<(String, &'static str)>, more: bool) -> Result<(Vec<(String, &'static str)>, bool), StorageError> {
        match self.cat.run(tx).await {
            Ok(_) => Ok((t, more)),
            // The record changed under the step (an UpdateTable): retry next pass.
            Err(CatError::Cond(0)) => Ok((vec![], true)),
            Err(e) => Err(map_cat(e)),
        }
    }

    /// One bounded backfill step of GSI `name`; true when the walk is done.
    async fn backfill_step(&self, rec: &mut TableRecord, name: &str) -> Result<bool, StorageError> {
        let Some(g) = rec.desc.global_secondary_indexes.iter().flatten().find(|g| g.index_name == name).cloned() else { return Ok(true) };
        let id = index_id(rec, name).unwrap_or_default();
        let mut idx = Vec::new();
        // The module reads the GSI definition from the encoded form it keeps in the table state.
        let def = gsi_def_bytes(&rec.table_id, &id, name, &g.key_schema, &g.projection);
        let def = p::Rd::new(&def).index_def().map_err(|e| StorageError::Internal(e.to_string()))?;
        idx.push(def);
        let ki = key_info(rec)?;
        let mut s = self.schema(&ki)?;
        s.indexes = idx;
        let ir = rec.indexes.iter_mut().find(|i| i.name == name && i.gsi).ok_or_else(|| StorageError::Internal(format!("index record {name}")))?;
        let mut pl = Vec::new();
        p::put_schema(&mut pl, &s);
        put_cursor(&mut pl, ir.cursor.as_ref());
        p::put_varint(&mut pl, BACKFILL_BATCH);
        let v = self.cmd(redis::cmd("DDB.BFSTEP").arg(p::dir_key(&self.prefix, &rec.table_id)).arg(pl)).await?;
        let next = parse_cursor_reply(v)?;
        let done = next.is_none();
        ir.cursor = next;
        Ok(done)
    }

    /// One pass over `drops`. True when work remains.
    pub async fn step_drops(&self) -> Result<bool, StorageError> {
        let zk = self.cat.key(&["drops"]);
        let ids = self.cat.members(&zk).await.map_err(map_cat)?;
        let mut busy = false;
        for id in ids {
            let jk = self.cat.key(&["drop", &id]);
            let Some((mut job, ver)) = self.cat.get_json::<DropJob>(&jk).await.map_err(map_cat)? else {
                let mut tx = self.cat.tx();
                tx.zrem(&zk, &id);
                self.cat.run(tx).await.map_err(map_cat)?;
                continue;
            };
            if let Some(space) = job.spaces.first().cloned() {
                let mut pl = Vec::new();
                p::put_str(&mut pl, &self.prefix);
                p::put_str(&mut pl, &space);
                p::put_varint(&mut pl, DROP_BATCH);
                let v = super::data::arr(self.cmd(redis::cmd("DDB.DROPSTEP").arg(p::dir_key(&self.prefix, &space)).arg(pl)).await?)?;
                busy = true;
                if matches!(v.first(), Some(redis::Value::Int(1))) {
                    continue;
                }
                job.spaces.remove(0);
                let mut tx = self.cat.tx();
                tx.frees();
                tx.version_is(&jk, &ver);
                tx.put_json(&jk, &job);
                let _ = self.cat.run(tx).await;
                continue;
            }
            for k in &job.keys {
                self.cmd(redis::cmd("UNLINK").arg(k.as_slice())).await?;
            }
            if !job.logs.is_empty() {
                let mut c = redis::cmd("DDB.SDROP");
                c.arg(p::streams_dir_key(&self.prefix, &id));
                for l in &job.logs {
                    c.arg(l.as_slice());
                }
                self.cmd(&c).await?;
            }
            let mut tx = self.cat.tx();
            tx.frees();
            tx.del(&jk);
            tx.zrem(&zk, &id);
            self.cat.run(tx).await.map_err(map_cat)?;
        }
        Ok(busy)
    }

    /// The TTL sweep: due items of every TTL table, deleted under the TTL
    /// condition with the service identity. Returns the number deleted.
    pub async fn ttl_sweep(self: &Arc<Self>, metrics: Option<&MetricsCollector>) -> Result<u64, StorageError> {
        let identity = UserIdentity { identity_type: "Service".into(), principal_id: "dynamodb.amazonaws.com".into() };
        let data = NativeData(self.clone());
        let mut deleted = 0u64;
        for rec in self.records_of("ttltbls").await? {
            let Some(ttl) = rec.ttl.clone() else { continue };
            if rec.desc.table_status != TableStatus::Active {
                continue;
            }
            let ki = key_info(&rec)?;
            let view = ki.stream_specification.as_ref().filter(|s| s.stream_enabled).and_then(|s| s.stream_view_type);
            let cap = view.map(|vt| StreamCapture { view_type: vt, user_identity: Some(identity.clone()), region: Arc::from(self.region.as_str()) });
            // Bounded per sweep: a backlog drains over several sweeps.
            for _ in 0..50 {
                let items = self.due_items(&rec.table_id, TTL_BATCH).await?;
                let now = (now_ms() / 1000).max(0) as u64;
                let (cond, maps) = ttl_condition(&ttl.attr, now);
                let mut gone = 0usize;
                for it in &items {
                    let staleness = match it.get(&ttl.attr) {
                        Some(AttributeValue::N(n)) => n.parse::<f64>().ok().map(|v| (now as f64 - v).max(0.0)),
                        _ => None,
                    };
                    let key: Item = ki.key_schema.iter().filter_map(|k| it.get(&k.attribute_name).map(|v| (k.attribute_name.clone(), v.clone()))).collect();
                    match data.delete_item(&ki, &key, view.is_some(), Some(&cond), &maps, cap.as_ref()).await {
                        Ok(_) => {
                            deleted += 1;
                            gone += 1;
                            if let Some(m) = metrics {
                                m.record_ttl_deletion(&rec.account_id, &rec.table_name);
                                if let Some(s) = staleness {
                                    m.record_ttl_staleness(&rec.account_id, &rec.table_name, s);
                                }
                            }
                        }
                        Err(StorageError::ConditionFailed(_)) => {}
                        Err(e) => tracing::warn!(table = %rec.table_name, error = %e, "module-native: TTL delete failed"),
                    }
                }
                if (items.len() as u64) < TTL_BATCH || gone == 0 {
                    break;
                }
            }
        }
        if deleted > 0 {
            tracing::info!(deleted, "module-native: TTL sweep deleted expired items");
        }
        Ok(deleted)
    }

    /// The background loop (see the module docs).
    pub async fn run_background(self: Arc<Self>, metrics: Option<Arc<MetricsCollector>>, token: CancellationToken) {
        let ttl_every = Duration::from_secs(std::env::var("XV_TTL_SWEEP_SECS").ok().and_then(|v| v.parse().ok()).unwrap_or(60u64).max(1));
        let mut next_ttl = tokio::time::Instant::now() + ttl_every;
        let mut next_trim = tokio::time::Instant::now() + TRIM_EVERY;
        loop {
            let mut busy = false;
            match self.step_tables().await {
                Ok((t, more)) => {
                    for (name, what) in t {
                        tracing::info!("Table '{name}': {what}");
                    }
                    busy |= more;
                }
                Err(e) => tracing::warn!(error = %e, "module-native: table jobs failed"),
            }
            match self.step_drops().await {
                Ok(more) => busy |= more,
                Err(e) => tracing::warn!(error = %e, "module-native: drop jobs failed"),
            }
            let now = tokio::time::Instant::now();
            if now >= next_ttl {
                next_ttl = now + ttl_every;
                if let Err(e) = self.ttl_sweep(metrics.as_deref()).await {
                    tracing::warn!(error = %e, "module-native: TTL sweep failed");
                }
            }
            if now >= next_trim {
                next_trim = now + TRIM_EVERY;
                if let Err(e) = self.trim_streams(STREAM_RETENTION_HOURS).await {
                    tracing::warn!(error = %e, "module-native: stream retention failed");
                }
            }
            let wait = if busy { Duration::from_millis(50) } else { Duration::from_secs(1) };
            let wait = wait.min(next_ttl.saturating_duration_since(tokio::time::Instant::now()));
            tokio::select! {
                () = token.cancelled() => return,
                () = self.notify.notified() => {}
                () = tokio::time::sleep(wait) => {}
            }
        }
    }
}

fn ttl_condition(attr: &str, now: u64) -> (Expr, ExpressionMaps) {
    let path = vec![PathElement::Attribute("#ttl".to_owned())];
    let cond = Expr::And(
        Box::new(Expr::Function { name: "attribute_exists".to_owned(), args: vec![Expr::Path(path.clone())] }),
        Box::new(Expr::Compare { left: Box::new(Expr::Path(path)), op: CompareOp::Le, right: Box::new(Expr::Placeholder("now".to_owned())) }),
    );
    let names = HashMap::from([("ttl".to_owned(), attr.to_owned())]);
    let values = HashMap::from([("now".to_owned(), AttributeValue::N(now.to_string()))]);
    (cond, ExpressionMaps::new(names, values))
}

/// Runs the engine's background task with the server's metrics and settings.
pub struct NativeHooks {
    pub core: Arc<Core>,
}

#[async_trait]
impl ServerRuntimeHooks for NativeHooks {
    async fn spawn_workers(&self, ctx: &WorkerContext) -> Vec<tokio::task::JoinHandle<()>> {
        let s: Arc<dyn SettingsStore> = ctx.catalog_store.clone();
        self.core.set_settings(s);
        let core = self.core.clone();
        let metrics = Some(ctx.metrics.clone());
        let token = ctx.shutdown.clone();
        tokio::spawn(super::vector::reconcile(core.clone()));
        vec![tokio::spawn(async move { core.run_background(metrics, token).await })]
    }

    fn backend_info(&self) -> Option<String> {
        Some("storage=valkey (module-native engine)".to_owned())
    }
}
