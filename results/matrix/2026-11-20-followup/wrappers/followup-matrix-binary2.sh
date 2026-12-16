#!/usr/bin/env bash
cd /home/matolson/ext-valkey/wt/main
OUT=/home/matolson/ext-valkey/wt/main/results/matrix/2026-11-20-followup
export XV_STAGE=followup-matrix XV_PORT_BASE=21900
export XV_VALKEY_SERVER=/home/matolson/ext-valkey/deps-phrange/bin/valkey-server XV_VALKEY_CLI=/home/matolson/ext-valkey/deps-phrange/bin/valkey-cli
export XV_FIXED_SECS=30 XV_KNEE_SECS=20 XV_KNEE_MAX_STEPS=6 XV_KNEE_RESOLUTION=1.1 XV_QUIESCE_MAX_SECS=60
exec bench/matrix/run-all.sh $OUT $OUT/plan-binary2.txt
