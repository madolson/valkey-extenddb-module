# extenddb-bench: kv/putitem-1kb (20261126T052247)

## Run metadata

| Field | Value |
|---|---|
| schema_version | 3 |
| run_id | `20261126T052247` |
| started_at | `2026-11-26T05:22:47.101178772+00:00` |
| ended_at | `2026-11-26T05:24:03.520879400+00:00` |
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
| payload | per_write (salt `6874bf66440c58ad`) |

## Sweep

| step | target_rps | started | finished | achieved_rps | ok | failed | skipped | err_rate | inflight_max | h2_stream_cap | LG_host_cpu_p99 | verdict |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 1000 | 10000 | 10000 | 1000.0 | 10000 | 0 | 0 | 0.0000 | 27 | 6400 | 5.0% | `pass` |
| 1 | 3500 | 35000 | 35000 | 3500.0 | 35000 | 0 | 0 | 0.0000 | 126 | 6400 | 6.4% | `pass` |
| 2 | 7000 | 60736 | 60736 | 6073.6 | 60736 | 0 | 9264 | 0.0000 | 4096 | 6400 | 15.6% | `load_not_delivered` |
| 3 | 10500 | 60672 | 60672 | 6067.2 | 60672 | 0 | 44328 | 0.0000 | 4096 | 6400 | 19.2% | `load_not_delivered` |

`step` is the position in the step list, from 0. `started` counts requests issued in the measure window, `finished` the answers among them. `achieved_rps` is `finished` per measure second. `err_rate` is (server_5xx + timeout + transport) / finished. `skipped` counts rate tokens granted at the in-flight cap; those requests were never sent. `inflight_max` is the highest in-flight value the step reached (read at every start, so a queue that fills and drains between two per-second samples still counts), and `h2_stream_cap` the HTTP/2 streams the step's connections hold on the wire (`h2_connections` x `h2_max_concurrent_streams`; `-` on the Postgres leg): requests above the cap waited inside the HTTP client.

## Verdicts

| step | target_rps | verdict | bound | measure_secs | bad_windows | first_bad_window | reason |
|---|---|---|---|---|---|---|---|
| 0 | 1000 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 1 | 3500 | `pass` | - | 10 | 0/1 | - | all 1 windows good |
| 2 | 7000 | `load_not_delivered` | sut | 10 | 1/1 | 0 | inflight_cap_sut_stall: 9264 requests skipped at the in-flight cap of 4096 (window 0); the generator offered the rate in every window (LG host CPU at most 10.3%) |
| 3 | 10500 | `load_not_delivered` | sut | 10 | 1/1 | 0 | inflight_cap_sut_stall: 44328 requests skipped at the in-flight cap of 4096 (window 0); the generator offered the rate in every window (LG host CPU at most 10.9%) |

One verdict per step, the first that applies: `invalid` (client_4xx > 0), `lg_bottlenecked` (LG host CPU above 90% in a window), `sut_unhealthy` (the SUT health poll was off for this run), `lg_bottlenecked` with the reason `h2_stream_cap` (inflight_max at or above 90% of the 6400 HTTP/2 streams of 32 connections x 200: requests waited inside the HTTP client), `load_not_delivered` (the step aborted at the in-flight cap, skipped > 0, or a rule of the step failed it and a window that rule read missed the target rate), `sla_breach` (a rule of the step failed it: 3 consecutive bad windows on latency or error rate, or every window of a shorter step (`consecutive_bad_windows`); more than half of the windows bad (`majority_bad_windows`); the response_time p99 of the step's ok requests over the SLA p99 (`step_p99`)), `pass`. The reason of a step the majority or step p99 rule failed begins with the rule's name. A window is bad when its response_time p99 or p50 is over the SLA, requests finished in it and none was ok (`no_latency_sample`: every answer failed, throttled and canceled included), its error rate is over 0.5%, or its `started` is outside 10% of the target. `bad_windows` counts bad windows against the windows that closed; a pass can carry bad windows that no rule of the step failed it on. `bound` names the side the verdict describes: `sut` for `sla_breach` and `sut_unhealthy`, `generator` for `lg_bottlenecked` and `invalid`, and for `load_not_delivered` either one: `sut` when the in-flight cap was hit while every window's `started + skipped` stayed within 10% of the target (the generator handled every token and the SUT held the cap's worth of answers back; the reason begins `inflight_cap_sut_stall:`), `generator` when a window fell short of the target, when no window closed, or when only the `started` rule failed; a cap hit on a step with no failed request is `generator`, reason `generator_burst:`, when the most requests a generator on its schedule holds in flight at the step's latencies (target x response_time max + 1, or target x (service_time max + 1 ms) + 1 when smaller) is under the in-flight cap by at least 1 ms of the target and at least 16 requests: the cap filled because the generator fell behind its schedule and then issued a burst, kept answered requests, or held requests longer than the allowance outside their call to the SUT (read before the samples).

## Windows (10 s)

| step | window | started | finished | ok | failed | skipped | err_rate | response_p50 | response_p99 | inflight_max | h2_stream_cap | LG_host_cpu | bad |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 0 | 10000 | 9983 | 9983 | 0 | 0 | 0.0000 | 18047 | 21615 | 27 | 6400 | 2.5% | - |
| 1 | 0 | 35000 | 34941 | 34941 | 0 | 0 | 0.0000 | 18911 | 25439 | 126 | 6400 | 4.4% | - |
| 2 | 0 | 60736 | 56649 | 56649 | 0 | 9264 | 0.0000 | 662015 | 908799 | 4096 | 6400 | 10.3% | p99, p50, started |
| 3 | 0 | 60672 | 56576 | 56576 | 0 | 44328 | 0.0000 | 666111 | 843775 | 4096 | 6400 | 10.9% | p99, p50, started |

`response_p50` and `response_p99` are the `response_time` of the ok requests that finished in the window, in microseconds; `started` counts the requests issued in it and `skipped` the tokens the in-flight cap refused, so `started + skipped` is the load the generator offered. `inflight_max` is the highest in-flight value reached in the window, next to `h2_stream_cap`, the HTTP/2 streams the connections hold. `bad` names the rules the window broke.

## Latency (microseconds, ok requests)

| step | target_rps | response_p50 | response_p90 | response_p99 | response_p99.9 | response_max | service_p50 | service_p90 | service_p99 | service_p99.9 | service_max | generator_queueing_p99 | read_p99 | write_p99 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 1000 | 18047 | 19855 | 21631 | 23503 | 63935 | 18031 | 19855 | 21615 | 23487 | 63903 | 16 | - | - |
| 1 | 3500 | 18895 | 20975 | 25503 | 32799 | 62111 | 18895 | 20959 | 25503 | 32767 | 62111 | 0 | - | - |
| 2 | 7000 | 659455 | 732671 | 908287 | 923647 | 928767 | 659455 | 732671 | 908287 | 923647 | 928767 | 0 | - | - |
| 3 | 10500 | 663551 | 744447 | 843775 | 863743 | 871423 | 663551 | 744447 | 843775 | 863743 | 871423 | 0 | - | - |

`response_*` runs from the rate-token grant to the response, `service_*` from the SDK call to the response; only `ok` requests enter either. `generator_queueing_p99` is `response_p99 - service_p99`: a difference of two percentiles, not the queueing of any one request; near zero means the generator did not shape the tail. `read_p99` and `write_p99` are `service_p99` per op kind for workloads that name one. The `.hgrm` files named in `sweep.json` hold the full histograms.

## Saturation

- highest passing rate: **3500 rps** (step 1), response_p99 25503 us
- first non-pass: step 2 at **7000 rps**, `load_not_delivered`, response_p99 908287 us, error_rate 0.0000

