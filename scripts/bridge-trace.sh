#!/usr/bin/env bash
# Load the same instrumented library from a C program and from a real JVM.
set -euo pipefail
cd "$(dirname "$0")/../mobile/bridge"
root="$PWD/target/llvm-cov-target"
mapfile -t libraries < <(find "$root/debug" -name libsitterlight.so -type f)
mapfile -t tests < <(find "$root/debug" -name 'native-*' -type f -executable)
test "${#libraries[@]}" = 1 && test "${#tests[@]}" = 1 || {
  echo "Expected one instrumented library and one native test executable" >&2
  exit 1
}
library=${libraries[0]}
test -n "$library"
lib=$(dirname "$library")
export LD_LIBRARY_PATH="$lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
export LLVM_PROFILE_FILE="$root/bridge-%p-%m.profraw"
cc -Wall -Wextra -Werror -Iinclude tests/client.c -L"$lib" -lsitterlight -o "$root/client"
"$root/client" < ../../fixtures/rowan.sitterlight
javac -d "$root" tests/BridgeCheck.java
java --enable-native-access=ALL-UNNAMED -ea -cp "$root" -Djava.library.path="$lib" studio.sitterlight.BridgeCheck ../../fixtures/rowan.sitterlight
# Keep the shared library first. The unused test harness has duplicate
# unmangled C symbols and can otherwise shadow the actual externally called code.
host=$(rustc -vV | sed -n 's/^host: //p')
llvm="$(rustc --print sysroot)/lib/rustlib/$host/bin"
"$llvm/llvm-profdata" merge -sparse "$root"/bridge-*.profraw -o "$root/bridge.profdata"
# Include production code compiled by path from the native integration test.
# LLVM preserves tests/../src in those paths. The gate resolves them before matching.
"$llvm/llvm-cov" export "$library" -object "${tests[0]}" \
  -instr-profile "$root/bridge.profdata" -ignore-filename-regex='/tests/native[.]rs$' > "$1"
python3 - "$1" <<'PY'
import json
import sys
with open(sys.argv[1]) as report:
    data, = json.load(report)["data"]
required = {"sl_version", "sl_request_v1", "sl_free_v1", "Java_studio_sitterlight_Bridge_requestV1"}
executed = {f["name"] for f in data["functions"] if f["count"] > 0}
if required - executed:
    raise SystemExit(f"Unobserved native entry points {required - executed}")
PY
