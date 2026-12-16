// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! The nine workloads and their tables. Names are a contract (bench/README.md).

use anyhow::{bail, Result};
use aws_sdk_dynamodb::config::http::HttpResponse;
use aws_sdk_dynamodb::error::{ProvideErrorMetadata, SdkError};
use aws_sdk_dynamodb::types::{
    AttributeDefinition, AttributeValue, BillingMode, GlobalSecondaryIndex, KeySchemaElement,
    KeyType, Projection, ProjectionType, PutRequest, ReturnValue, ScalarAttributeType,
    TableStatus, TransactWriteItem, Update, WriteRequest,
};
use aws_sdk_dynamodb::Client;
use serde::Serialize;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::Outcome;

pub const WORKLOADS: &[&str] = &[
    "kv/putitem-1kb",
    "kv/getitem-1kb",
    "kv/updateitem-1kb",
    "kv/mixed-rw",
    "cond/put-contention",
    "query/pk-range",
    "scan/full",
    "gsi/query",
    "txn/twi-hotset",
];

#[derive(clap::Args, Clone, Serialize)]
pub struct Dataset {
    #[arg(long, default_value_t = 100_000)]
    pub kv_items: u64,
    #[arg(long, default_value_t = 1000)]
    pub item_bytes: usize,
    #[arg(long, default_value_t = 50)]
    pub range_partitions: u64,
    #[arg(long, default_value_t = 1000)]
    pub range_items_per_partition: u64,
    #[arg(long, default_value_t = 200)]
    pub range_item_bytes: usize,
    #[arg(long, default_value_t = 10_000)]
    pub gsi_items: u64,
    #[arg(long, default_value_t = 10_000)]
    pub txn_items: u64,
    #[arg(long, default_value_t = 100)]
    pub cond_hot_keys: u64,
    #[arg(long, default_value_t = 42)]
    pub seed: u64,
}

const T_KV: &str = "xv_kv";
const T_COND: &str = "xv_cond";
const T_RANGE: &str = "xv_range";
const T_GSI: &str = "xv_gsi";
const T_TXN: &str = "xv_txn";
const RANGE_SPAN: i64 = 250; // 3 pages at Limit 100
const RANGE_LIMIT: i32 = 100;

fn s(v: impl Into<String>) -> AttributeValue {
    AttributeValue::S(v.into())
}
fn n(v: i64) -> AttributeValue {
    AttributeValue::N(v.to_string())
}
fn payload(rng: &mut fastrand::Rng, len: usize) -> String {
    std::iter::repeat_with(|| rng.alphanumeric()).take(len).collect()
}
fn kv_pk(i: u64) -> String {
    format!("k{i:09}")
}

/// Error class of a failed request.
pub fn classify<E: ProvideErrorMetadata>(e: &SdkError<E, HttpResponse>) -> String {
    match e {
        SdkError::TimeoutError(_) => "timeout".into(),
        SdkError::DispatchFailure(d) if d.is_timeout() => "timeout".into(),
        SdkError::DispatchFailure(_) => "transport".into(),
        SdkError::ResponseError(_) => "transport_response".into(),
        SdkError::ServiceError(se) => {
            let status = se.raw().status().as_u16();
            match e.code() {
                Some("ConditionalCheckFailedException") => "ccf".into(),
                Some("TransactionCanceledException") => "txn_canceled".into(),
                Some("TransactionConflictException") => "txn_conflict".into(),
                Some("ProvisionedThroughputExceededException")
                | Some("ThrottlingException")
                | Some("RequestLimitExceeded") => "throttle".into(),
                _ if status >= 500 => "server_5xx".into(),
                Some(c) => format!("client_4xx:{c}"),
                None => format!("http_{status}"),
            }
        }
        _ => "other".into(),
    }
}

#[async_trait::async_trait]
pub trait Workload: Send + Sync {
    async fn op(&self, seq: u64) -> Outcome;
    fn step_begin(&self) {}
    fn step_report(&self) -> serde_json::Value {
        serde_json::Value::Null
    }
}

struct Common {
    clients: Vec<Client>,
    rr: AtomicUsize,
    ds: Dataset,
}
impl Common {
    fn c(&self) -> &Client {
        let i = self.rr.fetch_add(1, Ordering::Relaxed);
        &self.clients[i % self.clients.len()]
    }
}

pub fn make(name: &str, clients: Vec<Client>, ds: &Dataset) -> Result<Arc<dyn Workload>> {
    let c = Common { clients, rr: AtomicUsize::new(0), ds: ds.clone() };
    Ok(match name {
        "kv/putitem-1kb" => Arc::new(Kv { c, get_pct: 0, update: false }),
        "kv/getitem-1kb" => Arc::new(Kv { c, get_pct: 100, update: false }),
        "kv/updateitem-1kb" => Arc::new(Kv { c, get_pct: 0, update: true }),
        "kv/mixed-rw" => Arc::new(Kv { c, get_pct: 80, update: false }),
        "cond/put-contention" => Arc::new(Cond {
            c,
            nonce: fastrand::u64(..),
            start: Mutex::new(Instant::now()),
            step: AtomicU64::new(0),
            wins: Mutex::new(HashMap::new()),
        }),
        "query/pk-range" => Arc::new(Range { c }),
        "scan/full" => Arc::new(ScanFull { c }),
        "gsi/query" => Arc::new(Gsi {
            c,
            version: AtomicU64::new(1),
            lag: Mutex::new(hdrhistogram::Histogram::new_with_bounds(1, 60_000_000, 3)?),
            first_try: AtomicU64::new(0),
        }),
        "txn/twi-hotset" => Arc::new(Twi { c }),
        _ => bail!("unknown workload {name}; known: {}", WORKLOADS.join(", ")),
    })
}

// ---- kv ----
struct Kv {
    c: Common,
    get_pct: u64,
    update: bool,
}
#[async_trait::async_trait]
impl Workload for Kv {
    async fn op(&self, seq: u64) -> Outcome {
        let mut rng = fastrand::Rng::with_seed(seq ^ self.c.ds.seed.rotate_left(17));
        let pk = kv_pk(rng.u64(0..self.c.ds.kv_items));
        if rng.u64(0..100) < self.get_pct {
            let r = self.c.c().get_item().table_name(T_KV).key("pk", s(&pk)).consistent_read(true).send().await;
            return match r {
                Ok(o) if o.item.is_some() => Outcome::Ok,
                Ok(_) => Outcome::Err("wrong_result".into()), // every key was pre-seeded
                Err(e) => Outcome::Err(classify(&e)),
            };
        }
        let val = payload(&mut rng, self.c.ds.item_bytes);
        let r = if self.update {
            self.c
                .c()
                .update_item()
                .table_name(T_KV)
                .key("pk", s(&pk))
                .update_expression("SET val = :v ADD cnt :one")
                .expression_attribute_values(":v", s(val))
                .expression_attribute_values(":one", n(1))
                .send()
                .await
                .map(|_| ())
                .map_err(|e| classify(&e))
        } else {
            self.c
                .c()
                .put_item()
                .table_name(T_KV)
                .item("pk", s(&pk))
                .item("val", s(val))
                .item("cnt", n(0))
                .send()
                .await
                .map(|_| ())
                .map_err(|e| classify(&e))
        };
        match r {
            Ok(()) => Outcome::Ok,
            Err(c) => Outcome::Err(c),
        }
    }
}

// ---- cond ----
/// attribute_not_exists(pk) on `cond_hot_keys` hot keys. The key names roll
/// to a new generation every 4 x cond_hot_keys requests, so there is always
/// a key to race for and about 75% of attempts lose.
/// ConditionalCheckFailed is the designed loser outcome; two winners for one
/// key is a correctness failure (`dup_winner`).
struct Cond {
    c: Common,
    nonce: u64,
    start: Mutex<Instant>,
    step: AtomicU64,
    wins: Mutex<HashMap<String, u32>>,
}
#[async_trait::async_trait]
impl Workload for Cond {
    fn step_begin(&self) {
        *self.start.lock().unwrap() = Instant::now();
        self.step.fetch_add(1, Ordering::Relaxed);
        self.wins.lock().unwrap().clear();
    }
    fn step_report(&self) -> serde_json::Value {
        let w = self.wins.lock().unwrap();
        let dup = w.values().filter(|&&v| v > 1).count();
        serde_json::json!({"keys_won": w.len(), "dup_winner_keys": dup})
    }
    async fn op(&self, seq: u64) -> Outcome {
        // Every key of a generation gets about 4 attempts: 1 winner, 3 losers.
        let gen = seq / (self.c.ds.cond_hot_keys * 4);
        let hot = fastrand::Rng::with_seed(seq).u64(0..self.c.ds.cond_hot_keys);
        let pk = format!("h{hot:03}-{:x}-{}-{gen}", self.nonce, self.step.load(Ordering::Relaxed));
        let r = self
            .c
            .c()
            .put_item()
            .table_name(T_COND)
            .item("pk", s(&pk))
            .item("seq", n(seq as i64))
            .condition_expression("attribute_not_exists(pk)")
            .send()
            .await;
        match r {
            Ok(_) => {
                let mut w = self.wins.lock().unwrap();
                let e = w.entry(pk).or_default();
                *e += 1;
                if *e > 1 {
                    return Outcome::Err("wrong_result".into());
                }
                Outcome::Ok
            }
            Err(e) => match classify(&e).as_str() {
                "ccf" => Outcome::Expected("ccf"),
                other => Outcome::Err(other.to_owned()),
            },
        }
    }
}

// ---- query/pk-range ----
/// pk = :p AND sk BETWEEN :a AND :a+249, Limit 100: three pages, checked for
/// count, bounds and ascending order. One op is the whole paginated query.
struct Range {
    c: Common,
}
#[async_trait::async_trait]
impl Workload for Range {
    async fn op(&self, seq: u64) -> Outcome {
        let mut rng = fastrand::Rng::with_seed(seq ^ 0x5eed);
        let p = rng.u64(0..self.c.ds.range_partitions);
        let ipp = self.c.ds.range_items_per_partition as i64;
        let a = rng.i64(0..=(ipp - RANGE_SPAN).max(0));
        let b = a + RANGE_SPAN - 1;
        let client = self.c.c();
        let mut lek = None;
        let mut got = 0i64;
        let mut last = a - 1;
        let mut pages = 0;
        loop {
            let r = client
                .query()
                .table_name(T_RANGE)
                .key_condition_expression("pk = :p AND sk BETWEEN :a AND :b")
                .expression_attribute_values(":p", s(format!("p{p:05}")))
                .expression_attribute_values(":a", n(a))
                .expression_attribute_values(":b", n(b))
                .limit(RANGE_LIMIT)
                .consistent_read(true)
                .set_exclusive_start_key(lek)
                .send()
                .await;
            let o = match r {
                Ok(o) => o,
                Err(e) => return Outcome::Err(classify(&e)),
            };
            pages += 1;
            for it in o.items() {
                let sk: i64 = match it.get("sk") {
                    Some(AttributeValue::N(v)) => v.parse().unwrap_or(i64::MIN),
                    _ => i64::MIN,
                };
                if sk <= last || sk > b {
                    return Outcome::Err("wrong_result".into());
                }
                last = sk;
                got += 1;
            }
            lek = o.last_evaluated_key;
            if lek.is_none() || pages > 10 {
                break;
            }
        }
        if got != RANGE_SPAN.min(ipp) || pages < 3 {
            return Outcome::Err("wrong_result".into());
        }
        Outcome::Ok
    }
}

// ---- scan/full ----
struct ScanFull {
    c: Common,
}
#[async_trait::async_trait]
impl Workload for ScanFull {
    async fn op(&self, _seq: u64) -> Outcome {
        let client = self.c.c();
        let mut lek = None;
        let mut got = 0u64;
        loop {
            let r = client.scan().table_name(T_RANGE).set_exclusive_start_key(lek).send().await;
            let o = match r {
                Ok(o) => o,
                Err(e) => return Outcome::Err(classify(&e)),
            };
            got += o.items().len() as u64;
            lek = o.last_evaluated_key;
            if lek.is_none() {
                break;
            }
        }
        if got != self.c.ds.range_partitions * self.c.ds.range_items_per_partition {
            return Outcome::Err("wrong_result".into());
        }
        Outcome::Ok
    }
}

// ---- gsi/query ----
/// UpdateItem SET g = :new (ReturnValues UPDATED_OLD), then Query the GSI for
/// the new value every 5 ms until it appears (at most 2 s), then Query the old
/// value, which must be gone. ExtendDB GSIs are asynchronous (PostgreSQL and
/// SQLite default index_propagation_delay_ms = 10), so one op's latency
/// includes the propagation lag; the lag alone is reported in `extra`.
/// Not visible within 2 s is `gsi_not_visible`; old value still visible
/// after the new one is `gsi_stale_old` (both errors).
struct Gsi {
    c: Common,
    version: AtomicU64,
    lag: Mutex<hdrhistogram::Histogram<u64>>,
    first_try: AtomicU64,
}
impl Gsi {
    async fn count(&self, client: &Client, g: &str) -> Result<usize, String> {
        client
            .query()
            .table_name(T_GSI)
            .index_name("by_g")
            .key_condition_expression("g = :g")
            .expression_attribute_values(":g", s(g))
            .send()
            .await
            .map(|o| o.items().len())
            .map_err(|e| classify(&e))
    }
}
#[async_trait::async_trait]
impl Workload for Gsi {
    fn step_begin(&self) {
        self.lag.lock().unwrap().reset();
        self.first_try.store(0, Ordering::Relaxed);
    }
    fn step_report(&self) -> serde_json::Value {
        let h = self.lag.lock().unwrap();
        let q = |p: f64| if h.is_empty() { None } else { Some(h.value_at_quantile(p) as f64 / 1000.0) };
        serde_json::json!({"visibility_lag_ms": {"p50": q(0.5), "p99": q(0.99), "max": q(1.0), "count": h.len()},
                           "visible_on_first_query": self.first_try.load(Ordering::Relaxed)})
    }
    async fn op(&self, seq: u64) -> Outcome {
        let i = seq % self.c.ds.gsi_items;
        let pk = format!("g{i:07}");
        let v = self.version.fetch_add(1, Ordering::Relaxed);
        let newg = format!("v-{pk}-{v}");
        let client = self.c.c();
        let r = client
            .update_item()
            .table_name(T_GSI)
            .key("pk", s(&pk))
            .update_expression("SET g = :g")
            .expression_attribute_values(":g", s(&newg))
            .return_values(ReturnValue::UpdatedOld)
            .send()
            .await;
        let written = Instant::now();
        let old = match r {
            Ok(o) => match o.attributes.and_then(|mut a| a.remove("g")) {
                Some(AttributeValue::S(g)) => g,
                _ => return Outcome::Err("wrong_result".into()),
            },
            Err(e) => return Outcome::Err(classify(&e)),
        };
        let mut tries = 0;
        loop {
            tries += 1;
            match self.count(client, &newg).await {
                Ok(1) => break,
                Ok(0) if written.elapsed() < Duration::from_secs(2) => {
                    tokio::time::sleep(Duration::from_millis(5)).await;
                }
                Ok(0) => return Outcome::Err("gsi_not_visible".into()),
                Ok(_) => return Outcome::Err("wrong_result".into()),
                Err(c) => return Outcome::Err(c),
            }
        }
        if tries == 1 {
            self.first_try.fetch_add(1, Ordering::Relaxed);
        }
        let _ = self.lag.lock().unwrap().record(written.elapsed().as_micros().max(1) as u64);
        match self.count(client, &old).await {
            Ok(0) => Outcome::Ok,
            Ok(_) => Outcome::Err("gsi_stale_old".into()),
            Err(c) => Outcome::Err(c),
        }
    }
}

// ---- txn/twi-hotset ----
/// TransactWriteItems of 4 Updates (SET gk) on distinct keys, 90% of draws
/// from the hottest 1% of `txn_items` (extenddb-bench's hotset:0.01:0.9).
struct Twi {
    c: Common,
}
#[async_trait::async_trait]
impl Workload for Twi {
    async fn op(&self, seq: u64) -> Outcome {
        let mut rng = fastrand::Rng::with_seed(seq ^ 0x7717);
        let nitems = self.c.ds.txn_items;
        let hot = (nitems / 100).max(4);
        let mut keys: Vec<u64> = Vec::with_capacity(4);
        while keys.len() < 4 {
            let k = if rng.f64() < 0.9 { rng.u64(0..hot) } else { rng.u64(0..nitems) };
            if !keys.contains(&k) {
                keys.push(k);
            }
        }
        let mut items = Vec::with_capacity(4);
        for k in keys {
            let up = Update::builder()
                .table_name(T_TXN)
                .key("pk", s(format!("t{k:07}")))
                .update_expression("SET gk = :g")
                .expression_attribute_values(":g", s(format!("{seq:016x}{:016x}", rng.u64(..))))
                .build();
            match up {
                Ok(u) => items.push(TransactWriteItem::builder().update(u).build()),
                Err(_) => return Outcome::Err("build".into()),
            }
        }
        match self.c.c().transact_write_items().set_transact_items(Some(items)).send().await {
            Ok(_) => Outcome::Ok,
            Err(e) => Outcome::Err(classify(&e)),
        }
    }
}

// ---- setup ----
fn attr(name: &str, t: ScalarAttributeType) -> Result<AttributeDefinition> {
    Ok(AttributeDefinition::builder().attribute_name(name).attribute_type(t).build()?)
}
fn key(name: &str, t: KeyType) -> Result<KeySchemaElement> {
    Ok(KeySchemaElement::builder().attribute_name(name).key_type(t).build()?)
}

async fn create(client: &Client, table: &str, range: Option<(&str, ScalarAttributeType)>, gsi: Option<(&str, &str)>) -> Result<()> {
    let mut b = client
        .create_table()
        .table_name(table)
        .billing_mode(BillingMode::PayPerRequest)
        .attribute_definitions(attr("pk", ScalarAttributeType::S)?)
        .key_schema(key("pk", KeyType::Hash)?);
    if let Some((r, t)) = range {
        b = b.attribute_definitions(attr(r, t)?).key_schema(key(r, KeyType::Range)?);
    }
    if let Some((idx, a)) = gsi {
        b = b.attribute_definitions(attr(a, ScalarAttributeType::S)?).global_secondary_indexes(
            GlobalSecondaryIndex::builder()
                .index_name(idx)
                .key_schema(key(a, KeyType::Hash)?)
                .projection(Projection::builder().projection_type(ProjectionType::All).build())
                .build()?,
        );
    }
    b.send().await.map_err(|e| anyhow::anyhow!("CreateTable {table}: {}", classify(&e)))?;
    for _ in 0..600 {
        let d = client.describe_table().table_name(table).send().await?;
        let Some(t) = d.table else { continue };
        let gsis_ok = t
            .global_secondary_indexes()
            .iter()
            .all(|g| g.index_status().map(|s| s.as_str() == "ACTIVE").unwrap_or(true));
        if t.table_status == Some(TableStatus::Active) && gsis_ok {
            return Ok(());
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    bail!("{table} did not become ACTIVE")
}

async fn fill<F>(clients: &[Client], table: &'static str, count: u64, make_item: F) -> Result<()>
where
    F: Fn(u64) -> HashMap<String, AttributeValue> + Send + Sync + 'static,
{
    let make_item = Arc::new(make_item);
    let next = Arc::new(AtomicU64::new(0));
    let mut tasks = Vec::new();
    for w in 0..32usize {
        let client = clients[w % clients.len()].clone();
        let make_item = make_item.clone();
        let next = next.clone();
        tasks.push(tokio::spawn(async move {
            loop {
                let lo = next.fetch_add(25, Ordering::Relaxed);
                if lo >= count {
                    return Ok::<(), anyhow::Error>(());
                }
                let hi = (lo + 25).min(count);
                let mut reqs: Vec<WriteRequest> = (lo..hi)
                    .map(|i| {
                        WriteRequest::builder()
                            .put_request(PutRequest::builder().set_item(Some(make_item(i))).build().unwrap())
                            .build()
                    })
                    .collect();
                for attempt in 0..50 {
                    let r = client.batch_write_item().request_items(table, reqs.clone()).send().await;
                    match r {
                        Ok(o) => {
                            reqs = o.unprocessed_items.and_then(|mut m| m.remove(table)).unwrap_or_default();
                            if reqs.is_empty() {
                                break;
                            }
                        }
                        Err(e) if attempt < 49 => {
                            eprintln!("fill {table}: {} (retrying)", classify(&e));
                        }
                        Err(e) => bail!("fill {table}: {}", classify(&e)),
                    }
                    tokio::time::sleep(Duration::from_millis(20 * (attempt + 1))).await;
                }
                if !reqs.is_empty() {
                    bail!("fill {table}: unprocessed items after retries");
                }
            }
        }));
    }
    for t in tasks {
        t.await??;
    }
    Ok(())
}

/// Create and fill one group's table. Returns the items written.
pub async fn setup(clients: &[Client], group: &str, ds: &Dataset) -> Result<u64> {
    let c = &clients[0];
    let seed = ds.seed;
    Ok(match group {
        "kv" => {
            create(c, T_KV, None, None).await?;
            let bytes = ds.item_bytes;
            fill(clients, T_KV, ds.kv_items, move |i| {
                let mut rng = fastrand::Rng::with_seed(seed ^ i);
                HashMap::from([
                    ("pk".into(), s(kv_pk(i))),
                    ("val".into(), s(payload(&mut rng, bytes))),
                    ("cnt".into(), n(0)),
                ])
            })
            .await?;
            ds.kv_items
        }
        "cond" => {
            create(c, T_COND, None, None).await?;
            0
        }
        "range" => {
            create(c, T_RANGE, Some(("sk", ScalarAttributeType::N)), None).await?;
            let ipp = ds.range_items_per_partition;
            let bytes = ds.range_item_bytes;
            let total = ds.range_partitions * ipp;
            fill(clients, T_RANGE, total, move |i| {
                let mut rng = fastrand::Rng::with_seed(seed ^ i ^ 0xa11);
                HashMap::from([
                    ("pk".into(), s(format!("p{:05}", i / ipp))),
                    ("sk".into(), n((i % ipp) as i64)),
                    ("d".into(), s(payload(&mut rng, bytes))),
                ])
            })
            .await?;
            total
        }
        "gsi" => {
            create(c, T_GSI, None, Some(("by_g", "g"))).await?;
            fill(clients, T_GSI, ds.gsi_items, |i| {
                let pk = format!("g{i:07}");
                HashMap::from([("g".into(), s(format!("v-{pk}-0"))), ("pk".into(), s(pk))])
            })
            .await?;
            ds.gsi_items
        }
        "txn" => {
            create(c, T_TXN, None, Some(("by_gk", "gk"))).await?;
            fill(clients, T_TXN, ds.txn_items, |i| {
                HashMap::from([("pk".into(), s(format!("t{i:07}"))), ("gk".into(), s(format!("init-{i}")))])
            })
            .await?;
            ds.txn_items
        }
        _ => bail!("unknown group {group}; known: kv cond range gsi txn"),
    })
}
