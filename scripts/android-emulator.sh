#!/usr/bin/env bash
# Disposable Android launch check. Never target a connected device by default.
set -euo pipefail
cd "$(dirname "$0")/.."
: "${ANDROID_HOME:?Set ANDROID_HOME to the preinstalled Android SDK}"
apk=mobile/android/app/build/outputs/apk/debug/app-debug.apk
test -s "$apk"
mkdir -p target/android-emulator
out=$(mktemp -d target/android-emulator/run.XXXXXXXX)
echo "Launch evidence in $out"
image='system-images;android-30;default;x86_64'
tools="$ANDROID_HOME/cmdline-tools/latest/bin"
emulator="$ANDROID_HOME/emulator/emulator"
adb="$ANDROID_HOME/platform-tools/adb"
# Use only licenses already present on this host. Fail on package drift.
"$tools/sdkmanager" --channel=0 emulator "$image" </dev/null 2>&1 | tee "$out/sdk.log"
# SDK Manager records the installed revision in package.xml. In the API 30
# archive the older source.properties value is still 10 even for package 11.
python3 - "$ANDROID_HOME" <<'PY' | tee -a "$out/sdk.log"
from pathlib import Path
import sys
import xml.etree.ElementTree as ET

for name, expected in [("emulator", (37, 3, 10)), ("system-images;android-30;default;x86_64", (11, 0, 0))]:
    package = Path(sys.argv[1], *name.split(";"), "package.xml")
    local = ET.parse(package).find("{*}localPackage")
    if local is None or local.get("path") != name:
        raise SystemExit(f"Unexpected package at {package}")
    revision = local.find("{*}revision")
    actual = tuple(int(revision.findtext("{*}" + part, "0")) for part in ("major", "minor", "micro"))
    print(name, "installed", actual, "expected", expected)
    if actual != expected or revision.find("{*}preview") is not None:
        raise SystemExit(f"Review new SDK revision for {name}")
PY

serial=emulator-5554
package=studio.sitterlight
device() { timeout 90 "$adb" -s "$serial" "$@"; }
devices=$("$adb" devices)
if grep -q "^$serial[[:space:]]" <<<"$devices"; then
    echo "$serial already in use" >&2
    exit 1
fi
ANDROID_AVD_HOME=$(mktemp -d)
export ANDROID_AVD_HOME
pid=
cleanup() {
    set +e
    if [[ -n "$pid" ]]; then
        timeout 15 "$adb" -s "$serial" logcat -d -t 1500 > "$out/logcat.txt" 2>&1
        timeout 15 "$adb" -s "$serial" shell dumpsys activity activities > "$out/activities.txt" 2>&1
        kill "$pid" 2>/dev/null
        wait "$pid"
    fi
    rm -rf -- "$ANDROID_AVD_HOME"
}
trap cleanup EXIT
printf 'no\n' | "$tools/avdmanager" create avd --name sitterlight --package "$image" --device pixel_2
if [[ ! -r /dev/kvm || ! -w /dev/kvm ]]; then
    echo "The emulator user needs read/write access to KVM on this host." >&2
    exit 1
fi
"$emulator" -accel-check | tee -a "$out/sdk.log"
"$emulator" -avd sitterlight -port 5554 -accel on -gpu swiftshader -no-window \
    -no-audio -no-boot-anim -no-snapshot -no-metrics > "$out/emulator.log" 2>&1 &
pid=$!
deadline=$((SECONDS + 900))
until [[ $(timeout 10 "$adb" -s "$serial" shell getprop sys.boot_completed 2>/dev/null | tr -d '\r') == 1 ]]; do
    if ! kill -0 "$pid" 2>/dev/null || (( SECONDS >= deadline )); then
        tail -80 "$out/emulator.log" >&2
        exit 1
    fi
    sleep 4
done
device shell input keyevent 82
device install "$apk" | tee "$out/install.txt"
grep -q 'Success' "$out/install.txt"
device shell am start -W -n "$package/.StudioActivity" | tee "$out/start.txt"
grep -q 'Status: ok' "$out/start.txt"
app_pid=$(device shell pidof -s "$package")
test -n "$app_pid"
sleep 10
device exec-out screencap -p > "$out/launch.png"
file "$out/launch.png" | grep 'PNG image data'
device shell dumpsys activity activities > "$out/foreground.txt"
grep -iE 'ResumedActivity.*studio\.sitterlight/.*StudioActivity' "$out/foreground.txt"
device exec-out run-as "$package" cat files/current.sitterlight > "$out/current.sitterlight"
cargo run --quiet --locked -p headless -- replay "$out/current.sitterlight" | tee "$out/replay.txt"
cargo run --quiet --locked -p headless -- scenario Untitled > "$out/expected.txt"
diff -u "$out/expected.txt" "$out/replay.txt"
test "$(device shell pidof -s "$package")" = "$app_pid"
echo "StudioActivity survived with PID $app_pid" | tee -a "$out/start.txt"
