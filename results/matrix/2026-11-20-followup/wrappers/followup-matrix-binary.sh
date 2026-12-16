#!/usr/bin/env bash
cd /home/matolson/ext-valkey/wt/main
while kill -0 "$(cat /home/matolson/ext-valkey/state/followup-matrix-spot.pid)" 2>/dev/null; do sleep 10; done
OUT=/home/matolson/ext-valkey/wt/main/results/matrix/2026-11-20-followup
cp bench/matrix/plan-20261120-binary.txt $OUT/plan-binary.txt
export XV_STAGE=followup-matrix XV_PORT_BASE=21900
unset XV_VALKEY_SERVER XV_VALKEY_CLI
export XV_FIXED_SECS=30 XV_KNEE_SECS=20 XV_KNEE_MAX_STEPS=6 XV_KNEE_RESOLUTION=1.1 XV_QUIESCE_MAX_SECS=60
exec bench/matrix/run-all.sh $OUT $OUT/plan-binary.txt
