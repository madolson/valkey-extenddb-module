// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! The catalog against a live valkey-server with the xvddb module loaded.
//! Set `XV_TEST_VALKEY_URL` (loopback, with the password); without it every
//! test returns at once. Each test uses a key prefix of its own.

use std::sync::Arc;
use std::time::Duration;

use extenddb_storage::authorization_store::AuthorizationStore;
use extenddb_storage::management_store::{
    AdminStore, ManagementStore, OpError, PasswordHashStore, RateLimitStore, SettingsStore,
};
use extenddb_storage::migrations::{CatalogMigrations, CatalogStatus, MigrationError, RunKind, Target};
use extenddb_storage::secret_keys::{SecretKeys, SecretRow, SecretTable};
use extenddb_storage_valkey::cat::Cat;
use extenddb_storage_valkey::catalog::ValkeyCatalog;
use extenddb_storage_valkey::config::ValkeySection;
use serde_json::json;

fn url() -> Option<String> {
    std::env::var("XV_TEST_VALKEY_URL").ok()
}

fn prefix(test: &str) -> String {
    format!("xt{}{}", test, uuid::Uuid::new_v4().simple().to_string().get(..8).unwrap_or_default())
}

fn section(url: &str, prefix: &str) -> ValkeySection {
    ValkeySection::from_location(&format!("{url}#key_prefix={prefix}&profile={}", std::env::var("XV_TEST_PROFILE").unwrap_or_else(|_| "ephemeral".into()))).unwrap()
}

async fn store(url: &str, prefix: &str) -> ValkeyCatalog {
    let cfg = section(url, prefix);
    let (client, _) = extenddb_storage_valkey::startup::connect(&cfg).await.unwrap();
    ValkeyCatalog::new(Cat::new(client, &cfg.key_prefix, cfg.effective_sync(), cfg.catalog_sync_timeout_ms))
}

async fn with_catalog_key(s: ValkeyCatalog) -> ValkeyCatalog {
    let key = extenddb_storage::bootstrapper::helpers::generate_encryption_key().unwrap();
    s.set_setting("encryption_key", &key).await.unwrap();
    let keys = SecretKeys::catalog_key(&key).unwrap();
    s.with_secret_keys(Some(Arc::new(keys)))
}

async fn ddb_cx_calls(s: &ValkeyCatalog) -> i64 {
    let info: String = s.cat.client.query(redis::cmd("INFO").arg("commandstats")).await.unwrap();
    // DDB.CX plus DDB.CXF (deletes and revocations, which run on a full instance).
    info.lines()
        .filter(|l| l.starts_with("cmdstat_ddb.cx:") || l.starts_with("cmdstat_ddb.cxf:"))
        .filter_map(|l| l.split("calls=").nth(1))
        .filter_map(|r| r.split(',').next())
        .filter_map(|n| n.parse::<i64>().ok())
        .sum()
}

#[tokio::test]
async fn iam_leftovers_conformance() {
    let Some(url) = url() else { return };
    let s = store(&url, &prefix("lo")).await;
    extenddb_storage::iam_leftovers_conformance::run(&s, "111111111111").await;
}

#[tokio::test]
async fn metrics_conformance() {
    let Some(url) = url() else { return };
    let s = store(&url, &prefix("me")).await;
    extenddb_storage::metrics_conformance::run(
        &s,
        extenddb_storage::metrics_conformance::Expectations { accumulates: true, prunes: true },
    )
    .await;
}

#[tokio::test]
async fn key_conformance() {
    let Some(url) = url() else { return };
    let p = prefix("ke");
    let location = section(&url, &p).location();
    let m = extenddb_storage_valkey::migrations::ValkeyCatalogMigrations;
    let init = Target { data_connection: Some("x".into()), ..Target::at(&location) };
    let lock = m.lock(&init, Duration::from_secs(5)).await.unwrap();
    extenddb_storage::migrations::run_locked(&m, &init, &lock, "test", RunKind::Create).await.unwrap();
    m.release(lock).await;
    let s = with_catalog_key(store(&url, &p).await).await;
    extenddb_storage::key_conformance::run(
        &s,
        &s,
        extenddb_storage::key_conformance::Expectations { write_timestamps: false, data_connection: false },
    )
    .await;
}

/// SQLite's observable answers for the management surface.
#[tokio::test]
async fn management_semantics_match_sqlite() {
    let Some(url) = url() else { return };
    let s = with_catalog_key(store(&url, &prefix("ms")).await).await;
    let a = "123456789012";
    s.create_account(a, "acct").await.unwrap();
    assert!(matches!(s.create_account(a, "other").await, Err(OpError::AlreadyExists(m)) if m == "Account already exists"));
    assert!(matches!(s.create_account("999999999999", "acct").await, Err(OpError::AlreadyExists(_))));
    s.create_account("000000000001", "zero").await.unwrap();
    assert_eq!(
        s.list_all_accounts().await.unwrap(),
        vec![("000000000001".into(), "zero".into()), (a.into(), "acct".into())]
    );
    assert!(matches!(s.create_user("555555555555", "x", None).await, Err(OpError::NotFound(m)) if m == "Account not found"));
    s.create_user(a, "bob", None).await.unwrap();
    s.create_user(a, "alice", Some("h1")).await.unwrap();
    assert!(matches!(s.create_user(a, "bob", None).await, Err(OpError::AlreadyExists(m)) if m == "IAM user already exists"));
    let users = s.list_users(a).await.unwrap();
    assert_eq!(users.iter().map(|u| (u.1.as_str(), u.2.as_str(), u.3)).collect::<Vec<_>>(), vec![
        ("alice", "arn:aws:iam::123456789012:user/alice", true),
        ("bob", "arn:aws:iam::123456789012:user/bob", false)
    ]);
    assert_eq!(s.list_policies(a, "user", "bob").await.unwrap().len(), 1);
    assert_eq!(s.get_user_password_hash(a, "alice").await.unwrap().as_deref(), Some("h1"));
    s.change_user_password(a, "bob", "h2").await.unwrap();
    assert!(matches!(s.change_user_password(a, "nobody", "h").await, Err(OpError::NotFound(m)) if m == "IAM user not found"));
    // Tags.
    s.tag_user(a, "bob", &[("b".into(), "2".into()), ("a".into(), "1".into())]).await.unwrap();
    assert!(matches!(s.tag_user(a, "nobody", &[("a".into(), "1".into())]).await, Err(OpError::NotFound(_))));
    assert_eq!(s.list_user_tags(a, "bob").await.unwrap(), vec![("a".into(), "1".into()), ("b".into(), "2".into())]);
    s.untag_user(a, "bob", &["a".into()]).await.unwrap();
    assert_eq!(s.fetch_caller_tags(a, "user/bob").await.unwrap(), vec![("b".into(), "2".into())]);
    // Groups.
    s.create_group(a, "devs").await.unwrap();
    assert!(matches!(s.create_group(a, "devs").await, Err(OpError::AlreadyExists(m)) if m == "IAM group already exists"));
    s.add_group_member(a, "devs", "bob").await.unwrap();
    assert!(matches!(s.add_group_member(a, "devs", "bob").await, Err(OpError::AlreadyExists(_))));
    assert!(matches!(s.add_group_member(a, "devs", "nobody").await, Err(OpError::NotFound(m)) if m == "Group or user not found"));
    s.put_policy(a, "group", "devs", "gp", &json!({"Version": "2012-10-17"})).await.unwrap();
    assert_eq!(s.fetch_user_group_policies(a, "bob").await.unwrap(), vec![("devs".into(), r#"{"Version":"2012-10-17"}"#.into())]);
    let gd = s.get_group_detail(a, "devs").await.unwrap().unwrap();
    assert_eq!((gd.members, gd.policies, gd.all_users), (vec!["bob".into()], vec!["gp".into()], vec!["alice".into(), "bob".into()]));
    assert!(matches!(s.remove_group_member(a, "devs", "alice").await, Err(OpError::NotFound(m)) if m == "Membership not found"));
    // Policies keep their created_at on replace.
    s.put_policy(a, "user", "bob", "p", &json!({"v": 1})).await.unwrap();
    let c1 = s.list_policies(a, "user", "bob").await.unwrap().into_iter().find(|p| p.0 == "p").unwrap().2;
    tokio::time::sleep(Duration::from_millis(5)).await;
    s.put_policy(a, "user", "bob", "p", &json!({"v": 2})).await.unwrap();
    let p = s.list_policies(a, "user", "bob").await.unwrap().into_iter().find(|p| p.0 == "p").unwrap();
    assert_eq!((p.1, p.2), (json!({"v": 2}), c1));
    assert!(matches!(s.delete_policy(a, "user", "bob", "zz").await, Err(OpError::NotFound(m)) if m == "Policy not found"));
    assert!(s.put_policy("555555555555", "user", "x", "p", &json!({})).await.is_err(), "no account: FK error");
    // Roles, boundaries, sessions.
    let trust = json!({"Version": "2012-10-17", "Statement": []});
    s.create_role(a, "r1", &trust).await.unwrap();
    assert!(matches!(s.create_role(a, "r1", &trust).await, Err(OpError::AlreadyExists(m)) if m == "IAM role already exists"));
    assert_eq!(s.get_role_trust_policy(a, "r1").await.unwrap(), Some(trust.clone()));
    s.set_role_boundary(a, "r1", &json!({"b": 1})).await.unwrap();
    assert_eq!(s.fetch_role_boundary(a, "r1").await.unwrap().as_deref(), Some(r#"{"b":1}"#));
    let keys = s.keys_arc().unwrap();
    let exp = time::OffsetDateTime::now_utc() + time::Duration::hours(1);
    let enc = keys.encrypt(&SecretRow::session("ASIAEXAMPLE000000001", a, "r1", "sess", exp.unix_timestamp()), "sekrit").unwrap();
    s.store_session("tok1", "ASIAEXAMPLE000000001", &enc, a, "r1", "sess", &Some(json!([{"Key": "k", "Value": "v"}])), &Some(json!({"P": 1})), exp)
        .await
        .unwrap();
    let sd = s.fetch_session_data(a, "r1", "sess").await.unwrap().unwrap();
    assert_eq!((sd.session_tags, sd.session_policy.as_deref()), (vec![("k".into(), "v".into())], Some(r#"{"P":1}"#)));
    let creds = extenddb_storage_valkey::credential::ValkeyCredentialStore::new(s.cat.clone(), Some(keys.clone()));
    let c = extenddb_auth::CredentialStore::lookup_credential(&creds, "ASIAEXAMPLE000000001").await.unwrap().unwrap();
    assert_eq!((c.secret_key.as_str(), c.principal_name.as_str(), c.session_token.as_deref()), ("sekrit", "r1", Some("tok1")));
    // Access keys.
    let k = s.create_access_key(a, "bob").await.unwrap();
    assert!(k.access_key_id.starts_with("AKIAEXTENDDB"));
    let c = extenddb_auth::CredentialStore::lookup_credential(&creds, &k.access_key_id).await.unwrap().unwrap();
    assert_eq!((c.secret_key.clone(), c.principal_name.as_str(), c.is_active), (k.secret_access_key.clone(), "bob", true));
    assert!(matches!(s.import_access_key(a, "bob", &k.access_key_id, "x").await, Err(OpError::AlreadyExists(m)) if m == "Access key ID already exists"));
    assert!(matches!(s.import_access_key(a, "nobody", "AKIAEXTENDDBXXXXXXXX", "x").await, Err(OpError::NotFound(m)) if m == "IAM user not found"));
    assert!(matches!(s.delete_access_key(a, "alice", &k.access_key_id).await, Err(OpError::NotFound(m)) if m == "Access key not found"));
    let page = s.read_secret_page(SecretTable::AccessKeys, None, 10).await.unwrap();
    assert_eq!(page.rows.len(), 1);
    assert_eq!(page.next, None);
    // Account delete refused while it owns a table, in the same command.
    let tbls = extenddb_storage_valkey::meta::tables_index(&s.cat, a);
    let mut tx = s.cat.tx();
    tx.zadd(&tbls, "t1");
    s.cat.run(tx).await.unwrap();
    assert!(matches!(s.delete_account(a).await, Err(OpError::HasDependents(_))));
    let mut tx = s.cat.tx();
    tx.zrem(&tbls, "t1");
    s.cat.run(tx).await.unwrap();
    assert!(matches!(s.delete_account("444444444444").await, Err(OpError::NotFound(m)) if m == "Account not found"));
    s.delete_account(a).await.unwrap();
    assert!(extenddb_auth::CredentialStore::lookup_credential(&creds, &k.access_key_id).await.unwrap().is_none());
    assert!(extenddb_auth::CredentialStore::lookup_credential(&creds, "ASIAEXAMPLE000000001").await.unwrap().is_none());
    assert!(s.fetch_session_data(a, "r1", "sess").await.unwrap().is_none());
    assert!(s.read_secret_page(SecretTable::AccessKeys, None, 10).await.unwrap().rows.is_empty());
    assert!(s.read_secret_page(SecretTable::IamSessions, None, 10).await.unwrap().rows.is_empty());
    assert_eq!(s.list_all_accounts().await.unwrap(), vec![("000000000001".into(), "zero".into())]);
    s.create_account("777777777777", "acct").await.expect("the account name is free again");
    // Admins.
    s.create_admin("ops", "hash-1").await.unwrap();
    assert!(matches!(s.create_admin("ops", "x").await, Err(OpError::AlreadyExists(m)) if m == "Admin user already exists"));
    s.change_admin_password("ops", "hash-2").await.unwrap();
    assert_eq!(s.get_admin_password_hash("ops").await.unwrap().as_deref(), Some("hash-2"));
    assert!(matches!(s.delete_admin("nobody").await, Err(OpError::NotFound(m)) if m == "Admin user not found"));
    assert_eq!(s.verify_admin_password("nobody", "x").await.unwrap(), None);
    assert_eq!(s.dashboard_counts().await.unwrap(), (2, 1));
    // Settings.
    assert!(!s.replace_setting("k", "a", "b").await.unwrap());
    s.set_setting("k", "a").await.unwrap();
    assert!(s.replace_setting("k", "a", "b").await.unwrap());
    assert_eq!(s.get_setting("k").await.unwrap().as_deref(), Some("b"));
}

/// Cascades over many children run as many bounded commands, and leave nothing.
#[tokio::test]
async fn unbounded_cascades_run_in_batches() {
    let Some(url) = url() else { return };
    let s = with_catalog_key(store(&url, &prefix("ca")).await).await;
    let a = "222222222222";
    s.create_account(a, "acct").await.unwrap();
    s.create_user(a, "u", None).await.unwrap();
    for i in 0..250 {
        let g = format!("g{i:03}");
        s.create_group(a, &g).await.unwrap();
        s.add_group_member(a, &g, "u").await.unwrap();
    }
    for i in 0..30 {
        s.record_failed_login(&format!("{a}/u"), Some(&format!("192.0.2.{i}"))).await;
    }
    let before = ddb_cx_calls(&s).await;
    s.delete_user(a, "u").await.unwrap();
    let calls = ddb_cx_calls(&s).await - before;
    assert!(calls >= 4, "250 memberships took {calls} DDB.CX calls; expected >= 3 batches and the final delete");
    for i in [0, 125, 249] {
        assert!(s.get_group_detail(a, &format!("g{i:03}")).await.unwrap().unwrap().members.is_empty());
    }
    assert_eq!(s.count_principal_failures(&format!("{a}/u"), "192.0.2.1", 900).await.unwrap(), 0);
    assert_eq!(s.count_ip_failures("192.0.2.1", 900).await.unwrap(), 0);
    // A role with many sessions.
    s.create_role(a, "r", &json!({})).await.unwrap();
    let keys = s.keys_arc().unwrap();
    let exp = time::OffsetDateTime::now_utc() + time::Duration::hours(1);
    for i in 0..230 {
        let id = format!("ASIA{i:016}");
        let enc = keys.encrypt(&SecretRow::session(&id, a, "r", "s", exp.unix_timestamp()), "x").unwrap();
        s.store_session(&format!("t{i}"), &id, &enc, a, "r", "s", &None, &None, exp).await.unwrap();
    }
    let before = ddb_cx_calls(&s).await;
    s.delete_role(a, "r").await.unwrap();
    assert!(ddb_cx_calls(&s).await - before >= 4);
    assert!(s.read_secret_page(SecretTable::IamSessions, None, 10).await.unwrap().rows.is_empty());
    // An account with many principals.
    for i in 0..120 {
        s.create_user(a, &format!("x{i}"), None).await.unwrap();
    }
    s.delete_account(a).await.unwrap();
    let left: Vec<Vec<u8>> = s.cat.client.query(redis::cmd("KEYS").arg(format!("{}*", s.cat.base))).await.unwrap();
    let left: Vec<String> = left.into_iter().map(|k| String::from_utf8_lossy(&k).into_owned()).collect();
    assert!(left.iter().all(|k| k.ends_with(":set")), "keys left after the account's delete: {left:?}");
}

/// init through the shared runner, the lock against servers, destroy.
#[tokio::test]
async fn migrations_lock_registrations_and_destroy() {
    let Some(url) = url() else { return };
    let p = prefix("mi");
    let cfg = section(&url, &p);
    let location = cfg.location();
    let m = extenddb_storage_valkey::migrations::ValkeyCatalogMigrations;
    assert_eq!(m.status(&Target::at(&location)).await.unwrap(), CatalogStatus::Uninitialized);
    assert!(matches!(m.lock(&Target::at(&location), Duration::from_secs(1)).await, Err(MigrationError::Status(CatalogStatus::Uninitialized))));
    let init = Target { data_connection: Some("x".into()), ..Target::at(&location) };
    let lock = m.lock(&init, Duration::from_secs(5)).await.unwrap();
    let report = extenddb_storage::migrations::run_locked(&m, &init, &lock, "test", RunKind::Create).await.unwrap();
    assert_eq!(report.to, Some(12), "{report:?}");
    // A server cannot register while the lock is held.
    let cat = extenddb_storage_valkey::migrations::connect_target(&location).await.unwrap();
    let refused = extenddb_storage_valkey::migrations::register_and_check_as(
        &cat,
        "test",
        extenddb_storage_valkey::migrations::SERVE_COMMAND,
        extenddb_storage_valkey::migrations::Timing::PRODUCTION,
    )
    .await;
    assert!(matches!(refused, Err(MigrationError::Locked(_))), "{:?}", refused.err());
    m.release(lock).await;
    assert_eq!(m.status(&Target::at(&location)).await.unwrap(), CatalogStatus::Current { version: 12 });
    let ledger = m.catalog_ledger(&Target::at(&location)).await.unwrap();
    assert_eq!(ledger.len(), 12);
    let s = store(&url, &p).await;
    assert!(s.get_setting("catalog_id").await.unwrap().is_some());
    assert_eq!(s.get_setting("catalog_version").await.unwrap().as_deref(), Some("12"));
    // A registered server makes the lock wait, then refuse.
    let reg = extenddb_storage_valkey::migrations::register_and_check_as(
        &cat,
        "test",
        extenddb_storage_valkey::migrations::SERVE_COMMAND,
        extenddb_storage_valkey::migrations::Timing::PRODUCTION,
    )
    .await
    .unwrap();
    let waited = m.lock(&Target::at(&location), Duration::from_secs(1)).await;
    assert!(matches!(&waited, Err(MigrationError::Locked(why)) if why.contains("a server is serving")), "{:?}", waited.err());
    extenddb_storage::hooks::ServingRegistrar::release(&reg).await;
    let lock = m.lock(&Target::at(&location), Duration::from_secs(5)).await.unwrap();
    let again = extenddb_storage::migrations::run_locked(&m, &Target::at(&location), &lock, "test", RunKind::Migrate).await.unwrap();
    assert!(again.applied.is_empty());
    assert!(matches!(
        extenddb_storage::migrations::run_locked(&m, &Target::at(&location), &lock, "test", RunKind::Create).await,
        Err(MigrationError::Refused(_))
    ));
    m.release(lock).await;
    // destroy removes every key under the prefix.
    unsafe { std::env::set_var("VALKEY_EXTENDDB_URL", &location) };
    let b = extenddb_storage_valkey::bootstrap::factory("/nonexistent/extenddb.toml".into(), vec![]).await.unwrap();
    b.drop_databases("").await.unwrap();
    let left: Vec<Vec<u8>> = s.cat.client.query(redis::cmd("KEYS").arg(format!("{p}:*"))).await.unwrap();
    assert!(left.is_empty(), "{} keys left", left.len());
}
