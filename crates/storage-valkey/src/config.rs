// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! The `[storage.valkey]` section of the module-native backend.
//!
//! ```toml
//! [storage]
//! backend = "valkey"
//!
//! [storage.valkey]
//! url = "redis://127.0.0.1:6379"   # EXTENDDB__STORAGE__VALKEY__URL when it carries a password
//! # key_prefix = "xv"
//! # connections = 4
//! # command_timeout_ms = 1000
//! # profile = "latency"            # ephemeral | latency | durable (startup checks, see lib.rs)
//! # catalog_sync = "auto"          # none | waitaof | replica | auto (barrier after catalog writes)
//! # catalog_sync_timeout_ms = 2000
//! # data_sync_replicas = 0         # item writes WAIT for this many replicas
//! ```

use extenddb_storage::config::StorageConfig;
use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Profile {
    /// No persistence required (tests, caches). Nothing is refused.
    Ephemeral,
    /// AOF required (`appendfsync everysec` or `always`); RDB-only refused.
    #[default]
    Latency,
    /// AOF with `appendfsync always` expected; catalog writes wait for a replica too.
    Durable,
}

/// Barrier sent with every catalog write, in the same round trip.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum CatalogSync {
    None,
    /// `WAITAOF 1 0 <timeout>`: local fsync. Unsafe under everysec on unpatched Valkey (see docs).
    Waitaof,
    /// `WAIT 1` + `WAITAOF 1 0`: one replica holds the write, and the local AOF fsynced it.
    Replica,
    /// `none` for ephemeral, `waitaof` for latency, `replica` for durable.
    #[default]
    Auto,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ValkeySection {
    #[serde(default = "default_url")]
    pub url: String,
    #[serde(default)]
    pub cluster: bool,
    #[serde(default)]
    pub cluster_urls: Vec<String>,
    #[serde(default = "default_prefix")]
    pub key_prefix: String,
    #[serde(default = "default_connections")]
    pub connections: u32,
    #[serde(default = "default_timeout")]
    pub command_timeout_ms: u64,
    #[serde(default)]
    pub profile: Profile,
    #[serde(default)]
    pub catalog_sync: CatalogSync,
    #[serde(default = "default_sync_timeout")]
    pub catalog_sync_timeout_ms: u64,
    /// Item writes also wait for this many replicas (`WAIT n <catalog_sync_timeout_ms>` in the
    /// write's round trip). 0 (default): acknowledged at the primary only.
    #[serde(default)]
    pub data_sync_replicas: u32,
}

fn default_url() -> String {
    "redis://127.0.0.1:6379".into()
}
fn default_prefix() -> String {
    "xv".into()
}
fn default_connections() -> u32 {
    4
}
fn default_timeout() -> u64 {
    1000
}
fn default_sync_timeout() -> u64 {
    2000
}

impl ValkeySection {
    pub fn effective_sync(&self) -> CatalogSync {
        match (self.catalog_sync, self.profile) {
            (CatalogSync::Auto, Profile::Ephemeral) => CatalogSync::None,
            (CatalogSync::Auto, Profile::Latency) => CatalogSync::Waitaof,
            (CatalogSync::Auto, Profile::Durable) => CatalogSync::Replica,
            (s, _) => s,
        }
    }
    /// The URL without credentials, for logs.
    pub fn redacted_url(&self) -> String {
        redact_url(&self.url)
    }

    /// The deployment's location string: what `connection_config()` returns
    /// and what the settings, management and diagnostics factories and the
    /// migration commands (`Target::location`) receive. Those get only this
    /// string, so it carries the URL (credentials included, as a PostgreSQL
    /// connection string does) and every option that is not the default,
    /// after `#`: `redis://:pw@127.0.0.1:6379#key_prefix=xv&catalog_sync=none`.
    /// [`ValkeySection::from_location`] reads it back.
    pub fn location(&self) -> String {
        let d = Self::from_location("").unwrap_or_else(|_| unreachable!());
        let mut opts = Vec::new();
        if self.cluster {
            opts.push("cluster=true".to_owned());
        }
        if !self.cluster_urls.is_empty() {
            opts.push(format!("cluster_urls={}", self.cluster_urls.join(",")));
        }
        if self.key_prefix != d.key_prefix {
            opts.push(format!("key_prefix={}", self.key_prefix));
        }
        if self.connections != d.connections {
            opts.push(format!("connections={}", self.connections));
        }
        if self.command_timeout_ms != d.command_timeout_ms {
            opts.push(format!("command_timeout_ms={}", self.command_timeout_ms));
        }
        if self.profile != d.profile {
            opts.push(format!("profile={}", self.profile.as_str()));
        }
        if self.catalog_sync != d.catalog_sync {
            opts.push(format!("catalog_sync={}", self.catalog_sync.as_str()));
        }
        if self.catalog_sync_timeout_ms != d.catalog_sync_timeout_ms {
            opts.push(format!("catalog_sync_timeout_ms={}", self.catalog_sync_timeout_ms));
        }
        if self.data_sync_replicas != d.data_sync_replicas {
            opts.push(format!("data_sync_replicas={}", self.data_sync_replicas));
        }
        if opts.is_empty() { self.url.clone() } else { format!("{}#{}", self.url, opts.join("&")) }
    }

    /// Parse a [`ValkeySection::location`] string. An empty string is the
    /// default section.
    pub fn from_location(location: &str) -> Result<Self, String> {
        let mut t = toml::Table::new();
        let (url, opts) = location.split_once('#').unwrap_or((location, ""));
        if !url.is_empty() {
            t.insert("url".into(), url.into());
        }
        for kv in opts.split('&').filter(|s| !s.is_empty()) {
            let (k, v) = kv.split_once('=').ok_or_else(|| format!("location option {kv:?} has no '='"))?;
            let val: toml::Value = match k {
                "cluster" => (v == "true").into(),
                "cluster_urls" => toml::Value::Array(v.split(',').map(|u| u.into()).collect()),
                "connections" | "command_timeout_ms" | "catalog_sync_timeout_ms" | "data_sync_replicas" => {
                    v.parse::<i64>().map_err(|e| format!("location option {k}: {e}"))?.into()
                }
                "key_prefix" | "profile" | "catalog_sync" => v.into(),
                _ => return Err(format!("unknown location option {k:?}")),
            };
            t.insert(k.into(), val);
        }
        t.try_into().map_err(|e: toml::de::Error| format!("location: {e}"))
    }
}

/// `scheme://[user:password@]host...` without the credentials.
pub fn redact_url(url: &str) -> String {
    let (url, opts) = match url.split_once('#') {
        Some((u, o)) => (u, format!("#{o}")),
        None => (url, String::new()),
    };
    match url.split_once("://") {
        Some((scheme, rest)) => format!("{scheme}://{}{opts}", rest.rsplit('@').next().unwrap_or(rest)),
        None => format!("{url}{opts}"),
    }
}

impl Profile {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ephemeral => "ephemeral",
            Self::Latency => "latency",
            Self::Durable => "durable",
        }
    }
}

impl CatalogSync {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Waitaof => "waitaof",
            Self::Replica => "replica",
            Self::Auto => "auto",
        }
    }
}

#[derive(Debug, Clone)]
pub struct ValkeyConfig {
    pub valkey: ValkeySection,
    /// `connection_config()` must return a `&str`: [`ValkeySection::location`].
    location: String,
    instance_id: Option<String>,
}

impl ValkeyConfig {
    pub fn from_table(table: &toml::Table) -> Result<Self, String> {
        let valkey: ValkeySection = table
            .clone()
            .try_into()
            .map_err(|e: toml::de::Error| format!("Failed to parse [storage.valkey]: {e}"))?;
        let location = valkey.location();
        Ok(Self { valkey, location, instance_id: None })
    }
}

pub fn deserialize_config(table: &toml::Table) -> Result<Box<dyn StorageConfig>, String> {
    Ok(Box::new(ValkeyConfig::from_table(table)?))
}

impl StorageConfig for ValkeyConfig {
    /// The location string (credentials included), because the factories
    /// and the migration commands receive nothing else. Displays go through
    /// `OperationsEngine::redact_connection_string`.
    fn connection_config(&self) -> &str {
        &self.location
    }
    fn max_connections(&self) -> u32 {
        self.valkey.connections
    }
    fn max_catalog_connections(&self) -> u32 {
        self.valkey.connections
    }
    fn clone_box(&self) -> Box<dyn StorageConfig> {
        Box::new(self.clone())
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn set_instance_id(&mut self, id: &str) {
        self.instance_id = Some(id.to_owned());
    }
    fn instance_id(&self) -> Option<&str> {
        self.instance_id.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_location_round_trips_and_redacts() {
        let mut t = toml::Table::new();
        t.insert("url".into(), "redis://:s3cret@127.0.0.1:21021".into());
        t.insert("key_prefix".into(), "xt".into());
        t.insert("catalog_sync".into(), "none".into());
        let c = ValkeyConfig::from_table(&t).unwrap();
        assert_eq!(c.connection_config(), "redis://:s3cret@127.0.0.1:21021#key_prefix=xt&catalog_sync=none");
        let back = ValkeySection::from_location(c.connection_config()).unwrap();
        assert_eq!((back.key_prefix.as_str(), back.catalog_sync), ("xt", CatalogSync::None));
        assert_eq!(back.url, "redis://:s3cret@127.0.0.1:21021");
        assert_eq!(redact_url(c.connection_config()), "redis://127.0.0.1:21021#key_prefix=xt&catalog_sync=none");
        assert_eq!(ValkeySection::from_location("redis://h:1").unwrap().location(), "redis://h:1");
    }
}
