# extenddb-bench: kv/getitem-1kb (20261130T095014)

## Run metadata

| Field | Value |
|---|---|
| schema_version | 3 |
| run_id | `20261130T095014` |
| started_at | `2026-11-30T09:50:14.864977839+00:00` |
| ended_at | `2026-11-30T10:07:12.433071470+00:00` |
| target | `https://127.0.0.1:21130` |
| leg | `extenddb` |
| table | `bench` |
| region | `us-east-1` |
| workload | `kv/getitem-1kb` |
| mode | `run` |
| steps | `1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s,1000x10s` |
| warmup_secs | 2 |
| cooldown_secs | 5 |
| request_timeout_ms | 5000 |
| max_inflight | 4096 |
| on_overflow | skip |
| window_secs | 10 |
| sla | `p99:100ms,p50:20ms` |
| max_error_rate | 0.5% |
| bad_windows | 3 |
| majority_bad_windows | on |
| step_p99 | on |
| fail_approx_rps | 10% |
| lg_host_cpu_limit_pct | 90 |
| sut_health | off |
| sut_sampling | off |
| h2_connections | 32 |
| h2_max_concurrent_streams | 200 (assumed, per connection) |
| h2_stream_cap | 6400 streams; a step with inflight_max at or above 90% of them is `lg_bottlenecked` (`h2_stream_cap`) |
| dataset | k10000 |
| keyspace | 10000 |
| key_dist | uniform (seed 0) |
| item_size_bytes | 1024 |

**Warning:** The generator stalled in steps 28 (1000 rps: a request waited at least 3.5 ms), 33 (1000 rps: a request waited at least 2.4 ms), 46 (1000 rps: a request waited at least 2.3 ms), 49 (1000 rps: a request waited at least 15.7 ms), 53 (1000 rps: a request waited at least 2.6 ms), 58 (1000 rps: a request waited at least 3.1 ms), 59 (1000 rps: a request waited at least 6.9 ms): a step is named when its in-flight peak is over the most requests a generator on its schedule holds at the step's latencies by at least 1 ms of the target and at least 16 requests; that bound is target x response_time max + 1, or target x (service_time max + 1 ms) + 1 when smaller (the service bound, which a request that spent more than 1 ms in the generator does not raise), and the generator passes it only after it fell behind its schedule and then issued a burst, kept answered requests, or, over the service bound, held requests longer than that outside their call to the SUT; or when its response_time max, less one histogram bucket, is at least 2 ms over its service_time max, the least time one request spent in the generator. The latency of such a step includes a stall of the generator's own. The verdict names it only for a cap hit that the burst filled (`generator_burst`).

## Sweep

| step | target_rps | started | finished | achieved_rps | ok | failed | skipped | err_rate | inflight_max | h2_stream_cap | LG_host_cpu_p99 | verdict |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 3 | 6400 | 6.2% | `pass` |
| 1 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 3 | 6400 | 6.7% | `pass` |
| 2 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 3 | 6400 | 14.3% | `pass` |
| 3 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 17 | 6400 | 31.8% | `pass` |
| 4 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 6 | 6400 | 27.6% | `pass` |
| 5 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 8 | 6400 | 54.9% | `pass` |
| 6 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 7 | 6400 | 15.1% | `pass` |
| 7 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 9 | 6400 | 6.0% | `pass` |
| 8 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 3 | 6400 | 4.1% | `pass` |
| 9 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 3 | 6400 | 4.6% | `pass` |
| 10 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 3 | 6400 | 4.1% | `pass` |
| 11 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 3 | 6400 | 6.3% | `pass` |
| 12 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 3 | 6400 | 7.0% | `pass` |
| 13 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 3 | 6400 | 11.5% | `pass` |
| 14 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 3 | 6400 | 6.2% | `pass` |
| 15 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 3 | 6400 | 10.9% | `pass` |
| 16 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 3 | 6400 | 7.2% | `pass` |
| 17 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 3 | 6400 | 10.8% | `pass` |
| 18 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 4 | 6400 | 10.2% | `pass` |
| 19 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 5 | 6400 | 5.3% | `pass` |
| 20 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 3 | 6400 | 10.7% | `pass` |
| 21 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 3 | 6400 | 9.3% | `pass` |
| 22 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 4 | 6400 | 6.5% | `pass` |
| 23 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 3 | 6400 | 7.9% | `pass` |
| 24 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 2 | 6400 | 10.7% | `pass` |
| 25 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 2 | 6400 | 5.3% | `pass` |
| 26 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 2 | 6400 | 5.3% | `pass` |
| 27 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 3 | 6400 | 9.2% | `pass` |
| 28 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 5 | 6400 | 4.5% | `pass` |
| 29 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 21 | 6400 | 13.2% | `pass` |
| 30 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 20 | 6400 | 5.2% | `pass` |
| 31 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 20 | 6400 | 6.1% | `pass` |
| 32 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 2 | 6400 | 11.1% | `pass` |
| 33 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 4 | 6400 | 4.9% | `pass` |
| 34 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 4 | 6400 | 14.9% | `pass` |
| 35 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 2 | 6400 | 6.4% | `pass` |
| 36 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 2 | 6400 | 8.2% | `pass` |
| 37 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 4 | 6400 | 7.3% | `pass` |
| 38 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 3 | 6400 | 11.6% | `pass` |
| 39 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 3 | 6400 | 13.2% | `pass` |
| 40 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 3 | 6400 | 8.2% | `pass` |
| 41 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 2 | 6400 | 7.7% | `pass` |
| 42 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 3 | 6400 | 7.0% | `pass` |
| 43 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 6 | 6400 | 17.6% | `pass` |
| 44 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 3 | 6400 | 17.6% | `pass` |
| 45 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 5 | 6400 | 15.2% | `pass` |
| 46 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 4 | 6400 | 18.4% | `pass` |
| 47 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 7 | 6400 | 23.2% | `pass` |
| 48 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 4 | 6400 | 39.5% | `pass` |
| 49 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 18 | 6400 | 27.5% | `pass` |
| 50 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 7 | 6400 | 20.6% | `pass` |
| 51 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 7 | 6400 | 24.6% | `pass` |
| 52 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 7 | 6400 | 22.2% | `pass` |
| 53 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 5 | 6400 | 16.4% | `pass` |
| 54 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 5 | 6400 | 10.7% | `pass` |
| 55 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 10 | 6400 | 24.0% | `pass` |
| 56 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 2 | 6400 | 10.4% | `pass` |
| 57 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 3 | 6400 | 14.3% | `pass` |
| 58 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 6 | 6400 | 21.0% | `pass` |
| 59 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 7 | 6400 | 20.1% | `pass` |

`step` is the position in the step list, from 0. `started` counts requests issued in the measure window, `finished` the answers among them. `achieved_rps` is `finished` per measure second. `err_rate` is (server_5xx + timeout + transport) / finished. `skipped` counts rate tokens granted at the in-flight cap; those requests were never sent. `inflight_max` is the highest in-flight value the step reached (read at every start, so a queue that fills and drains between two per-second samples still counts), and `h2_stream_cap` the HTTP/2 streams the step's connections hold on the wire (`h2_connections` x `h2_max_concurrent_streams`; `-` on the Postgres leg): requests above the cap waited inside the HTTP client.

## Verdicts

| step | target_rps | verdict | bound | measure_secs | bad_windows | first_bad_window | reason |
|---|---|---|---|---|---|---|---|
| 0 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 1 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 2 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 3 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 4 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 5 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 6 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 7 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 8 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 9 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 10 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 11 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 12 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 13 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 14 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 15 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 16 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 17 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 18 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 19 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 20 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 21 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 22 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 23 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 24 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 25 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 26 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 27 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 28 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 29 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 30 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 31 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 32 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 33 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 34 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 35 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 36 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 37 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 38 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 39 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 40 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 41 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 42 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 43 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 44 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 45 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 46 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 47 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 48 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 49 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 50 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 51 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 52 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 53 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 54 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 55 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 56 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 57 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 58 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 59 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |

One verdict per step, the first that applies: `invalid` (client_4xx > 0), `lg_bottlenecked` (LG host CPU above 90% in a window), `sut_unhealthy` (the SUT health poll was off for this run), `lg_bottlenecked` with the reason `h2_stream_cap` (inflight_max at or above 90% of the 6400 HTTP/2 streams of 32 connections x 200: requests waited inside the HTTP client), `load_not_delivered` (the step aborted at the in-flight cap, skipped > 0, or a rule of the step failed it and a window that rule read missed the target rate), `sla_breach` (a rule of the step failed it: 3 consecutive bad windows on latency or error rate, or every window of a shorter step (`consecutive_bad_windows`); more than half of the windows bad (`majority_bad_windows`); the response_time p99 of the step's ok requests over the SLA p99 (`step_p99`)), `pass`. The reason of a step the majority or step p99 rule failed begins with the rule's name. A window is bad when its response_time p99 or p50 is over the SLA, requests finished in it and none was ok (`no_latency_sample`: every answer failed, throttled and canceled included), its error rate is over 0.5%, or its `started` is outside 10% of the target. `bad_windows` counts bad windows against the windows that closed; a pass can carry bad windows that no rule of the step failed it on. `bound` names the side the verdict describes: `sut` for `sla_breach` and `sut_unhealthy`, `generator` for `lg_bottlenecked` and `invalid`, and for `load_not_delivered` either one: `sut` when the in-flight cap was hit while every window's `started + skipped` stayed within 10% of the target (the generator handled every token and the SUT held the cap's worth of answers back; the reason begins `inflight_cap_sut_stall:`), `generator` when a window fell short of the target, when no window closed, or when only the `started` rule failed; a cap hit on a step with no failed request is `generator`, reason `generator_burst:`, when the most requests a generator on its schedule holds in flight at the step's latencies (target x response_time max + 1, or target x (service_time max + 1 ms) + 1 when smaller) is under the in-flight cap by at least 1 ms of the target and at least 16 requests: the cap filled because the generator fell behind its schedule and then issued a burst, kept answered requests, or held requests longer than the allowance outside their call to the SUT (read before the samples).

## Windows (10 s)

| step | window | started | finished | ok | failed | skipped | err_rate | response_p50 | response_p99 | inflight_max | h2_stream_cap | LG_host_cpu | bad |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 340 | 1214 | 3 | 6400 | 3.0% | - |
| 1 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 340 | 1166 | 3 | 6400 | 3.0% | - |
| 2 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 338 | 1200 | 3 | 6400 | 6.7% | - |
| 3 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 337 | 1256 | 17 | 6400 | 12.5% | - |
| 4 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 337 | 1357 | 6 | 6400 | 7.1% | - |
| 5 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 350 | 1304 | 8 | 6400 | 28.5% | - |
| 6 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 341 | 1250 | 7 | 6400 | 10.6% | - |
| 7 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 337 | 1340 | 9 | 6400 | 3.7% | - |
| 8 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 338 | 1209 | 3 | 6400 | 2.4% | - |
| 9 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 336 | 1333 | 3 | 6400 | 2.8% | - |
| 10 | 0 | 10000 | 9999 | 9999 | 0 | 0 | 0.0000 | 336 | 1372 | 3 | 6400 | 2.5% | - |
| 11 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 337 | 1334 | 3 | 6400 | 3.0% | - |
| 12 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 339 | 1210 | 3 | 6400 | 2.7% | - |
| 13 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 356 | 1078 | 3 | 6400 | 6.1% | - |
| 14 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 337 | 1404 | 3 | 6400 | 2.8% | - |
| 15 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 341 | 1188 | 3 | 6400 | 5.2% | - |
| 16 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 339 | 1162 | 3 | 6400 | 3.7% | - |
| 17 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 339 | 1150 | 3 | 6400 | 4.1% | - |
| 18 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 338 | 1179 | 4 | 6400 | 4.5% | - |
| 19 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 341 | 1121 | 5 | 6400 | 3.4% | - |
| 20 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 341 | 483 | 3 | 6400 | 4.5% | - |
| 21 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 336 | 483 | 3 | 6400 | 3.6% | - |
| 22 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 334 | 490 | 4 | 6400 | 3.3% | - |
| 23 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 336 | 483 | 3 | 6400 | 3.4% | - |
| 24 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 336 | 487 | 2 | 6400 | 6.6% | - |
| 25 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 334 | 487 | 2 | 6400 | 3.0% | - |
| 26 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 333 | 475 | 2 | 6400 | 2.9% | - |
| 27 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 333 | 473 | 3 | 6400 | 2.8% | - |
| 28 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 333 | 477 | 5 | 6400 | 2.6% | - |
| 29 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 335 | 476 | 21 | 6400 | 3.3% | - |
| 30 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 335 | 472 | 20 | 6400 | 2.5% | - |
| 31 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 335 | 492 | 20 | 6400 | 2.9% | - |
| 32 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 337 | 472 | 2 | 6400 | 5.9% | - |
| 33 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 334 | 478 | 4 | 6400 | 2.8% | - |
| 34 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 338 | 482 | 4 | 6400 | 7.6% | - |
| 35 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 336 | 482 | 2 | 6400 | 3.1% | - |
| 36 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 335 | 472 | 2 | 6400 | 6.3% | - |
| 37 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 336 | 484 | 4 | 6400 | 4.0% | - |
| 38 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 336 | 486 | 3 | 6400 | 9.0% | - |
| 39 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 336 | 484 | 3 | 6400 | 9.5% | - |
| 40 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 332 | 487 | 3 | 6400 | 6.4% | - |
| 41 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 334 | 479 | 2 | 6400 | 5.9% | - |
| 42 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 334 | 484 | 3 | 6400 | 5.8% | - |
| 43 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 337 | 491 | 6 | 6400 | 7.4% | - |
| 44 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 338 | 482 | 3 | 6400 | 9.3% | - |
| 45 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 333 | 484 | 5 | 6400 | 6.3% | - |
| 46 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 331 | 483 | 4 | 6400 | 11.1% | - |
| 47 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 329 | 493 | 7 | 6400 | 16.8% | - |
| 48 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 335 | 490 | 4 | 6400 | 15.4% | - |
| 49 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 336 | 509 | 18 | 6400 | 25.2% | - |
| 50 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 335 | 507 | 7 | 6400 | 13.8% | - |
| 51 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 331 | 502 | 7 | 6400 | 13.9% | - |
| 52 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 334 | 488 | 7 | 6400 | 12.6% | - |
| 53 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 333 | 478 | 5 | 6400 | 5.7% | - |
| 54 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 336 | 477 | 5 | 6400 | 5.2% | - |
| 55 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 336 | 491 | 10 | 6400 | 11.3% | - |
| 56 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 335 | 479 | 2 | 6400 | 4.9% | - |
| 57 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 336 | 482 | 3 | 6400 | 8.0% | - |
| 58 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 334 | 486 | 6 | 6400 | 6.3% | - |
| 59 | 0 | 10000 | 10000 | 10000 | 0 | 0 | 0.0000 | 333 | 492 | 7 | 6400 | 11.5% | - |

`response_p50` and `response_p99` are the `response_time` of the ok requests that finished in the window, in microseconds; `started` counts the requests issued in it and `skipped` the tokens the in-flight cap refused, so `started + skipped` is the load the generator offered. `inflight_max` is the highest in-flight value reached in the window, next to `h2_stream_cap`, the HTTP/2 streams the connections hold. `bad` names the rules the window broke.

## Latency (microseconds, ok requests)

| step | target_rps | response_p50 | response_p90 | response_p99 | response_p99.9 | response_max | service_p50 | service_p90 | service_p99 | service_p99.9 | service_max | generator_queueing_p99 | read_p99 | write_p99 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 1000 | 340 | 373 | 1214 | 2233 | 2869 | 325 | 358 | 1200 | 2221 | 2857 | 14 | - | - |
| 1 | 1000 | 340 | 375 | 1166 | 2219 | 2371 | 325 | 359 | 1151 | 2201 | 2345 | 15 | - | - |
| 2 | 1000 | 338 | 378 | 1200 | 2229 | 2889 | 324 | 364 | 1182 | 2213 | 2873 | 18 | - | - |
| 3 | 1000 | 337 | 379 | 1256 | 11039 | 16463 | 323 | 364 | 1243 | 11031 | 16447 | 13 | - | - |
| 4 | 1000 | 337 | 376 | 1357 | 1896 | 2289 | 323 | 361 | 1341 | 1880 | 2275 | 16 | - | - |
| 5 | 1000 | 350 | 405 | 1304 | 2725 | 6099 | 336 | 390 | 1270 | 2367 | 6083 | 34 | - | - |
| 6 | 1000 | 341 | 387 | 1250 | 2281 | 3739 | 327 | 372 | 1234 | 2261 | 2801 | 16 | - | - |
| 7 | 1000 | 337 | 375 | 1340 | 1537 | 2006 | 323 | 359 | 1325 | 1520 | 1993 | 15 | - | - |
| 8 | 1000 | 338 | 370 | 1209 | 2249 | 2859 | 324 | 355 | 1194 | 2239 | 2841 | 15 | - | - |
| 9 | 1000 | 336 | 367 | 1333 | 1855 | 2045 | 322 | 353 | 1318 | 1538 | 2031 | 15 | - | - |
| 10 | 1000 | 336 | 372 | 1372 | 1940 | 2249 | 322 | 356 | 1355 | 1925 | 2233 | 17 | - | - |
| 11 | 1000 | 337 | 372 | 1334 | 1878 | 2395 | 323 | 357 | 1321 | 1859 | 2375 | 13 | - | - |
| 12 | 1000 | 339 | 372 | 1210 | 2259 | 2857 | 325 | 357 | 1191 | 2239 | 2845 | 19 | - | - |
| 13 | 1000 | 356 | 803 | 1078 | 1322 | 2253 | 342 | 788 | 1063 | 1288 | 2243 | 15 | - | - |
| 14 | 1000 | 337 | 374 | 1404 | 1721 | 2119 | 323 | 359 | 1390 | 1708 | 2109 | 14 | - | - |
| 15 | 1000 | 341 | 381 | 1188 | 2145 | 2527 | 326 | 365 | 1170 | 2123 | 2241 | 18 | - | - |
| 16 | 1000 | 339 | 375 | 1162 | 2137 | 2243 | 325 | 360 | 1147 | 2123 | 2229 | 15 | - | - |
| 17 | 1000 | 339 | 374 | 1150 | 2161 | 2769 | 325 | 359 | 1136 | 2149 | 2759 | 14 | - | - |
| 18 | 1000 | 338 | 379 | 1179 | 2151 | 3547 | 324 | 363 | 1159 | 2127 | 2433 | 20 | - | - |
| 19 | 1000 | 341 | 377 | 1121 | 2099 | 2665 | 326 | 362 | 1107 | 2087 | 2649 | 14 | - | - |
| 20 | 1000 | 341 | 381 | 483 | 757 | 2081 | 327 | 366 | 467 | 709 | 1396 | 16 | - | - |
| 21 | 1000 | 336 | 366 | 483 | 743 | 2819 | 322 | 351 | 468 | 715 | 2365 | 15 | - | - |
| 22 | 1000 | 334 | 367 | 490 | 927 | 3649 | 320 | 352 | 472 | 743 | 3229 | 18 | - | - |
| 23 | 1000 | 336 | 370 | 483 | 732 | 2105 | 322 | 355 | 466 | 710 | 1572 | 17 | - | - |
| 24 | 1000 | 336 | 370 | 487 | 912 | 1531 | 321 | 354 | 467 | 732 | 1452 | 20 | - | - |
| 25 | 1000 | 334 | 366 | 487 | 783 | 1985 | 319 | 350 | 470 | 725 | 1626 | 17 | - | - |
| 26 | 1000 | 333 | 363 | 475 | 728 | 1690 | 319 | 348 | 458 | 569 | 1631 | 17 | - | - |
| 27 | 1000 | 333 | 360 | 473 | 664 | 2535 | 319 | 345 | 457 | 552 | 1114 | 16 | - | - |
| 28 | 1000 | 333 | 363 | 477 | 856 | 4563 | 319 | 348 | 461 | 539 | 1029 | 16 | - | - |
| 29 | 1000 | 335 | 367 | 476 | 12327 | 21359 | 321 | 352 | 462 | 12319 | 21343 | 14 | - | - |
| 30 | 1000 | 335 | 363 | 472 | 13767 | 20303 | 321 | 348 | 458 | 13759 | 20287 | 14 | - | - |
| 31 | 1000 | 335 | 364 | 492 | 16247 | 19455 | 321 | 349 | 476 | 16231 | 19439 | 16 | - | - |
| 32 | 1000 | 337 | 370 | 472 | 569 | 1643 | 323 | 355 | 456 | 521 | 901 | 16 | - | - |
| 33 | 1000 | 334 | 363 | 478 | 800 | 3589 | 320 | 348 | 461 | 566 | 1154 | 17 | - | - |
| 34 | 1000 | 338 | 374 | 482 | 700 | 1954 | 324 | 358 | 465 | 613 | 1942 | 17 | - | - |
| 35 | 1000 | 336 | 364 | 482 | 651 | 960 | 322 | 349 | 467 | 563 | 948 | 15 | - | - |
| 36 | 1000 | 335 | 370 | 472 | 560 | 1526 | 321 | 355 | 456 | 525 | 1351 | 16 | - | - |
| 37 | 1000 | 336 | 371 | 484 | 889 | 3111 | 322 | 355 | 465 | 637 | 3101 | 19 | - | - |
| 38 | 1000 | 336 | 371 | 486 | 824 | 2785 | 321 | 356 | 469 | 622 | 1233 | 17 | - | - |
| 39 | 1000 | 336 | 373 | 484 | 658 | 907 | 322 | 357 | 469 | 639 | 895 | 15 | - | - |
| 40 | 1000 | 332 | 366 | 487 | 1138 | 2663 | 318 | 351 | 463 | 575 | 1116 | 24 | - | - |
| 41 | 1000 | 334 | 363 | 479 | 598 | 1967 | 320 | 348 | 463 | 530 | 939 | 16 | - | - |
| 42 | 1000 | 334 | 364 | 484 | 875 | 1935 | 320 | 349 | 465 | 664 | 1791 | 19 | - | - |
| 43 | 1000 | 337 | 378 | 491 | 1196 | 5079 | 323 | 362 | 473 | 1147 | 4947 | 18 | - | - |
| 44 | 1000 | 338 | 377 | 482 | 998 | 2439 | 323 | 362 | 465 | 772 | 2423 | 17 | - | - |
| 45 | 1000 | 333 | 366 | 484 | 1093 | 2963 | 319 | 350 | 464 | 943 | 2943 | 20 | - | - |
| 46 | 1000 | 331 | 366 | 483 | 1061 | 3931 | 317 | 350 | 464 | 694 | 1631 | 19 | - | - |
| 47 | 1000 | 329 | 361 | 493 | 2453 | 4527 | 315 | 346 | 471 | 928 | 2623 | 22 | - | - |
| 48 | 1000 | 335 | 373 | 490 | 1085 | 3511 | 321 | 357 | 468 | 873 | 1722 | 22 | - | - |
| 49 | 1000 | 336 | 374 | 509 | 8247 | 17615 | 323 | 359 | 487 | 1216 | 1923 | 22 | - | - |
| 50 | 1000 | 335 | 371 | 507 | 3789 | 6387 | 320 | 355 | 472 | 1844 | 6371 | 35 | - | - |
| 51 | 1000 | 331 | 363 | 502 | 1438 | 3229 | 317 | 348 | 473 | 1169 | 3215 | 29 | - | - |
| 52 | 1000 | 334 | 370 | 488 | 1207 | 6203 | 320 | 354 | 467 | 955 | 6187 | 21 | - | - |
| 53 | 1000 | 333 | 365 | 478 | 1496 | 5015 | 319 | 351 | 462 | 737 | 2399 | 16 | - | - |
| 54 | 1000 | 336 | 373 | 477 | 862 | 4591 | 323 | 358 | 460 | 591 | 3039 | 17 | - | - |
| 55 | 1000 | 336 | 373 | 491 | 4367 | 9751 | 322 | 358 | 473 | 4343 | 9743 | 18 | - | - |
| 56 | 1000 | 335 | 372 | 479 | 729 | 1383 | 321 | 356 | 465 | 698 | 1114 | 14 | - | - |
| 57 | 1000 | 336 | 371 | 482 | 782 | 2231 | 322 | 357 | 467 | 674 | 2205 | 15 | - | - |
| 58 | 1000 | 334 | 372 | 486 | 1400 | 5211 | 320 | 357 | 467 | 855 | 2155 | 19 | - | - |
| 59 | 1000 | 333 | 365 | 492 | 1465 | 8199 | 319 | 350 | 471 | 653 | 1335 | 21 | - | - |

`response_*` runs from the rate-token grant to the response, `service_*` from the SDK call to the response; only `ok` requests enter either. `generator_queueing_p99` is `response_p99 - service_p99`: a difference of two percentiles, not the queueing of any one request; near zero means the generator did not shape the tail. `read_p99` and `write_p99` are `service_p99` per op kind for workloads that name one. The `.hgrm` files named in `sweep.json` hold the full histograms.

## Saturation

- highest passing rate: **1000 rps** (step 59), response_p99 492 us
- every step passed

