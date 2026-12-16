// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! Connect and check the server before serving.
//!
//! * `DDB.HELLO <wire>`: the module is loaded and speaks this crate's wire
//!   version, else refuse (no MODULE LIST or CONFIG needed; both can be
//!   restricted by ACLs or managed services).
//! * `INFO memory` `maxmemory_policy`: refuse any evicting policy (an evicted
//!   catalog key or partition is silent data loss). Only `noeviction` passes.
//! * `INFO persistence` `aof_enabled`: outside the `ephemeral` profile,
//!   refuse when AOF is off (RDB-only loses everything since the last
//!   snapshot, Leeroy B4). `appendfsync` is not in INFO: the profile is the
//!   operator's word on it.

use redis::Value;

use crate::client::ValkeyClient;
use crate::config::{Profile, ValkeySection};

#[derive(Debug, Clone)]
pub struct Hello {
    pub wire: i64,
    pub module_version: String,
    pub epoch: i64,
    pub role: String,
}

fn info_field(info: &str, name: &str) -> Option<String> {
    info.lines().find_map(|l| l.strip_prefix(name).and_then(|r| r.strip_prefix(':'))).map(|s| s.trim().to_owned())
}

/// The checks, as a pure function of the INFO text, for tests.
pub fn check_info(profile: Profile, memory: &str, persistence: &str) -> Result<(), String> {
    let policy = info_field(memory, "maxmemory_policy").unwrap_or_else(|| "unknown".into());
    if policy != "noeviction" {
        return Err(format!(
            "Valkey maxmemory-policy is {policy}; this backend needs noeviction (an evicted key is lost data)"
        ));
    }
    if profile != Profile::Ephemeral {
        let aof = info_field(persistence, "aof_enabled").unwrap_or_default();
        if aof != "1" {
            return Err(format!(
                "Valkey AOF is off (aof_enabled:{aof}); profile {profile:?} needs appendonly yes \
                 (set profile = \"ephemeral\" to run without persistence)"
            ));
        }
    }
    Ok(())
}

pub async fn connect(cfg: &ValkeySection) -> Result<(ValkeyClient, Hello), String> {
    let client = ValkeyClient::connect(cfg).await.map_err(|e| format!("connect {}: {e}", cfg.redacted_url()))?;
    let v: Value = client
        .query(redis::cmd("DDB.HELLO").arg(crate::cat::WIRE))
        .await
        .map_err(|e| {
            if e.to_string().contains("unknown command") {
                format!("the xvddb module is not loaded on {} (loadmodule libxv_ddb_module.so)", cfg.redacted_url())
            } else {
                format!("DDB.HELLO: {e}")
            }
        })?;
    let a: Vec<Value> = redis::from_redis_value(v).map_err(|e| format!("DDB.HELLO reply: {e}"))?;
    let g = |i: usize| a.get(i).cloned().unwrap_or(Value::Nil);
    let hello = Hello {
        wire: redis::from_redis_value(g(0)).unwrap_or(-1),
        module_version: redis::from_redis_value(g(1)).unwrap_or_default(),
        epoch: redis::from_redis_value(g(2)).unwrap_or(0),
        role: redis::from_redis_value(g(3)).unwrap_or_default(),
    };
    if hello.wire != crate::cat::WIRE {
        return Err(format!("module wire version {} != backend {}", hello.wire, crate::cat::WIRE));
    }
    // Key layout: one slot per table in cluster mode (`xv_ddb_proto::set_table_slot`).
    let module_slot: i64 = redis::from_redis_value(g(5)).unwrap_or(0);
    if (module_slot == 1) != client.cluster {
        return Err(format!(
            "cluster = {} in the config but the Valkey server is {} (the key layout must match)",
            client.cluster,
            if module_slot == 1 { "in cluster mode" } else { "standalone" }
        ));
    }
    xv_ddb_proto::set_table_slot(client.cluster);
    // Cluster mode: INFO fans out to every primary (a map of node -> text); check each.
    fn per_node(v: Value) -> Result<Vec<String>, String> {
        match v {
            Value::Map(m) => m.into_iter().map(|(_, v)| redis::from_redis_value(v).map_err(|e| e.to_string())).collect(),
            v => Ok(vec![redis::from_redis_value(v).map_err(|e| e.to_string())?]),
        }
    }
    let memory = per_node(client.query(redis::cmd("INFO").arg("memory")).await.map_err(|e| format!("INFO memory: {e}"))?).map_err(|e| format!("INFO memory: {e}"))?;
    let persistence =
        per_node(client.query(redis::cmd("INFO").arg("persistence")).await.map_err(|e| format!("INFO persistence: {e}"))?).map_err(|e| format!("INFO persistence: {e}"))?;
    for (m, p) in memory.iter().zip(&persistence) {
        check_info(cfg.profile, m, p)?;
    }
    Ok((client, hello))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn refuses_eviction_and_missing_aof() {
        let m_ok = "maxmemory_policy:noeviction\r\n";
        let m_bad = "maxmemory_policy:allkeys-lru\r\n";
        let p_on = "aof_enabled:1\r\n";
        let p_off = "aof_enabled:0\r\n";
        assert!(check_info(Profile::Latency, m_ok, p_on).is_ok());
        assert!(check_info(Profile::Latency, m_bad, p_on).unwrap_err().contains("noeviction"));
        assert!(check_info(Profile::Latency, m_ok, p_off).unwrap_err().contains("AOF is off"));
        assert!(check_info(Profile::Durable, m_ok, p_off).is_err());
        assert!(check_info(Profile::Ephemeral, m_ok, p_off).is_ok());
        assert!(check_info(Profile::Ephemeral, m_bad, p_off).is_err());
    }
}
