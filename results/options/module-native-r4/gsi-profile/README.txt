gsi/query profile, appendfsync always, standalone module-native, server CPUs 16-23, xvbench on 24-31,
20 s per rate (tests/stress/module-native-r4/gsi_profile.py under up.sh; ~/ext-valkey/state/module-native-r4/prof.sh).
before = option/module-native e128e79 binaries (round 3), after = this branch with DDB.CDEREF.
The cluster conformance run was using CPUs 8-15 and the disk at the same time (disk-before.txt: raw
fdatasync p50 2.84-2.87 ms during the runs), so absolute latencies are smoke numbers; the per-op
command and event-loop counts are not load dependent.
gsi_stale_old errors are an artifact of this profiler: each rate is a new xvbench process, whose
version counter restarts at 0, so the update of pk i at rate 2 writes the same value as at rate 1
(old == new). The matrix runs every rate of a workload in one process.
