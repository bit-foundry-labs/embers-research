# ER-001: Initial harness usage (pilot only)

This implementation is an instrument smoke-test and calibration starting point, not a benchmark result or an evaluation of SCHED_DEADLINE. No special privileges are needed. No scheduling policy, affinity, governor or system configuration is changed by the programs.

Build both binaries with `cargo build --release --bins`. Example idle run:
```sh
mkdir -p runs
target/release/embers-research register 600 60 10000 42 > runs/idle.csv 2> runs/idle.meta
```
Arguments: workload (register or memory), measured release count, warmup release count, fixed iterations per release, unsigned seed. Use the same seed and iteration count for each variant across conditions. Memory workload uses a fixed 16 MiB buffer and sequential reads/writes; it is a memory-sensitive proxy, not proof of DRAM bandwidth saturation. Validate workload/counter behavior on the actual host.

One logical release every 16,666,667 ns, relative deadline equal to period. The origin is monotonic Instant; releases derive from the origin, not previous completion. At most one foreground job runs at a time; an already-expired release is recorded as dropped rather than queued. A started job finishes even if late. Completion exactly at deadline is on time. No CPU time or physical display presentation latency is measured. Start is a timestamp immediately before dispatching the fixed workload. Sleep wake-up and bookkeeping overhead are included in the observed response; no precision guarantee. Warmup is identified in each row and excluded from measured counts. Timestamps are relative to run origin; blank fields mean unavailable, not zero.

The CSV contains every scheduled release including dropped jobs; stderr contains configuration and counts. Misses = late + dropped, denominator = all measured releases. A process/I/O failure is a failed run, not a successful partial sample. Check exit status and row count. Output is buffered until after measurement to avoid timed-loop I/O. The digest tracks executed workload state, so drops can change it. It is not an assertion of identical completed work across conditions.

Optional separate antagonist (explicitly opt-in):
```sh
target/release/interfere register 1000 10000 43
```
Arguments: workload, requested duration in ms, batch iterations, seed. It is a continuously runnable synthetic process up to its duration or work cap; reports observed elapsed duration and completed iterations. The cap may end the stressor early, so do not interpret the example as a valid synchronized contention run. A supervisor with common overlap/placement verification is deferred. A single process runs at most 100 million fixed iterations and a foreground schedule at most 7200 releases; these are work/time-horizon caps, not hard wall-clock bounds under OS starvation. The antagonist checks time between finite batches. External timeout is recommended during pilot runs.

Before evaluation: capture exact Git commit, compiler version, kernel, CPU topology, affinity, memory, governor, thermal state, scheduling policy and clock overhead. Use Linux bare metal for primary evidence, label WSL/VM exploratory. Calibrate independently for each workload. No claims about memory-bandwidth causality without relevant counters. CI tests correctness only. Still deferred: synchronized contention supervisor, machine metadata capture, calibration and clock overhead, run-level statistics, affinity verification, admitted SCHED_DEADLINE baseline, and real inference/accelerator workloads.
