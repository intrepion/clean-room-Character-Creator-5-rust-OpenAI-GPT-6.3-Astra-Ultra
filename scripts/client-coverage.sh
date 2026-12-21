#!/usr/bin/env bash
# Run under Xvfb with Mesa Vulkan, a JDK, C compiler and xdotool.
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$PWD/target/tools/bin:$PATH"
nightly=nightly-2026-12-18
test "$(cargo llvm-cov --version)" = "cargo-llvm-cov 0.9.4"
mkdir -p target/reports
run_client() {
  local name=$1 dir=$2
  local flags=(--branch) tool=(cargo "+$nightly")
  if [[ $name == bridge ]]; then flags=(); tool=(cargo); fi
  local report="$PWD/target/reports/$name.json"
  "${tool[@]}" llvm-cov "${flags[@]}" --locked --workspace --manifest-path "$dir/Cargo.toml" --json --output-path "$report" -- --include-ignored
  if [[ $name == desktop ]]; then
    (cd desktop/raw
     LLVM_PROFILE_FILE="$PWD/target/llvm-cov-target/raw-%p-%m.profraw" bash tests/smoke.sh target/llvm-cov-target/debug/sitterlight)
  elif [[ $name == bridge ]]; then
    bash scripts/bridge-trace.sh "$report"
  fi
  if [[ $name == desktop ]]; then
    "${tool[@]}" llvm-cov report "${flags[@]}" --manifest-path "$dir/Cargo.toml" --json --output-path "$report"
  fi
  python3 -B scripts/coverage_gate.py "$report" "$name"
}
run_client graphics graphics
run_client desktop desktop/raw
run_client bridge mobile/bridge
