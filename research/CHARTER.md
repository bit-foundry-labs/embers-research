# Research charter

Status: proposed, 2026-11-30. All claims are hypotheses until evaluated.

## Scope
Investigate mixed interactive and AI workloads on commodity heterogeneous systems. Start with CPU scheduling and shared-memory interference; later consider GPU/NPU queueing, transfer dependencies and energy where instrumentation and hardware are available.

## Questions
- RQ1: How do interactive deadline-miss ratio and tail response latency change under controlled CPU and memory contention relative to idle and default Linux baselines?
- RQ2: What improvement, if any, does an explicit temporal contract add over a properly configured Linux SCHED_DEADLINE reservation at comparable resource budgets and offered load?
- RQ3: Can coordinating CPU work and accelerator submissions improve the Pareto frontier between interactivity and inference throughput? Which workloads and architectures invalidate that result?

## Falsifiable initial hypotheses
H1: Competing load increases deadline misses or tail response latency for at least one calibrated interactive workload. A negligible effect is a valid negative result.
H2: Reservation-based scheduling reduces misses under a specified contention regime relative to default scheduling; it may reduce background throughput. No guarantee under overload or shared-resource interference.
H3: A future coordination mechanism outperforms a tuned reservation baseline on at least one declared regime without exceeding a prespecified throughput loss budget. Specify that budget and mechanism before collecting evaluation data. Report failures, not only favorable regimes.

## Non-goals
No emulator product development, new general-purpose kernel, model training, hardware procurement dependency, claims of hard real-time guarantees on unqualified hardware, or presumed novelty. CHIP-8 alone is not sufficient for general claims.

## Interfaces
Research depends on optional pinned workload versions via adapters or subprocesses. No reverse dependency. Separate logical guest time from host monotonic time. Do not infer real deadlines from virtual instruction counts. Publish the boundary contract and preserve workload correctness independently of scheduling policy.

## Evidence
Use primary peer-reviewed publications and official implementation documentation. State assumptions, competing approaches, limitations, and unsuccessful trials. A paper contribution is possible only after systematic prior-art review and reproducible comparison.
