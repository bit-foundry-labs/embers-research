# Engineering and evidence standards

- Rust-first for experiment implementations and data processing; prefer the standard library, justify dependencies, document any necessary unsafe platform boundary and isolate it. Shell may orchestrate builds. No requirement to rewrite third-party workloads.
- Keep experimental policy separate from workload, measurement, and platform adapters. No mandatory dependencies in Arcade or Kernel; do not duplicate their source.
- One bounded PR per milestone. Record exact source commits, tests, configs, assumptions, limitations and rollback path. Require formatting, Clippy and tests when Rust code exists. Review before merging; distinguish human review from automated checks.
- Record a protocol before evaluation and preserve raw observations, exclusions, errors, and environment metadata. Separate guest time, host wall-clock duration, and CPU time.
- Do not fabricate performance, use CI timing as platform evidence, claim novelty without a documented prior-art search, or present simulated results as measurements.
- Cite primary sources with stable links and source locations. Respect licenses; do not commit commercial ROMs, proprietary models, secrets, or papers without permission.
- Data artifacts should be machine-readable and accompanied by provenance; large raw datasets should use a documented external artifact mechanism and checksum manifest.
