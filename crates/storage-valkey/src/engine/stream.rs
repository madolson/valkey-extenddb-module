// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! StreamEngine. Shards and lineage live in the table record (`shards`,
//! `desc.latest_stream_label`, `desc.stream_specification`), named by
//! `stream_lineage::shard_id`; records live in one module log per shard
//! (`p::log_key`), appended by the data commands in the same command as the
//! write. Sequence numbers are 40 digits: 20 of replication epoch, 20 of the
//! shard's counter (`sequence_number_width` = 40), so a number minted after a
//! failover sorts after every number minted before it. Each record keeps its
//! creation time (the same clock read as ApproximateCreationDateTime), which
//! `first_sequence_number_at_or_after` seeks on.

use std::sync::Arc;

use extenddb_core::types::{DescribeStreamInput, StreamDescription, StreamRecord};
use extenddb_storage::error::StorageError;
use extenddb_storage::stream_lineage;
use extenddb_storage::util::{parse_stream_arn, shard_does_not_exist, stream_arn, stream_does_not_exist, stream_not_found};
use extenddb_storage::{StreamEngine, StreamListResult, StreamRecordsResult};
use futures::future::BoxFuture;
use redis::Value;
use xv_ddb_proto as p;

use super::data::{arr, bytes};
use super::table::{shard_rows, stream_row};
use super::Core;

pub struct NativeStream(pub Arc<Core>);

/// Records dropped per `DDB.STRIM` (retention).
const TRIM_BATCH: u64 = 1000;

impl Core {
    fn log(&self, shard_id: &str) -> Vec<u8> {
        p::log_key(&self.prefix, shard_id)
    }

    pub async fn trim_streams(&self, retention_hours: i64) -> Result<u64, StorageError> {
        let cutoff = super::now_ms().saturating_sub(retention_hours.max(0).saturating_mul(3_600_000)).max(0);
        // Standalone: one registry of every shard log. Cluster layout: one per
        // table, in the table's slot, so trim table by table.
        let dirs: Vec<Vec<u8>> = if p::table_slot() {
            self.records_of("tblall").await?.iter().filter(|r| !r.shards.is_empty()).map(|r| p::streams_dir_key(&self.prefix, &r.table_id)).collect()
        } else {
            vec![p::streams_dir_key(&self.prefix, "")]
        };
        let mut total = 0u64;
        for d in dirs {
            loop {
                let v = self.cmd(redis::cmd("DDB.STRIM").arg(d.as_slice()).arg(cutoff).arg(TRIM_BATCH)).await?;
                let n = match v {
                    Value::Int(n) => n.max(0) as u64,
                    _ => 0,
                };
                total += n;
                if n < TRIM_BATCH {
                    break;
                }
            }
        }
        Ok(total)
    }
}

impl StreamEngine for NativeStream {
    fn write_stream_record(&self, _account_id: &str, record: &StreamRecord, shard_id: &str, _table_name: &str) -> BoxFuture<'_, Result<(), StorageError>> {
        let k = self.0.log(shard_id);
        let json = serde_json::to_vec(record).map_err(|e| StorageError::Internal(e.to_string()));
        let seq = record.dynamodb.sequence_number.clone();
        let ms = record.dynamodb.approximate_creation_date_time.max(0).saturating_mul(1000);
        Box::pin(async move {
            self.0.cmd(redis::cmd("DDB.SAPPEND").arg(k).arg(&self.0.prefix).arg(seq).arg(ms).arg(json?)).await?;
            Ok(())
        })
    }

    fn get_stream_records(&self, account_id: &str, stream_arn: &str, shard_id: &str, after_sequence: Option<&str>, limit: i64) -> BoxFuture<'_, StreamRecordsResult> {
        let (a, arn, shard) = (account_id.to_owned(), stream_arn.to_owned(), shard_id.to_owned());
        let after = after_sequence.filter(|s| !s.is_empty()).map(str::to_owned);
        Box::pin(async move {
            let (table_name, label) = parse_stream_arn(&arn)?;
            let rec = self.0.load(&a, &table_name).await?.map(|(r, _)| r);
            // A shard outside the ARN's stream reads as "Stream does not exist"
            // (storage-sqlite's GetRecords; StreamEngine::get_stream_records).
            stream_lineage::validate_shard(rec.as_ref().map(stream_row).as_ref(), &label, &rec.as_ref().map(shard_rows).unwrap_or_default(), &shard).map_err(|e| {
                if e.to_string() == shard_does_not_exist().to_string() { stream_does_not_exist() } else { e }
            })?;
            let mut pl = Vec::new();
            match after.as_deref() {
                None => pl.push(0),
                Some(s) => {
                    let v = p::parse_seq(s).ok_or_else(|| StorageError::Validation("Invalid SequenceNumber".into()))?;
                    pl.push(1);
                    p::put_u128(&mut pl, v);
                }
            }
            p::put_varint(&mut pl, limit.max(0) as u64);
            let recs = arr(self.0.cmd(redis::cmd("DDB.SREAD").arg(self.0.log(&shard)).arg(pl)).await?)?
                .iter()
                .filter_map(bytes)
                .map(|b| serde_json::from_slice::<StreamRecord>(&b).map_err(|e| StorageError::Internal(e.to_string())))
                .collect::<Result<Vec<_>, _>>()?;
            let last = recs.last().map(|r| r.dynamodb.sequence_number.clone());
            Ok((recs, last))
        })
    }

    fn describe_stream(&self, account_id: &str, input: &DescribeStreamInput) -> BoxFuture<'_, Result<StreamDescription, StorageError>> {
        let a = account_id.to_owned();
        let (arn, limit, start) = (input.stream_arn.clone(), input.limit, input.exclusive_start_shard_id.clone());
        Box::pin(async move {
            let (table_name, label) = parse_stream_arn(&arn)?;
            let (rec, _) = self.0.load(&a, &table_name).await?.ok_or_else(|| stream_not_found(&arn))?;
            stream_lineage::describe_stream(arn, &stream_row(&rec), rec.desc.key_schema.clone(), label, &shard_rows(&rec), limit, start.as_deref())
        })
    }

    fn list_streams(&self, account_id: &str, table_name: Option<&str>, limit: i64, exclusive_start_stream_arn: Option<&str>) -> BoxFuture<'_, StreamListResult> {
        let a = account_id.to_owned();
        let t = table_name.map(str::to_owned);
        let start = exclusive_start_stream_arn.map(str::to_owned);
        Box::pin(async move {
            let start = start.as_deref().map(parse_stream_arn).transpose()?;
            let recs: Vec<_> = self.0.account_records(&a).await?.into_iter().filter(|r| r.desc.latest_stream_label.is_some()).collect();
            let tables: Vec<_> = recs.iter().map(stream_row).collect();
            let shards: Vec<_> = recs.iter().flat_map(shard_rows).collect();
            stream_lineage::list_streams(&tables, &shards, t.as_deref(), limit, start, |tn, l| stream_arn(&self.0.region, &a, tn, l))
        })
    }

    fn cleanup_expired_stream_records(&self, retention_hours: i64) -> BoxFuture<'_, Result<u64, StorageError>> {
        Box::pin(async move { self.0.trim_streams(retention_hours).await })
    }

    fn assign_shard(&self, account_id: &str, table_name: &str, partition_key: &str) -> BoxFuture<'_, Result<String, StorageError>> {
        let (a, n, pk) = (account_id.to_owned(), table_name.to_owned(), partition_key.to_owned());
        Box::pin(async move {
            let (rec, _) = self.0.load(&a, &n).await?.ok_or_else(|| StorageError::TableNotFound(n.clone()))?;
            let mut open: Vec<String> = rec.shards.iter().filter(|s| s.end.is_none()).map(|s| s.shard_id.clone()).collect();
            open.sort();
            if open.is_empty() {
                return Err(StorageError::Internal(format!("No stream shards for table {n}")));
            }
            Ok(open[p::crc32(pk.as_bytes()) as usize % open.len()].clone())
        })
    }

    fn next_sequence_number(&self, _shard_id: &str) -> BoxFuture<'_, Result<String, StorageError>> {
        Box::pin(async move {
            let (e, n): (Option<i64>, i64) = self
                .0
                .client
                .pipe(redis::pipe().cmd("GET").arg(p::epoch_keys(Some("c")).0).cmd("INCR").arg(self.0.cat.key(&["seqctr"])))
                .await
                .map_err(crate::errors::map_redis)?;
            Ok(p::format_seq((u128::from(e.unwrap_or(0).max(1) as u64) << 64) | u128::from(n.max(0) as u64)))
        })
    }

    fn sequence_number_width(&self) -> usize {
        p::SEQ_WIDTH
    }

    fn validate_shard(&self, account_id: &str, stream_arn: &str, shard_id: &str) -> BoxFuture<'_, Result<(), StorageError>> {
        let (a, arn, shard) = (account_id.to_owned(), stream_arn.to_owned(), shard_id.to_owned());
        Box::pin(async move {
            let (table_name, label) = parse_stream_arn(&arn)?;
            let rec = self.0.load(&a, &table_name).await?.map(|(r, _)| r);
            stream_lineage::validate_shard(rec.as_ref().map(stream_row).as_ref(), &label, &rec.as_ref().map(shard_rows).unwrap_or_default(), &shard)
        })
    }

    fn latest_sequence_number(&self, shard_id: &str) -> BoxFuture<'_, Result<Option<String>, StorageError>> {
        let k = self.0.log(shard_id);
        Box::pin(async move { Ok(bytes(&self.0.cmd(redis::cmd("DDB.SLAST").arg(k)).await?).map(|b| String::from_utf8_lossy(&b).into_owned())) })
    }

    fn first_sequence_number_at_or_after(&self, shard_id: &str, at_ms: i64) -> BoxFuture<'_, Result<Option<String>, StorageError>> {
        let k = self.0.log(shard_id);
        Box::pin(async move { Ok(bytes(&self.0.cmd(redis::cmd("DDB.SFIRST").arg(k).arg(at_ms)).await?).map(|b| String::from_utf8_lossy(&b).into_owned())) })
    }
}
