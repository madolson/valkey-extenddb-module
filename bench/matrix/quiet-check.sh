#!/usr/bin/env bash
# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
# bench/matrix/quiet-check.sh: uptime, per-core busy % over 5 s (/proc/stat),
# top 5 CPU processes. Run before each matrix backend.
set -euo pipefail
echo "## $(date -u +%FT%TZ)"
echo "## uptime"; uptime
echo "## per-core busy % over 5 s (/proc/stat)"
snap() { grep -E '^cpu[0-9]+ ' /proc/stat; }
a="$(snap)"; sleep 5; b="$(snap)"
paste <(echo "$a") <(echo "$b") | awk '{
  n=NF/2; it0=0; t0=0; it1=0; t1=0
  for(i=2;i<=n;i++){t0+=$i} it0=$5+$6
  for(i=n+2;i<=NF;i++){t1+=$i} it1=$(n+5)+$(n+6)
  dt=t1-t0; busy=(dt>0)?100*(1-(it1-it0)/dt):0; tot+=busy
  printf "%s %.0f%s", $1, busy, (NR%8==0)?"\n":"  "
} END { printf "total busy cores %.2f\n", tot/100 }'
echo "## top 5 CPU processes (ps, lifetime %CPU) and top -b one 2 s sample"
ps -eo pid,user,pcpu,etime,comm --sort=-pcpu | head -6
top -b -n 2 -d 2 -o %CPU | awk '/^top -/{n++} n==2' | sed -n '7,12p'
