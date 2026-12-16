// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! Backup parts against a real valkey-server with the xvddb module.
//!
//! Each test starts its own server on 127.0.0.1 with a generated
//! `requirepass`. Environment: `XV_VALKEY_SERVER` (valkey-server binary,
//! default `~/ext-valkey/deps/valkey/src/valkey-server`), `XV_MODULE` (the
//! module, default `target/release/libxv_ddb_module.so`), `XV_PORT_BASE`
//! (default 21060; tests use base+11..base+19).
//!
//! `stall_1m` is ignored by default (it loads `XV_STALL_ITEMS`, default
//! 1,000,000 items): `cargo test --release -p extenddb-storage-valkey --test
//! backup_native stall -- --ignored --nocapture`.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use extenddb_core::expression::ExpressionMaps;
use extenddb_core::types::{
    AttributeDefinition, AttributeValue, BillingMode, CreateTableInput, Item, KeySchemaElement, KeyType, ScalarAttributeType, TableDescription,
    TableStatus,
};
use extenddb_storage::backup_catalog::{
    BackupCatalog, BackupKey, BackupRow, BackupStatus, DeleteStart, Heartbeat, JobStatus, RestoreRegistrationRow, RestoreTargetKey, StatusFields,
    StoreIdentity, StoreKind, WriteOutcome,
};
use extenddb_storage::error::StorageError;
use extenddb_storage::restore_engine::{BulkLoadFile, Finished, RestoreEngine};
use extenddb_storage::snapshot::SnapshotEngine;
use extenddb_storage_valkey::backup::BackupParts;
use extenddb_storage_valkey::engine::Core;
use extenddb_storage_valkey::engine::table::NativeTable;
use extenddb_storage_valkey::client::ValkeyClient;
use extenddb_storage_valkey::meta::{table_key, tables_index, TableRecord};
use futures::StreamExt;
use redis::Value;
use xv_ddb_proto::{self as p, Schema};

mod common;
use common::{parts as parts3, start, PREFIX};

thread_local! {
    static CORE: std::cell::RefCell<Option<Arc<Core>>> = const { std::cell::RefCell::new(None) };
}

async fn parts(s: &common::Server) -> (BackupParts, ValkeyClient) {
    let (b, c, core) = parts3(s).await;
    CORE.with(|x| *x.borrow_mut() = Some(core));
    (b, c)
}

fn s(v: &str) -> AttributeValue {
    AttributeValue::S(v.to_owned())
}

fn input(name: &str) -> CreateTableInput {
    CreateTableInput {
        table_name: name.into(),
        key_schema: vec![
            KeySchemaElement { attribute_name: "pk".into(), key_type: KeyType::Hash },
            KeySchemaElement { attribute_name: "sk".into(), key_type: KeyType::Range },
        ],
        attribute_definitions: vec![
            AttributeDefinition { attribute_name: "pk".into(), attribute_type: ScalarAttributeType::S },
            AttributeDefinition { attribute_name: "sk".into(), attribute_type: ScalarAttributeType::S },
        ],
        billing_mode: Some(BillingMode::PayPerRequest),
        ..Default::default()
    }
}

/// CreateTable through the engine, then ACTIVE at once (no worker runs).
async fn make_table(b: &BackupParts, account: &str, name: &str) -> TableRecord {
    let _ = b;
    let core = CORE.with(|c| c.borrow().clone()).expect("core");
    NativeTable(core.clone()).create(account, input(name), false).await.unwrap();
    let (mut rec, v) = b.table(account, name).await.unwrap().unwrap();
    rec.desc.table_status = TableStatus::Active;
    rec.transition_at_ms = None;
    let mut tx = b.cat.tx();
    tx.version_is(&table_key(&b.cat, account, name), &v);
    tx.put_json(&table_key(&b.cat, account, name), &rec);
    b.cat.run(tx).await.unwrap();
    rec
}

fn item(pk: usize, sk: usize, v: usize) -> Item {
    let mut it = Item::new();
    it.insert("pk".into(), s(&format!("p{pk:06}")));
    it.insert("sk".into(), s(&format!("s{sk:06}")));
    it.insert("v".into(), AttributeValue::N(v.to_string()));
    it.insert("pad".into(), s(&"x".repeat(64)));
    it
}

/// One `DDB.WRITE` (tag 0 put, 1 delete).
fn write_cmd(sch: &Schema, tag: u8, it: &Item) -> redis::Cmd {
    let mut pl = Vec::with_capacity(256);
    p::put_schema(&mut pl, sch);
    pl.push(tag);
    p::put_bytes(&mut pl, &p::encode_item(it));
    p::put_opt_expr(&mut pl, None);
    p::put_maps(&mut pl, &ExpressionMaps::default());
    pl.push(0);
    pl.push(0);
    let pk = p::key_tuple(it, &sch.hash).unwrap();
    let mut c = redis::cmd("DDB.WRITE");
    c.arg(p::partition_key(&sch.prefix, &sch.table_id, &pk)).arg(pl);
    c
}

async fn put_many(client: &ValkeyClient, sch: &Schema, items: impl Iterator<Item = Item>) {
    let mut pipe = redis::pipe();
    let mut n = 0;
    for it in items {
        pipe.add_command(write_cmd(sch, 0, &it));
        n += 1;
        if n == 1000 {
            let _: Vec<Value> = client.pipe(&pipe).await.unwrap();
            pipe = redis::pipe();
            n = 0;
        }
    }
    if n > 0 {
        let _: Vec<Value> = client.pipe(&pipe).await.unwrap();
    }
}

fn key_of(it: &Item) -> (String, String) {
    let g = |n: &str| match it.get(n) {
        Some(AttributeValue::S(x)) => x.clone(),
        _ => String::new(),
    };
    (g("pk"), g("sk"))
}
fn v_of(it: &Item) -> String {
    match it.get("v") {
        Some(AttributeValue::N(x)) => x.clone(),
        _ => String::new(),
    }
}

/// Writes (deletes, inserts, overwrites) race the drain of an open
/// snapshot; the snapshot must equal the table at the open: every item
/// once, at its pre-open value, no item the writer inserted.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn snapshot_is_the_table_at_open_under_concurrent_writes() {
    let srv = start(0, &[]);
    let (b, client) = parts(&srv).await;
    let rec = make_table(&b, "111122223333", "snap").await;
    let sch = b.tables.schema(&rec).unwrap();
    // 3000 partitions of 1-12 items, 20,000 items: pages cut mid-partition.
    let mut base = BTreeMap::new();
    let mut n = 0;
    'fill: for pk in 0..3000 {
        for sk in 0..(1 + pk % 12) {
            base.insert((pk, sk), 0usize);
            n += 1;
            if n == 20_000 {
                break 'fill;
            }
        }
    }
    put_many(&client, &sch, base.keys().map(|(pk, sk)| item(*pk, *sk, 0))).await;
    for round in 0..3 {
        let mut snap = b.open_table_snapshot("111122223333", "snap").await.unwrap();
        assert_eq!(snap.description.table_id, rec.table_id);
        let first = snap.items.next().await.unwrap().unwrap();
        let mut got = vec![first];
        // Writer: delete every 7th, overwrite every 3rd, insert new keys
        // (new partitions and new sort keys in existing ones), 3 times over.
        let done = Arc::new(AtomicBool::new(false));
        let (c2, s2, d2) = (client.clone(), sch.clone(), done.clone());
        let keys: Vec<(usize, usize)> = base.keys().copied().collect();
        let writer = tokio::spawn(async move {
            for pass in 1..=3usize {
                let mut pipe = redis::pipe();
                for (i, (pk, sk)) in keys.iter().enumerate() {
                    if i % 7 == round {
                        pipe.add_command(write_cmd(&s2, 1, &item(*pk, *sk, 0)));
                    } else if i % 3 == 0 {
                        pipe.add_command(write_cmd(&s2, 0, &item(*pk, *sk, pass + 100 * round + 1)));
                    }
                    if i % 11 == 0 {
                        pipe.add_command(write_cmd(&s2, 0, &item(*pk, 1000 + sk + pass, 9)));
                        pipe.add_command(write_cmd(&s2, 0, &item(5000 + i, 0, 9)));
                    }
                    if i % 200 == 0 {
                        let _: Vec<Value> = c2.pipe(&pipe).await.unwrap();
                        pipe = redis::pipe();
                        tokio::task::yield_now().await;
                    }
                }
                let _: Vec<Value> = c2.pipe(&pipe).await.unwrap();
            }
            d2.store(true, Ordering::SeqCst);
        });
        while let Some(it) = snap.items.next().await {
            got.push(it.unwrap());
            if got.len() % 997 == 0 {
                tokio::task::yield_now().await;
            }
        }
        writer.await.unwrap();
        assert!(done.load(Ordering::SeqCst));
        let mut seen: BTreeMap<(String, String), String> = BTreeMap::new();
        for it in &got {
            assert!(seen.insert(key_of(it), v_of(it)).is_none(), "duplicate {:?}", key_of(it));
        }
        let want: BTreeMap<(String, String), String> =
            base.iter().map(|((pk, sk), v)| ((format!("p{pk:06}"), format!("s{sk:06}")), v.to_string())).collect();
        let missing = want.keys().filter(|k| !seen.contains_key(*k)).count();
        let extra = seen.keys().filter(|k| !want.contains_key(*k)).count();
        let changed = want.iter().filter(|(k, v)| seen.get(*k).is_some_and(|g| g != *v)).count();
        println!("round {round}: snapshot {} items, want {}, missing {missing}, extra {extra}, changed {changed}", got.len(), want.len());
        assert_eq!((missing, extra, changed), (0, 0, 0));
        assert_eq!(seen, want);
        // The table moved on: the next round's base is the live table.
        drop(snap);
        let mut live = b.open_table_snapshot("111122223333", "snap").await.unwrap();
        let mut nb = BTreeMap::new();
        while let Some(it) = live.items.next().await {
            let it = it.unwrap();
            let (pk, sk) = key_of(&it);
            nb.insert((pk[1..].parse::<usize>().unwrap(), sk[1..].parse::<usize>().unwrap()), v_of(&it).parse::<usize>().unwrap());
        }
        assert_ne!(nb, base, "the writer changed the table");
        base = nb;
    }
    tokio::time::sleep(Duration::from_millis(200)).await;
    let info: Vec<Value> = client.query(&redis::cmd("DDB.SNAPINFO")).await.unwrap();
    assert!(info.is_empty(), "dropped streams close their sessions: {info:?}");
}

/// Refusals and expiry: missing table, non-ACTIVE table, an idle session
/// ends with SnapshotExpired, the memory bound ends a session.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn snapshot_refusals_and_expiry() {
    let srv = start(1, &["snapshot-idle-ms", "300", "snapshot-max-bytes", "20000"]);
    let (b, client) = parts(&srv).await;
    assert!(matches!(b.open_table_snapshot("111122223333", "nope").await, Err(StorageError::TableNotFound(_))));
    let rec = make_table(&b, "111122223333", "t").await;
    let sch = b.tables.schema(&rec).unwrap();
    put_many(&client, &sch, (0..3000).map(|i| item(i, 0, 0))).await;
    let mut snap = b.open_table_snapshot("111122223333", "t").await.unwrap();
    snap.items.next().await.unwrap().unwrap();
    tokio::time::sleep(Duration::from_millis(600)).await;
    let mut last = None;
    while let Some(r) = snap.items.next().await {
        if let Err(e) = r {
            last = Some(e);
        }
    }
    assert!(matches!(last, Some(StorageError::SnapshotExpired(_))), "{last:?}");
    // Memory bound: overwrite everything ahead of the cursor.
    let mut snap = b.open_table_snapshot("111122223333", "t").await.unwrap();
    snap.items.next().await.unwrap().unwrap();
    put_many(&client, &sch, (0..3000).map(|i| item(i, 0, 1))).await;
    let mut last = None;
    while let Some(r) = snap.items.next().await {
        if let Err(e) = r {
            last = Some(e);
        }
    }
    assert!(matches!(&last, Some(StorageError::SnapshotExpired(m)) if m.contains("snapshot-max-bytes")), "{last:?}");
    // Not ACTIVE.
    let (mut r2, v) = b.table("111122223333", "t").await.unwrap().unwrap();
    r2.desc.table_status = TableStatus::Updating;
    let mut tx = b.cat.tx();
    tx.version_is(&table_key(&b.cat, "111122223333", "t"), &v);
    tx.put_json(&table_key(&b.cat, "111122223333", "t"), &r2);
    b.cat.run(tx).await.unwrap();
    assert!(matches!(b.open_table_snapshot("111122223333", "t").await, Err(StorageError::TableNotActive(_))));
    let _ = tables_index(&b.cat, "x");
}

fn store() -> StoreIdentity {
    StoreIdentity { store_kind: StoreKind::Filesystem, store_root: "/tmp/root".into(), store_id: "sid-1".into() }
}

fn row(id: &str, table: &str) -> BackupRow {
    BackupRow {
        backup_id: id.into(),
        account_id: "111122223333".into(),
        table_name: table.into(),
        backup_arn: format!("arn:aws:dynamodb:us-east-1:111122223333:table/{table}/backup/{id}"),
        backup_name: "b".into(),
        status: BackupStatus::Creating,
        store: store(),
        size_bytes: 0,
        item_count: 0,
        created_at: 1_757_500_000.123,
        completed_at: None,
        failure_reason: None,
        source_table_details_json: serde_json::json!({"table_id": "tid", "table_arn": "arn"}),
        owner_generation: 0,
        heartbeat_at: 0.0,
    }
}

/// The catalog and restore flow end to end on the trait surface.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn catalog_claims_restore_and_in_use() {
    let srv = start(2, &[]);
    let (b, _client) = parts(&srv).await;
    let id1 = b.catalog_id().await.unwrap();
    assert_eq!(id1, b.catalog_id().await.unwrap());
    let r = row("01757500000123-0badcafe", "src");
    let claim = b.claim_backup(&r).await.unwrap();
    let again = b.claim_backup(&r).await.map(|_| ());
    assert!(matches!(again, Err(StorageError::AlreadyExists(_))), "{again:?}");
    assert_eq!(claim.heartbeat().await.unwrap(), Heartbeat::Confirmed);
    let f = StatusFields { size_bytes: Some(10), item_count: Some(3), completed: true, ..Default::default() };
    assert_eq!(claim.set_status(JobStatus::Creating, JobStatus::Available, &f).await.unwrap(), WriteOutcome::Matched);
    assert_eq!(claim.set_status(JobStatus::Creating, JobStatus::Available, &f).await.unwrap(), WriteOutcome::NotMatched);
    let rows: Vec<_> = b.list_backup_rows(None, &store()).collect::<Vec<_>>().await;
    assert_eq!(rows.len(), 1);
    let got = rows[0].as_ref().unwrap();
    assert_eq!((got.status, got.item_count, got.size_bytes), (BackupStatus::Available, 3, 10));
    assert!(got.completed_at.is_some());
    assert!(b.newest_available_backup_row(&store()).await.unwrap().is_some());
    // Restore registration, the in-use rule, bulk load, finish.
    let key = r.key();
    let reg = RestoreRegistrationRow {
        backup: key.clone(),
        source_table_arn: "arn:src".into(),
        restore_date_time: r.created_at,
        store: store(),
        spool_host: None,
        owner_generation: 4242,
    };
    let (desc, rclaim): (TableDescription, _) = b.claim_restore("111122223333", input("dst"), &reg).await.unwrap();
    assert_eq!(desc.table_status, TableStatus::Creating);
    assert!(matches!(b.claim_restore("111122223333", input("dst2"), &reg).await, Err(StorageError::BackupInUse(_))));
    assert!(matches!(b.claim_restore("111122223333", input("src"), &reg).await, Err(StorageError::BackupInUse(_))));
    assert_eq!(b.backup_in_use(&key).await.unwrap().as_deref(), Some("dst"));
    assert_eq!(b.start_backup_delete(&key).await.unwrap(), DeleteStart::InUse("dst".into()));
    let target = RestoreTargetKey { account_id: "111122223333".into(), table_name: "dst".into(), table_id: desc.table_id.clone() };
    assert!(b.restore_target_ready(&target).await.unwrap());
    let items: Vec<Result<Item, StorageError>> = (0..1200).map(|i| Ok(item(i % 100, i, 0))).collect();
    let file = BulkLoadFile { file_index: 0, start_at: 0, reapplying: false };
    let n = b.bulk_load(&target, rclaim.as_ref(), file, Box::pin(futures::stream::iter(items))).await.unwrap();
    assert_eq!(n, 1200);
    let job = b.read_restore_job(&target).await.unwrap().unwrap();
    assert_eq!((job.file_index, job.items_applied), (Some(0), Some(1200)));
    // A duplicate fails the file; with reapplying it is skipped.
    let dup = vec![Ok(item(0, 0, 0))];
    let file1 = BulkLoadFile { file_index: 1, start_at: 0, reapplying: false };
    assert!(matches!(b.bulk_load(&target, rclaim.as_ref(), file1, Box::pin(futures::stream::iter(dup))).await, Err(StorageError::Validation(_))));
    let dup = vec![Ok(item(0, 0, 0)), Ok(item(7, 5000, 0))];
    let file1 = BulkLoadFile { file_index: 1, start_at: 0, reapplying: true };
    assert_eq!(b.bulk_load(&target, rclaim.as_ref(), file1, Box::pin(futures::stream::iter(dup))).await.unwrap(), 2);
    assert_eq!(b.count_restore_target(&target).await.unwrap(), 1201);
    // A taken-over claim is fenced out.
    let stale = b.claim_restore_dead(&target, Duration::from_secs(3600), None).await.unwrap();
    assert!(stale.is_none(), "a live record is not taken over");
    let taken = b.claim_restore_dead(&target, Duration::ZERO, Some("h:/spool")).await.unwrap().expect("taken over");
    let more = vec![Ok(item(8, 6000, 0))];
    let f2 = BulkLoadFile { file_index: 2, start_at: 0, reapplying: false };
    let e = b.bulk_load(&target, rclaim.as_ref(), f2, Box::pin(futures::stream::iter(more))).await.unwrap_err();
    assert!(e.to_string().contains("claim lost"), "{e}");
    assert_eq!(rclaim.heartbeat().await.unwrap(), Heartbeat::Lost);
    assert!(matches!(b.finish_restore(&target, rclaim.as_ref(), 1201, 1).await.unwrap(), Finished::NotMatched(_)));
    assert_eq!(b.finish_restore(&target, taken.as_ref(), 1201, 99).await.unwrap(), Finished::Active);
    let (t, _) = b.table("111122223333", "dst").await.unwrap().unwrap();
    let td = b.tables.describe(&t).await.unwrap();
    assert_eq!((td.table_status, td.item_count), (TableStatus::Active, 1201), "the module's counters, kept by DDB.BULKLOAD");
    assert!(td.table_size_bytes > 0);
    assert_eq!(b.backup_in_use(&key).await.unwrap(), None);
    // The restored target holds what was loaded.
    let mut snap = b.open_table_snapshot("111122223333", "dst").await.unwrap();
    let mut c = 0;
    while let Some(it) = snap.items.next().await {
        it.unwrap();
        c += 1;
    }
    assert_eq!(c, 1201);
    // DeleteBackup now proceeds.
    assert_eq!(b.start_backup_delete(&key).await.unwrap(), DeleteStart::Deleting);
    assert!(b.set_backup_deleted(&key).await.unwrap());
    assert!(b.remove_backup_row(&key, StoreKind::Filesystem, "/tmp/root").await.unwrap());
    assert!(b.read_backup_row(&extenddb_core::backup_format::BackupArn::parse(&r.backup_arn).unwrap()).await.unwrap().is_none());
    // Maintenance claim.
    let m = b.maintenance_claim("test@host", Duration::from_secs(60)).await.unwrap();
    assert!(matches!(b.maintenance_claim("other", Duration::from_secs(60)).await, Err(StorageError::AlreadyExists(_))));
    assert!(b.check_maintenance_claim(Duration::from_secs(60)).await.unwrap());
    assert_eq!(m.heartbeat().await.unwrap(), Heartbeat::Confirmed);
    let m2 = b.maintenance_claim("other", Duration::ZERO).await.unwrap();
    assert_eq!(m.heartbeat().await.unwrap(), Heartbeat::Lost);
    m.release().await.unwrap();
    assert!(b.check_maintenance_claim(Duration::from_secs(60)).await.unwrap());
    m2.release().await.unwrap();
    assert!(!b.check_maintenance_claim(Duration::from_secs(60)).await.unwrap());
    // A failed restore target is removed with its job and in-use entry.
    let r2 = row("01757500000999-0badcafe", "src");
    let c2 = b.claim_backup(&r2).await.unwrap();
    c2.set_status(JobStatus::Creating, JobStatus::Available, &StatusFields::default()).await.unwrap();
    let reg2 = RestoreRegistrationRow { backup: r2.key(), owner_generation: 7, ..reg.clone() };
    let (d2, _c) = b.claim_restore("111122223333", input("dst3"), &reg2).await.unwrap();
    let t2 = RestoreTargetKey { account_id: "111122223333".into(), table_name: "dst3".into(), table_id: d2.table_id.clone() };
    let j = b.read_restore_job(&t2).await.unwrap().unwrap();
    assert!(b.fail_restore_job(&t2, j.owner_generation, j.heartbeat_at, "test").await.unwrap());
    assert_eq!(b.list_dead_restore_jobs(Duration::ZERO).await.unwrap().len(), 1);
    assert!(b.remove_restore_target(&t2).await.unwrap());
    assert!(b.table("111122223333", "dst3").await.unwrap().is_none());
    assert_eq!(b.backup_in_use(&r2.key()).await.unwrap(), None);
    let _: BackupKey = r2.key();
    let _: HashMap<(), ()> = HashMap::new();
}

fn pct(v: &mut [f64], q: f64) -> f64 {
    v.sort_by(f64::total_cmp);
    v[((v.len() as f64 - 1.0) * q) as usize]
}

/// Stall measurement: a large table, a snapshot drained under concurrent
/// writes while a reader issues DDB.GET and LATENCY records every event
/// over 1 ms. Then the prior approach (one DDB.SCAN of the whole table)
/// for contrast.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "loads a large table; run explicitly"]
async fn stall_1m() {
    let n: usize = std::env::var("XV_STALL_ITEMS").ok().and_then(|v| v.parse().ok()).unwrap_or(1_000_000);
    let srv = start(3, &["--latency-monitor-threshold", "1", "--slowlog-log-slower-than", "500", "--slowlog-max-len", "100000", "--latency-tracking-info-percentiles", "50 99 99.9 100"]);
    let (b, client) = parts(&srv).await;
    let rec = make_table(&b, "111122223333", "big").await;
    let sch = b.tables.schema(&rec).unwrap();
    let t0 = Instant::now();
    // XV_STALL_PER_PART items per partition (default 10; 1 = hash-only shape).
    let per: usize = std::env::var("XV_STALL_PER_PART").ok().and_then(|v| v.parse().ok()).unwrap_or(10);
    println!("{n} items, {per} per partition");
    put_many(&client, &sch, (0..n).map(|i| item(i / per, i % per, 0))).await;
    let mem: String = client.query(redis::cmd("INFO").arg("memory")).await.unwrap();
    let used = mem.lines().find(|l| l.starts_with("used_memory_human:")).unwrap_or_default().to_owned();
    println!("loaded {n} items in {:?} ({used})", t0.elapsed());
    let _: Value = client.query(redis::cmd("LATENCY").arg("RESET")).await.unwrap();
    let _: Value = client.query(redis::cmd("CONFIG").arg("RESETSTAT")).await.unwrap();
    let _: Value = client.query(redis::cmd("SLOWLOG").arg("RESET")).await.unwrap();
    let stop = Arc::new(AtomicBool::new(false));
    // Reader: DDB.GET of random items, one at a time, latency per call.
    let (c2, s2, st2) = (client.clone(), sch.clone(), stop.clone());
    let reader = tokio::spawn(async move {
        let mut lat = Vec::new();
        let mut i = 0usize;
        while !st2.load(Ordering::Relaxed) {
            i = (i * 7919 + 13) % n;
            let it = item(i / per, i % per, 0);
            let pk = p::key_tuple(&it, &s2.hash).unwrap();
            let sk = p::key_tuple(&it, &s2.range).unwrap();
            let t = Instant::now();
            let _: Value = c2.query(redis::cmd("DDB.GET").arg(p::partition_key(&s2.prefix, &s2.table_id, &pk)).arg(sk)).await.unwrap();
            lat.push(t.elapsed().as_secs_f64() * 1e3);
        }
        lat
    });
    tokio::time::sleep(Duration::from_millis(300)).await;
    let t1 = Instant::now();
    let mut snap = b.open_table_snapshot("111122223333", "big").await.unwrap();
    // Writer, started after the open (so every item is 0 at the open): overwrites ahead of and behind the cursor, steady rate.
    let (c3, s3, st3) = (client.clone(), sch.clone(), stop.clone());
    let writer = tokio::spawn(async move {
        let mut w = 0usize;
        let mut i = 1usize;
        while !st3.load(Ordering::Relaxed) {
            let mut pipe = redis::pipe();
            for _ in 0..50 {
                i = (i * 104_729 + 7) % n;
                pipe.add_command(write_cmd(&s3, 0, &item(i / per, i % per, 1)));
            }
            let _: Vec<Value> = c3.pipe(&pipe).await.unwrap();
            w += 50;
            tokio::time::sleep(Duration::from_millis(2)).await;
        }
        w
    });
    let mut got = 0usize;
    let mut zero = 0usize;
    while let Some(it) = snap.items.next().await {
        let it = it.unwrap();
        if v_of(&it) == "0" {
            zero += 1;
        }
        got += 1;
    }
    let snap_time = t1.elapsed();
    stop.store(true, Ordering::Relaxed);
    let mut lat = reader.await.unwrap();
    let writes = writer.await.unwrap();
    let stats: String = client.query(redis::cmd("INFO").arg("commandstats")).await.unwrap();
    let latest: Value = client.query(redis::cmd("LATENCY").arg("LATEST")).await.unwrap();
    let hist: Value = client.query(redis::cmd("LATENCY").arg("HISTORY").arg("command")).await.unwrap();
    println!("snapshot: {got} items (all at the pre-open value: {}) in {snap_time:?}, {writes} concurrent overwrites", zero == got);
    assert_eq!(got, n);
    assert_eq!(zero, n);
    let reads = lat.len();
    println!(
        "concurrent DDB.GET: {reads} reads, p50 {:.3} ms, p99 {:.3} ms, p99.9 {:.3} ms, max {:.3} ms",
        pct(&mut lat, 0.5),
        pct(&mut lat, 0.99),
        pct(&mut lat, 0.999),
        pct(&mut lat, 1.0)
    );
    for l in stats.lines().filter(|l| l.contains("ddb.snap") || l.contains("ddb.get") || l.contains("ddb.write")) {
        println!("{l}");
    }
    println!("LATENCY LATEST (threshold 1 ms): {latest:?}");
    slowlog(&client, "snapshot").await;
    let ls: String = client.query(redis::cmd("INFO").arg("latencystats")).await.unwrap();
    for l in ls.lines().filter(|l| l.contains("ddb.")) {
        println!("{l}");
    }
    println!("LATENCY HISTORY command: {hist:?}");
    // Contrast: the prior hybrid's one-command DDB.SCAN of the table.
    let _: Value = client.query(redis::cmd("LATENCY").arg("RESET")).await.unwrap();
    let mut pl = Vec::new();
    p::put_str(&mut pl, &sch.prefix);
    p::put_str(&mut pl, &sch.table_id);
    p::put_opt_bytes(&mut pl, None);
    p::put_varint(&mut pl, 0);
    p::put_bool(&mut pl, false);
    p::put_opt_bytes(&mut pl, None);
    p::put_opt_bytes(&mut pl, None);
    p::put_varint(&mut pl, u64::MAX / 4);
    let t2 = Instant::now();
    match client.query::<Vec<Value>>(redis::cmd("DDB.SCAN").arg(p::dir_key(&sch.prefix, &sch.table_id)).arg(pl)).await {
        Ok(v) => println!("prior approach: one DDB.SCAN returned {} items in {:?}", v.len() - 1, t2.elapsed()),
        Err(e) => {
            println!("prior approach: one DDB.SCAN failed after {:?}: {e}", t2.elapsed());
            tokio::time::sleep(Duration::from_secs(3)).await;
        }
    }
    let latest: Value = client.query(redis::cmd("LATENCY").arg("LATEST")).await.unwrap();
    println!("LATENCY LATEST after the one-command scan: {latest:?}");
    slowlog(&client, "one-command scan").await;
}

/// Every SLOWLOG entry (>= 500 us), summarized per command: count and max.
async fn slowlog(client: &ValkeyClient, phase: &str) {
    let v: Vec<Value> = client.query(redis::cmd("SLOWLOG").arg("GET").arg(-1)).await.unwrap();
    let mut per: BTreeMap<String, (usize, i64)> = BTreeMap::new();
    for e in v {
        let Value::Array(f) = e else { continue };
        let us = match f.get(2) {
            Some(Value::Int(n)) => *n,
            _ => 0,
        };
        let name = match f.get(3) {
            Some(Value::Array(a)) => match a.first() {
                Some(Value::BulkString(b)) => String::from_utf8_lossy(b).into_owned(),
                _ => String::new(),
            },
            _ => String::new(),
        };
        let x = per.entry(name).or_default();
        x.0 += 1;
        x.1 = x.1.max(us);
    }
    println!("SLOWLOG {phase} (commands >= 500 us): {per:?}");
    let _: Value = client.query(redis::cmd("SLOWLOG").arg("RESET")).await.unwrap();
}

/// Restore stall: `XV_RESTORE_ITEMS` (default 200,000) items with a GSI
/// through `bulk_load`; every `DDB.BULKLOAD` is one bounded batch.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "loads a large table; run explicitly"]
async fn restore_stall() {
    use extenddb_core::types::{GsiInput, Projection, ProjectionType};
    let n: usize = std::env::var("XV_RESTORE_ITEMS").ok().and_then(|v| v.parse().ok()).unwrap_or(200_000);
    let srv = start(4, &["--slowlog-log-slower-than", "500", "--slowlog-max-len", "100000", "--latency-tracking-info-percentiles", "50 99 99.9 100"]);
    let (b, client) = parts(&srv).await;
    let r = row("01757500000123-0badcafe", "src");
    let c = b.claim_backup(&r).await.unwrap();
    c.set_status(JobStatus::Creating, JobStatus::Available, &StatusFields::default()).await.unwrap();
    let mut inp = input("dst");
    inp.attribute_definitions.push(AttributeDefinition { attribute_name: "gk".into(), attribute_type: ScalarAttributeType::S });
    inp.global_secondary_indexes = Some(vec![GsiInput {
        index_name: "g".into(),
        key_schema: vec![KeySchemaElement { attribute_name: "gk".into(), key_type: KeyType::Hash }],
        projection: Projection { projection_type: ProjectionType::All, non_key_attributes: None },
        provisioned_throughput: None,
        warm_throughput: None,
    }]);
    let reg = RestoreRegistrationRow { backup: r.key(), source_table_arn: "arn:src".into(), restore_date_time: r.created_at, store: store(), spool_host: None, owner_generation: 9 };
    let (desc, claim) = b.claim_restore("111122223333", inp, &reg).await.unwrap();
    let target = RestoreTargetKey { account_id: "111122223333".into(), table_name: "dst".into(), table_id: desc.table_id.clone() };
    let _: Value = client.query(redis::cmd("CONFIG").arg("RESETSTAT")).await.unwrap();
    let _: Value = client.query(redis::cmd("SLOWLOG").arg("RESET")).await.unwrap();
    let items = (0..n).map(|i| {
        let mut it = item(i / 10, i % 10, 0);
        it.insert("gk".into(), s(&format!("g{}", i % 1000)));
        Ok(it)
    });
    let t = Instant::now();
    let got = b
        .bulk_load(&target, claim.as_ref(), BulkLoadFile { file_index: 0, start_at: 0, reapplying: false }, Box::pin(futures::stream::iter(items)))
        .await
        .unwrap();
    println!("restore: {got} items with a GSI in {:?}", t.elapsed());
    // The GSI holds every item (DDB.BULKLOAD maintained it from the table state).
    let core = CORE.with(|c| c.borrow().clone()).expect("core");
    let (rec, _) = b.table("111122223333", "dst").await.unwrap().unwrap();
    let ki = extenddb_storage_valkey::engine::table::key_info(&rec).unwrap();
    let data = extenddb_storage_valkey::engine::data::NativeData(core);
    let mut esk = None;
    let mut in_gsi = 0usize;
    loop {
        let (items, lek) = extenddb_storage::DataEngine::scan(&data, &ki, Some(1000), esk.as_ref(), None, None, Some("g")).await.unwrap();
        in_gsi += items.len();
        match lek {
            Some(k) => esk = Some(k),
            None => break,
        }
    }
    println!("GSI g holds {in_gsi} entries");
    assert_eq!(in_gsi, n);
    assert_eq!(b.count_restore_target(&target).await.unwrap(), n as u64);
    assert_eq!(b.finish_restore(&target, claim.as_ref(), n as u64, 0).await.unwrap(), Finished::Active);
    let stats: String = client.query(redis::cmd("INFO").arg("commandstats")).await.unwrap();
    for l in stats.lines().filter(|l| l.contains("ddb.bulkload")) {
        println!("{l}");
    }
    let ls: String = client.query(redis::cmd("INFO").arg("latencystats")).await.unwrap();
    for l in ls.lines().filter(|l| l.contains("ddb.bulkload")) {
        println!("{l}");
    }
    slowlog(&client, "restore").await;
}

/// A restore replicates: the replica re-runs each DDB.BULKLOAD verbatim and
/// ends with the same items, counters and job progress.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn restore_replicates() {
    let srv = start(6, &[]);
    let port = srv.port.to_string();
    let rep = start(7, &["--replicaof", "127.0.0.1", port.as_str(), "--masterauth", srv.pass.as_str()]);
    let (b, client) = parts(&srv).await;
    for _ in 0..100 {
        let info: String = client.query(redis::cmd("INFO").arg("replication")).await.unwrap();
        if info.contains("state=online") {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    let r = row("01757500000123-0badcafe", "src");
    let c = b.claim_backup(&r).await.unwrap();
    c.set_status(JobStatus::Creating, JobStatus::Available, &StatusFields::default()).await.unwrap();
    let reg = RestoreRegistrationRow { backup: r.key(), source_table_arn: "arn:src".into(), restore_date_time: r.created_at, store: store(), spool_host: None, owner_generation: 5 };
    let (desc, claim) = b.claim_restore("111122223333", input("dst"), &reg).await.unwrap();
    let target = RestoreTargetKey { account_id: "111122223333".into(), table_name: "dst".into(), table_id: desc.table_id.clone() };
    let items: Vec<Result<Item, StorageError>> = (0..3000).map(|i| Ok(item(i % 300, i, 0))).collect();
    b.bulk_load(&target, claim.as_ref(), BulkLoadFile { file_index: 0, start_at: 0, reapplying: false }, Box::pin(futures::stream::iter(items))).await.unwrap();
    assert_eq!(b.finish_restore(&target, claim.as_ref(), 3000, 0).await.unwrap(), Finished::Active);
    let acked: i64 = client.query(redis::cmd("WAIT").arg(1).arg(800)).await.unwrap();
    assert_eq!(acked, 1);
    let rc = redis::Client::open(rep.url.as_str()).unwrap();
    let mut rcon = rc.get_multiplexed_async_connection().await.unwrap();
    let tst = String::from_utf8(p::table_state_key(PREFIX, &desc.table_id)).unwrap();
    let rj = b.cat.key(&["bk", "rj", &desc.table_id]);
    for key in [tst.as_str(), rj.as_str()] {
        let mut want: Vec<(String, String)> = client.query(redis::cmd("HGETALL").arg(key)).await.unwrap();
        let mut got: Vec<(String, String)> = redis::cmd("HGETALL").arg(key).query_async(&mut rcon).await.unwrap();
        want.sort();
        got.sort();
        assert_eq!(got, want, "{key} on the replica");
        println!("{key}: {want:?}");
    }
    let dk = p::dir_key(PREFIX, &desc.table_id);
    let a: Value = client.query(redis::cmd("DDB.INFO").arg(dk.as_slice())).await.unwrap();
    let r2: Value = redis::cmd("DDB.INFO").arg(dk.as_slice()).query_async(&mut rcon).await.unwrap();
    assert_eq!(format!("{a:?}"), format!("{r2:?}"));
}
