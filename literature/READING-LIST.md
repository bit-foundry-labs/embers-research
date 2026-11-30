# Literature map and review protocol

Status: seed bibliography, not a systematic review or assertion of novelty. Publisher landing pages checked on 2026-11-30. Read full papers before drawing detailed design conclusions.

| Source | Relevance | Question to investigate |
| --- | --- | --- |
| Liu and Layland, [Scheduling Algorithms for Multiprogramming in a Hard-Real-Time Environment](https://doi.org/10.1145/321738.321743), JACM 1973 | Foundational periodic-task scheduling | Which assumptions of the classical model fail under shared resource interference? |
| [Linux SCHED_DEADLINE documentation](https://docs.kernel.org/6.19/scheduler/sched-deadline.html) | EDF and Constant Bandwidth Server baseline | What runtime/deadline/period parameters and admission constraints apply on the actual test kernel? |
| Fried et al., [Caladan: Mitigating Interference at Microsecond Timescales](https://www.usenix.org/conference/osdi20/presentation/fried), OSDI 2020 | Shared-resource interference and scheduling | Which observable interference signals and controls transfer to commodity interactive systems? |
| Han et al., [Microsecond-scale Preemption for Concurrent GPU-accelerated DNN Inferences](https://www.usenix.org/conference/osdi22/presentation/han), OSDI 2022 | REEF accelerator preemption | Which kernel properties, runtime and hardware assumptions are required? |
| Fan et al., [GPREEMPT: GPU Preemptive Scheduling Made General and Efficient](https://www.usenix.org/conference/atc25/presentation/fan), ATC 2025 | GPU preemption mechanisms | How does the proposed approach compare in scope and cost to hardware-dependent preemption? |
| [XSched: Preemptive Scheduling for Diverse XPUs](https://www.usenix.org/conference/osdi25/presentation/shen-weihang), OSDI 2025 | Cross-accelerator scheduling and priority/fairness | What coordination is already available across different accelerator types, and what remains untested for interactive deadlines? |

| Abeni and Buttazzo, [Integrating Multimedia Applications in Hard Real-Time Systems](https://doi.org/10.1109/REAL.1998.739726), RTSS 1998 | Constant Bandwidth Server foundations | How do reservation semantics isolate soft real-time demand, and which assumptions are needed? |
| Yun et al., [MemGuard: Memory Bandwidth Reservation System for Efficient Performance Isolation in Multi-core Platforms](https://ittc.ku.edu/~heechul/papers/memguard-rtas13.pdf), RTAS 2013 | Memory bandwidth isolation | Can a CPU reservation alone control shared-memory interference? Which counters and hardware assumptions matter? |
| Xu et al., [Nixie: Efficient, Transparent Temporal Multiplexing for Consumer GPUs](https://www.usenix.org/conference/osdi26/presentation/xu-yechen), OSDI 2026 | Consumer GPU temporal sharing | How do working-set pressure and GPU memory multiplexing influence interactive deadline predictability? |

## Foundation audit (2026-11-30)
Checked publication titles/venues and Linux documentation against publisher or university records. The three additional entries address reservation foundations, shared DRAM interference, and consumer GPU multiplexing. These are reading priorities, not full-paper assessments. Distinguish CPU time isolation from cache/DRAM and device queue isolation; a reservation alone is not an end-to-end latency guarantee. Compare mechanisms within their actual hardware and workload assumptions. No novelty claim or numerical result is inferred from abstracts.


## Review method
Search ACM DL, IEEE Xplore, USENIX proceedings, ECRTS, RTSS, EuroSys, SOSP, OSDI, ASPLOS and relevant journals. Include foundational work and current publications; document query, database, date, inclusion/exclusion rationale and citation chasing. Use arXiv as a discovery source; distinguish preprints from peer-reviewed papers.

For each paper record: bibliographic metadata, problem, assumptions, mechanism, resource model, workload/hardware, baselines, metrics, results with source location, reproducibility artifacts, limitations, and implications for our hypotheses. Separate source claims from our interpretation. Record contradictory findings. Do not infer novelty from an incomplete search. No PDFs committed unless redistribution is authorized.

Next search areas: reservation scheduling (CBS and multiprocessor EDF), real-time shared cache and DRAM interference, mixed-criticality systems, GPU scheduling and heterogeneous resource reservations, tail latency and reproducibility, energy and thermal constraints.


## Review batches
- [Batch 1: CPU reservations and shared-resource interference](ER-001-EVIDENCE-01.md): targeted section review and experimental implications; accelerator abstracts screened only.
- [Batch 2: Accelerator scheduling](ER-001-EVIDENCE-02.md): selected full-paper sections, capability distinctions and prior-art overlap.
- [Batch 3: End-to-end timing and typed task graphs](ER-001-EVIDENCE-03.md): prior-art screening and selected recent formal-analysis sections.
