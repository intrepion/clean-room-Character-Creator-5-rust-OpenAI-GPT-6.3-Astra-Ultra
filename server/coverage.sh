#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export PATH="$PWD/../target/tools/bin:$PATH"
nightly=nightly-2026-12-18
[[ $(cargo +"$nightly" llvm-cov --version) == "cargo-llvm-cov 0.9.4" ]]
python3 -B -m unittest discover -s ../scripts -p test_coverage_gate.py
cargo +"$nightly" llvm-cov --locked --workspace --branch --json --output-path target/coverage.json
PYTHONPATH=../scripts python3 -B - <<'PYTHON'
from coverage_gate import verify
from pathlib import Path
import json

report = json.loads(Path('target/coverage.json').read_text())
floors = json.loads(Path('coverage-floors.json').read_text())
print(*verify(report, floors, set(Path('src').rglob('*.rs'))), sep='\n')
PYTHON
