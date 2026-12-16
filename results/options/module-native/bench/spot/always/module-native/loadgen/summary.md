# extenddb-bench: kv/putitem-1kb (20261126T051945)

## Run metadata

| Field | Value |
|---|---|
| schema_version | 3 |
| run_id | `20261126T051945` |
| started_at | `2026-11-26T05:19:45.170080757+00:00` |
| ended_at | `2026-11-26T05:20:25.184508571+00:00` |
| target | `https://127.0.0.1:21070` |
| leg | `extenddb` |
| table | `bench` |
| region | `us-east-1` |
| workload | `kv/putitem-1kb` |
| mode | `run` |
| steps | `3500x30s` |
| warmup_secs | 10 |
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
| payload | per_write (salt `577fe3374c7d52ed`) |

**Nagle holds:** step 0 (3500 rps, gap 9.1 ms): window 0; a window is a Nagle hold when the gap between two requests on one connection (h2_connections / target rate) is over 2 ms, its response_time p99 is within 10% of that gap, and its p50 is within the SLA p50: a share of the connections held each response until the client's next request, a defect of the SUT (Nagle on its accepted sockets), and whether a window holds is chance. No verdict reads it.

## Sweep

| step | target_rps | started | finished | achieved_rps | ok | failed | skipped | err_rate | inflight_max | h2_stream_cap | LG_host_cpu_p99 | verdict |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 3500 | 105000 | 105000 | 3500.0 | 105000 | 0 | 0 | 0.0000 | 87 | 6400 | 18.6% | `pass` |

`step` is the position in the step list, from 0. `started` counts requests issued in the measure window, `finished` the answers among them. `achieved_rps` is `finished` per measure second. `err_rate` is (server_5xx + timeout + transport) / finished. `skipped` counts rate tokens granted at the in-flight cap; those requests were never sent. `inflight_max` is the highest in-flight value the step reached (read at every start, so a queue that fills and drains between two per-second samples still counts), and `h2_stream_cap` the HTTP/2 streams the step's connections hold on the wire (`h2_connections` x `h2_max_concurrent_streams`; `-` on the Postgres leg): requests above the cap waited inside the HTTP client.

## Verdicts

| step | target_rps | verdict | bound | measure_secs | bad_windows | first_bad_window | reason |
|---|---|---|---|---|---|---|---|
| 0 | 3500 | `pass` | - | 30 | 0/3 | - | all 3 windows good |

One verdict per step, the first that applies: `invalid` (client_4xx > 0), `lg_bottlenecked` (LG host CPU above 90% in a window), `sut_unhealthy` (the SUT health poll was off for this run), `lg_bottlenecked` with the reason `h2_stream_cap` (inflight_max at or above 90% of the 6400 HTTP/2 streams of 32 connections x 200: requests waited inside the HTTP client), `load_not_delivered` (the step aborted at the in-flight cap, skipped > 0, or a rule of the step failed it and a window that rule read missed the target rate), `sla_breach` (a rule of the step failed it: 3 consecutive bad windows on latency or error rate, or every window of a shorter step (`consecutive_bad_windows`); more than half of the windows bad (`majority_bad_windows`); the response_time p99 of the step's ok requests over the SLA p99 (`step_p99`)), `pass`. The reason of a step the majority or step p99 rule failed begins with the rule's name. A window is bad when its response_time p99 or p50 is over the SLA, requests finished in it and none was ok (`no_latency_sample`: every answer failed, throttled and canceled included), its error rate is over 0.5%, or its `started` is outside 10% of the target. `bad_windows` counts bad windows against the windows that closed; a pass can carry bad windows that no rule of the step failed it on. `bound` names the side the verdict describes: `sut` for `sla_breach` and `sut_unhealthy`, `generator` for `lg_bottlenecked` and `invalid`, and for `load_not_delivered` either one: `sut` when the in-flight cap was hit while every window's `started + skipped` stayed within 10% of the target (the generator handled every token and the SUT held the cap's worth of answers back; the reason begins `inflight_cap_sut_stall:`), `generator` when a window fell short of the target, when no window closed, or when only the `started` rule failed; a cap hit on a step with no failed request is `generator`, reason `generator_burst:`, when the most requests a generator on its schedule holds in flight at the step's latencies (target x response_time max + 1, or target x (service_time max + 1 ms) + 1 when smaller) is under the in-flight cap by at least 1 ms of the target and at least 16 requests: the cap filled because the generator fell behind its schedule and then issued a burst, kept answered requests, or held requests longer than the allowance outside their call to the SUT (read before the samples).

## Windows (10 s)

| step | window | started | finished | ok | failed | skipped | err_rate | response_p50 | response_p99 | inflight_max | h2_stream_cap | LG_host_cpu | bad |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 0 | 35003 | 34975 | 34975 | 0 | 0 | 0.0000 | 5851 | 9423 | 84 | 6400 | 9.1% | - |
| 0 | 1 | 34999 | 35001 | 35001 | 0 | 0 | 0.0000 | 6535 | 10167 | 87 | 6400 | 16.2% | - |
| 0 | 2 | 34998 | 35004 | 35004 | 0 | 0 | 0.0000 | 5879 | 10143 | 73 | 6400 | 11.5% | - |

`response_p50` and `response_p99` are the `response_time` of the ok requests that finished in the window, in microseconds; `started` counts the requests issued in it and `skipped` the tokens the in-flight cap refused, so `started + skipped` is the load the generator offered. `inflight_max` is the highest in-flight value reached in the window, next to `h2_stream_cap`, the HTTP/2 streams the connections hold. `bad` names the rules the window broke.

## Latency (microseconds, ok requests)

| step | target_rps | response_p50 | response_p90 | response_p99 | response_p99.9 | response_max | service_p50 | service_p90 | service_p99 | service_p99.9 | service_max | generator_queueing_p99 | read_p99 | write_p99 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 3500 | 6095 | 7975 | 9983 | 17775 | 24895 | 6083 | 7959 | 9975 | 17743 | 24879 | 8 | - | - |

`response_*` runs from the rate-token grant to the response, `service_*` from the SDK call to the response; only `ok` requests enter either. `generator_queueing_p99` is `response_p99 - service_p99`: a difference of two percentiles, not the queueing of any one request; near zero means the generator did not shape the tail. `read_p99` and `write_p99` are `service_p99` per op kind for workloads that name one. The `.hgrm` files named in `sweep.json` hold the full histograms.

## Saturation

- highest passing rate: **3500 rps** (step 0), response_p99 9983 us
- every step passed

