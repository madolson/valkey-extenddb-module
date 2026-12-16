// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! `DiagnosticsStore` for `verify` (table and index counts, the data
//! connection). `catalog-check` connects a PostgreSQL pool first
//! (extenddb crates/app/src/cmd_catalog_check.rs:66), so on this backend, as
//! on SQLite and MongoDB, the relation check is the trait's "not supported".

use extenddb_storage::diagnostics::{DiagError, DiagResult, DiagnosticsStore};
use futures::future::BoxFuture;

use crate::catalog::ValkeyCatalog;
use crate::meta::TableRecord;

impl ValkeyCatalog {
    /// Every table record, account by account (an offline command's scan).
    async fn all_tables(&self) -> DiagResult<Vec<TableRecord>> {
        let q = |e: crate::cat::CatError| DiagError::QueryFailed(e.to_string());
        let accounts = self.cat.members(&self.cat.key(&["accts"])).await.map_err(q)?;
        let mut out = Vec::new();
        for a in accounts {
            let rows = self
                .cat
                .list(&crate::meta::tables_index(&self.cat, &a), &crate::meta::table_key(&self.cat, &a, ""), "-", "+", -1)
                .await
                .map_err(q)?;
            for (_, r) in rows {
                if let Ok((t, _)) = crate::cat::parse_rec::<TableRecord>(&r) {
                    out.push(t);
                }
            }
        }
        Ok(out)
    }
}

impl DiagnosticsStore for ValkeyCatalog {
    fn count_tables(&self) -> BoxFuture<'_, DiagResult<i64>> {
        Box::pin(async move {
            let accounts = self.cat.members(&self.cat.key(&["accts"])).await.map_err(|e| DiagError::QueryFailed(e.to_string()))?;
            let mut p = redis::pipe();
            for a in &accounts {
                p.cmd("ZCARD").arg(crate::meta::tables_index(&self.cat, a));
            }
            let n: Vec<i64> =
                if accounts.is_empty() { Vec::new() } else { self.cat.client.pipe(&p).await.map_err(|e| DiagError::QueryFailed(e.to_string()))? };
            Ok(n.into_iter().sum())
        })
    }

    fn count_indexes(&self) -> BoxFuture<'_, DiagResult<i64>> {
        Box::pin(async move {
            Ok(self
                .all_tables()
                .await?
                .iter()
                .map(|t| {
                    (t.desc.global_secondary_indexes.as_ref().map_or(0, Vec::len) + t.desc.local_secondary_indexes.as_ref().map_or(0, Vec::len))
                        as i64
                })
                .sum())
        })
    }

    fn test_data_database_connection(&self, _key: &extenddb_storage::server_components::KeySource) -> BoxFuture<'_, DiagResult<String>> {
        Box::pin(async move {
            let _: String = self.cat.client.query(&redis::cmd("PING")).await.map_err(|e| DiagError::ConnectionFailed(e.to_string()))?;
            Ok(self
                .hget(&self.settings_key(), "data_database_name", "data_database_name")
                .await
                .map_err(|e| DiagError::QueryFailed(e.message().to_owned()))?
                .unwrap_or_else(|| "valkey (catalog and data in one server)".to_owned()))
        })
    }
}
