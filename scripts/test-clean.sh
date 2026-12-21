#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
scratch=$(mktemp -d)
trap 'rm -rf -- "$scratch"' EXIT
mkdir -p "$scratch/project"/{scripts,desktop/raw,research/target/release,web/dist,web/target/debug,target/reports,results/run-a} "$scratch/outside/debug"
cp scripts/clean.sh "$scratch/project/scripts/"
cd "$scratch/project"
touch research/Cargo.lock research/target/release/output Cargo.toml Cargo.lock web/dist/index.html web/target/debug/ephemeral target/reports/a.json results/run-a/data.json ../outside/debug/keep
ln -s "$scratch/outside" desktop/raw/target
bash scripts/clean.sh
test -f web/dist/index.html
bash scripts/clean.sh --apply
test -f Cargo.lock && test -f target/reports/a.json && test -f ../outside/debug/keep
test -L desktop/raw/target
test ! -d web/dist
test ! -e web/target/debug/ephemeral
test -f results/run-a/data.json
test ! -e research/target/release/output
test -f research/Cargo.lock
mkdir -p web/dist
touch web/dist/project.sitterlight
bash scripts/clean.sh --apply
test -f web/dist/project.sitterlight
mkdir -p server/target/{debug,release} mobile/bridge/target/{debug,aarch64-linux-android/release} mobile/android/app/build mobile/ios/target/iphonesimulator
touch server/target/debug/private.sqlite3 server/target/release/test mobile/bridge/target/debug/keep.glb mobile/bridge/target/aarch64-linux-android/release/output mobile/android/app/build/debug.apk mobile/ios/target/iphonesimulator/output
bash scripts/clean.sh --apply
test -f server/target/debug/private.sqlite3
test -f mobile/bridge/target/debug/keep.glb
test ! -f server/target/release/test
test ! -f mobile/bridge/target/aarch64-linux-android/release/output
test ! -f mobile/android/app/build/debug.apk
test ! -f mobile/ios/target/iphonesimulator/output
