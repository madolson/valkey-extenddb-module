#!/usr/bin/env bash
cd /home/matolson/ext-valkey/wt/main
while kill -0 "$(cat /home/matolson/ext-valkey/state/followup-matrix-recheck.pid)" 2>/dev/null; do sleep 10; done
export XV_STAGE=followup-matrix XV_PORT_BASE=21900
export XV_VALKEY_SERVER=/home/matolson/ext-valkey/deps-phrange/bin/valkey-server XV_VALKEY_CLI=/home/matolson/ext-valkey/deps-phrange/bin/valkey-cli
export XV_SPOT_MATRIX_DIR=/home/matolson/ext-valkey/wt/main/results/matrix/2026-11-20-followup XV_SPOT_BACKENDS="hash-functions hash-functions-eval pathhash pathhash-range rust-module"
exec bench/matrix/spot-all.sh /home/matolson/ext-valkey/wt/main/results/matrix/2026-11-20-followup/spot-check 3500 30
