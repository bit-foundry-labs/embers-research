# Temporal contract (v0.1 proposal)

A portable experimental workload description, not a kernel ABI, and not a new scheduling mechanism.

## CPU-only first
Represent periodic jobs by period T, relative deadline D, CPU execution budget C, and release phase. Use integer nanoseconds with 0 < C <= D <= T for the initial constrained-deadline experiment. C is a requested reservation or experimentally selected budget, not a proved worst-case execution time. Define a job ID, release timestamp, absolute deadline, start timestamp, completion timestamp, consumed CPU time (where available), and outcome. Use a monotonic host clock for durations; record clock source and measurement overhead. Define an explicit bounded queue and an overrun policy before measurement; do not silently drop samples.

For the Linux reservation baseline, map C, D, T to SCHED_DEADLINE runtime, deadline and period subject to actual platform admission and permissions. Failed admission is an explicit result. No resource guarantees beyond those established by the actual system. Default-scheduler comparisons must use the same offered work and job definition.

## Future heterogeneous extension
Specify stages and dependencies in a directed acyclic graph, resource class, nonpreemptible sections, transfer costs, completion deadlines and optional degradation policy. Model unknown device execution bounds explicitly. Do not promise cross-resource deadline guarantees merely by adding a CPU reservation. Separate workload requirements from policy and measurement adapters.

## Validation
Reject invalid durations and checked-arithmetic overflow. Record missing, late, dropped and failed jobs separately. Keep contract serialization versioned and deterministic. Measure overhead before interpreting scheduling differences. Future Rust API and test vectors belong in a separate implementation PR.
