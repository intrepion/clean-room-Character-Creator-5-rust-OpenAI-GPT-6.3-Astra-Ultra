#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export DEVELOPER_DIR="${DEVELOPER_DIR:-/Applications/Xcode_26.6.app/Contents/Developer}"
id="$(xcrun simctl create Sitterlight com.apple.CoreSimulator.SimDeviceType.iPhone-17 com.apple.CoreSimulator.SimRuntime.iOS-26-5)"
cleanup() {
    local result=$?
    set +e
    if [[ "$result" != 0 && "${GITHUB_ACTIONS:-}" == true ]]; then
        if [[ -n "${container:-}" ]]; then cat "$container/Documents/stage.txt"; fi
        xcrun simctl io "$id" screenshot target/simulator.png
        xcrun simctl spawn "$id" log show --style compact --last 3m \
          --predicate 'process == "Sitterlight"' | tail -100
        for report in "$HOME"/Library/Logs/DiagnosticReports/Sitterlight-*.ips; do
            if [[ -f "$report" ]]; then
                grep -Ei '"(exception|termination|reason|asi)"' "$report" | cut -c1-600 | head -12
            fi
        done
    fi
    xcrun simctl shutdown "$id"
    xcrun simctl delete "$id"
    exit "$result"
}
trap cleanup EXIT
echo "Booting iPhone 17 with iOS 26.5"
xcrun simctl bootstatus "$id" -b
echo "Installing Sitterlight"
xcrun simctl install "$id" target/iphonesimulator/Sitterlight.app
# Wait out the initial simulator migration spike on constrained hosted machines.
# Never retry a terminated app or skip the draft check.
if [[ "${GITHUB_ACTIONS:-}" == true ]]; then
    for tick in {1..40}; do
        load="$(sysctl -n vm.loadavg | awk '{print int($2)}')"
        echo "One-minute load $load"
        if (( load <= 100 )); then break; fi
        sleep 12
    done
fi
echo "Launching and checking local save"
export SIMCTL_CHILD_SITTERLIGHT_PROBE=1
export SIMCTL_CHILD_RUST_BACKTRACE=1
launch="$(xcrun simctl launch "$id" studio.sitterlight)"
echo "$launch"
pid="${launch##* }"
container="$(xcrun simctl get_app_container "$id" studio.sitterlight data)"
for attempt in {1..60}; do
    kill -0 "$pid"
    if test -s "$container/Documents/current.sitterlight"; then break; fi
    sleep 1
done
test -s "$container/Documents/current.sitterlight"
probe="$container/Documents/preview.txt"
for attempt in {1..60}; do
    kill -0 "$pid"
    if test -s "$probe"; then break; fi
    sleep 1
done
cat "$probe"
grep -q '^Rendered 1048576 bytes' "$probe"
if [[ -f "$container/Documents/preview-path.txt" ]]; then
    cat "$container/Documents/preview-path.txt"
fi
# Check a copy of the actual private draft, independently of Swift.
cp "$container/Documents/current.sitterlight" target/current.sitterlight
cargo run --manifest-path ../../Cargo.toml --quiet --locked -p headless -- replay target/current.sitterlight | tee target/replay.txt
cargo run --manifest-path ../../Cargo.toml --quiet --locked -p headless -- scenario Untitled > target/expected.txt
diff -u target/expected.txt target/replay.txt
sleep 3
kill -0 "$pid"
xcrun simctl io "$id" screenshot target/simulator.png
