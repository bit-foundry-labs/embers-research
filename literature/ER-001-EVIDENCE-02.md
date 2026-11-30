# Evidence review, batch 2: Accelerator scheduling
2026-11-30. Targeted inspection of selected sections of four full-text USENIX papers, not exhaustive reading or systematic novelty review. Source locations use printed proceedings pages. No performance results from Embers.

## REEF
Han et al., OSDI 2022, [paper](https://www.usenix.org/system/files/osdi22-han.pdf), pp. 540–541 and §8 (p. 552). Reset/restart preemption relies on replay-safe best-effort kernels, while padding fills otherwise idle execution capacity. The discussion identifies limits on kernel selection and unmodeled GPU-memory contention. The AMD implementation and restricted NVIDIA port differ. Design consequence: distinguish restartable and stateful work; do not grant a reset capability unless correctness of retry is established. Measure lost work separately from context-switch delay.

## GPREEMPT
Fan et al., ATC 2025, [paper](https://www.usenix.org/system/files/atc25-fan.pdf), §3.2 and §§4–5.1 (pp. 266–267). Driver timeslice control enables switching instead of reset; hints during host preparation can hide switching delay. Evaluation includes A100 and MI100, with driver modifications. Design consequence: advance reservation hints and anticipatory preemption are prior art. Quantify early-reservation idle time, context costs and effects on non-idempotent operations.

## XSched
Shen et al., OSDI 2025, [paper](https://www.usenix.org/system/files/osdi25-shen-weihang.pdf), p. 672, §§7.2–7.4 and Figs. 10–12 (pp. 681–682). XQueue separates policy from implementation, distinguishing control of pending, launched-but-not-running and executing commands. Cooperative GPU/NPU priority scheduling already addresses shared SoC resource interference; reported foreground NPU P99 improvement reaches 2.63x versus native scheduling in those tests. Higher preemption levels reduce blocking but are device-specific, and queue thresholds trade delay against pipeline utilization. Some driver interfaces are unstable or undocumented. Design consequence: cross-accelerator priority itself is not novel. Record actual capabilities and overhead; compare with cooperative scheduling where feasible.

## Nixie
Xu et al., OSDI 2026, [paper](https://www.usenix.org/system/files/osdi26-xu-yechen.pdf), §§2–3, 7.3 and 8 (pp. 2086–2088, 2095–2096). Coordinates allocation and launches to avoid thrashing when large working sets compete for device memory; uses adaptive priority based on execution behavior. Linux CUDA prototype evaluated on RTX 5090 and RTX A5000 testbeds. Discussion leaves semantic memory hints, spatial/temporal composition and richer policy as future work; its single-user threat model excludes malicious same-UID peers. Design consequence: jointly controlling memory movement and dispatch is established. Explicitly distinguish capacity, bandwidth, residency and isolation, and do not generalize discrete GPU migration results to integrated memory.

## Candidate question (our inference)
Can an explicit end-to-end deadline/slack contract coordinate CPU preparation, memory movement and accelerator dispatch across differing preemption capabilities while retaining a bounded loss of background throughput? This is a candidate hypothesis, not a demonstrated gap. GPREEMPT already anticipates GPU demand, XSched coordinates XPUs, Nixie coordinates memory and compute, and REEF exploits replay-safe work. Search DAG scheduling, holistic real-time analysis, distributed deadline propagation, heterogeneous resource reservations, GPU memory QoS and mixed-criticality systems before proposing a new mechanism.

## Experiment requirements
- Separate host release/ready/start, transfer, device queue, execution and completion timestamps. Record clock domains and correlation uncertainty; do not sum overlapping stages.
- Record preemption capability and measured blocking, queue depth, data residency, transfers, control overhead and background throughput. Unknown capability is not zero cost or a guarantee.
- Compare native scheduling, device-local priority, and an applicable cooperative or anticipatory baseline, not only unmanaged contention. Report unsupported baselines and why.
- Keep the CPU-only pilot first. No new accelerator API or kernel changes; use the existing workload contract draft as an experimental vocabulary, not a claimed novel scheduler.
