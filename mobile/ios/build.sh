#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export DEVELOPER_DIR="${DEVELOPER_DIR:-/Applications/Xcode_26.6.app/Contents/Developer}"
xcodebuild -version | grep -Fx "Xcode 26.6"
xcodebuild -version | grep -Fx "Build version 17F113"
case "${1:-simulator}" in
    simulator) target=aarch64-apple-ios-sim; sdk=iphonesimulator; triple=arm64-apple-ios17.0-simulator ;;
    device) target=aarch64-apple-ios; sdk=iphoneos; triple=arm64-apple-ios17.0 ;;
    *) echo 'Use simulator or device' >&2; exit 2 ;;
esac
test "$(xcrun --sdk "$sdk" --show-sdk-version)" = 26.5
rustup target add "$target"
export IPHONEOS_DEPLOYMENT_TARGET=17.0
export CARGO_TARGET_DIR="$PWD/../bridge/target"
cargo fetch --manifest-path ../bridge/Cargo.toml --locked --target "$target"
cargo build --manifest-path ../bridge/Cargo.toml --locked --target "$target"
app=target/$sdk/Sitterlight.app
mkdir -p "$app"
plutil -lint Info.plist
cp Info.plist "$app/"
node ../../web/scripts/notices.mjs ../bridge/Cargo.toml "$target" > "$app/notices.txt"
xcrun --sdk "$sdk" swiftc -parse-as-library -swift-version 5 \
    -target "$triple" -sdk "$(xcrun --sdk "$sdk" --show-sdk-path)" \
    -I ../bridge/include Bridge.swift Sitterlight.swift \
    "$CARGO_TARGET_DIR/$target/debug/libsitterlight.a" \
    -framework UIKit -framework Metal -framework QuartzCore -framework CoreGraphics \
    -framework Foundation -framework CoreFoundation -framework Security -lc++ \
    -o "$app/Sitterlight"
file "$app/Sitterlight"
