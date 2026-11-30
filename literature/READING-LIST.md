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

## Review method
Search ACM DL, IEEE Xplore, USENIX proceedings, ECRTS, RTSS, EuroSys, SOSP, OSDI, ASPLOS and relevant journals. Include foundational work and current publications; document query, database, date, inclusion/exclusion rationale and citation chasing. Use arXiv as a discovery source; distinguish preprints from peer-reviewed papers.

For each paper record: bibliographic metadata, problem, assumptions, mechanism, resource model, workload/hardware, baselines, metrics, results with source location, reproducibility artifacts, limitations, and implications for our hypotheses. Separate source claims from our interpretation. Record contradictory findings. Do not infer novelty from an incomplete search. No PDFs committed unless redistribution is authorized.

Next search areas: reservation scheduling (CBS and multiprocessor EDF), real-time shared cache and DRAM interference, mixed-criticality systems, GPU scheduling and heterogeneous resource reservations, tail latency and reproducibility, energy and thermal constraints.
