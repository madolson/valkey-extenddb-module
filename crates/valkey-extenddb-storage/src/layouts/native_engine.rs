// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! Layout `native-engine`: every engine trait from the module-native crate
//! (`extenddb-storage-valkey`, `engine::NativeEngine`), with this crate's
//! SQLite CatalogStore, credentials and bootstrapper; the backup traits are
//! the native crate's (`backup::backup_parts`). For end-to-end tests of the
//! engine before the native catalog exists.
//!
//! Table tags are mirrored into SQLite's `tags` table (CreateTable,
//! TagResource, UntagResource, DeleteTable): the SQLite AuthorizationStore
//! reads resource tags for ABAC from there. The native engine's own tag
//! hash stays the source of ListTagsOfResource.
//!
//! Options (`[storage.valkey.native-engine]`): `profile`, `catalog_sync`,
//! `catalog_sync_timeout_ms` as in the native crate's `[storage.valkey]`;
//! `catalog_sync` defaults to `none` here.

use std::sync::Arc;

use extenddb_core::types::{
    CreateTableInput, DeleteTableInput, DescribeTableInput, IndexInfo, Item, ListTablesInput, ListTablesOutput, TableDescription,
    TableKeyInfo, Tag, TimeToLiveDescription, UpdateTableInput,
};
use extenddb_storage::error::StorageError;
use extenddb_storage::server_components::BackendError;
use extenddb_storage::{MetadataEngine, StorageEngine, TableEngine, TtlTableInfo};
use futures::future::BoxFuture;

use crate::engine::ValkeyEngine;
use crate::layout::LayoutContext;

pub async fn build(ctx: LayoutContext) -> Result<ValkeyEngine, BackendError> {
    let v = &ctx.config.valkey;
    let mut t = toml::Table::new();
    t.insert("url".into(), v.url.clone().into());
    t.insert("cluster".into(), v.cluster.into());
    t.insert("cluster_urls".into(), toml::Value::Array(v.cluster_urls.iter().cloned().map(Into::into).collect()));
    t.insert("key_prefix".into(), v.key_prefix.clone().into());
    t.insert("connections".into(), i64::from(v.connections).into());
    t.insert("command_timeout_ms".into(), (v.command_timeout_ms as i64).into());
    t.insert("catalog_sync".into(), "none".into());
    if let Some(toml::Value::Table(o)) = v.layout_options.get("native-engine") {
        for (k, val) in o {
            t.insert(k.clone(), val.clone());
        }
    }
    let sec = extenddb_storage_valkey::config::ValkeyConfig::from_table(&t).map_err(BackendError::InitializationFailed)?.valkey;
    let native = extenddb_storage_valkey::engine::build_engine(&sec, &ctx.region).await?;
    // Accounts live in SQLite here.
    native.core.check_account.store(false, std::sync::atomic::Ordering::Relaxed);
    if let Some(cs) = &ctx.catalog_store {
        let s: std::sync::Arc<dyn extenddb_storage::management_store::SettingsStore> = cs.clone();
        native.core.set_settings(s);
    }
    Ok(ValkeyEngine {
        table: Arc::new(MirrorTable { native: native.table.clone(), sqlite: ctx.catalog_engine.clone(), region: ctx.region.clone() }),
        data: native.data.clone(),
        metadata: Arc::new(MirrorMeta { native: native.metadata.clone(), sqlite: ctx.catalog_engine.clone() }),
        stream: native.stream.clone(),
        worker: native.worker.clone(),
        backup: native.backup.clone(),
        legacy_backup: native.legacy_backup.clone(),
        restore: native.restore.clone(),
        snapshot: native.snapshot.clone(),
        extra_hooks: Some(Box::new(native.hooks())),
    })
}

struct MirrorTable {
    native: Arc<dyn TableEngine>,
    sqlite: Arc<dyn StorageEngine>,
    region: String,
}

impl TableEngine for MirrorTable {
    fn create_table(&self, account_id: &str, input: CreateTableInput) -> BoxFuture<'_, Result<TableDescription, StorageError>> {
        let tags = input.tags.clone().unwrap_or_default();
        let fut = self.native.create_table(account_id, input);
        Box::pin(async move {
            let d = fut.await?;
            if !tags.is_empty() {
                self.sqlite.tag_resource(&d.table_arn, &tags).await?;
            }
            Ok(d)
        })
    }
    fn delete_table(&self, account_id: &str, input: DeleteTableInput) -> BoxFuture<'_, Result<TableDescription, StorageError>> {
        let arn = extenddb_storage::util::table_arn(&self.region, account_id, &input.table_name);
        let fut = self.native.delete_table(account_id, input);
        Box::pin(async move {
            let d = fut.await?;
            let keys: Vec<String> = self.sqlite.list_tags(&arn).await?.into_iter().map(|t| t.key).collect();
            if !keys.is_empty() {
                self.sqlite.untag_resource(&arn, &keys).await?;
            }
            Ok(d)
        })
    }
    fn describe_table(&self, a: &str, i: DescribeTableInput) -> BoxFuture<'_, Result<TableDescription, StorageError>> {
        self.native.describe_table(a, i)
    }
    fn list_tables(&self, a: &str, i: ListTablesInput) -> BoxFuture<'_, Result<ListTablesOutput, StorageError>> {
        self.native.list_tables(a, i)
    }
    fn update_table(&self, a: &str, i: UpdateTableInput) -> BoxFuture<'_, Result<TableDescription, StorageError>> {
        self.native.update_table(a, i)
    }
    fn table_key_info(&self, a: &str, t: &str) -> BoxFuture<'_, Result<TableKeyInfo, StorageError>> {
        self.native.table_key_info(a, t)
    }
    fn index_info(&self, a: &str, t: &str, i: &str) -> BoxFuture<'_, Result<IndexInfo, StorageError>> {
        self.native.index_info(a, t, i)
    }
    fn index_info_by_table_id(&self, t: &str, i: &str) -> BoxFuture<'_, Result<IndexInfo, StorageError>> {
        self.native.index_info_by_table_id(t, i)
    }
}

struct MirrorMeta {
    native: Arc<dyn MetadataEngine>,
    sqlite: Arc<dyn StorageEngine>,
}

impl MetadataEngine for MirrorMeta {
    fn describe_ttl(&self, a: &str, t: &str) -> BoxFuture<'_, Result<TimeToLiveDescription, StorageError>> {
        self.native.describe_ttl(a, t)
    }
    fn update_ttl(&self, a: &str, t: &str, attr: &str, enabled: bool) -> BoxFuture<'_, Result<(), StorageError>> {
        self.native.update_ttl(a, t, attr, enabled)
    }
    fn tag_resource(&self, arn: &str, tags: &[Tag]) -> BoxFuture<'_, Result<(), StorageError>> {
        let (n, q) = (self.native.tag_resource(arn, tags), self.sqlite.tag_resource(arn, tags));
        Box::pin(async move {
            n.await?;
            q.await
        })
    }
    fn untag_resource(&self, arn: &str, keys: &[String]) -> BoxFuture<'_, Result<(), StorageError>> {
        let (n, q) = (self.native.untag_resource(arn, keys), self.sqlite.untag_resource(arn, keys));
        Box::pin(async move {
            n.await?;
            q.await
        })
    }
    fn list_tags(&self, arn: &str) -> BoxFuture<'_, Result<Vec<Tag>, StorageError>> {
        self.native.list_tags(arn)
    }
    fn tables_with_ttl(&self, a: &str) -> BoxFuture<'_, Result<Vec<(String, String)>, StorageError>> {
        self.native.tables_with_ttl(a)
    }
    fn all_tables_with_ttl(&self) -> BoxFuture<'_, Result<Vec<TtlTableInfo>, StorageError>> {
        self.native.all_tables_with_ttl()
    }
    fn all_tables_with_ttl_index_ready(&self) -> BoxFuture<'_, Result<Vec<TtlTableInfo>, StorageError>> {
        self.native.all_tables_with_ttl_index_ready()
    }
    fn create_ttl_index(&self, a: &str, t: &str, attr: &str) -> BoxFuture<'_, Result<(), StorageError>> {
        self.native.create_ttl_index(a, t, attr)
    }
    fn drop_ttl_index(&self, a: &str, t: &str, attr: &str) -> BoxFuture<'_, Result<(), StorageError>> {
        self.native.drop_ttl_index(a, t, attr)
    }
    fn find_expired_items_indexed(&self, a: &str, t: &str, attr: &str, limit: usize) -> BoxFuture<'_, Result<Vec<Item>, StorageError>> {
        self.native.find_expired_items_indexed(a, t, attr, limit)
    }
    fn refresh_table_size(&self, a: &str, t: &str) -> BoxFuture<'_, Result<(), StorageError>> {
        self.native.refresh_table_size(a, t)
    }
    fn list_active_table_names(&self, a: &str) -> BoxFuture<'_, Result<Vec<String>, StorageError>> {
        self.native.list_active_table_names(a)
    }
    fn all_active_tables(&self) -> BoxFuture<'_, Result<Vec<(String, String)>, StorageError>> {
        self.native.all_active_tables()
    }
}
