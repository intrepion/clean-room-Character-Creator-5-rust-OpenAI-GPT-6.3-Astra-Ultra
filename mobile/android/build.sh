#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
echo "621008afc4f5d59357fcf06ffa644dd5aade5e091bdc363742710445f73cdaf8  gradle/wrapper/gradle-wrapper.jar" | sha256sum --check
grep -Fx 'distributionSha256Sum=b2e9488498a2495d12f499d55c9a16fc48b1961ef051d384e13276e333de9f9b' gradle/wrapper/gradle-wrapper.properties
grep -Fx 'distributionUrl=https\://services.gradle.org/distributions/gradle-9.9.4-bin.zip' gradle/wrapper/gradle-wrapper.properties
: "${ANDROID_HOME:?Set ANDROID_HOME to the Android SDK root}"
ndk="$ANDROID_HOME/ndk/30.0.16248370/toolchains/llvm/prebuilt/linux-x86_64/bin"
test -x "$ndk/llvm-readelf"
test -d "$ANDROID_HOME/platforms/android-37.0"
test -d "$ANDROID_HOME/build-tools/37.0.0"
export CARGO_TARGET_DIR="$PWD/../bridge/target"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$ndk/aarch64-linux-android30-clang"
export CARGO_TARGET_X86_64_LINUX_ANDROID_LINKER="$ndk/x86_64-linux-android30-clang"
manifest=../bridge/Cargo.toml
cargo build --manifest-path "$manifest" --locked
build_abi() {
    local target="$1" abi="$2"
    rustup target add "$target"
    cargo fetch --manifest-path "$manifest" --locked --target "$target"
    cargo build --manifest-path "$manifest" --locked --target "$target"
    mkdir -p "app/src/main/jniLibs/$abi"
    cp "$CARGO_TARGET_DIR/$target/debug/libsitterlight.so" "app/src/main/jniLibs/$abi/"
    node ../../web/scripts/notices.mjs "$manifest" "$target" > "app/src/main/assets/rust-notices-$abi.txt"
}
build_abi aarch64-linux-android arm64-v8a
build_abi x86_64-linux-android x86_64
./gradlew --no-daemon :app:testDebugUnitTest :app:assembleDebug
apk=app/build/outputs/apk/debug/app-debug.apk
verify_abi() {
    local abi="$1" machine="$2" lib="app/build/$1.so"
    unzip -p "$apk" "lib/$abi/libsitterlight.so" > "$lib"
    "$ndk/llvm-readelf" -h "$lib" | grep -E "Machine:.*$machine"
    "$ndk/llvm-readelf" -Ws "$lib" | grep -F 'Java_studio_sitterlight_Bridge_requestV1'
    unzip -Z1 "$apk" | grep -Fx "assets/rust-notices-$abi.txt"
}
verify_abi arm64-v8a AArch64
verify_abi x86_64 'X86-64|x86-64'
unzip -Z1 "$apk" | grep -Fx assets/kotlin-notices.txt
