# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
# Option pathhash-range: the pathhash layout reading through PHRANGE ... WITHVALUES
# (docs/options/pathhash-range.md). Runs on the PHRANGE prototype in
# deps-phrange/bin (deps-phrange/LOCK). XV_PATHHASH_READS=scan gives the old read
# path on the same binary.
source "/home/matolson/ext-valkey/wt/matrix-pathhash-range/bench/backends/pathhash.sh"
BACKEND_NAME=pathhash-range
XV_VALKEY_SERVER="${XV_VALKEY_SERVER_PHRANGE:-$XV_ROOT/deps-phrange/bin/valkey-server}"
XV_VALKEY_CLI="${XV_VALKEY_CLI_PHRANGE:-$XV_ROOT/deps-phrange/bin/valkey-cli}"
eval "$(declare -f backend_serve_env | sed '1s/backend_serve_env/_ph_serve_env/')"
backend_serve_env() {
  _ph_serve_env
  echo "VALKEY_EXTENDDB_PATHHASH_READS=${XV_PATHHASH_READS:-phrange}"
}
