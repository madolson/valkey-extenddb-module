// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! The Valkey client every layout uses.
//!
//! Choice: redis-rs (`redis` 1.8, BSD-3-Clause), async on tokio.
//! * Async: `ConnectionManager` multiplexes one connection per handle and
//!   reconnects; `cluster_async::ClusterConnection` likewise per node.
//! * Cluster: slot routing, MOVED/ASK handling, and read-from-primary by
//!   default (ConsistentRead needs the primary).
//! * Pipelining: `redis::pipe()` and atomic `MULTI/EXEC` pipelines.
//! * Functions and modules: `redis::cmd("FCALL")`, `cmd("PHSET")`,
//!   `cmd("JSON.SET")`, `cmd("FT.SEARCH")` take any command, so no layout waits
//!   on typed bindings.
//!
//! Rejected: fred (async, cluster and pipelining too, but a single-maintainer
//! crate and its own runtime model), valkey-glide (its Rust core is not
//! published as a standalone crate on crates.io).

use redis::aio::ConnectionManager;
use redis::cluster_async::ClusterConnection;
use redis::{Cmd, FromRedisValue, Pipeline, RedisResult, Value};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use crate::config::ValkeySection;

#[derive(Clone)]
enum Conn {
    Standalone(ConnectionManager),
    Cluster(ClusterConnection),
}

/// A small pool of multiplexed connections (standalone) or one cluster client.
#[derive(Clone)]
pub struct ValkeyClient {
    conns: std::sync::Arc<Vec<Conn>>,
    next: std::sync::Arc<AtomicUsize>,
    pub cluster: bool,
}

impl ValkeyClient {
    pub async fn connect(cfg: &ValkeySection) -> RedisResult<Self> {
        let timeout = Duration::from_millis(cfg.command_timeout_ms);
        let mut conns = Vec::new();
        if cfg.cluster {
            let mut seeds = vec![cfg.url.clone()];
            seeds.extend(cfg.cluster_urls.iter().cloned());
            let client = redis::cluster::ClusterClientBuilder::new(seeds)
                .response_timeout(timeout)
                .build()?;
            conns.push(Conn::Cluster(client.get_async_connection().await?));
        } else {
            let client = redis::Client::open(cfg.url.as_str())?;
            let mcfg = redis::aio::ConnectionManagerConfig::new().set_response_timeout(Some(timeout));
            for _ in 0..cfg.connections.max(1) {
                conns.push(Conn::Standalone(ConnectionManager::new_with_config(client.clone(), mcfg.clone()).await?));
            }
        }
        Ok(Self { conns: std::sync::Arc::new(conns), next: std::sync::Arc::new(AtomicUsize::new(0)), cluster: cfg.cluster })
    }

    fn pick(&self) -> Conn {
        let i = self.next.fetch_add(1, Ordering::Relaxed);
        self.conns[i % self.conns.len()].clone()
    }

    /// Run one command (routed by its first key in cluster mode).
    pub async fn query<T: FromRedisValue>(&self, cmd: &Cmd) -> RedisResult<T> {
        match self.pick() {
            Conn::Standalone(mut c) => cmd.query_async(&mut c).await,
            Conn::Cluster(mut c) => cmd.query_async(&mut c).await,
        }
    }

    /// Run a pipeline (`.atomic()` for MULTI/EXEC). In cluster mode every key
    /// of the pipeline must hash to one slot.
    pub async fn pipe<T: FromRedisValue>(&self, p: &Pipeline) -> RedisResult<T> {
        match self.pick() {
            Conn::Standalone(mut c) => p.query_async(&mut c).await,
            Conn::Cluster(mut c) => p.query_async(&mut c).await,
        }
    }

    /// `INFO server` valkey_version and the loaded modules, for a layout to
    /// check its requirements at startup.
    pub async fn server_facts(&self) -> RedisResult<ServerFacts> {
        // In cluster mode a keyless command fans out and answers a map of
        // node -> reply; read the first node's.
        fn one(v: Value) -> Value {
            match v {
                Value::Map(m) if !self::is_module_entry(&m) => m.into_iter().next().map(|(_, v)| v).unwrap_or(Value::Nil),
                v => v,
            }
        }
        let info = String::from_redis_value(one(self.query::<Value>(redis::cmd("INFO").arg("server")).await?))?;
        let version = info
            .lines()
            .find_map(|l| l.strip_prefix("valkey_version:"))
            .unwrap_or("unknown")
            .trim()
            .to_owned();
        let modules = one(self.query::<Value>(&redis::cmd("MODULE").arg("LIST").clone()).await?);
        let mut names = Vec::new();
        if let Value::Array(list) = modules {
            for m in list {
                let kv: Vec<Value> = match m {
                    Value::Array(v) => v,
                    Value::Map(v) => v.into_iter().flat_map(|(k, v)| [k, v]).collect(),
                    _ => continue,
                };
                for pair in kv.chunks(2) {
                    if let [Value::BulkString(k), v] = pair
                        && k.as_slice() == b"name"
                        && let Ok(n) = String::from_redis_value(v.clone())
                    {
                        names.push(n);
                    }
                }
            }
        }
        Ok(ServerFacts { valkey_version: version, modules: names })
    }
}

/// A RESP3 module entry is itself a map keyed by "name"; a fan-out reply is not.
fn is_module_entry(m: &[(Value, Value)]) -> bool {
    m.iter().any(|(k, _)| matches!(k, Value::BulkString(b) if b.as_slice() == b"name"))
}

#[derive(Debug, Clone)]
pub struct ServerFacts {
    pub valkey_version: String,
    pub modules: Vec<String>,
}
