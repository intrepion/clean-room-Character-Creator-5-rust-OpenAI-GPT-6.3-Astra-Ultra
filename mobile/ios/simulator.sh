#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export DEVELOPER_DIR="${DEVELOPER_DIR:-/Applications/Xcode_27.2.app/Contents/Developer}"
id="$(xcrun simctl create Sitterlight com.apple.CoreSimulator.SimDeviceType.iPhone-17 com.apple.CoreSimulator.SimRuntime.iOS-27-2)"
trap 'xcrun simctl shutdown "$id" || true; xcrun simctl delete "$id"' EXIT
xcrun simctl bootstatus "$id" -b
xcrun simctl install "$id" target/iphonesimulator/Sitterlight.app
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
sleep 5
kill -0 "$pid"
xcrun simctl io "$id" screenshot target/simulator.png
