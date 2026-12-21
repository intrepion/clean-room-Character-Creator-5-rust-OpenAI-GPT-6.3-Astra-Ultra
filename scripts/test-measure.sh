#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
scratch=$(mktemp -d)
trap 'rm -rf -- "$scratch"' EXIT
bash scripts/measure.sh "$scratch/trial" --smoke --only command
test -s "$scratch/trial/raw.json"
test -s "$scratch/trial/summary.json"
test -s "$scratch/trial/index.html"
if bash scripts/measure.sh "$scratch/trial" --smoke; then
  echo "Existing run accepted" >&2
  exit 1
fi
if RUSTFLAGS=-Cinstrument-coverage bash scripts/measure.sh "$scratch/profile" --smoke; then
  echo "Instrumentation accepted" >&2
  exit 1
fi
test ! -e "$scratch/profile"
