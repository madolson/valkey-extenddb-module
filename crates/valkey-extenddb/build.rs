// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0
//! Bakes the git hash and build time that `extenddb_app::BuildInfo` reports.
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-env-changed=EXTENDDB_GIT_HASH");
    let hash = std::env::var("EXTENDDB_GIT_HASH").ok().filter(|v| !v.is_empty()).unwrap_or_else(|| {
        Command::new("git")
            .args(["rev-parse", "--short", "HEAD"])
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
            .unwrap_or_else(|| "unknown".to_owned())
    });
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    println!("cargo:rustc-env=EXTENDDB_GIT_HASH={hash}");
    println!("cargo:rustc-env=EXTENDDB_BUILD_TIME={secs}");
}
