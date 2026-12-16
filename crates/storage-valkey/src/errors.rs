// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! Valkey errors to `StorageError`, shared by every part of the backend.
//!
//! | Valkey | StorageError | DynamoDB on the wire |
//! |---|---|---|
//! | `OOM` (maxmemory reached, write refused) | `LimitExceeded` | 400 `LimitExceededException` |
//! | `BUSY` (a script or module command is running), `LOADING`, `READONLY` / `MASTERDOWN` (failover in progress), `TRYAGAIN`, `CLUSTERDOWN`, I/O, timeout | `Transient` | 503 `ServiceUnavailable` (SDKs retry) |
//! | `DDBV` (module validation) | `Validation` | 400 `ValidationException` |
//! | `DDBU` | `Unsupported` | 400 `ValidationException` |
//! | `DDBWIRE` (module and backend disagree) | `Internal` | 500 |
//! | `DDBPANIC` (a module command panicked and was caught) | `Internal` | 500 |
//! | `CROSSSLOT` | `Unsupported` | 400 |

use extenddb_storage::error::StorageError;

pub fn map_redis(e: redis::RedisError) -> StorageError {
    let detail = || e.detail().unwrap_or_default().to_owned();
    match e.code() {
        Some("DDBV") => StorageError::Validation(detail()),
        Some("DDBU") => StorageError::Unsupported(detail()),
        Some("OOM") => StorageError::LimitExceeded(format!("Valkey is out of memory (maxmemory); writes are refused until memory is freed: {e}")),
        Some("BUSY" | "LOADING" | "READONLY" | "MASTERDOWN" | "TRYAGAIN" | "CLUSTERDOWN" | "NOREPLICAS") => {
            StorageError::Transient(format!("valkey unavailable, retry: {e}"))
        }
        Some("CROSSSLOT") => StorageError::Unsupported("A multi-item operation across hash slots (cluster mode) is not supported by the Valkey backend".into()),
        _ if e.is_io_error() || e.is_timeout() || e.is_connection_dropped() || e.is_connection_refusal() => {
            StorageError::Transient(format!("valkey: {e}"))
        }
        _ => StorageError::Internal(format!("valkey: {e}")),
    }
}

pub fn map_cat(e: crate::cat::CatError) -> StorageError {
    match e {
        crate::cat::CatError::Cond(i) => StorageError::Internal(format!("unexpected catalog precondition failure {i}")),
        crate::cat::CatError::NotDurable(m) => StorageError::Transient(m),
        crate::cat::CatError::Valkey(m) => {
            if m.contains("OOM") {
                StorageError::LimitExceeded(m)
            } else if ["BUSY", "LOADING", "READONLY", "MASTERDOWN", "TRYAGAIN"].iter().any(|c| m.contains(c)) {
                StorageError::Transient(m)
            } else {
                StorageError::Internal(m)
            }
        }
    }
}
