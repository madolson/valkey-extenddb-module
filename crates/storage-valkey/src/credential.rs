// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! `extenddb_auth::CredentialStore` over the catalog's `ak:` and `sess:`
//! records (keys in `catalog/mod.rs`), decrypting with the key holder the
//! catalog store shares, as storage-sqlite's `credential_store.rs`.

use std::sync::Arc;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as B64;
use extenddb_auth::{CredentialStore, StoredCredential};
use extenddb_core::error::DynamoDbError;
use extenddb_storage::secret_keys::{SecretKeys, SecretRow};

use crate::cat::{Cat, Rec};

pub struct ValkeyCredentialStore {
    cat: Cat,
    keys: Option<Arc<SecretKeys>>,
}

fn internal() -> DynamoDbError {
    DynamoDbError::InternalServerError("Internal error during authentication".to_owned())
}

fn field(m: &serde_json::Map<String, serde_json::Value>, k: &str) -> String {
    m.get(k).and_then(|v| v.as_str()).unwrap_or_default().to_owned()
}

impl ValkeyCredentialStore {
    pub fn new(cat: Cat, keys: Option<Arc<SecretKeys>>) -> Self {
        Self { cat, keys }
    }

    async fn get(&self, key: &str, what: &str) -> Result<Option<Rec>, DynamoDbError> {
        self.cat.get(key).await.map_err(|e| {
            tracing::error!("{what} lookup failed: {e}");
            internal()
        })
    }

    fn open(&self, row: &SecretRow<'_>, r: &Rec, what: &str) -> Result<String, DynamoDbError> {
        let enc = B64.decode(r.get("s").map_or("", String::as_str)).map_err(|e| {
            tracing::error!("{what}: stored secret is not base64: {e}");
            internal()
        })?;
        let opened = match &self.keys {
            Some(keys) => keys.decrypt(row, &enc),
            None => Err("the store was opened without an encryption key".to_owned()),
        };
        let mut secret = opened.map_err(|e| {
            tracing::error!("Failed to decrypt {what}: {e}");
            internal()
        })?;
        Ok(std::mem::take(&mut *secret))
    }

    async fn lookup_user(&self, id: &str) -> Result<Option<StoredCredential>, DynamoDbError> {
        let Some(r) = self.get(&self.cat.key(&["ak", id]), "access key").await? else { return Ok(None) };
        let m: serde_json::Map<String, serde_json::Value> =
            r.get("d").and_then(|s| serde_json::from_str(s).ok()).unwrap_or_default();
        let (account_id, user_name) = (field(&m, "account_id"), field(&m, "user_name"));
        let secret_key = self.open(&SecretRow::access_key(id, &account_id, &user_name), &r, "secret")?;
        Ok(Some(StoredCredential {
            secret_key,
            account_id,
            principal_name: user_name,
            session_name: None,
            is_session: false,
            session_token: None,
            is_active: m.get("is_active").and_then(|v| v.as_bool()).unwrap_or(true),
            expires_at: None,
        }))
    }

    async fn lookup_session(&self, id: &str) -> Result<Option<StoredCredential>, DynamoDbError> {
        let Some(token) = self
            .cat
            .client
            .query::<Option<String>>(redis::cmd("HGET").arg(self.cat.key(&["sessak", id])).arg("t"))
            .await
            .map_err(|e| {
                tracing::error!("session lookup failed: {e}");
                internal()
            })?
        else {
            return Ok(None);
        };
        let Some(r) = self.get(&self.cat.key(&["sess", &token]), "session").await? else { return Ok(None) };
        let m: serde_json::Map<String, serde_json::Value> =
            r.get("d").and_then(|s| serde_json::from_str(s).ok()).unwrap_or_default();
        let (account_id, role_name, session_name) = (field(&m, "account_id"), field(&m, "role_name"), field(&m, "session_name"));
        let expires = time::OffsetDateTime::parse(&field(&m, "expires_at"), &time::format_description::well_known::Rfc3339)
            .map_err(|e| {
                tracing::error!("session expires_at does not parse: {e}");
                internal()
            })?;
        if expires < time::OffsetDateTime::now_utc() {
            return Err(DynamoDbError::ExpiredTokenException("The security token included in the request is expired".to_owned()));
        }
        let secret_key = self.open(
            &SecretRow::session(id, &account_id, &role_name, &session_name, expires.unix_timestamp()),
            &r,
            "session secret",
        )?;
        Ok(Some(StoredCredential {
            secret_key,
            account_id,
            principal_name: role_name,
            session_name: Some(session_name),
            is_session: true,
            session_token: Some(token),
            is_active: true,
            expires_at: Some(expires),
        }))
    }
}

#[async_trait::async_trait]
impl CredentialStore for ValkeyCredentialStore {
    async fn lookup_credential(&self, access_key_id: &str) -> Result<Option<StoredCredential>, DynamoDbError> {
        if access_key_id.starts_with("ASIA") {
            self.lookup_session(access_key_id).await
        } else if access_key_id.starts_with("AKIA") {
            self.lookup_user(access_key_id).await
        } else {
            Ok(None)
        }
    }
}
