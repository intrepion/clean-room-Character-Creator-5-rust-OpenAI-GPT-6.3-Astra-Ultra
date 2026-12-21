#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ $# == 0 ]]; then
  echo 'Usage: bash scripts/measure.sh DEST [--only WORKLOAD] [--samples N | --smoke | --studio-smoke]' >&2
  echo '       bash scripts/measure.sh compare BASELINE CANDIDATE DEST' >&2
  exit 2
fi
flags="${RUSTFLAGS:-} ${CARGO_ENCODED_RUSTFLAGS:-}"
if [[ $flags =~ (instrument-coverage|profile-generate|profile-use|sanitizer) || -n ${CARGO_LLVM_COV:-} || -n ${LLVM_PROFILE_FILE:-} ]]; then
  echo 'Run without profiling or instrumentation' >&2
  exit 2
fi
features=()
args=()
smoke=no
studio=no
only=
previous=
for arg in "$@"; do
  if [[ $previous == --only ]]; then only=$arg; fi
  case "$arg" in
    --smoke) smoke=yes ;;
    --studio-smoke) smoke=yes; studio=yes; arg=--smoke ;;
  esac
  args+=("$arg")
  previous=$arg
done
if [[ $1 != compare ]]; then
  case "$only" in
    '') if [[ $smoke == no ]]; then studio=yes; fi ;;
    mesh|export|input|full|render|resize|first-frame) studio=yes ;;
  esac
  if [[ $studio == yes ]]; then features=(--features studio); fi
  if [[ $only == sync || ( $smoke == no && -z $only && -f server/Cargo.toml ) ]]; then
    if [[ -z ${SITTERLIGHT_BENCH_SERVER:-} ]]; then
      [[ -f server/Cargo.toml ]] || { echo 'This revision lacks the optional service.' >&2; exit 1; }
      cargo build --locked --release --manifest-path server/Cargo.toml
      binary="${CARGO_TARGET_DIR:-server/target}/release/sitterlight-server"
      if [[ -f "$binary.exe" ]]; then binary="$binary.exe"; fi
      export SITTERLIGHT_BENCH_SERVER="$binary"
    fi
    features+=(--features sync)
  fi
  if [[ $smoke == no && ( -z $only || $only == build ) ]]; then
    # Populate Cargo's cache before measuring the offline disposable builds.
    cargo fetch --locked
  fi
fi
exec cargo run --locked --release --manifest-path research/Cargo.toml "${features[@]}" -- "${args[@]}"
