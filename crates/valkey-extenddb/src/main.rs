// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! valkey-extenddb: the ExtendDB server with the Valkey backend installed.
//! A copy of extenddb@2ef5613:crates/bin/src/main.rs with the backend swapped,
//! as that file's header invites third-party backends to do.

/// `XV_BACKEND=native` installs the module-native backend
/// (`crates/storage-valkey`); otherwise the hybrid one (SQLite catalog).
fn main() -> anyhow::Result<()> {
    let backend = match std::env::var("XV_BACKEND").as_deref() {
        Ok("native") => extenddb_storage_valkey::backend::backend(),
        _ => valkey_extenddb_storage::backend(),
    };
    extenddb_storage::set_backend(backend)?;
    extenddb_app::run(extenddb_app::BuildInfo {
        version: env!("CARGO_PKG_VERSION"),
        git_hash: env!("EXTENDDB_GIT_HASH"),
        build_time: env!("EXTENDDB_BUILD_TIME"),
        test_hooks_enabled: false,
    })
}
