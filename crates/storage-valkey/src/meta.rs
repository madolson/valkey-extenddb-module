// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! Table metadata records in the catalog slot (owned by `engine/`; read by
//! `backup/` and `catalog/`).
//!
//! * `tbl:<account_id>:<table_name>`: hash, `d` = [`TableRecord`] JSON, `v` = version.
//! * `tbls:<account_id>`: lex sorted set of the account's table names.
//!   `delete_account` refuses while it is non-empty, in the same `DDB.CX`.
//! * `tblid:<table_id>`: hash, `a` = account id, `n` = table name.
//!
//! * `tblall`: lex sorted set of `<account_id>:<table_name>` (every table).
//! * `tbljob`: lex sorted set of `<account_id>:<table_name>` with background
//!   work (a CREATING/DELETING transition, a GSI backfill).
//! * `ttltbls`: lex sorted set of `<account_id>:<table_name>` with TTL enabled.
//! * `tst:<table_id>`: the table state hash the module reads on every write
//!   (`xv_ddb_proto::table_state_key`): `n`/`b` counters, `ttl`, `sv`/`sh`
//!   stream, `g:<name>` GSI definitions.
//! * `tag:<arn>`: hash, tag key -> value.
//! * `drops`: lex sorted set of drop job ids; `drop:<id>`: hash, `d` = [`DropJob`].
//!
//! Data keys use `table_id` as the space (`xv:p:{<table_id>:<hash>}:...`).

use extenddb_core::types::TableDescription;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableRecord {
    pub account_id: String,
    pub table_name: String,
    pub table_id: String,
    /// The description as DescribeTable returns it (status, schema, indexes
    /// with their status, stream spec, ...). Counters are not kept here: see
    /// `engine/` for ItemCount and TableSizeBytes.
    pub desc: TableDescription,
    /// Engine-owned fields this struct does not name yet.
    #[serde(default)]
    pub extra: serde_json::Map<String, serde_json::Value>,
    /// Secondary index ids and the state `desc` cannot carry.
    #[serde(default)]
    pub indexes: Vec<IndexRec>,
    /// Every stream shard the table has had (`stream_lineage::ShardRow`).
    #[serde(default)]
    pub shards: Vec<ShardRec>,
    #[serde(default)]
    pub ttl: Option<TtlRec>,
    /// `PROVISIONED` or `PAY_PER_REQUEST`.
    #[serde(default)]
    pub billing: Option<String>,
    /// When a CREATING or DELETING table moves on (epoch ms); `None` with
    /// CREATING is a restore target the restore flips itself.
    #[serde(default)]
    pub transition_at_ms: Option<i64>,
    /// The table's `WarmThroughputRecord` JSON (not serialized by `desc`).
    #[serde(default)]
    pub warm: Option<String>,
    /// Vector index ids (`desc.vector_indexes` holds the definitions).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub vectors: Vec<VecRec>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VecRec {
    pub name: String,
    pub index_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndexRec {
    pub name: String,
    pub index_id: String,
    pub gsi: bool,
    /// The GSI's `WarmThroughputRecord` JSON.
    #[serde(default)]
    pub warm: Option<String>,
    /// Backfill position of a CREATING GSI: (directory member, last sort key).
    #[serde(default)]
    pub cursor: Option<(Vec<u8>, Option<Vec<u8>>)>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShardRec {
    pub shard_id: String,
    #[serde(default)]
    pub parent: Option<String>,
    pub start: String,
    #[serde(default)]
    pub end: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TtlRec {
    pub attr: String,
    /// The expiry index holds every pre-existing item (`create_ttl_index`).
    pub ready: bool,
}

/// Data a background task drops in bounded batches: spaces (directories and
/// their partitions), plain keys, stream logs.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DropJob {
    pub spaces: Vec<String>,
    #[serde(default)]
    pub keys: Vec<Vec<u8>>,
    #[serde(default)]
    pub logs: Vec<Vec<u8>>,
}

pub fn table_key(cat: &crate::cat::Cat, account_id: &str, table_name: &str) -> String {
    cat.key(&["tbl", account_id, table_name])
}
pub fn tables_index(cat: &crate::cat::Cat, account_id: &str) -> String {
    cat.key(&["tbls", account_id])
}
pub fn table_id_key(cat: &crate::cat::Cat, table_id: &str) -> String {
    cat.key(&["tblid", table_id])
}
/// `tag:<resource_arn>` (see the list above). Written by the engine; read by
/// `catalog/` for `fetch_resource_tags`.
pub fn resource_tags_key(cat: &crate::cat::Cat, arn: &str) -> String {
    cat.key(&["tag", arn])
}
