// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! extenddb-storage-valkey: an ExtendDB backend whose every piece of state
//! (catalog, IAM, credentials, settings, table metadata, items, indexes,
//! streams, TTL, backups) lives in one Valkey server running the `xvddb`
//! module (`crates/xv-ddb-module`). Depends only on `extenddb-storage`,
//! `extenddb-core` and `extenddb-auth` (RFC-0002:247).
//!
//! * [`config`]: `[storage.valkey]`.
//! * [`client`]: redis-rs connections.
//! * [`startup`]: wire handshake and the INFO checks.
//! * [`cat`]: the catalog substrate (`DDB.CX`, `DDB.CLIST`).
//! * [`errors`]: Valkey errors to `StorageError`.
//! * [`meta`]: table metadata records.
//! * [`catalog`]: `CatalogStore` (accounts, IAM, credentials, settings,
//!   metrics, rate limits) and the `catalog_components` entry point.
//! * [`credential`], [`bootstrap`], [`migrations`], [`diagnostics`],
//!   [`operations`]: the rest of the catalog side of `Backend`.
//! * [`backup`]: backup catalog, snapshots and restores.
//! * [`engine`]: every StorageEngine trait but the backup ones ([`engine::build_engine`]).

pub mod backend;
pub mod backup;
pub mod bootstrap;
pub mod cat;
pub mod catalog;
pub mod credential;
pub mod diagnostics;
pub mod migrations;
pub mod operations;
pub mod client;
pub mod config;
pub mod engine;
pub mod errors;
pub mod meta;
pub mod startup;
