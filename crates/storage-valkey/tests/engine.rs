// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! Engine tests against a live Valkey with the xvddb module
//! (`tests/stress/module-native/engine.sh` starts one and sets
//! `XV_TEST_VALKEY_URL`). Each test is one of the gaps the hybrid layout had:
//! GSI status during an incremental backfill (4a), exact counters (4b),
//! stream ids, retention and epoch sequence numbers (4c), the TTL expiry
//! index (4d), incremental DeleteTable (4e). Skipped without the variable.

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use extenddb_core::expression::{parse_update, tokenize, ExpressionMaps};
use extenddb_core::types::{
    item_size_bytes, AttributeDefinition, AttributeValue, CreateGsiAction, CreateTableInput, DeleteTableInput, DescribeStreamInput,
    DescribeTableInput, GlobalSecondaryIndexUpdate, Item, KeySchemaElement, KeyType, Projection, ProjectionType,
    ScalarAttributeType, StreamSpecification, StreamViewType, TableStatus, UpdateTableInput,
};
use extenddb_storage::error::StorageError;
use extenddb_storage::management_store::{OpResult, SettingsStore};
use extenddb_storage_valkey::config::ValkeyConfig;
use extenddb_storage_valkey::engine::{build_engine, NativeEngine};
use futures::future::BoxFuture;

const ACCT: &str = "000000000001";

struct Delay(&'static str);
impl SettingsStore for Delay {
    fn get_setting(&self, key: &str) -> BoxFuture<'_, OpResult<Option<String>>> {
        let v = (key == "control_plane_delay_seconds").then(|| self.0.to_owned());
        Box::pin(async move { Ok(v) })
    }
    fn set_setting(&self, _: &str, _: &str) -> BoxFuture<'_, OpResult<()>> {
        Box::pin(async { Ok(()) })
    }
    fn list_settings(&self) -> BoxFuture<'_, OpResult<Vec<(String, String)>>> {
        Box::pin(async { Ok(vec![]) })
    }
}

async fn engine(delay: &'static str) -> Option<(NativeEngine, redis::aio::MultiplexedConnection)> {
    let url = std::env::var("XV_TEST_VALKEY_URL").ok()?;
    let mut t = toml::Table::new();
    t.insert("url".into(), url.clone().into());
    t.insert("profile".into(), "ephemeral".into());
    t.insert("key_prefix".into(), format!("t{}", uuid::Uuid::new_v4().simple()).into());
    let sec = ValkeyConfig::from_table(&t).unwrap().valkey;
    let e = build_engine(&sec, "us-east-1").await.unwrap();
    e.core.set_settings(Arc::new(Delay(delay)));
    let mut c = redis::Client::open(url).unwrap().get_multiplexed_async_connection().await.unwrap();
    // CreateTable requires the account record.
    let _: i64 = redis::cmd("HSET").arg(e.core.cat.key(&["acct", ACCT])).arg("d").arg("{}").arg("v").arg("1").query_async(&mut c).await.unwrap();
    Some((e, c))
}

fn s(v: &str) -> AttributeValue {
    AttributeValue::S(v.into())
}
fn n(v: i64) -> AttributeValue {
    AttributeValue::N(v.to_string())
}
fn item(kv: &[(&str, AttributeValue)]) -> Item {
    kv.iter().map(|(k, v)| ((*k).to_owned(), v.clone())).collect()
}
fn ks(h: &str, r: Option<&str>) -> Vec<KeySchemaElement> {
    let mut v = vec![KeySchemaElement { attribute_name: h.into(), key_type: KeyType::Hash }];
    if let Some(r) = r {
        v.push(KeySchemaElement { attribute_name: r.into(), key_type: KeyType::Range });
    }
    v
}
fn ad(name: &str, t: ScalarAttributeType) -> AttributeDefinition {
    AttributeDefinition { attribute_name: name.into(), attribute_type: t }
}
fn no_maps() -> ExpressionMaps {
    ExpressionMaps::new(HashMap::new(), HashMap::new())
}

async fn create(e: &NativeEngine, name: &str, stream: Option<StreamViewType>) {
    let input = CreateTableInput {
        table_name: name.into(),
        key_schema: ks("pk", Some("sk")),
        attribute_definitions: vec![ad("pk", ScalarAttributeType::S), ad("sk", ScalarAttributeType::N)],
        stream_specification: stream.map(|v| StreamSpecification { stream_enabled: true, stream_view_type: Some(v) }),
        ..Default::default()
    };
    e.table.create_table(ACCT, input).await.unwrap();
    // CREATING for the control-plane delay, then the worker flips it.
    for _ in 0..100 {
        e.core.step_tables().await.unwrap();
        if describe(e, name).await.table_status == TableStatus::Active {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    panic!("table {name} never became ACTIVE");
}

async fn describe(e: &NativeEngine, name: &str) -> extenddb_core::types::TableDescription {
    e.table.describe_table(ACCT, DescribeTableInput { table_name: name.into() }).await.unwrap()
}

async fn scan_all(e: &NativeEngine, name: &str, index: Option<&str>) -> Vec<Item> {
    let ki = e.table.table_key_info(ACCT, name).await.unwrap();
    let mut out = Vec::new();
    let mut esk: Option<Item> = None;
    loop {
        let (items, lek) = e.data.scan(&ki, Some(100), esk.as_ref(), None, None, index).await.unwrap();
        out.extend(items);
        match lek {
            Some(k) => esk = Some(k),
            None => return out,
        }
    }
}

macro_rules! need {
    ($d:expr) => {
        match engine($d).await {
            Some(x) => x,
            None => {
                eprintln!("XV_TEST_VALKEY_URL unset: skipped");
                return;
            }
        }
    };
}

/// 4a: a GSI added by UpdateTable stays CREATING (and unqueryable) until its
/// bounded backfill reaches the end; writes during the backfill maintain it.
#[tokio::test]
async fn gsi_creating_until_incremental_backfill_done() {
    let (e, _c) = need!("0");
    create(&e, "g", None).await;
    let ki = e.table.table_key_info(ACCT, "g").await.unwrap();
    for i in 0..1000 {
        e.data.put_item(&ki, item(&[("pk", s(&format!("p{}", i % 50))), ("sk", n(i)), ("gk", s(&format!("g{}", i % 7)))]), false, None, &no_maps(), None).await.unwrap();
    }
    let out = e
        .table
        .update_table(
            ACCT,
            UpdateTableInput {
                table_name: "g".into(),
                billing_mode: None,
                table_throughput_mode: None,
                provisioned_throughput: None,
                deletion_protection_enabled: None,
                global_secondary_index_updates: Some(vec![GlobalSecondaryIndexUpdate {
                    create: Some(CreateGsiAction {
                        index_name: "byg".into(),
                        key_schema: ks("gk", Some("sk")),
                        projection: Projection { projection_type: ProjectionType::All, non_key_attributes: None },
                        provisioned_throughput: None,
                        warm_throughput: None,
                    }),
                    update: None,
                    delete: None,
                }]),
                attribute_definitions: Some(vec![ad("gk", ScalarAttributeType::S), ad("sk", ScalarAttributeType::N)]),
                stream_specification: None,
                table_class: None,
                on_demand_throughput: None,
                vector_index_updates: None,
                warm_throughput: None,
                sse_specification: None,
            },
        )
        .await
        .unwrap();
    let st = |d: &extenddb_core::types::TableDescription| d.global_secondary_indexes.as_ref().unwrap()[0].index_status.clone();
    assert_eq!(st(&out), "CREATING");
    assert!(matches!(e.table.index_info(ACCT, "g", "byg").await, Err(StorageError::IndexNotFound(_))), "a CREATING GSI is not queryable");
    let ki2 = e.table.table_key_info(ACCT, "g").await.unwrap();
    let mut steps = 0;
    loop {
        // Between steps: writes with the old key info (no GSI) and new ones.
        e.data.put_item(&ki, item(&[("pk", s("late")), ("sk", n(steps)), ("gk", s("gL"))]), false, None, &no_maps(), None).await.unwrap();
        let key = item(&[("pk", s("p0")), ("sk", n(steps * 50))]);
        let acts = parse_update(&tokenize("SET gk = :v").unwrap()).unwrap();
        let maps = ExpressionMaps::new(HashMap::new(), HashMap::from([("v".to_owned(), s("gMoved"))]));
        e.data.update_item(&ki, &key, &acts, false, false, None, &maps, None).await.unwrap();
        e.data.delete_item(&ki2, &item(&[("pk", s("p1")), ("sk", n(1 + steps * 50))]), false, None, &no_maps(), None).await.unwrap();
        e.core.step_tables().await.unwrap();
        steps += 1;
        let d = describe(&e, "g").await;
        if st(&d) == "ACTIVE" {
            break;
        }
        assert_eq!(st(&d), "CREATING");
        assert!(steps < 100);
    }
    println!("4a: backfill of 1000 items took {steps} bounded steps (batch {}); CREATING until the last", extenddb_storage_valkey::engine::worker::BACKFILL_BATCH);
    assert!(steps >= 4, "1000 items at 256 per step is at least 4 steps");
    let base = scan_all(&e, "g", None).await;
    let idx = scan_all(&e, "g", Some("byg")).await;
    let want: BTreeSet<String> = base.iter().filter(|i| i.contains_key("gk")).map(|i| format!("{:?}", i)).collect();
    let got: BTreeSet<String> = idx.iter().map(|i| format!("{:?}", i)).collect();
    println!("4a: base items with gk {}, GSI entries {}", want.len(), got.len());
    assert_eq!(want, got, "GSI entries equal the base items after concurrent writes");
}

/// 4b: ItemCount and TableSizeBytes are exact after puts, updates, deletes
/// and transactions.
#[tokio::test]
async fn counters_are_exact() {
    let (e, _c) = need!("0");
    create(&e, "c", None).await;
    let ki = e.table.table_key_info(ACCT, "c").await.unwrap();
    for i in 0..300 {
        e.data.put_item(&ki, item(&[("pk", s(&format!("p{}", i % 10))), ("sk", n(i)), ("pad", s(&"x".repeat((i % 13) as usize)))]), false, None, &no_maps(), None).await.unwrap();
    }
    for i in 0..100 {
        e.data.delete_item(&ki, &item(&[("pk", s(&format!("p{}", i % 10))), ("sk", n(i))]), false, None, &no_maps(), None).await.unwrap();
    }
    let acts = parse_update(&tokenize("SET big = :b").unwrap()).unwrap();
    let maps = ExpressionMaps::new(HashMap::new(), HashMap::from([("b".to_owned(), s(&"y".repeat(500)))]));
    for i in 100..150 {
        e.data.update_item(&ki, &item(&[("pk", s(&format!("p{}", i % 10))), ("sk", n(i))]), &acts, false, false, None, &maps, None).await.unwrap();
    }
    // Overwrite with a put, and a delete of a missing item (no change).
    e.data.put_item(&ki, item(&[("pk", s("p0")), ("sk", n(200))]), false, None, &no_maps(), None).await.unwrap();
    e.data.delete_item(&ki, &item(&[("pk", s("nope")), ("sk", n(1))]), false, None, &no_maps(), None).await.unwrap();
    let (ti, tk, m) = (item(&[("pk", s("t")), ("sk", n(1)), ("a", n(1))]), item(&[("pk", s("p1")), ("sk", n(201))]), no_maps());
    let ops = vec![
        extenddb_storage::TransactWriteOp::Put { key_info: &ki, item: &ti, condition: None, maps: &m, return_values_on_ccf: Default::default(), stream: None },
        extenddb_storage::TransactWriteOp::Delete { key_info: &ki, key: &tk, condition: None, maps: &m, return_values_on_ccf: Default::default(), stream: None },
    ];
    e.data.transact_write_items(&ops, None).await.unwrap();
    let all = scan_all(&e, "c", None).await;
    let want_n = all.len() as i64;
    let want_b: i64 = all.iter().map(|i| item_size_bytes(i) as i64).sum();
    let d = describe(&e, "c").await;
    println!("4b: scan {want_n} items / {want_b} bytes; DescribeTable ItemCount {} TableSizeBytes {}", d.item_count, d.table_size_bytes);
    assert_eq!((d.item_count, d.table_size_bytes), (want_n, want_b));
}

/// 4c: lineage shard ids, 40-digit sequence numbers led by the epoch, a
/// number minted after a failover that lost the log's tail sorts after every
/// earlier one, retention honors its argument, AT_TIMESTAMP seeks on the
/// stored creation time.
#[tokio::test]
async fn streams_lineage_epoch_retention_at_timestamp() {
    let (e, mut c) = need!("0");
    create(&e, "s", Some(StreamViewType::NewAndOldImages)).await;
    let d = describe(&e, "s").await;
    let arn = d.latest_stream_arn.clone().unwrap();
    let sd = e.stream.describe_stream(ACCT, &DescribeStreamInput { stream_arn: arn.clone(), limit: None, exclusive_start_shard_id: None }).await.unwrap();
    assert_eq!(sd.shards.len(), 4);
    for sh in &sd.shards {
        assert!(extenddb_storage::stream_lineage::parse_shard_id(&d.table_id, &sh.shard_id).is_some_and(|(k, _)| matches!(k, extenddb_storage::stream_lineage::ShardStream::Labelled { .. })), "lineage shard id {}", sh.shard_id);
    }
    assert_eq!(e.stream.sequence_number_width(), 40);
    let ki = e.table.table_key_info(ACCT, "s").await.unwrap();
    let cap = extenddb_storage::StreamCapture { view_type: StreamViewType::NewAndOldImages, user_identity: None, region: Arc::from("us-east-1") };
    let put = |i: i64| item(&[("pk", s("one")), ("sk", n(i))]);
    let t0 = extenddb_storage_valkey::engine::now_ms_pub();
    e.data.put_item(&ki, put(1), false, None, &no_maps(), Some(&cap)).await.unwrap();
    let shard = e.stream.assign_shard(ACCT, "s", "one").await.unwrap();
    let log = xv_ddb_proto::log_key(&e.core.prefix, &shard);
    let dump: Vec<u8> = redis::cmd("DUMP").arg(&log).query_async(&mut c).await.unwrap();
    tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    let t1 = extenddb_storage_valkey::engine::now_ms_pub();
    e.data.put_item(&ki, put(2), false, None, &no_maps(), Some(&cap)).await.unwrap();
    e.data.put_item(&ki, put(3), false, None, &no_maps(), Some(&cap)).await.unwrap();
    let (recs, _) = e.stream.get_stream_records(ACCT, &arn, &shard, None, 100).await.unwrap();
    assert_eq!(recs.len(), 3);
    let before_max = recs.iter().map(|r| r.dynamodb.sequence_number.clone()).max().unwrap();
    for r in &recs {
        assert_eq!(r.dynamodb.sequence_number.len(), 40);
    }
    println!("4c: sequence numbers before failover: {:?}", recs.iter().map(|r| &r.dynamodb.sequence_number).collect::<Vec<_>>());
    // AT_TIMESTAMP: the first record at or after t1 is the second one.
    let at = e.stream.first_sequence_number_at_or_after(&shard, t1).await.unwrap();
    assert_eq!(at.as_deref(), Some(recs[1].dynamodb.sequence_number.as_str()), "AT_TIMESTAMP {t1} (t0 {t0})");
    assert_eq!(e.stream.first_sequence_number_at_or_after(&shard, t1 + 3_600_000).await.unwrap(), None);
    // Failover that lost the tail: the log goes back to one record, the epoch moves on.
    let _: () = redis::cmd("RESTORE").arg(&log).arg(0).arg(dump).arg("REPLACE").query_async(&mut c).await.unwrap();
    let _: i64 = redis::cmd("INCR").arg("xvddb:epoch").query_async(&mut c).await.unwrap();
    e.data.put_item(&ki, put(4), false, None, &no_maps(), Some(&cap)).await.unwrap();
    let (recs2, _) = e.stream.get_stream_records(ACCT, &arn, &shard, None, 100).await.unwrap();
    let newest = recs2.last().unwrap().dynamodb.sequence_number.clone();
    println!("4c: after failover (log lost 2 records, epoch+1): newest {newest} > old max {before_max}");
    assert!(newest > before_max, "{newest} > {before_max}");
    // Retention: 1 hour keeps everything, 0 hours drops everything older than now.
    assert_eq!(e.stream.cleanup_expired_stream_records(1).await.unwrap(), 0);
    tokio::time::sleep(std::time::Duration::from_millis(5)).await;
    let dropped = e.stream.cleanup_expired_stream_records(0).await.unwrap();
    println!("4c: retention 1h dropped 0, retention 0h dropped {dropped}");
    assert!(dropped >= 2);
    let (recs3, _) = e.stream.get_stream_records(ACCT, &arn, &shard, None, 100).await.unwrap();
    assert!(recs3.is_empty());
}

/// 4d: TTL through the expiry index: writes keep it, enabling on a populated
/// table fills it in bounded steps, the sweep deletes only due items.
#[tokio::test]
async fn ttl_expiry_index() {
    let (e, mut c) = need!("0");
    create(&e, "t", None).await;
    let ki = e.table.table_key_info(ACCT, "t").await.unwrap();
    let now = extenddb_storage_valkey::engine::now_ms_pub() / 1000;
    // Before TTL is enabled: 600 items, a third expired.
    for i in 0..600 {
        let exp = if i % 3 == 0 { now - 10 } else { now + 3600 };
        e.data.put_item(&ki, item(&[("pk", s(&format!("p{}", i % 20))), ("sk", n(i)), ("exp", n(exp))]), false, None, &no_maps(), None).await.unwrap();
    }
    e.metadata.update_ttl(ACCT, "t", "exp", true).await.unwrap();
    e.metadata.create_ttl_index(ACCT, "t", "exp").await.unwrap();
    // After: writes kept by the module (string TTL ignored, as DynamoDB).
    e.data.put_item(&ki, item(&[("pk", s("w")), ("sk", n(1)), ("exp", n(now - 5))]), false, None, &no_maps(), None).await.unwrap();
    e.data.put_item(&ki, item(&[("pk", s("w")), ("sk", n(2)), ("exp", s("soon"))]), false, None, &no_maps(), None).await.unwrap();
    e.data.put_item(&ki, item(&[("pk", s("w")), ("sk", n(3)), ("exp", n(now - 5))]), false, None, &no_maps(), None).await.unwrap();
    let acts = parse_update(&tokenize("SET exp = :f").unwrap()).unwrap();
    let maps = ExpressionMaps::new(HashMap::new(), HashMap::from([("f".to_owned(), n(now + 3600))]));
    e.data.update_item(&ki, &item(&[("pk", s("w")), ("sk", n(3))]), &acts, false, false, None, &maps, None).await.unwrap();
    let zk = xv_ddb_proto::ttl_key(&e.core.prefix, &ki.table_id);
    let zc: i64 = redis::cmd("ZCARD").arg(&zk).query_async(&mut c).await.unwrap();
    assert_eq!(zc, 602, "600 filled + 2 numeric written after");
    assert_eq!(e.metadata.all_tables_with_ttl_index_ready().await.unwrap().len(), 1);
    let deleted = e.core.ttl_sweep(None).await.unwrap();
    let left = scan_all(&e, "t", None).await;
    let zc2: i64 = redis::cmd("ZCARD").arg(&zk).query_async(&mut c).await.unwrap();
    println!("4d: expiry index {zc} entries; sweep deleted {deleted}; {} items left; index now {zc2}", left.len());
    assert_eq!(deleted, 201);
    assert_eq!(left.len(), 402);
    assert_eq!(zc2, 401);
    assert!(left.iter().all(|i| match i.get("exp") {
        Some(AttributeValue::N(v)) => v.parse::<i64>().unwrap() > now,
        _ => true,
    }));
    // Disable: writes stop maintaining it, the index is dropped.
    e.metadata.update_ttl(ACCT, "t", "exp", false).await.unwrap();
    e.metadata.drop_ttl_index(ACCT, "t", "exp").await.unwrap();
    let ex: i64 = redis::cmd("EXISTS").arg(&zk).query_async(&mut c).await.unwrap();
    assert_eq!(ex, 0);
}

/// 4e: DeleteTable: DELETING (delay >= 1 s) then removed, data dropped in
/// bounded steps by the background task, writes with stale key info refused.
#[tokio::test]
async fn delete_table_incremental() {
    let (e, mut c) = need!("1");
    create(&e, "d", None).await;
    let ki = e.table.table_key_info(ACCT, "d").await.unwrap();
    for i in 0..3000 {
        e.data.put_item(&ki, item(&[("pk", s(&format!("p{}", i % 7))), ("sk", n(i))]), false, None, &no_maps(), None).await.unwrap();
    }
    let out = e.table.delete_table(ACCT, DeleteTableInput { table_name: "d".into() }).await.unwrap();
    assert_eq!(out.table_status, TableStatus::Deleting);
    assert_eq!(describe(&e, "d").await.table_status, TableStatus::Deleting);
    assert!(matches!(e.table.table_key_info(ACCT, "d").await, Err(StorageError::TableNotFound(_))));
    // Past the delay the record goes and the data drop starts.
    tokio::time::sleep(std::time::Duration::from_millis(1100)).await;
    e.core.step_tables().await.unwrap();
    assert!(matches!(e.table.describe_table(ACCT, DescribeTableInput { table_name: "d".into() }).await, Err(StorageError::TableNotFound(_))));
    let stale = e.data.put_item(&ki, item(&[("pk", s("zombie")), ("sk", n(1))]), false, None, &no_maps(), None).await;
    assert!(matches!(stale, Err(StorageError::TableNotFound(_))), "stale write refused: {stale:?}");
    let mut steps = 0;
    while e.core.step_drops().await.unwrap() {
        steps += 1;
        assert!(steps < 100);
    }
    let keys: Vec<Vec<u8>> = redis::cmd("KEYS").arg(format!("{}:*{}*", e.core.prefix, ki.table_id)).query_async(&mut c).await.unwrap();
    println!("4e: 3000 items dropped in {steps} DDB.DROPSTEP calls of {}; keys left for the table: {}", extenddb_storage_valkey::engine::worker::DROP_BATCH, keys.len());
    assert!(steps >= 6);
    assert!(keys.is_empty(), "{:?}", keys.iter().map(|k| String::from_utf8_lossy(k).into_owned()).collect::<Vec<_>>());
    // The name is free again.
    create(&e, "d", None).await;
    assert_eq!(describe(&e, "d").await.item_count, 0);
}

/// CreateTable of a taken name is TableAlreadyExists (a failed `DDB.CX` precondition).
#[tokio::test]
async fn duplicate_create_is_already_exists() {
    let (e, _c) = need!("0");
    create(&e, "dup", None).await;
    let input = CreateTableInput { table_name: "dup".into(), key_schema: ks("pk", None), attribute_definitions: vec![ad("pk", ScalarAttributeType::S)], ..Default::default() };
    let r = e.table.create_table(ACCT, input).await;
    assert!(matches!(r, Err(StorageError::TableAlreadyExists(_))), "{r:?}");
}

/// No Query or Scan reply grows with the table: past 8 MiB of items the
/// page ends with a LastEvaluatedKey, and paging returns every item.
#[tokio::test]
async fn pages_are_byte_bounded() {
    let (e, _c) = need!("0");
    create(&e, "big", None).await;
    let ki = e.table.table_key_info(ACCT, "big").await.unwrap();
    // Incompressible (stored items are zstd-compressed).
    let mut x: u64 = 0x9E37_79B9_7F4A_7C15;
    for i in 0..40 {
        let pad: Vec<u8> = (0..350_000)
            .map(|_| {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                x as u8
            })
            .collect();
        e.data.put_item(&ki, item(&[("pk", s("one")), ("sk", n(i)), ("pad", AttributeValue::B(pad))]), false, None, &no_maps(), None).await.unwrap();
    }
    let (first, lek) = e.data.scan(&ki, Some(1000), None, None, None, None).await.unwrap();
    println!("pages: first Scan page {} of 40 items (350 KB each), LEK {}", first.len(), lek.is_some());
    assert!(first.len() < 40 && lek.is_some());
    assert_eq!(scan_all(&e, "big", None).await.len(), 40);
}

/// CreateTable in an account with no record fails in the same `DDB.CX`.
#[tokio::test]
async fn create_needs_the_account() {
    let (e, _c) = need!("0");
    let input = CreateTableInput { table_name: "orphan".into(), key_schema: ks("pk", None), attribute_definitions: vec![ad("pk", ScalarAttributeType::S)], ..Default::default() };
    let r = e.table.create_table("999999999999", input).await;
    assert!(matches!(&r, Err(StorageError::Internal(m)) if m.contains("does not exist")), "{r:?}");
}
