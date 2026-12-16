// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! MetadataEngine: TTL settings, tags, table lists for the workers.
//!
//! TTL: the table record carries `ttl {attr, ready}`; the table state's `ttl`
//! field makes every write keep the table's expiry index (a sorted set by the
//! TTL attribute's value). Enabling sets both in one `DDB.CX`; the engine then
//! awaits `create_ttl_index`, which adds the pre-existing items in bounded
//! batches (`DDB.TTLSTEP`) and marks the index ready. DescribeTimeToLive
//! answers ENABLED at once, as storage-sqlite does. `find_expired_items_indexed`
//! reads due entries from the index (`DDB.TTLDUE`), never the table.
//! `refresh_table_size` is a no-op: the counters are kept by every write.

use std::sync::Arc;

use extenddb_core::types::{Item, Tag, TableStatus, TimeToLiveDescription, TimeToLiveStatus};
use extenddb_storage::error::StorageError;
use extenddb_storage::{MetadataEngine, TtlTableInfo};
use futures::future::BoxFuture;
use xv_ddb_proto as p;

use super::table::{member, split_member};
use super::Core;
use crate::cat::{parse_rec, CatError};
use crate::errors::{map_cat, map_redis};
use crate::meta::{self, TableRecord, TtlRec};

pub struct NativeMeta(pub Arc<Core>);

/// Items added to the expiry index per `DDB.TTLSTEP`.
const TTL_FILL_BATCH: u64 = 512;

impl Core {
    /// Records of the members of a `<acct>:<name>` sorted set, one `DDB.CLIST`.
    pub async fn records_of(&self, zset: &str) -> Result<Vec<TableRecord>, StorageError> {
        let rows = self.cat.list(&self.cat.key(&[zset]), &self.cat.key(&["tbl", ""]), "-", "+", -1).await.map_err(map_cat)?;
        Ok(rows.iter().filter_map(|(_, r)| parse_rec::<TableRecord>(r).ok().map(|(t, _)| t)).collect())
    }

    /// Records of one account's tables.
    pub async fn account_records(&self, account_id: &str) -> Result<Vec<TableRecord>, StorageError> {
        let prefix = self.cat.key(&["tbl", account_id, ""]);
        let rows = self.cat.list(&meta::tables_index(&self.cat, account_id), &prefix, "-", "+", -1).await.map_err(map_cat)?;
        Ok(rows.iter().filter_map(|(_, r)| parse_rec::<TableRecord>(r).ok().map(|(t, _)| t)).collect())
    }

    /// Fill the expiry index from the table's items, bounded batches, then
    /// mark it ready.
    pub async fn ttl_fill(&self, account_id: &str, table_name: &str, attr: &str) -> Result<(), StorageError> {
        let (rec, _) = self.load(account_id, table_name).await?.ok_or_else(|| StorageError::TableNotFound(table_name.to_owned()))?;
        let mut cursor: Option<(Vec<u8>, Option<Vec<u8>>)> = None;
        loop {
            let mut pl = Vec::new();
            p::put_str(&mut pl, &self.prefix);
            p::put_str(&mut pl, &rec.table_id);
            p::put_str(&mut pl, attr);
            put_cursor(&mut pl, cursor.as_ref());
            p::put_varint(&mut pl, TTL_FILL_BATCH);
            let v = self.cmd(redis::cmd("DDB.TTLSTEP").arg(p::dir_key(&self.prefix, &rec.table_id)).arg(pl)).await?;
            match parse_cursor_reply(v)? {
                Some(c) => cursor = Some(c),
                None => break,
            }
        }
        for _ in 0..8 {
            let Some((mut r, ver)) = self.load(account_id, table_name).await? else { return Ok(()) };
            match &mut r.ttl {
                Some(t) if t.attr == attr && r.table_id == rec.table_id => t.ready = true,
                _ => return Ok(()),
            }
            let mut tx = self.cat.tx();
            let k = self.tbl_key(account_id, table_name);
            tx.version_is(&k, &ver);
            tx.put_json(&k, &r);
            match self.cat.run(tx).await {
                Ok(_) => return Ok(()),
                Err(CatError::Cond(0)) => continue,
                Err(e) => return Err(map_cat(e)),
            }
        }
        Err(StorageError::Transient("TTL index: the table changed concurrently, retry".into()))
    }
}

pub fn put_cursor(pl: &mut Vec<u8>, c: Option<&(Vec<u8>, Option<Vec<u8>>)>) {
    match c {
        None => pl.push(0),
        Some((m, sk)) => {
            pl.push(1);
            p::put_bytes(pl, m);
            p::put_opt_bytes(pl, sk.as_deref());
        }
    }
}

/// `[done, member, sk, n]` -> the next cursor (None = done).
pub fn parse_cursor_reply(v: redis::Value) -> Result<Option<(Vec<u8>, Option<Vec<u8>>)>, StorageError> {
    let a = super::data::arr(v)?;
    if matches!(a.first(), Some(redis::Value::Int(1))) {
        return Ok(None);
    }
    let m = a.get(1).and_then(super::data::bytes).ok_or_else(|| StorageError::Internal("step cursor".into()))?;
    Ok(Some((m, a.get(2).and_then(super::data::bytes))))
}

impl NativeMeta {
    async fn update_ttl_impl(&self, account_id: &str, table_name: &str, attr: &str, enabled: bool) -> Result<(), StorageError> {
        let core = &self.0;
        for _ in 0..8 {
            let (mut rec, ver) = core.load(account_id, table_name).await?.ok_or_else(|| StorageError::TableNotFound(table_name.to_owned()))?;
            if rec.desc.table_status != TableStatus::Active {
                return Err(StorageError::TableNotActive(table_name.to_owned()));
            }
            let k = core.tbl_key(account_id, table_name);
            let tst = core.tst_key(&rec.table_id);
            let zk = String::from_utf8_lossy(&p::ttl_key(&core.prefix, &rec.table_id)).into_owned();
            let mut tx = core.cat.tx();
            tx.version_is(&k, &ver);
            let m = member(account_id, table_name);
            if enabled {
                rec.ttl = Some(TtlRec { attr: attr.to_owned(), ready: false });
                tx.op("UNLINK", &[zk.as_str()]);
                tx.hset(&tst, &[("ttl", attr)]);
                tx.zadd(&core.cat.key(&["ttltbls"]), &m);
            } else {
                rec.ttl = None;
                tx.op("HDEL", &[tst.as_str(), "ttl"]);
                tx.zrem(&core.cat.key(&["ttltbls"]), &m);
            }
            tx.put_json(&k, &rec);
            match core.cat.run(tx).await {
                Ok(_) => return Ok(()),
                Err(CatError::Cond(0)) => continue,
                Err(e) => return Err(map_cat(e)),
            }
        }
        Err(StorageError::Transient("UpdateTimeToLive: the table changed concurrently, retry".into()))
    }

    async fn ttl_tables(&self, ready_only: bool) -> Result<Vec<TtlTableInfo>, StorageError> {
        Ok(self
            .0
            .records_of("ttltbls")
            .await?
            .into_iter()
            .filter(|r| r.desc.table_status == TableStatus::Active)
            .filter_map(|r| r.ttl.clone().filter(|t| !ready_only || t.ready).map(|t| (r.account_id, r.table_name, t.attr)))
            .collect())
    }
}

impl MetadataEngine for NativeMeta {
    fn describe_ttl(&self, account_id: &str, table_name: &str) -> BoxFuture<'_, Result<TimeToLiveDescription, StorageError>> {
        let (a, n) = (account_id.to_owned(), table_name.to_owned());
        Box::pin(async move {
            let (rec, _) = self.0.load(&a, &n).await?.ok_or_else(|| StorageError::TableNotFound(n.clone()))?;
            Ok(match rec.ttl {
                Some(t) => TimeToLiveDescription { time_to_live_status: TimeToLiveStatus::Enabled, attribute_name: Some(t.attr) },
                None => TimeToLiveDescription { time_to_live_status: TimeToLiveStatus::Disabled, attribute_name: None },
            })
        })
    }

    fn update_ttl(&self, account_id: &str, table_name: &str, attribute_name: &str, enabled: bool) -> BoxFuture<'_, Result<(), StorageError>> {
        let (a, n, at) = (account_id.to_owned(), table_name.to_owned(), attribute_name.to_owned());
        Box::pin(async move { self.update_ttl_impl(&a, &n, &at, enabled).await })
    }

    fn tag_resource(&self, arn: &str, tags: &[Tag]) -> BoxFuture<'_, Result<(), StorageError>> {
        let k = self.0.tag_key(arn);
        let tags = tags.to_vec();
        Box::pin(async move {
            if tags.is_empty() {
                return Ok(());
            }
            let mut tx = self.0.cat.tx();
            let mut a: Vec<&str> = vec![k.as_str()];
            for t in &tags {
                a.push(&t.key);
                a.push(&t.value);
            }
            tx.op("HSET", &a);
            self.0.cat.run(tx).await.map_err(map_cat)?;
            Ok(())
        })
    }

    fn untag_resource(&self, arn: &str, tag_keys: &[String]) -> BoxFuture<'_, Result<(), StorageError>> {
        let k = self.0.tag_key(arn);
        let keys = tag_keys.to_vec();
        Box::pin(async move {
            if keys.is_empty() {
                return Ok(());
            }
            let mut tx = self.0.cat.tx();
            let mut a: Vec<&str> = vec![k.as_str()];
            a.extend(keys.iter().map(String::as_str));
            tx.op("HDEL", &a);
            self.0.cat.run(tx).await.map_err(map_cat)?;
            Ok(())
        })
    }

    fn list_tags(&self, arn: &str) -> BoxFuture<'_, Result<Vec<Tag>, StorageError>> {
        let k = self.0.tag_key(arn);
        Box::pin(async move {
            let m = self.0.cat.get(&k).await.map_err(map_cat)?.unwrap_or_default();
            let mut v: Vec<Tag> = m.into_iter().map(|(key, value)| Tag { key, value }).collect();
            v.sort_by(|a, b| a.key.cmp(&b.key));
            Ok(v)
        })
    }

    fn tables_with_ttl(&self, account_id: &str) -> BoxFuture<'_, Result<Vec<(String, String)>, StorageError>> {
        let a = account_id.to_owned();
        Box::pin(async move { Ok(self.ttl_tables(false).await?.into_iter().filter(|(acc, _, _)| *acc == a).map(|(_, n, at)| (n, at)).collect()) })
    }

    fn all_tables_with_ttl(&self) -> BoxFuture<'_, Result<Vec<TtlTableInfo>, StorageError>> {
        Box::pin(async move { self.ttl_tables(false).await })
    }

    fn all_tables_with_ttl_index_ready(&self) -> BoxFuture<'_, Result<Vec<TtlTableInfo>, StorageError>> {
        Box::pin(async move { self.ttl_tables(true).await })
    }

    fn create_ttl_index(&self, account_id: &str, table_name: &str, ttl_attribute: &str) -> BoxFuture<'_, Result<(), StorageError>> {
        let (a, n, at) = (account_id.to_owned(), table_name.to_owned(), ttl_attribute.to_owned());
        Box::pin(async move { self.0.ttl_fill(&a, &n, &at).await })
    }

    fn drop_ttl_index(&self, account_id: &str, table_name: &str, _ttl_attribute: &str) -> BoxFuture<'_, Result<(), StorageError>> {
        let (a, n) = (account_id.to_owned(), table_name.to_owned());
        Box::pin(async move {
            let (rec, _) = self.0.load(&a, &n).await?.ok_or_else(|| StorageError::TableNotFound(n.clone()))?;
            if rec.ttl.is_some() {
                // Re-enabled meanwhile: the index belongs to the new setting.
                return Ok(());
            }
            self.0.client.query::<redis::Value>(redis::cmd("UNLINK").arg(p::ttl_key(&self.0.prefix, &rec.table_id))).await.map_err(map_redis)?;
            Ok(())
        })
    }

    fn find_expired_items_indexed(&self, account_id: &str, table_name: &str, _ttl_attribute: &str, limit: usize) -> BoxFuture<'_, Result<Vec<Item>, StorageError>> {
        let (a, n) = (account_id.to_owned(), table_name.to_owned());
        Box::pin(async move {
            let (rec, _) = self.0.load(&a, &n).await?.ok_or_else(|| StorageError::TableNotFound(n.clone()))?;
            self.0.due_items(&rec.table_id, limit as u64).await
        })
    }

    fn refresh_table_size(&self, _account_id: &str, _table_name: &str) -> BoxFuture<'_, Result<(), StorageError>> {
        Box::pin(async { Ok(()) })
    }

    fn list_active_table_names(&self, account_id: &str) -> BoxFuture<'_, Result<Vec<String>, StorageError>> {
        let a = account_id.to_owned();
        Box::pin(async move {
            Ok(self.0.account_records(&a).await?.into_iter().filter(|r| r.desc.table_status == TableStatus::Active).map(|r| r.table_name).collect())
        })
    }

    fn all_active_tables(&self) -> BoxFuture<'_, Result<Vec<(String, String)>, StorageError>> {
        Box::pin(async move {
            let mut v: Vec<(String, String)> = self.0.records_of("tblall").await?.into_iter().filter(|r| r.desc.table_status == TableStatus::Active).map(|r| (r.account_id, r.table_name)).collect();
            v.sort();
            Ok(v)
        })
    }
}

impl Core {
    /// Items whose expiry is due now, lowest expiry first.
    pub async fn due_items(&self, table_id: &str, limit: u64) -> Result<Vec<Item>, StorageError> {
        let now = (super::now_ms() / 1000).max(0) as u64;
        let mut pl = Vec::new();
        p::put_str(&mut pl, &self.prefix);
        p::put_str(&mut pl, table_id);
        p::put_varint(&mut pl, now);
        p::put_varint(&mut pl, limit);
        let v = self.cmd(redis::cmd("DDB.TTLDUE").arg(p::ttl_key(&self.prefix, table_id)).arg(pl)).await?;
        super::data::arr(v)?.iter().filter_map(super::data::bytes).map(|b| super::data::item_of(&b)).collect()
    }
}

#[allow(dead_code)]
fn _m(_: &str) -> Option<(&str, &str)> {
    split_member("")
}
