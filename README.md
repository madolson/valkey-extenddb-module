# valkey-extenddb-storage

An evaluation of a Valkey storage backend for [ExtendDB](https://github.com/ExtendDB/extenddb), the DynamoDB-compatible API server with pluggable Rust storage backends. It holds the shared crate and binary every candidate design builds on, the conformance and benchmark harness, the PostgreSQL and SQLite baselines, and one branch per candidate layout. **Results:** [`docs/SUMMARY.md`](docs/SUMMARY.md) (one page) and [`docs/recommendation.md`](docs/recommendation.md) (the full recommendation, per-option sections, candidate RFCs, roadmap).

Licence: Apache-2.0 (matches ExtendDB).

## Layout

| Path | What |
|---|---|
| `docs/00-rfc-process.md` | How an ExtendDB backend RFC is accepted, what reviewers asked for, checklists for a Valkey RFC. |
| `docs/01-requirements.md` | RFC-0003 criteria 1.1 to 10.3 plus manual 12 constraints, mapped to Valkey: the rubric every option fills in. |
| `docs/SUMMARY.md`, `docs/recommendation.md` | The recommendation: one page, and in full. |
| `docs/02-options-template.md` | The exact layout of `docs/options/<option>.md` on each option branch. |
| `crates/valkey-extenddb-storage` | Shared crate: `[storage.valkey]` config, redis-rs client, key and sort-key encodings, hybrid backend (SQLite catalog, Valkey data plane), layout selector. |
| `crates/valkey-extenddb` | The server binary with the Valkey backend installed. |
| `bench/` | Harness: `run.sh`, `conformance.sh`, `run-matrix.sh`, the `xvbench` driver, backend files. Contracts in `bench/README.md`. |
| `deps/LOCK`, `deps/build.sh` | Every pinned SHA and the commands that rebuild them into `~/ext-valkey/deps`. |
| `results/` | Raw outputs: `baseline/` (PostgreSQL, SQLite), `deps/`, `core/`, later `options/` and `matrix/`. |
| `tools/gen_delegate.py` | Regenerates the trait forwarding code from the pinned ExtendDB. |
| `tools/verify_matrix.py`, `tools/verify_conformance.py`, `tools/synthesis_spot.sh` | Synthesis checks: re-derive matrix and conformance numbers from raw results; spot-check an option backend. Output in `results/synthesis/`. |

## Branches

| Branch | Content |
|---|---|
| `main` | Everything above. Harness changes land here only. |
| `option/json` | Items as valkey-json documents. |
| `option/pathhash` | Tables in Valkey 9.2 PATHHash keys (radix tree of paths, field/value hash per path). |
| `option/search` | valkey-search indexes for GSIs, queries, scans. |
| `option/rust-module` | A custom Valkey module in Rust (valkeymodule-rs) implementing the operations server-side. |
| `option/hash-functions` | Plain hashes plus Valkey Functions (FUNCTION LOAD, FCALL) for conditions and transactions. |
| `option/wasm` | A WASM scripting engine through Valkey's scripting engine module API. |

## Commands

```bash
deps/build.sh                                                     # rebuild every pinned dep, the venv, Node, the driver
cargo build --release -p valkey-extenddb                          # the Valkey backend binary
bench/conformance.sh --backend sqlite --out /tmp/conf-sqlite      # baseline conformance (also: --backend postgres)
bench/run.sh --backend postgres --profile full --out /tmp/pg      # baseline bench (also: sqlite; --profile smoke for minutes)
bench/run-matrix.sh postgres sqlite pathhash@option/pathhash      # every backend, serially, with main's harness
bench/demo-hybrid.sh                                              # valkey-extenddb + AWS CLI ListTables over SigV4
```

Each command takes `XV_PORT_BASE`, `XV_SERVER_CPUS` and `XV_LOADGEN_CPUS` (see `bench/README.md`).
