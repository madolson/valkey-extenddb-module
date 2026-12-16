# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
# Hybrid wiring check: valkey-extenddb with every trait on SQLite (no Valkey data).
BACKEND_NAME=valkey-passthrough
XV_VALKEY_LAYOUT=passthrough
source "$XV_HARNESS/backends/lib/valkey-common.sh"
