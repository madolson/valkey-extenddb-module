// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! A private valkey-server with the xvddb module for the tests, and the
//! engine core on it.
#![allow(dead_code)]

use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::time::Duration;

use extenddb_storage_valkey::backup::BackupParts;
use extenddb_storage_valkey::cat::Cat;
use extenddb_storage_valkey::client::ValkeyClient;
use extenddb_storage_valkey::config::{CatalogSync, ValkeySection};
use extenddb_storage_valkey::engine::Core;

pub const PREFIX: &str = "xvt";

pub struct Server {
    child: Child,
    pub url: String,
    pub pass: String,
    pub port: u16,
    _dir: std::path::PathBuf,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn home() -> String {
    std::env::var("HOME").unwrap_or_default()
}

pub fn start(slot: u16, extra: &[&str]) -> Server {
    let base: u16 = std::env::var("XV_PORT_BASE").ok().and_then(|v| v.parse().ok()).unwrap_or(21060);
    let port = base + 11 + slot;
    let bin = std::env::var("XV_VALKEY_SERVER").unwrap_or_else(|_| format!("{}/ext-valkey/deps/valkey/src/valkey-server", home()));
    let module = std::env::var("XV_MODULE").unwrap_or_else(|_| format!("{}/../../target/release/libxv_ddb_module.so", env!("CARGO_MANIFEST_DIR")));
    let pass = format!("t{}", uuid::Uuid::new_v4().simple());
    let dir = std::env::temp_dir().join(format!("xvbk-{port}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut args: Vec<String> = vec![
        "--port".into(),
        port.to_string(),
        "--bind".into(),
        "127.0.0.1".into(),
        "-::1".into(),
        "--protected-mode".into(),
        "yes".into(),
        "--requirepass".into(),
        pass.clone(),
        "--save".into(),
        "".into(),
        "--appendonly".into(),
        "no".into(),
        "--dir".into(),
        dir.display().to_string(),
        "--loadmodule".into(),
        module,
    ];
    args.extend(extra.iter().map(|s| (*s).to_owned()));
    let mut cmd = Command::new(bin);
    cmd.args(&args).stdout(Stdio::null()).stderr(Stdio::inherit());
    if let Ok(cpus) = std::env::var("XV_SERVER_CPUS") {
        let mut c = Command::new("taskset");
        c.arg("-c").arg(cpus).arg(cmd.get_program()).args(&args).stdout(Stdio::null()).stderr(Stdio::inherit());
        cmd = c;
    }
    let child = cmd.spawn().expect("start valkey-server");
    let url = format!("redis://:{pass}@127.0.0.1:{port}/");
    let c = redis::Client::open(url.as_str()).unwrap();
    for _ in 0..100 {
        if let Ok(mut con) = c.get_connection()
            && redis::cmd("PING").query::<String>(&mut con).is_ok()
        {
            return Server { child, url, pass, port, _dir: dir };
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    panic!("valkey-server on {port} did not start");
}

pub async fn parts(s: &Server) -> (BackupParts, ValkeyClient, Arc<Core>) {
    let sec: ValkeySection = toml::from_str(&format!("url = '{}'\nkey_prefix = '{PREFIX}'\nconnections = 4\n", s.url)).unwrap();
    let client = ValkeyClient::connect(&sec).await.unwrap();
    let cat = Cat::new(client.clone(), PREFIX, CatalogSync::None, 1000);
    let core = Arc::new(Core {
        client: client.clone(),
        cat,
        prefix: PREFIX.into(),
        region: "us-east-1".into(),
        cluster: false,
        max_item_bytes: 400 * 1024,
        settings: std::sync::RwLock::new(None),
        notify: tokio::sync::Notify::new(),
        check_account: std::sync::atomic::AtomicBool::new(false),
        data_sync: (0, 1000),
    });
    (BackupParts::new(core.clone()), client, core)
}

