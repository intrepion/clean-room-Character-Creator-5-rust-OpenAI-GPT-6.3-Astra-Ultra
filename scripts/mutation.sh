#!/usr/bin/env bash
# Isolate the root workspace to avoid copying every client build per worker.
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$PWD/target/tools/bin:$PATH"
[[ $(cargo mutants --version) == 'cargo-mutants 27.1.0' ]] || {
  echo 'Expected cargo-mutants 27.1.0. See docs/quality.md.' >&2
  exit 1
}
mkdir -p target/reports
report="$PWD/target/reports"
scratch="$(mktemp -d "$PWD/target/mutations.XXXXXXXX")"
trap 'rm -rf -- "$scratch"' EXIT
cp -R -- crates Cargo.toml Cargo.lock rust-toolchain.toml fixtures "$scratch/"
(
  cd "$scratch"
  cargo mutants --workspace --test-workspace=true --cargo-arg=--locked \
    --jobs "${MUTATION_JOBS:-2}" --output "$report"
)
