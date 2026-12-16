// Copyright 2026 valkey-extenddb-storage contributors
// SPDX-License-Identifier: Apache-2.0

//! xvbench: open-loop DynamoDB API driver for the evaluation workloads.
//!
//! `setup` creates and fills the tables of a workload group. `sweep` runs the
//! fixed-rate steps and a bounded knee search for one workload and writes one
//! JSON document. Latency is measured from the scheduled send time, so a slow
//! server cannot hide queueing (no coordinated omission).

mod client;
mod workloads;

use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand};
use hdrhistogram::Histogram;
use serde::Serialize;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::mpsc;

#[derive(Parser)]
#[command(name = "xvbench")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(clap::Args, Clone)]
struct Conn {
    /// ExtendDB endpoint, https://127.0.0.1:<port>
    #[arg(long, env = "XV_ENDPOINT")]
    endpoint: String,
    /// PEM CA bundle (the server's self-signed cert)
    #[arg(long, env = "XV_CA_BUNDLE")]
    ca_bundle: std::path::PathBuf,
    #[arg(long, default_value = "us-east-1")]
    region: String,
    /// SDK clients, each with its own HTTP/2 connection
    #[arg(long, default_value_t = 16)]
    clients: u32,
    #[arg(long, default_value_t = 5000)]
    request_timeout_ms: u64,
}

#[derive(Subcommand)]
enum Cmd {
    /// Create and fill the table(s) of one group: kv, cond, range, gsi, txn.
    Setup {
        #[command(flatten)]
        conn: Conn,
        #[arg(long)]
        group: String,
        #[command(flatten)]
        ds: workloads::Dataset,
    },
    /// Fixed-rate steps, then a bounded knee search, for one workload.
    Sweep {
        #[command(flatten)]
        conn: Conn,
        #[arg(long)]
        workload: String,
        #[command(flatten)]
        ds: workloads::Dataset,
        /// Comma-separated fixed rates (ops/s); empty for none
        #[arg(long, default_value = "")]
        fixed_rates: String,
        #[arg(long, default_value_t = 60)]
        fixed_secs: u64,
        /// First knee rate when no fixed step passed
        #[arg(long, default_value_t = 100.0)]
        knee_start: f64,
        /// Reference knee (PostgreSQL's): the first knee step tries it
        #[arg(long)]
        knee_ref: Option<f64>,
        #[arg(long, default_value_t = 30)]
        knee_secs: u64,
        #[arg(long, default_value_t = 3)]
        knee_max_steps: u32,
        /// Stop bisecting once upper/lower < this ratio
        #[arg(long, default_value_t = 1.1)]
        knee_resolution: f64,
        /// Seconds at the start of every step that are sent but not recorded
        #[arg(long, default_value_t = 5)]
        warmup_secs: u64,
        #[arg(long, default_value_t = 100.0)]
        sla_p99_ms: f64,
        #[arg(long, default_value_t = 20.0)]
        sla_p50_ms: f64,
        #[arg(long, default_value_t = 0.005)]
        sla_error_ratio: f64,
        /// CPU sources sampled around each step: pid:<pid> or cgroup:<cpuacct dir>
        #[arg(long = "cpu-source")]
        cpu_sources: Vec<String>,
        /// Before every step, wait until the server CPU sources are idle
        /// (< --quiesce-cores for 1 s), at most this many seconds; 0 = off
        #[arg(long, default_value_t = 0)]
        quiesce_max_secs: u64,
        #[arg(long, default_value_t = 0.5)]
        quiesce_cores: f64,
        /// Maximum requests in flight; beyond it a send is counted as lg_overload
        #[arg(long, default_value_t = 8192)]
        max_inflight: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
}

/// What one request did.
pub enum Outcome {
    Ok,
    /// A designed outcome that is not an error (ConditionalCheckFailed in
    /// cond/put-contention, a GSI read that has not caught up yet).
    Expected(&'static str),
    Err(String),
}

struct Sample {
    recorded: bool,
    latency_us: u64,
    /// Scheduled time to the moment the spawned task first ran (driver-side delay).
    send_lag_us: u64,
    /// Task start to completion (SDK + network + server).
    service_us: u64,
    class: Option<String>, // None = ok
    expected: bool,
}

#[derive(Serialize)]
struct StepResult {
    phase: &'static str,
    offered_rps: f64,
    measure_secs: f64,
    sent: u64,
    completed: u64,
    ok: u64,
    expected: BTreeMap<String, u64>,
    errors: BTreeMap<String, u64>,
    error_ratio: f64,
    achieved_rps: f64,
    p50_ms: f64,
    p99_ms: f64,
    p999_ms: f64,
    max_ms: f64,
    cpu_secs: Option<f64>,
    cpu_secs_per_1k_ops: Option<f64>,
    pass: bool,
    fail_reasons: Vec<String>,
    extra: serde_json::Value,
    /// Driver-side saturation signals; see bench/README.md "Driver saturation".
    driver: serde_json::Value,
}

/// utime + stime of this process, seconds.
fn self_cpu() -> Option<f64> {
    let stat = std::fs::read_to_string("/proc/self/stat").ok()?;
    let rest = &stat[stat.rfind(')')? + 2..];
    let f: Vec<&str> = rest.split_whitespace().collect();
    Some((f.get(11)?.parse::<f64>().ok()? + f.get(12)?.parse::<f64>().ok()?) / 100.0)
}

fn cpu_each(sources: &[String]) -> Vec<Option<f64>> {
    sources.iter().map(|s| cpu_now(std::slice::from_ref(s))).collect()
}

fn cpu_now(sources: &[String]) -> Option<f64> {
    if sources.is_empty() {
        return None;
    }
    let mut total = 0.0;
    for s in sources {
        if let Some(pid) = s.strip_prefix("pid:") {
            let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
            // Fields after the parenthesised comm: utime is field 14, stime 15.
            let rest = &stat[stat.rfind(')')? + 2..];
            let f: Vec<&str> = rest.split_whitespace().collect();
            let ticks: f64 = f.get(11)?.parse::<f64>().ok()? + f.get(12)?.parse::<f64>().ok()?;
            total += ticks / 100.0; // CLK_TCK is 100 on Linux x86_64
        } else if let Some(dir) = s.strip_prefix("cgroup:") {
            let ns: f64 = std::fs::read_to_string(format!("{dir}/cpuacct.usage"))
                .ok()?
                .trim()
                .parse()
                .ok()?;
            total += ns / 1e9;
        } else {
            return None;
        }
    }
    Some(total)
}

/// Wait until the server is idle (work left over from an overloaded step,
/// e.g. requests the client already timed out, has drained). Returns
/// (seconds waited, cores busy in the last 1 s sample).
async fn quiesce(sources: &[String], max_secs: u64, cores: f64) -> (f64, Option<f64>) {
    let t0 = Instant::now();
    let mut last = None;
    if max_secs == 0 || sources.is_empty() {
        return (0.0, None);
    }
    while t0.elapsed() < Duration::from_secs(max_secs) {
        let a = cpu_now(sources);
        let ta = Instant::now();
        tokio::time::sleep(Duration::from_secs(1)).await;
        let b = cpu_now(sources);
        if let (Some(a), Some(b)) = (a, b) {
            let busy = (b - a) / ta.elapsed().as_secs_f64();
            last = Some(busy);
            if busy < cores {
                break;
            }
        }
    }
    (t0.elapsed().as_secs_f64(), last)
}

#[allow(clippy::too_many_arguments)]
async fn run_step(
    wl: Arc<dyn workloads::Workload>,
    phase: &'static str,
    rate: f64,
    secs: u64,
    warmup: u64,
    max_inflight: u64,
    cpu_sources: &[String],
    sla: (f64, f64, f64),
    qz: (u64, f64),
) -> Result<StepResult> {
    let (q_secs, q_busy) = quiesce(cpu_sources, qz.0, qz.1).await;
    let (tx, mut rx) = mpsc::unbounded_channel::<Sample>();
    let inflight = Arc::new(AtomicU64::new(0));
    let start = Instant::now();
    let warm_end = Duration::from_secs(warmup);
    let total = Duration::from_secs(warmup + secs);
    let interval = 1.0 / rate;
    let mut seq: u64 = 0;
    let mut sent: u64 = 0;
    let mut overload: u64 = 0;
    let mut cpu0 = None;
    let mut each0: Vec<Option<f64>> = Vec::new();
    let mut self0 = None;
    let mut t_measure = start;
    let peak = Arc::new(AtomicU64::new(0));
    let mut measuring = false;
    wl.step_begin();
    loop {
        let now = start.elapsed();
        if now >= total {
            break;
        }
        if !measuring && now >= warm_end {
            measuring = true;
            cpu0 = cpu_now(cpu_sources);
            each0 = cpu_each(cpu_sources);
            self0 = self_cpu();
            t_measure = Instant::now();
        }
        // Issue every request due by now.
        loop {
            let due = Duration::from_secs_f64(seq as f64 * interval);
            if due > now || due >= total {
                break;
            }
            let recorded = due >= warm_end;
            seq += 1;
            if inflight.load(Ordering::Relaxed) >= max_inflight {
                if recorded {
                    overload += 1;
                }
                continue;
            }
            if recorded {
                sent += 1;
            }
            let n = inflight.fetch_add(1, Ordering::Relaxed) + 1;
            if recorded {
                peak.fetch_max(n, Ordering::Relaxed);
            }
            let wl = wl.clone();
            let tx = tx.clone();
            let inflight = inflight.clone();
            let scheduled = start + due;
            let s = seq;
            tokio::spawn(async move {
                let t_start = Instant::now();
                let send_lag_us = t_start.saturating_duration_since(scheduled).as_micros() as u64;
                let out = wl.op(s).await;
                let service_us = t_start.elapsed().as_micros() as u64;
                let lat = scheduled.elapsed().as_micros() as u64;
                inflight.fetch_sub(1, Ordering::Relaxed);
                let (class, expected) = match out {
                    Outcome::Ok => (None, false),
                    Outcome::Expected(k) => (Some(k.to_owned()), true),
                    Outcome::Err(c) => (Some(c), false),
                };
                let _ = tx.send(Sample { recorded, latency_us: lat, send_lag_us, service_us, class, expected });
            });
        }
        tokio::time::sleep(Duration::from_micros(500)).await;
    }
    let cpu1 = cpu_now(cpu_sources);
    let each1 = cpu_each(cpu_sources);
    let self1 = self_cpu();
    let wall = t_measure.elapsed().as_secs_f64();
    let measure_secs = secs as f64;
    drop(tx);
    // Drain: every spawned request finishes within the SDK timeout.
    let mut hist = Histogram::<u64>::new_with_bounds(1, 120_000_000, 3)?;
    let mut lag_hist = Histogram::<u64>::new_with_bounds(1, 120_000_000, 3)?;
    let mut svc_hist = Histogram::<u64>::new_with_bounds(1, 120_000_000, 3)?;
    let mut ok = 0u64;
    let mut completed = 0u64;
    let mut errors: BTreeMap<String, u64> = BTreeMap::new();
    let mut expected: BTreeMap<String, u64> = BTreeMap::new();
    let drain = tokio::time::timeout(Duration::from_secs(30), async {
        while let Some(s) = rx.recv().await {
            if !s.recorded {
                continue;
            }
            completed += 1;
            let _ = lag_hist.record(s.send_lag_us.max(1));
            if s.class.is_none() || s.expected {
                let _ = svc_hist.record(s.service_us.max(1));
            }
            match (&s.class, s.expected) {
                (None, _) => {
                    ok += 1;
                    let _ = hist.record(s.latency_us.max(1));
                }
                (Some(c), true) => {
                    *expected.entry(c.clone()).or_default() += 1;
                    let _ = hist.record(s.latency_us.max(1));
                }
                (Some(c), false) => {
                    *errors.entry(c.clone()).or_default() += 1;
                }
            }
        }
    })
    .await;
    if drain.is_err() {
        let lost = sent.saturating_sub(completed);
        *errors.entry("lost".into()).or_default() += lost;
    }
    if overload > 0 {
        *errors.entry("lg_overload".into()).or_default() += overload;
    }
    let err_total: u64 = errors.values().sum();
    let attempts = completed + overload + if drain.is_err() { sent - completed } else { 0 };
    let error_ratio = if attempts == 0 { 1.0 } else { err_total as f64 / attempts as f64 };
    let q = |p: f64| if hist.is_empty() { f64::NAN } else { hist.value_at_quantile(p) as f64 / 1000.0 };
    let (p50, p99, p999) = (q(0.50), q(0.99), q(0.999));
    let good = ok + expected.values().sum::<u64>();
    let cpu_secs = match (cpu0, cpu1) {
        (Some(a), Some(b)) => Some(b - a),
        _ => None,
    };
    let hq = |h: &Histogram<u64>, p: f64| if h.is_empty() { f64::NAN } else { h.value_at_quantile(p) as f64 / 1000.0 };
    let cores = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1) as f64;
    let drv_cpu = match (self0, self1) {
        (Some(a), Some(b)) => Some(b - a),
        _ => None,
    };
    let per_source: Vec<serde_json::Value> = cpu_sources
        .iter()
        .zip(each0.iter().zip(each1.iter()))
        .map(|(src, (a, b))| {
            let c = match (a, b) {
                (Some(a), Some(b)) => Some(b - a),
                _ => None,
            };
            serde_json::json!({"source": src, "cpu_secs": c, "cores_busy": c.map(|c| c / wall)})
        })
        .collect();
    let driver = serde_json::json!({
        "cpu_secs": drv_cpu,
        "cores_available": cores,
        "cores_busy": drv_cpu.map(|c| c / wall),
        "utilization": drv_cpu.map(|c| c / wall / cores),
        "send_lag_ms": {"p50": hq(&lag_hist, 0.5), "p99": hq(&lag_hist, 0.99), "p999": hq(&lag_hist, 0.999), "max": if lag_hist.is_empty() { f64::NAN } else { lag_hist.max() as f64 / 1000.0 }},
        "service_ms": {"p50": hq(&svc_hist, 0.5), "p99": hq(&svc_hist, 0.99), "p999": hq(&svc_hist, 0.999)},
        "peak_inflight": peak.load(Ordering::Relaxed),
        "max_inflight": max_inflight,
        "measure_wall_secs": wall,
        "server_cpu_by_source": per_source,
        "quiesce": {"max_secs": qz.0, "cores": qz.1, "waited_secs": q_secs, "last_busy_cores": q_busy},
    });
    let mut fail = Vec::new();
    if !(p99 <= sla.0) {
        fail.push(format!("p99 {p99:.1}ms > {}ms", sla.0));
    }
    if !(p50 <= sla.1) {
        fail.push(format!("p50 {p50:.1}ms > {}ms", sla.1));
    }
    if error_ratio > sla.2 {
        fail.push(format!("error ratio {error_ratio:.4} > {}", sla.2));
    }
    let achieved = good as f64 / measure_secs;
    if achieved < 0.95 * rate {
        fail.push(format!("achieved {achieved:.1}/s < 95% of {rate:.1}/s"));
    }
    Ok(StepResult {
        phase,
        offered_rps: rate,
        measure_secs,
        sent,
        completed,
        ok,
        expected,
        errors,
        error_ratio,
        achieved_rps: achieved,
        p50_ms: p50,
        p99_ms: p99,
        p999_ms: p999,
        max_ms: if hist.is_empty() { f64::NAN } else { hist.max() as f64 / 1000.0 },
        cpu_secs,
        cpu_secs_per_1k_ops: cpu_secs.filter(|_| good > 0).map(|c| c * 1000.0 / good as f64),
        pass: fail.is_empty(),
        fail_reasons: fail,
        extra: wl.step_report(),
        driver,
    })
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Setup { conn, group, ds } => {
            let clients = client::build(&conn).await?;
            let t0 = Instant::now();
            let items = workloads::setup(&clients, &group, &ds).await?;
            println!(
                "{}",
                serde_json::json!({"group": group, "items": items, "secs": t0.elapsed().as_secs_f64()})
            );
        }
        Cmd::Sweep {
            mut conn,
            workload,
            ds,
            fixed_rates,
            fixed_secs,
            knee_start,
            knee_ref,
            knee_secs,
            knee_max_steps,
            knee_resolution,
            warmup_secs,
            sla_p99_ms,
            sla_p50_ms,
            sla_error_ratio,
            cpu_sources,
            quiesce_max_secs,
            quiesce_cores,
            max_inflight,
            out,
        } => {
            if workload == "cond/put-contention" {
                conn.clients = 64;
            }
            let clients = client::build(&conn).await?;
            let wl = workloads::make(&workload, clients, &ds)?;
            let sla = (sla_p99_ms, sla_p50_ms, sla_error_ratio);
            let rates: Vec<f64> = fixed_rates
                .split(',')
                .filter(|s| !s.is_empty())
                .map(|s| s.parse::<f64>().context("fixed rate"))
                .collect::<Result<_>>()?;
            let mut steps = Vec::new();
            let mut lo: Option<f64> = None;
            let mut hi: Option<f64> = None;
            let note = |r: &StepResult, lo: &mut Option<f64>, hi: &mut Option<f64>| {
                if r.pass {
                    *lo = Some(lo.map_or(r.offered_rps, |l: f64| l.max(r.offered_rps)));
                } else {
                    *hi = Some(hi.map_or(r.offered_rps, |h: f64| h.min(r.offered_rps)));
                }
            };
            for r in rates {
                let s = run_step(wl.clone(), "fixed", r, fixed_secs, warmup_secs, max_inflight, &cpu_sources, sla, (quiesce_max_secs, quiesce_cores)).await?;
                eprintln!("{workload} fixed {r:.1}/s: p50 {:.2} p99 {:.2} err {:.4} pass {}", s.p50_ms, s.p99_ms, s.error_ratio, s.pass);
                note(&s, &mut lo, &mut hi);
                steps.push(s);
            }
            let mut ref_pending = knee_ref;
            for _ in 0..knee_max_steps {
                if let Some(r) = ref_pending.take() {
                    if lo.map_or(true, |l| l < r) && hi.map_or(true, |h| h > r) {
                        let s = run_step(wl.clone(), "knee", r, knee_secs, warmup_secs, max_inflight, &cpu_sources, sla, (quiesce_max_secs, quiesce_cores)).await?;
                        eprintln!("{workload} knee {r:.1}/s: p50 {:.2} p99 {:.2} err {:.4} pass {}", s.p50_ms, s.p99_ms, s.error_ratio, s.pass);
                        note(&s, &mut lo, &mut hi);
                        steps.push(s);
                        continue;
                    }
                }
                let next = match (lo, hi) {
                    (None, None) => knee_start,
                    (Some(l), None) => l * 2.0,
                    (None, Some(h)) => h / 2.0,
                    (Some(l), Some(h)) => {
                        if h / l < knee_resolution {
                            break;
                        }
                        (l + h) / 2.0
                    }
                };
                let s = run_step(wl.clone(), "knee", next, knee_secs, warmup_secs, max_inflight, &cpu_sources, sla, (quiesce_max_secs, quiesce_cores)).await?;
                eprintln!("{workload} knee {next:.1}/s: p50 {:.2} p99 {:.2} err {:.4} pass {}", s.p50_ms, s.p99_ms, s.error_ratio, s.pass);
                note(&s, &mut lo, &mut hi);
                steps.push(s);
            }
            let doc = serde_json::json!({
                "workload": workload,
                "knee_rps": lo,
                "knee_upper_bound_rps": hi,
                "knee_is_lower_bound": hi.is_none(),
                "sla": {"p99_ms": sla_p99_ms, "p50_ms": sla_p50_ms, "error_ratio": sla_error_ratio, "min_achieved_fraction": 0.95},
                "fixed_secs": fixed_secs, "knee_secs": knee_secs, "warmup_secs": warmup_secs,
                "knee_max_steps": knee_max_steps, "knee_resolution": knee_resolution, "quiesce_max_secs": quiesce_max_secs, "knee_ref_rps": knee_ref, "clients": conn.clients,
                "dataset": ds,
                "steps": steps,
            });
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            if steps.iter().any(|s| s.errors.contains_key("wrong_result")) {
                bail!("{workload}: wrong results observed, see {}", out.display());
            }
        }
    }
    Ok(())
}
