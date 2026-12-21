#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
lib=../bridge/target/debug
export CARGO_TARGET_DIR="$PWD/../bridge/target"
cargo build --manifest-path ../bridge/Cargo.toml --locked
export DYLD_LIBRARY_PATH="$lib${DYLD_LIBRARY_PATH:+:$DYLD_LIBRARY_PATH}"
export LD_LIBRARY_PATH="$lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
swiftc -I ../bridge/include -L "$lib" -lsitterlight Bridge.swift tests/main.swift -o "$lib/check-swift"
"$lib/check-swift" ../../fixtures/rowan.sitterlight "$@"
