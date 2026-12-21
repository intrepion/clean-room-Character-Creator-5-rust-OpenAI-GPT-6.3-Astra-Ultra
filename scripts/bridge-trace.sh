#!/usr/bin/env bash
# Load the same instrumented library from a C program and from a real JVM.
set -euo pipefail
cd "$(dirname "$0")/../mobile/bridge"
root="$PWD/target/llvm-cov-target"
library=$(find "$root/debug" -name libsitterlight.so -type f -print -quit)
test -n "$library"
lib=$(dirname "$library")
export LD_LIBRARY_PATH="$lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
export LLVM_PROFILE_FILE="$root/bridge-%p-%m.profraw"
cc -Wall -Wextra -Werror -Iinclude tests/client.c -L"$lib" -lsitterlight -o "$root/client"
"$root/client" < ../../fixtures/rowan.sitterlight
javac -d "$root" tests/BridgeCheck.java
java --enable-native-access=ALL-UNNAMED -ea -cp "$root" -Djava.library.path="$lib" studio.sitterlight.BridgeCheck ../../fixtures/rowan.sitterlight
