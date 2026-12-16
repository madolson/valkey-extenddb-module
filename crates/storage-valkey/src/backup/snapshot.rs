// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! [`SnapshotEngine`] on the module's snapshot sessions
//! (`crates/xv-ddb-module/src/snap.rs`).
//!
//! The open reads the table record to learn its id, then sends
//! `DDB.SNAPOPEN`, which opens the session and reads the record again in the
//! same command: the description and the items are fixed at that command.
//! A record whose id changed between the two reads (the table re-created) is
//! retried. Both test pauses ([`paging::open_pause`]) run after
//! `DDB.SNAPOPEN`, inside the read window.
//!
//! The stream sends one `DDB.SNAPREAD` per page ([`paging::fetch_batch`]
//! rows, [`paging::fetch_bytes`] bytes capped at [`MAX_PAGE_BYTES`]) and records one fetch per page. Pages
//! follow the scan directory (hash order), so `key_ordered` is false. Dropping
//! the stream sends `DDB.SNAPCLOSE`; a session nobody reads ends after the
//! module's `snapshot-idle-ms`. A gone session is
//! [`StorageError::SnapshotExpired`].

use extenddb_core::types::{Item, TableStatus};
use extenddb_storage::error::StorageError;
use extenddb_storage::snapshot::{drop_deleting_indexes, paging, SnapshotEngine, SnapshotInfo, TableSnapshot};
use futures::future::BoxFuture;
use redis::Value;
use xv_ddb_proto as p;

use super::BackupParts;
use crate::client::ValkeyClient;
use crate::errors::map_redis;
use crate::meta::{table_key, TableRecord};

/// Bytes of items per `DDB.SNAPREAD`, at most, whatever
/// [`paging::fetch_bytes`] allows: a page is copied in one command, and 4 MiB
/// is about a millisecond of copying.
pub const MAX_PAGE_BYTES: usize = 4 * 1024 * 1024;

/// The manifest's `snapshot.kind` for this backend.
pub const KIND_XVDDB_COW_SESSION: &str = "valkey_xvddb_cow_session";

fn snap_err(e: redis::RedisError) -> StorageError {
    match e.code() {
        Some("DDBEXPIRED") => StorageError::SnapshotExpired(e.detail().unwrap_or_default().to_owned()),
        Some("DDBLIMIT") => StorageError::LimitExceeded(e.detail().unwrap_or_default().to_owned()),
        _ => map_redis(e),
    }
}

/// Closes the session when the stream is dropped.
struct Session {
    client: ValkeyClient,
    id: i64,
    open: bool,
    /// The table's directory key: sessions live on the node of the table's slot (cluster).
    route: Vec<u8>,
}

impl Drop for Session {
    fn drop(&mut self) {
        if !self.open {
            return;
        }
        let (client, id, route) = (self.client.clone(), self.id, self.route.clone());
        if let Ok(h) = tokio::runtime::Handle::try_current() {
            h.spawn(async move {
                let _: Result<i64, _> = client.query_at(redis::cmd("DDB.SNAPCLOSE").arg(id), &route).await;
            });
        }
    }
}

struct ReadState {
    s: Session,
    dirkey: Vec<u8>,
    rows: usize,
    bytes: usize,
    buf: std::vec::IntoIter<Item>,
    done: bool,
}

async fn next_page(st: &mut ReadState) -> Result<(), StorageError> {
    let v: Value = st
        .s
        .client
        .query(redis::cmd("DDB.SNAPREAD").arg(st.dirkey.as_slice()).arg(st.s.id).arg(st.rows).arg(st.bytes))
        .await
        .map_err(snap_err)?;
    paging::record_fetch();
    let Value::Array(mut a) = v else { return Err(StorageError::Internal("DDB.SNAPREAD: unexpected reply".into())) };
    if a.is_empty() {
        return Err(StorageError::Internal("DDB.SNAPREAD: empty reply".into()));
    }
    let rest = a.split_off(1);
    st.done = matches!(a[0], Value::Int(1));
    let mut items = Vec::with_capacity(rest.len());
    let mut page_bytes = 0usize;
    for x in rest {
        let Value::BulkString(b) = x else { return Err(StorageError::Internal("DDB.SNAPREAD: item is not a string".into())) };
        page_bytes += p::item_text_len(&b);
        items.push(p::decode_item(&b).map_err(|e| StorageError::Internal(format!("stored item does not decode: {e}")))?);
    }
    paging::record_page_bytes(page_bytes);
    if st.done {
        st.s.open = false;
    }
    st.buf = items.into_iter();
    Ok(())
}

impl BackupParts {
    async fn open_snapshot(&self, account_id: &str, table_name: &str) -> Result<TableSnapshot, StorageError> {
        let rkey = table_key(&self.cat, account_id, table_name);
        let mut tries = 0;
        let (sid, ms, rec) = loop {
            tries += 1;
            let Some((first, _)) = self.table(account_id, table_name).await? else {
                return Err(StorageError::TableNotFound(table_name.to_owned()));
            };
            let dirkey = p::dir_key(&self.data_prefix, &first.table_id);
            // Cluster layout: the record is in the catalog slot, the items in the table's, so
            // SNAPOPEN cannot read both at one instant. Read the record before and after the
            // open instead: the same version on both sides means the definition did not change
            // around the instant the session fixed the items.
            let cluster = self.client.cluster;
            let before = if cluster { self.cat.get(&rkey).await.map_err(crate::errors::map_cat)? } else { None };
            let mut v: (i64, i64, std::collections::HashMap<String, String>) = self
                .client
                .query_at(redis::cmd("DDB.SNAPOPEN").arg(&dirkey).arg(&self.data_prefix).arg(&first.table_id).arg(if cluster { "" } else { rkey.as_str() }), &dirkey)
                .await
                .map_err(snap_err)?;
            let session = Session { client: self.client.clone(), id: v.0, open: true, route: dirkey.clone() };
            if cluster {
                let after = self.cat.get(&rkey).await.map_err(crate::errors::map_cat)?;
                match (before, after) {
                    (Some(b), Some(a)) if b.get("v") == a.get("v") => v.2 = a,
                    _ => {
                        drop(session);
                        if tries >= 3 {
                            return Err(StorageError::Transient(format!("table {table_name} changed during the snapshot open")));
                        }
                        continue;
                    }
                }
            }
            let Some(d) = v.2.get("d") else {
                return Err(StorageError::TableNotFound(table_name.to_owned()));
            };
            let rec: TableRecord = serde_json::from_str(d).map_err(|e| StorageError::Internal(format!("table record JSON: {e}")))?;
            if rec.table_id == first.table_id {
                break (session, v.1, rec);
            }
            drop(session);
            if tries >= 3 {
                return Err(StorageError::Transient(format!("table {table_name} was re-created during the snapshot open")));
            }
        };
        if rec.desc.table_status != TableStatus::Active {
            return Err(StorageError::TableNotActive(table_name.to_owned()));
        }
        paging::open_pause(paging::OpenStage::AfterDefinition).await;
        paging::open_pause(paging::OpenStage::BeforeItems).await;
        let mut description = self.tables.describe(&rec).await?;
        drop_deleting_indexes(&mut description);
        let st = ReadState {
            s: sid,
            dirkey: p::dir_key(&self.data_prefix, &rec.table_id),
            rows: paging::fetch_batch(),
            bytes: paging::fetch_bytes().min(MAX_PAGE_BYTES),
            buf: Vec::new().into_iter(),
            done: false,
        };
        let marker = format!("session {} at {ms}", st.s.id);
        let items = futures::stream::unfold(Some(st), |st| async move {
            let mut st = st?;
            loop {
                if let Some(it) = st.buf.next() {
                    return Some((Ok(it), Some(st)));
                }
                if st.done {
                    return None;
                }
                if let Err(e) = next_page(&mut st).await {
                    return Some((Err(e), None));
                }
            }
        });
        Ok(TableSnapshot {
            description,
            info: SnapshotInfo { kind: KIND_XVDDB_COW_SESSION.to_owned(), marker },
            key_ordered: false,
            items: Box::pin(items),
        })
    }
}

impl SnapshotEngine for BackupParts {
    fn open_table_snapshot(&self, account_id: &str, table_name: &str) -> BoxFuture<'_, Result<TableSnapshot, StorageError>> {
        let (a, t) = (account_id.to_owned(), table_name.to_owned());
        Box::pin(async move { self.open_snapshot(&a, &t).await })
    }
}
