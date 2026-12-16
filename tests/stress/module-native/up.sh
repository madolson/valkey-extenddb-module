#!/usr/bin/env bash
# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
# Bring up a backend (XV_BACKEND_NAME, default module-native) (bench/lib.sh) and run an AWS CLI session.
set -euo pipefail
H="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../../bench" && pwd)"
source "$H/lib.sh"
xv_load_backend "${XV_BACKEND_NAME:-module-native}"
trap 'xv_stop' EXIT
xv_up >/dev/null 2>&1 || { cat "$XV_STATE/serve.log" >&2; exit 1; }
run() { echo; echo "\$ aws dynamodb $*"; xv_aws "$@" 2>&1 || true; }
export XV_ENDPOINT XV_CA XV_REGION XV_STORE_PORT XV_STORE_PASSWORD XV_STATE XV_PORT_BASE XV_SERVER_CPUS XV_BIN XV_CONFIG XV_ADMIN_PASSWORD XV_EXTENDDB_PORT XV_ACCOUNT_ID
"$@"
