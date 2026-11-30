# ER-001: Linux periodic-workload baseline

Status: proposed protocol; no results. Run on an available Linux machine, preferably bare metal for the primary evaluation. Virtualized/WSL measurements are exploratory and labeled separately.

## Design
Use a dependency-light Rust periodic synthetic interactive workload with a fixed bounded amount of CPU work per release. Start with 60 Hz logical releases (period about 16.67 ms), equal relative deadline, and calibrate fixed work on the test host before evaluation. This is not actual display presentation latency. Use a second, separately controlled CPU stressor and then a memory-bandwidth stressor; these are synthetic interference proxies, not AI inference. Include idle, CPU contention and memory contention conditions. Measure and pin actual CPU affinity and load placement; distinguish same-core and separate-core interference. Record workload versions, seed, release phase, job count, policy, affinity, kernel, topology, RAM, frequency governor, thermal state and measurement permissions.

## Baselines
Default fair scheduler under matched load; then SCHED_DEADLINE with admitted runtime/deadline/period and explicit failure handling. Compare the same offered work with calibrated reservation budget; no unfair reduction in background offered load. Record background completion throughput. Record available scheduler and CPU accounting instrumentation; don't label wall-clock elapsed time as CPU execution time.


## Evidence-driven pilot refinements
See [batch 1 literature evidence](../literature/ER-001-EVIDENCE-01.md). Use two fixed-work foreground variants (register-heavy and memory-sensitive), calibrated independently; compare each variant with itself across conditions. Start with idle and steady CPU load, then add separate-core memory pressure and bursty pressure. Record SMT sibling versus distinct physical-core placement; avoid interpreting same logical-core contention as isolated DRAM interference. If memory counter access is unavailable, report the limitation and do not attribute measured delays uniquely to DRAM. Measure background work completed and offered load separately. Record actual policy and admission outcome, distinguish scheduler deadlines from application deadlines, and report tardiness for completed late jobs. Prototype adaptive control only after the baseline and pilot; establish its control overhead and throughput-loss threshold before evaluating it.

## Proposed sampling
Pilot first to choose run duration, warmup, load levels and meaningful effect size. Provisional evaluation: 30 independent runs per condition, 60 seconds each after 10 seconds of warmup; randomize condition order with recorded seed and account for thermal drift. Do not change settings after seeing evaluation outcomes without marking a new protocol version. Independent runs, not individual frames, are the unit for uncertainty estimates. Publish per-run statistics and raw machine-readable job records; report median, p95/p99 latency, deadline miss ratio, dropped/failed jobs, and throughput with run-level uncertainty. Deadline miss denominator includes every scheduled measured release; dropped/unfinished jobs count as misses and have distinct outcome labels. Report latency distribution for completed jobs and counts of incomplete jobs separately. No cherry-picking or simulated performance as empirical results.

## Acceptance
Clock overhead and idle sanity checks pass; release count and job outcomes reconcile; exact config and source commit captured; repeated runs produce interpretable distributions; admission failures and negative results retained. Safety: bounded run time, unprivileged default mode, explicitly authorized real-time policy setup, restore any changed system configuration, no uncontrolled stress. Avoid treating CI-host timing as hardware evidence.

## Deferred
Pinned Arcade workload and real AI inference (model, runtime, tokens, accelerator and quantization documented); accelerator scheduling and energy measurement only once appropriate resources exist.
