#!/usr/bin/env python3
"""Reproducible verification-gate benchmark harness for impatient-programming.

Usage:
    python3 scripts/bench.py [--json]
"""
import argparse
import json
import pathlib
import subprocess
import time

ROOT = pathlib.Path(__file__).resolve().parent.parent


def measure(cmd: list[str], runs: int = 3) -> float:
    samples = []
    for _ in range(runs):
        t0 = time.perf_counter()
        subprocess.run(cmd, cwd=ROOT, check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        samples.append((time.perf_counter() - t0) * 1000.0)
    samples.sort()
    return round(samples[len(samples) // 2], 2)


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--json", action="store_true")
    args = ap.parse_args()

    # Warm build so cargo test measures guard execution rather than compilation
    subprocess.run(["cargo", "test", "--no-run", "--locked"], cwd=ROOT, check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    results = {
        "codepoint_scan_ms": measure(["python3", "scripts/codepoint_scan.py"], runs=5),
        "cargo_test_guards_ms": measure(["cargo", "test", "--locked"], runs=3),
    }
    if args.json:
        print(json.dumps(results, indent=2))
    else:
        for k, v in results.items():
            print(f"{k}: {v}")


if __name__ == "__main__":
    main()
