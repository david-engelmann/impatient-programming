# Verification Gate Performance

<p align="center">
  <img src="media/benchmark-chart.svg" alt="impatient-programming gate profile" width="920">
</p>

Measured on hosted CI (`ubuntu-latest`, AMD EPYC 9V45 96-Core Processor, 4 CPUs, `rustc 1.100.1 (20ddd0171 2026-11-25)`) by `.github/workflows/bench.yml` in its run at head `fe3a357f`, medians taken by `scripts/bench.py` and banked from that run's `bench-results` artifact:

| Gate Step | Target Scope | Measured Time |
| :--- | :--- | ---: |
| `python3 scripts/codepoint_scan.py` | All `.md`, `.txt`, `.rs`, `.toml`, `.yml`, `.py`, `.lock` files, median of 5 runs | `27.04 ms` |
| `cargo test --locked` (warm build, guard execution) | `tests/test_documents.rs` (13) + `tests/test_practice.rs` (7), median of 3 runs | `908.3 ms` |

The entire document and tree-boundary verification suite runs in about a second on hosted CI, keeping local pre-push enforcement effectively instantaneous.
