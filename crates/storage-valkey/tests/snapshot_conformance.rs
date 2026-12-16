// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! ExtendDB's backend-independent snapshot check
//! (`extenddb-storage::snapshot_conformance`, feature `test-hooks`) against
//! `NativeEngine` on a private valkey-server with the xvddb module.

mod common;

use extenddb_storage::snapshot::paging::OpenStage;
use extenddb_storage::snapshot_conformance::{self, Expectations};
use extenddb_storage_valkey::engine::NativeEngine;

const ACCOUNT: &str = "111122223333";

const EXPECT: Expectations = Expectations {
    // Directory (hash) order, not the backup format's key order.
    key_ordered: false,
    numeric_key_digits: 38,
    // UpdateTable never waits on an open snapshot session.
    update_table_waits_at: &[] as &[OpenStage],
};

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn snapshot_conformance_native() {
    let hooks = snapshot_conformance::hooks_lock().await;
    let srv = common::start(5, &[]);
    let (_b, _c, core) = common::parts(&srv).await;
    let engine = NativeEngine::from_core(core.clone());
    let pump = || {
        let core = core.clone();
        async move {
            core.step_tables().await.expect("pump");
            core.step_drops().await.expect("pump drops");
        }
    };
    snapshot_conformance::run(&hooks, &engine, ACCOUNT, "snap_src", 50, EXPECT, pump).await;
    let bounds = snapshot_conformance::run_page_bounds(&hooks, &engine, ACCOUNT, "snap_bounds", pump).await;
    println!("page bounds: {bounds:?}");
    let core2 = core.clone();
    snapshot_conformance::run_refusals(&hooks, &engine, ACCOUNT, "snap_refused", pump, |table| async move {
        let (mut rec, v) = core2.load(ACCOUNT, &table).await.unwrap().unwrap();
        rec.desc.table_status = extenddb_core::types::TableStatus::Updating;
        let k = core2.tbl_key(ACCOUNT, &table);
        let mut tx = core2.cat.tx();
        tx.version_is(&k, &v);
        tx.put_json(&k, &rec);
        core2.cat.run(tx).await.unwrap();
    })
    .await;
}
