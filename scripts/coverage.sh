#!/usr/bin/env bash
# Keep experimental branch instrumentation isolated from production builds.
set -euo pipefail
cd "$(dirname "$0")/.."
nightly=nightly-2026-12-18
export PATH="$PWD/target/tools/bin:$PATH"
python3 -B -m unittest discover -s scripts -p test_coverage_gate.py
if [[ $(cargo +"$nightly" llvm-cov --version) != "cargo-llvm-cov 0.9.4" ]]; then
    echo "Install cargo-llvm-cov 0.9.4 as described in docs/core.md" >&2
    exit 1
fi
mkdir -p target/reports
cargo +"$nightly" llvm-cov --locked --workspace --branch --json --output-path target/reports/core.json
python3 -B scripts/coverage_gate.py target/reports/core.json

cargo +"$nightly" llvm-cov --locked --workspace --branch --manifest-path research/Cargo.toml \
  --json --output-path target/reports/research.json -- --include-ignored
python3 -B scripts/coverage_gate.py target/reports/research.json research
