# Embers Research

An independent systems research project investigating predictable interactive execution, temporal isolation, and heterogeneous resource coordination under concurrent AI workloads.

## Research question
Under controlled interference, can a cross-resource scheduling mechanism reduce interactive deadline misses without unacceptable losses in AI throughput or energy efficiency, relative to strong existing baselines?

This is a hypothesis, not a claim of novelty or measured advantage. The initial experiments will run on Linux, with a CPU-only baseline before accelerator work.

## Project boundaries
- [Embers Arcade](https://github.com/bit-foundry-labs/embers-arcade) is a standalone emulator and future physical-console project. Research may consume a pinned version as an optional workload, but Arcade must never require this repository.
- [Embers Kernel](https://github.com/bit-foundry-labs/embers-kernel) is an independent OS kernel. Findings may inform separately reviewed kernel designs. No kernel modification or integration is implied.
- Research experiments, policy prototypes and datasets live here. Compatibility testing and product features remain in Arcade. Kernel safety, mechanisms and production policy remain in Kernel.

## Start here
- [Research charter](research/CHARTER.md)
- [Literature seed and review protocol](literature/READING-LIST.md)
- [Temporal contract draft](specifications/TEMPORAL-CONTRACT.md)
- [First experiment protocol](experiments/ER-001-linux-baseline.md)
- [Initial harness usage and limitations](experiments/ER-001-RUNNING.md)
- [Engineering and evidence standards](CONTRIBUTING.md)

## Status
Foundations, protocol design and initial CPU measurement instrument; no experimental results yet. No hardware or operating system performance claims. The repository is Apache-2.0 licensed; third-party papers, models and ROMs retain their respective licenses and are not redistributed.

## Roadmap
ER-001: Establish a calibrated Linux periodic-workload baseline.
ER-002: Compare CPU reservation and interference-aware mechanisms under identical offered loads.
ER-003: Extend to a pinned real inference workload and an independent interactive workload.
ER-004: Study accelerator contention and cross-resource contracts where hardware and evidence justify it.
