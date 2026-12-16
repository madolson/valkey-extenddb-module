# extenddb-bench: kv/putitem-1kb (20261126T051924)

## Run metadata

| Field | Value |
|---|---|
| schema_version | 3 |
| run_id | `20261126T051924` |
| started_at | `2026-11-26T05:19:24.871759061+00:00` |
| ended_at | `2026-11-26T05:20:39.922660466+00:00` |
| target | `https://127.0.0.1:21050` |
| leg | `extenddb` |
| table | `bench` |
| region | `us-east-1` |
| workload | `kv/putitem-1kb` |
| mode | `run` |
| steps | `1000x10s,3500x10s,7000x10s,10500x10s` |
| warmup_secs | 5 |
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
| dataset | k100000 |
| keyspace | 100000 |
| key_dist | uniform (seed 0) |
| item_size_bytes | 1024 |
| payload | per_write (salt `d53f705cf7298001`) |

**Nagle holds:** step 1 (3500 rps, gap 9.1 ms): window 0; a window is a Nagle hold when the gap between two requests on one connection (h2_connections / target rate) is over 2 ms, its response_time p99 is within 10% of that gap, and its p50 is within the SLA p50: a share of the connections held each response until the client's next request, a defect of the SUT (Nagle on its accepted sockets), and whether a window holds is chance. No verdict reads it.

## Sweep

| step | target_rps | started | finished | achieved_rps | ok | failed | skipped | err_rate | inflight_max | h2_stream_cap | LG_host_cpu_p99 | verdict |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 11 | 6400 | 12.9% | `pass` |
| 1 | 3500 | 35000 | 35000 | 3500.0 | 35000 | 0 | 0 | 0.0000 | 55 | 6400 | 14.6% | `pass` |
| 2 | 7000 | 70000 | 70000 | 7000.0 | 70000 | 0 | 0 | 0.0000 | 175 | 6400 | 18.7% | `pass` |
| 3 | 10500 | 105001 | 105001 | 10500.1 | 105001 | 0 | 0 | 0.0000 | 235 | 6400 | 17.0% | `pass` |

`step` is the position in the step list, from 0. `started` counts requests issued in the measure window, `finished` the answers among them. `achieved_rps` is `finished` per measure second. `err_rate` is (server_5xx + timeout + transport) / finished. `skipped` counts rate tokens granted at the in-flight cap; those requests were never sent. `inflight_max` is the highest in-flight value the step reached (read at every start, so a queue that fills and drains between two per-second samples still counts), and `h2_stream_cap` the HTTP/2 streams the step's connections hold on the wire (`h2_connections` x `h2_max_concurrent_streams`; `-` on the Postgres leg): requests above the cap waited inside the HTTP client.

## Verdicts

| step | target_rps | verdict | bound | measure_secs | bad_windows | first_bad_window | reason |
|---|---|---|---|---|---|---|---|
| 0 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 1 | 3500 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 2 | 7000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 3 | 10500 | `pass` | - | 10 | 0/1 | - | all 1 windows good |

One verdict per step, the first that applies: `invalid` (client_4xx > 0), `lg_bottlenecked` (LG host CPU above 90% in a window), `sut_unhealthy` (the SUT health poll was off for this run), `lg_bottlenecked` with the reason `h2_stream_cap` (inflight_max at or above 90% of the 6400 HTTP/2 streams of 32 connections x 200: requests waited inside the HTTP client), `load_not_delivered` (the step aborted at the in-flight cap, skipped > 0, or a rule of the step failed it and a window that rule read missed the target rate), `sla_breach` (a rule of the step failed it: 3 consecutive bad windows on latency or error rate, or every window of a shorter step (`consecutive_bad_windows`); more than half of the windows bad (`majority_bad_windows`); the response_time p99 of the step's ok requests over the SLA p99 (`step_p99`)), `pass`. The reason of a step the majority or step p99 rule failed begins with the rule's name. A window is bad when its response_time p99 or p50 is over the SLA, requests finished in it and none was ok (`no_latency_sample`: every answer failed, throttled and canceled included), its error rate is over 0.5%, or its `started` is outside 10% of the target. `bad_windows` counts bad windows against the windows that closed; a pass can carry bad windows that no rule of the step failed it on. `bound` names the side the verdict describes: `sut` for `sla_breach` and `sut_unhealthy`, `generator` for `lg_bottlenecked` and `invalid`, and for `load_not_delivered` either one: `sut` when the in-flight cap was hit while every window's `started + skipped` stayed within 10% of the target (the generator handled every token and the SUT held the cap's worth of answers back; the reason begins `inflight_cap_sut_stall:`), `generator` when a window fell short of the target, when no window closed, or when only the `started` rule failed; a cap hit on a step with no failed request is `generator`, reason `generator_burst:`, when the most requests a generator on its schedule holds in flight at the step's latencies (target x response_time max + 1, or target x (service_time max + 1 ms) + 1 when smaller) is under the in-flight cap by at least 1 ms of the target and at least 16 requests: the cap filled because the generator fell behind its schedule and then issued a burst, kept answered requests, or held requests longer than the allowance outside their call to the SUT (read before the samples).

## Windows (10 s)

| step | window | started | finished | ok | failed | skipped | err_rate | response_p50 | response_p99 | inflight_max | h2_stream_cap | LG_host_cpu | bad |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 0 | 10000 | 9994 | 9994 | 0 | 0 | 0.0000 | 4915 | 7059 | 11 | 6400 | 8.0% | - |
| 1 | 0 | 35000 | 34980 | 34980 | 0 | 0 | 0.0000 | 6459 | 9327 | 55 | 6400 | 10.2% | - |
| 2 | 0 | 70000 | 69954 | 69954 | 0 | 0 | 0.0000 | 6651 | 10879 | 175 | 6400 | 16.1% | - |
| 3 | 0 | 105001 | 104928 | 104928 | 0 | 0 | 0.0000 | 6683 | 11263 | 235 | 6400 | 13.0% | - |

`response_p50` and `response_p99` are the `response_time` of the ok requests that finished in the window, in microseconds; `started` counts the requests issued in it and `skipped` the tokens the in-flight cap refused, so `started + skipped` is the load the generator offered. `inflight_max` is the highest in-flight value reached in the window, next to `h2_stream_cap`, the HTTP/2 streams the connections hold. `bad` names the rules the window broke.

## Latency (microseconds, ok requests)

| step | target_rps | response_p50 | response_p90 | response_p99 | response_p99.9 | response_max | service_p50 | service_p90 | service_p99 | service_p99.9 | service_max | generator_queueing_p99 | read_p99 | write_p99 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 1000 | 4915 | 6107 | 7059 | 9447 | 11151 | 4903 | 6091 | 7043 | 9439 | 11135 | 16 | - | - |
| 1 | 3500 | 6459 | 8087 | 9327 | 12847 | 16559 | 6447 | 8071 | 9311 | 12839 | 16543 | 16 | - | - |
| 2 | 7000 | 6651 | 8391 | 10879 | 20559 | 25087 | 6635 | 8375 | 10871 | 20543 | 25087 | 8 | - | - |
| 3 | 10500 | 6683 | 8367 | 11263 | 18159 | 22895 | 6671 | 8351 | 11247 | 18143 | 22879 | 16 | - | - |

`response_*` runs from the rate-token grant to the response, `service_*` from the SDK call to the response; only `ok` requests enter either. `generator_queueing_p99` is `response_p99 - service_p99`: a difference of two percentiles, not the queueing of any one request; near zero means the generator did not shape the tail. `read_p99` and `write_p99` are `service_p99` per op kind for workloads that name one. The `.hgrm` files named in `sweep.json` hold the full histograms.

## Saturation

- highest passing rate: **10500 rps** (step 3), response_p99 11263 us
- every step passed

