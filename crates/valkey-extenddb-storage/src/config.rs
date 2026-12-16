// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! The `[storage.valkey]` config section.
//!
//! ```toml
//! [storage]
//! backend = "valkey"
//!
//! [storage.valkey]
//! catalog_path = "/var/lib/extenddb/catalog.sqlite"  # SQLite catalog (required)
//! # catalog_pool_size = 10
//! url = "redis://127.0.0.1:6379"                     # standalone, or one seed in cluster mode
//! # cluster = false
//! # cluster_urls = []                                # more cluster seeds
//! layout = "unsupported"                              # data-plane layout, see crate::layout
//! # key_prefix = "xv"
//! # connections = 4
//! # command_timeout_ms = 1000
//! # [storage.valkey.<layout>]                         # layout-specific options
//! ```
//!
//! Secrets stay out of the file: the URL may carry a password, so set it with
//! `EXTENDDB__STORAGE__VALKEY__URL`, which ExtendDB layers over the file.

use extenddb_storage::config::StorageConfig;
use serde::Deserialize;

/// Valkey side of the config, as written in the file.
#[derive(Debug, Clone, Deserialize)]
pub struct ValkeySection {
    #[serde(default = "default_catalog_path")]
    pub catalog_path: String,
    #[serde(default)]
    pub catalog_pool_size: Option<u32>,
    #[serde(default = "default_url")]
    pub url: String,
    #[serde(default)]
    pub cluster: bool,
    #[serde(default)]
    pub cluster_urls: Vec<String>,
    #[serde(default = "default_layout")]
    pub layout: String,
    #[serde(default = "default_prefix")]
    pub key_prefix: String,
    #[serde(default = "default_connections")]
    pub connections: u32,
    #[serde(default = "default_timeout")]
    pub command_timeout_ms: u64,
    /// Layout options: the `[storage.valkey.<layout>]` sub-table, parsed by the layout.
    #[serde(flatten)]
    pub layout_options: toml::Table,
}

fn default_catalog_path() -> String {
    "extenddb.sqlite".into()
}
fn default_url() -> String {
    "redis://127.0.0.1:6379".into()
}
fn default_layout() -> String {
    "unsupported".into()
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

/// The deserialized `[storage.valkey]` section. Every [`StorageConfig`] method
/// answers for the SQLite catalog, so ExtendDB's catalog-only commands
/// (`manage`, `settings`, `migrate`, `catalog-check`) work unchanged.
#[derive(Debug)]
pub struct ValkeyConfig {
    pub valkey: ValkeySection,
    /// The SQLite catalog's own config, built by storage-sqlite's deserializer.
    pub catalog: Box<dyn StorageConfig>,
}

impl Clone for ValkeyConfig {
    fn clone(&self) -> Self {
        Self { valkey: self.valkey.clone(), catalog: self.catalog.clone_box() }
    }
}

impl ValkeyConfig {
    /// Parse the section; the catalog half goes through storage-sqlite.
    pub fn from_table(table: &toml::Table) -> Result<Self, String> {
        let valkey: ValkeySection = table
            .clone()
            .try_into()
            .map_err(|e: toml::de::Error| format!("Failed to parse [storage.valkey]: {e}"))?;
        // Unknown keys land in layout_options; only the layout's own table may.
        if let Some(k) = valkey.layout_options.keys().find(|k| **k != valkey.layout) {
            return Err(format!("[storage.valkey]: unknown key `{k}` (layout options go in [storage.valkey.{}])", valkey.layout));
        }
        let mut cat = toml::Table::new();
        cat.insert("path".into(), toml::Value::String(valkey.catalog_path.clone()));
        if let Some(n) = valkey.catalog_pool_size {
            cat.insert("pool_size".into(), toml::Value::Integer(i64::from(n)));
        }
        let catalog = extenddb_storage_sqlite::config::deserialize_config(&cat)?;
        Ok(Self { valkey, catalog })
    }

    /// All seed URLs (standalone: just `url`).
    pub fn urls(&self) -> Vec<String> {
        let mut v = vec![self.valkey.url.clone()];
        v.extend(self.valkey.cluster_urls.iter().cloned());
        v
    }
}

pub fn deserialize_config(table: &toml::Table) -> Result<Box<dyn StorageConfig>, String> {
    Ok(Box::new(ValkeyConfig::from_table(table)?))
}

impl StorageConfig for ValkeyConfig {
    fn connection_config(&self) -> &str {
        self.catalog.connection_config()
    }
    fn max_connections(&self) -> u32 {
        self.catalog.max_connections()
    }
    fn max_catalog_connections(&self) -> u32 {
        self.catalog.max_catalog_connections()
    }
    fn max_connections_override(&self) -> Option<u32> {
        self.catalog.max_connections_override()
    }
    fn max_catalog_connections_override(&self) -> Option<u32> {
        self.catalog.max_catalog_connections_override()
    }
    fn startup_warnings(&self) -> Vec<extenddb_storage::config::StartupWarning> {
        self.catalog.startup_warnings()
    }
    fn database_file(&self) -> Option<std::path::PathBuf> {
        self.catalog.database_file()
    }
    fn database_location(&self) -> Result<Option<std::path::PathBuf>, String> {
        self.catalog.database_location()
    }
    fn clone_box(&self) -> Box<dyn StorageConfig> {
        Box::new(self.clone())
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn set_instance_id(&mut self, id: &str) {
        self.catalog.set_instance_id(id);
    }
    fn instance_id(&self) -> Option<&str> {
        self.catalog.instance_id()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_defaults_and_layout_options() {
        let t: toml::Table = toml::from_str(
            "catalog_path = \"/tmp/c.sqlite\"\nlayout = \"pathhash\"\n[pathhash]\nbucket_bits = 4\n",
        )
        .unwrap();
        let c = ValkeyConfig::from_table(&t).unwrap();
        assert_eq!(c.connection_config(), "/tmp/c.sqlite");
        assert_eq!(c.valkey.url, "redis://127.0.0.1:6379");
        assert_eq!(c.valkey.layout, "pathhash");
        assert!(c.valkey.layout_options.contains_key("pathhash"));
    }
}
