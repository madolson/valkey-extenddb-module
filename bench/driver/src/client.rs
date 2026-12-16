// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0
//
// The HTTPS client setup follows extenddb-bench@55943d4 loadgen/src/client.rs
// (Apache-2.0): one hyper 0.14 connector per SDK client, a PEM CA bundle,
// TCP_NODELAY, retries off.

use anyhow::{Context, Result};
use aws_config::{retry::RetryConfig, timeout::TimeoutConfig, BehaviorVersion, Region};
use aws_credential_types::Credentials;
use aws_sdk_dynamodb::Client;
use aws_smithy_runtime::client::http::hyper_014::HyperClientBuilder;
use std::time::Duration;

use crate::Conn;

pub async fn build(conn: &Conn) -> Result<Vec<Client>> {
    let creds = Credentials::new(
        std::env::var("AWS_ACCESS_KEY_ID").context("AWS_ACCESS_KEY_ID not set")?,
        std::env::var("AWS_SECRET_ACCESS_KEY").context("AWS_SECRET_ACCESS_KEY not set")?,
        None,
        None,
        "xvbench",
    );
    let pem = std::fs::read(&conn.ca_bundle).with_context(|| format!("read {}", conn.ca_bundle.display()))?;
    let mut roots = rustls::RootCertStore::empty();
    for cert in rustls_pemfile::certs(&mut pem.as_slice()) {
        roots.add(cert?)?;
    }
    let tls = rustls::ClientConfig::builder()
        .with_root_certificates(roots)
        .with_no_client_auth();
    let timeout = Duration::from_millis(conn.request_timeout_ms);
    let sdk = aws_config::defaults(BehaviorVersion::latest())
        .region(Region::new(conn.region.clone()))
        .credentials_provider(creds)
        .endpoint_url(&conn.endpoint)
        .retry_config(RetryConfig::disabled())
        .timeout_config(
            TimeoutConfig::builder()
                .operation_timeout(timeout)
                .operation_attempt_timeout(timeout)
                .connect_timeout(Duration::from_secs(5))
                .build(),
        )
        .load()
        .await;
    Ok((0..conn.clients.max(1))
        .map(|_| {
            let mut http = hyper::client::HttpConnector::new();
            http.enforce_http(false);
            http.set_nodelay(true);
            let connector = hyper_rustls::HttpsConnectorBuilder::new()
                .with_tls_config(tls.clone())
                .https_only()
                .enable_all_versions()
                .wrap_connector(http);
            let mut hb = hyper::client::Builder::default();
            hb.pool_idle_timeout(None);
            let http_client = HyperClientBuilder::new().hyper_builder(hb).build(connector);
            Client::from_conf(
                aws_sdk_dynamodb::config::Builder::from(&sdk)
                    .http_client(http_client)
                    .build(),
            )
        })
        .collect())
}
