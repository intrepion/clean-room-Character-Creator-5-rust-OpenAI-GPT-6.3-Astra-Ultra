#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="$PWD/target"
cargo build --locked
fixture=../../fixtures/rowan.sitterlight
export LD_LIBRARY_PATH="$PWD/target/debug${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
cc -Wall -Wextra -Werror -Iinclude tests/client.c -Ltarget/debug -lsitterlight -o target/client
target/client < "$fixture"
javac -d target tests/BridgeCheck.java
java --enable-native-access=ALL-UNNAMED -ea -cp target -Djava.library.path=target/debug studio.sitterlight.BridgeCheck "$fixture"
