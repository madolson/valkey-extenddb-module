// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! `OperationsEngine`: the location string (`config.rs`
//! `ValkeySection::location`) parsed, redacted and the settings defaults.

use extenddb_storage::error::StorageError;
use extenddb_storage::operations::{ConnectionParts, OperationsEngine};

/// The engine's defaults for the runtime settings it reads when the catalog
/// has no row (the engine owns the values; these match storage-sqlite's,
/// crates/storage-sqlite/src/lib.rs:228,233).
pub const DEFAULT_CONTROL_PLANE_DELAY_SECONDS: f64 = 0.25;
pub const DEFAULT_INDEX_PROPAGATION_DELAY_MS: u64 = 10;

pub struct ValkeyOperations;

impl OperationsEngine for ValkeyOperations {
    /// `redis[s]://[user][:password]@host[:port][/db][#options]`; `database`
    /// is the key prefix.
    fn parse_connection_string(&self, s: &str) -> Result<ConnectionParts, StorageError> {
        let cfg = crate::config::ValkeySection::from_location(s).map_err(StorageError::Validation)?;
        let rest = cfg
            .url
            .split_once("://")
            .map(|(_, r)| r)
            .ok_or_else(|| StorageError::Validation(format!("not a redis:// URL: {}", crate::config::redact_url(s))))?;
        let (creds, hostpart) = match rest.rsplit_once('@') {
            Some((c, h)) => (c, h),
            None => ("", rest),
        };
        let (user, password) = creds.split_once(':').unwrap_or((creds, ""));
        let hostport = hostpart.split('/').next().unwrap_or(hostpart);
        let (host, port) = match hostport.rsplit_once(':') {
            Some((h, p)) if !h.ends_with(']') || h.starts_with('[') => {
                (h.to_owned(), p.parse().map_err(|_| StorageError::Validation(format!("bad port {p:?}")))?)
            }
            _ => (hostport.to_owned(), 6379),
        };
        Ok(ConnectionParts { host, port, user: user.to_owned(), password: password.to_owned(), database: cfg.key_prefix })
    }

    fn redact_connection_string(&self, s: &str) -> String {
        crate::config::redact_url(s)
    }

    /// A key prefix: non-empty ASCII without the glob and hash tag
    /// characters (`destroy` SCANs `<prefix>:*`).
    fn validate_identifier(&self, name: &str, label: &str) -> Result<(), StorageError> {
        if name.is_empty() {
            return Err(StorageError::Internal(format!("{label} must not be empty")));
        }
        if !name.is_ascii() || name.chars().any(|c| matches!(c, '*' | '?' | '[' | ']' | '\\' | '{' | '}') || c.is_ascii_control()) {
            return Err(StorageError::Internal(format!("{label} contains characters invalid for a Valkey key prefix")));
        }
        Ok(())
    }

    /// The URL carries the password.
    fn is_sensitive_key(&self, key: &str) -> bool {
        let k = key.to_ascii_lowercase();
        k.contains("url") || k.contains("password")
    }

    fn setting_default(&self, key: &str) -> Option<String> {
        use extenddb_core::settings_keys::INDEX_PROPAGATION_DELAY_MS;
        match key {
            "control_plane_delay_seconds" => Some(DEFAULT_CONTROL_PLANE_DELAY_SECONDS.to_string()),
            INDEX_PROPAGATION_DELAY_MS => Some(DEFAULT_INDEX_PROPAGATION_DELAY_MS.to_string()),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_and_redacts() {
        let p = ValkeyOperations.parse_connection_string("redis://:pw@127.0.0.1:21021#key_prefix=xt").unwrap();
        assert_eq!((p.host.as_str(), p.port, p.password.as_str(), p.database.as_str()), ("127.0.0.1", 21021, "pw", "xt"));
        assert_eq!(ValkeyOperations.redact_connection_string("redis://u:pw@h:1"), "redis://h:1");
    }
}
