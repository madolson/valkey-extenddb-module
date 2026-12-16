// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0
// Derived from the generated delegate.rs (tools/gen_delegate.py, extenddb@2ef5613):
// forwarding wrappers whose interesting methods are overridden by hand below
// each `// OVERRIDE` marker in rust_module.rs.
#![allow(unused_imports, unused_variables, clippy::too_many_arguments)]
mod table_fwd {
        use extenddb_storage::*;
    use extenddb_storage::backend::{Backend, BackendAlreadySet, backend_name, set_backend, try_backend};
    use extenddb_storage::backup_catalog::{
        BackupCatalog, JobClaim, JobPermit, LegacyBackupReader, MaintenanceClaim,
    };
    use extenddb_storage::backup_definition::{
        BackupRestoreSource, RestoreRequest, RestoreSource, RestoreTableOverrides,
    };
    use extenddb_storage::restore_engine::{BulkLoadFile, Finished, RestoreEngine};
    use extenddb_storage::snapshot::{SnapshotEngine, SnapshotInfo, TableSnapshot};
    use extenddb_storage::transact::{IdempotencyKey, TransactGetOp, TransactWriteOp};
    use extenddb_storage::server_components::{
        BackendError, KeySource, ServerComponents, ServerComponentsFactory, create_server_components,
    };
    use extenddb_storage::hooks::{CancellationToken, ServerRuntimeHooks, WorkerContext, sleep_or_shutdown};
    use std::sync::Arc;
    use futures::future::BoxFuture;
    use extenddb_core::expression::{Expr, ExpressionMaps, KeyCondition, UpdateAction};
    use extenddb_core::types::{
        AttributeValue, CreateTableInput, DeleteTableInput, DescribeStreamInput, DescribeTableInput,
        IndexInfo, Item, ListTablesInput, ListTablesOutput, StreamDescription, StreamRecord,
        StreamSummary, StreamViewType, TableDescription, TableKeyInfo, Tag, TimeToLiveDescription,
        UpdateTableInput, UserIdentity,
    };
    use extenddb_storage::error::StorageError;
    impl TableEngine for super::super::RmTable {
        fn create_table(
            &self,
            account_id: &str,
            input: CreateTableInput,
        ) -> BoxFuture<'_, Result<TableDescription, StorageError>> {
            self.create_table_checked(account_id, input) // OVERRIDE
        }
        fn delete_table(
            &self,
            account_id: &str,
            input: DeleteTableInput,
        ) -> BoxFuture<'_, Result<TableDescription, StorageError>> {
            self.delete_table_and_data(account_id, input) // OVERRIDE
        }
        fn describe_table(
            &self,
            account_id: &str,
            input: DescribeTableInput,
        ) -> BoxFuture<'_, Result<TableDescription, StorageError>> {
            self.inner.describe_table(account_id, input)
        }
        fn list_tables(
            &self,
            account_id: &str,
            input: ListTablesInput,
        ) -> BoxFuture<'_, Result<ListTablesOutput, StorageError>> {
            self.inner.list_tables(account_id, input)
        }
        fn update_table(
            &self,
            account_id: &str,
            input: UpdateTableInput,
        ) -> BoxFuture<'_, Result<TableDescription, StorageError>> {
            self.update_table_checked(account_id, input) // OVERRIDE
        }
        fn table_key_info(
            &self,
            account_id: &str,
            table_name: &str,
        ) -> BoxFuture<'_, Result<TableKeyInfo, StorageError>> {
            self.inner.table_key_info(account_id, table_name)
        }
        fn index_info(
            &self,
            account_id: &str,
            table_name: &str,
            index_name: &str,
        ) -> BoxFuture<'_, Result<IndexInfo, StorageError>> {
            self.inner.index_info(account_id, table_name, index_name)
        }
        fn index_info_by_table_id(
            &self,
            table_id: &str,
            index_name: &str,
        ) -> BoxFuture<'_, Result<IndexInfo, StorageError>> {
            self.inner.index_info_by_table_id(table_id, index_name)
        }
    }
}
mod meta_fwd {
        use extenddb_storage::*;
    use extenddb_storage::backend::{Backend, BackendAlreadySet, backend_name, set_backend, try_backend};
    use extenddb_storage::backup_catalog::{
        BackupCatalog, JobClaim, JobPermit, LegacyBackupReader, MaintenanceClaim,
    };
    use extenddb_storage::backup_definition::{
        BackupRestoreSource, RestoreRequest, RestoreSource, RestoreTableOverrides,
    };
    use extenddb_storage::restore_engine::{BulkLoadFile, Finished, RestoreEngine};
    use extenddb_storage::snapshot::{SnapshotEngine, SnapshotInfo, TableSnapshot};
    use extenddb_storage::transact::{IdempotencyKey, TransactGetOp, TransactWriteOp};
    use extenddb_storage::server_components::{
        BackendError, KeySource, ServerComponents, ServerComponentsFactory, create_server_components,
    };
    use extenddb_storage::hooks::{CancellationToken, ServerRuntimeHooks, WorkerContext, sleep_or_shutdown};
    use std::sync::Arc;
    use futures::future::BoxFuture;
    use extenddb_core::expression::{Expr, ExpressionMaps, KeyCondition, UpdateAction};
    use extenddb_core::types::{
        AttributeValue, CreateTableInput, DeleteTableInput, DescribeStreamInput, DescribeTableInput,
        IndexInfo, Item, ListTablesInput, ListTablesOutput, StreamDescription, StreamRecord,
        StreamSummary, StreamViewType, TableDescription, TableKeyInfo, Tag, TimeToLiveDescription,
        UpdateTableInput, UserIdentity,
    };
    use extenddb_storage::error::StorageError;
    impl MetadataEngine for super::super::RmMeta {
        fn describe_ttl(
            &self,
            account_id: &str,
            table_name: &str,
        ) -> BoxFuture<'_, Result<TimeToLiveDescription, StorageError>> {
            self.inner.describe_ttl(account_id, table_name)
        }
        fn update_ttl(
            &self,
            account_id: &str,
            table_name: &str,
            attribute_name: &str,
            enabled: bool,
        ) -> BoxFuture<'_, Result<(), StorageError>> {
            self.update_ttl_checked(account_id, table_name, attribute_name, enabled) // OVERRIDE
        }
        fn tag_resource(&self, arn: &str, tags: &[Tag]) -> BoxFuture<'_, Result<(), StorageError>> {
            self.inner.tag_resource(arn, tags)
        }
        fn untag_resource(
            &self,
            arn: &str,
            tag_keys: &[String],
        ) -> BoxFuture<'_, Result<(), StorageError>> {
            self.inner.untag_resource(arn, tag_keys)
        }
        fn list_tags(&self, arn: &str) -> BoxFuture<'_, Result<Vec<Tag>, StorageError>> {
            self.inner.list_tags(arn)
        }
        fn tables_with_ttl(
            &self,
            account_id: &str,
        ) -> BoxFuture<'_, Result<Vec<(String, String)>, StorageError>> {
            self.inner.tables_with_ttl(account_id)
        }
        fn all_tables_with_ttl(&self) -> BoxFuture<'_, Result<Vec<TtlTableInfo>, StorageError>> {
            self.inner.all_tables_with_ttl()
        }
        fn all_tables_with_ttl_index_ready(
            &self,
        ) -> BoxFuture<'_, Result<Vec<TtlTableInfo>, StorageError>> {
            self.inner.all_tables_with_ttl_index_ready()
        }
        fn create_ttl_index(
            &self,
            account_id: &str,
            table_name: &str,
            ttl_attribute: &str,
        ) -> BoxFuture<'_, Result<(), StorageError>> {
            self.inner.create_ttl_index(account_id, table_name, ttl_attribute)
        }
        fn drop_ttl_index(
            &self,
            account_id: &str,
            table_name: &str,
            ttl_attribute: &str,
        ) -> BoxFuture<'_, Result<(), StorageError>> {
            self.inner.drop_ttl_index(account_id, table_name, ttl_attribute)
        }
        fn find_expired_items_indexed(
            &self,
            account_id: &str,
            table_name: &str,
            ttl_attribute: &str,
            limit: usize,
        ) -> BoxFuture<'_, Result<Vec<Item>, StorageError>> {
            self.inner.find_expired_items_indexed(account_id, table_name, ttl_attribute, limit)
        }
        fn refresh_table_size(
            &self,
            account_id: &str,
            table_name: &str,
        ) -> BoxFuture<'_, Result<(), StorageError>> {
            self.inner.refresh_table_size(account_id, table_name)
        }
        fn list_active_table_names(
            &self,
            account_id: &str,
        ) -> BoxFuture<'_, Result<Vec<String>, StorageError>> {
            self.inner.list_active_table_names(account_id)
        }
        fn all_active_tables(&self) -> BoxFuture<'_, Result<Vec<(String, String)>, StorageError>> {
            self.inner.all_active_tables()
        }
    }
}
mod restore_stub {
        use extenddb_storage::*;
    use extenddb_storage::restore_engine::*;
    use extenddb_core::types::Item;
    use futures::future::BoxFuture;
    use futures::stream::BoxStream;
    use extenddb_storage::backup_catalog::{JobClaim, RestoreTargetKey};
    use extenddb_storage::error::StorageError;
    impl RestoreEngine for super::super::RmRestore {
        fn bulk_load<'a>(
            &'a self,
            target: &'a RestoreTargetKey,
            claim: &'a dyn JobClaim,
            file: BulkLoadFile,
            items: BoxStream<'a, Result<Item, StorageError>>,
        ) -> BoxFuture<'a, Result<u64, StorageError>> {
            self.inner.bulk_load(target, claim, file, items)
        }
        fn finish_restore<'a>(
            &'a self,
            target: &'a RestoreTargetKey,
            claim: &'a dyn JobClaim,
            item_count: u64,
            size_bytes: u64,
        ) -> BoxFuture<'a, Result<Finished, StorageError>> {
            self.finish_restore_valkey(target, claim, item_count, size_bytes) // OVERRIDE
        }
        fn count_restore_target<'a>(
            &'a self,
            key: &'a RestoreTargetKey,
        ) -> BoxFuture<'a, Result<u64, StorageError>> {
            self.inner.count_restore_target(key)
        }
        fn restore_target_ready<'a>(
            &'a self,
            key: &'a RestoreTargetKey,
        ) -> BoxFuture<'a, Result<bool, StorageError>> {
            self.inner.restore_target_ready(key)
        }
        fn read_restore_progress<'a>(
            &'a self,
            key: &'a RestoreTargetKey,
        ) -> BoxFuture<'a, Result<Vec<(u32, u64)>, StorageError>> {
            self.inner.read_restore_progress(key)
        }
        fn sweep_restore_progress<'a>(
            &'a self,
            running: &'a [String],
        ) -> BoxFuture<'a, Result<u64, StorageError>> {
            self.inner.sweep_restore_progress(running)
        }
    }
}
mod snapshot_stub {
        use extenddb_storage::*;
    use extenddb_storage::snapshot::*;
    use extenddb_core::backup_format::{BackupGsi, BackupLsi, KeyOrder, SourceTableSchema};
    use extenddb_core::types::{
        BillingMode, IndexStatus, Item, ProvisionedThroughput, ProvisionedThroughputDescription,
        TableDescription, TimeToLiveDescription, VectorIndexSpecification,
    };
    use futures::future::BoxFuture;
    use futures::stream::BoxStream;
    use extenddb_storage::error::StorageError;
    use extenddb_core::backup_format::SnapshotDescriptor as SnapshotInfo;
    impl SnapshotEngine for super::super::RmRestore {
        fn open_table_snapshot(
            &self,
            account_id: &str,
            table_name: &str,
        ) -> BoxFuture<'_, Result<TableSnapshot, StorageError>> {
            self.open_table_snapshot_valkey(account_id, table_name) // OVERRIDE
        }
    }
}

mod stream_fwd {
        use extenddb_storage::*;
    use extenddb_storage::backend::{Backend, BackendAlreadySet, backend_name, set_backend, try_backend};
    use extenddb_storage::backup_catalog::{
        BackupCatalog, JobClaim, JobPermit, LegacyBackupReader, MaintenanceClaim,
    };
    use extenddb_storage::backup_definition::{
        BackupRestoreSource, RestoreRequest, RestoreSource, RestoreTableOverrides,
    };
    use extenddb_storage::restore_engine::{BulkLoadFile, Finished, RestoreEngine};
    use extenddb_storage::snapshot::{SnapshotEngine, SnapshotInfo, TableSnapshot};
    use extenddb_storage::transact::{IdempotencyKey, TransactGetOp, TransactWriteOp};
    use extenddb_storage::server_components::{
        BackendError, KeySource, ServerComponents, ServerComponentsFactory, create_server_components,
    };
    use extenddb_storage::hooks::{CancellationToken, ServerRuntimeHooks, WorkerContext, sleep_or_shutdown};
    use std::sync::Arc;
    use futures::future::BoxFuture;
    use extenddb_core::expression::{Expr, ExpressionMaps, KeyCondition, UpdateAction};
    use extenddb_core::types::{
        AttributeValue, CreateTableInput, DeleteTableInput, DescribeStreamInput, DescribeTableInput,
        IndexInfo, Item, ListTablesInput, ListTablesOutput, StreamDescription, StreamRecord,
        StreamSummary, StreamViewType, TableDescription, TableKeyInfo, Tag, TimeToLiveDescription,
        UpdateTableInput, UserIdentity,
    };
    use extenddb_storage::error::StorageError;
    impl StreamEngine for super::super::RmStream {
        fn write_stream_record(
            &self,
            account_id: &str,
            record: &StreamRecord,
            shard_id: &str,
            table_name: &str,
        ) -> BoxFuture<'_, Result<(), StorageError>> {
            self.write_stream_record_valkey(account_id, record, shard_id, table_name) // OVERRIDE
        }
        fn get_stream_records(
            &self,
            account_id: &str,
            stream_arn: &str,
            shard_id: &str,
            after_sequence: Option<&str>,
            limit: i64,
        ) -> BoxFuture<'_, StreamRecordsResult> {
            self.get_stream_records_valkey(account_id, stream_arn, shard_id, after_sequence, limit) // OVERRIDE
        }
        fn describe_stream(
            &self,
            account_id: &str,
            input: &DescribeStreamInput,
        ) -> BoxFuture<'_, Result<StreamDescription, StorageError>> {
            self.describe_stream_valkey(account_id, input) // OVERRIDE
        }
        fn list_streams(
            &self,
            account_id: &str,
            table_name: Option<&str>,
            limit: i64,
            exclusive_start_stream_arn: Option<&str>,
        ) -> BoxFuture<'_, StreamListResult> {
            self.inner.list_streams(account_id, table_name, limit, exclusive_start_stream_arn)
        }
        fn cleanup_expired_stream_records(
            &self,
            retention_hours: i64,
        ) -> BoxFuture<'_, Result<u64, StorageError>> {
            self.cleanup_expired_stream_records_valkey(retention_hours) // OVERRIDE
        }
        fn assign_shard(
            &self,
            account_id: &str,
            table_name: &str,
            partition_key: &str,
        ) -> BoxFuture<'_, Result<String, StorageError>> {
            self.inner.assign_shard(account_id, table_name, partition_key)
        }
        fn next_sequence_number(&self, shard_id: &str) -> BoxFuture<'_, Result<String, StorageError>> {
            self.inner.next_sequence_number(shard_id)
        }
        fn first_sequence_number_at_or_after(
            &self,
            shard_id: &str,
            at_ms: i64,
        ) -> BoxFuture<'_, Result<Option<String>, StorageError>> {
            self.inner.first_sequence_number_at_or_after(shard_id, at_ms)
        }
        fn sequence_number_width(&self) -> usize {
            self.inner.sequence_number_width()
        }
        fn validate_shard(
            &self,
            account_id: &str,
            stream_arn: &str,
            shard_id: &str,
        ) -> BoxFuture<'_, Result<(), StorageError>> {
            self.inner.validate_shard(account_id, stream_arn, shard_id)
        }
        fn latest_sequence_number(
            &self,
            shard_id: &str,
        ) -> BoxFuture<'_, Result<Option<String>, StorageError>> {
            self.latest_sequence_number_valkey(shard_id) // OVERRIDE
        }
    }
}
