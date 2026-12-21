# Sitterlight on mobile

Both apps edit the same local study as desktop and web. They use native controls, native system document pickers and the shared Rust renderer. They do not require an account, service or network. Choose a local folder in the picker for an offline copy. A cloud provider selected by the user can require a connection.

## Try a study

1. Open the app. Start on the portrait or choose **Files → New study**. Tap the value beside **Jaw width**, enter `-16` and apply. Drag a second slider, pause to preview and release. Undo should reverse just that drag. Redo should restore it.
2. Drag the preview sideways. Swipe across the toolbar for Profile, zoom and recenter controls. Try Clay and a different light. Use the pose button initially labeled Rest to try Smile and Open arms. Pose, camera and material preview selections stay outside the project.
3. Tap the current name, rename the variation Rowan, then add a variation named Vale. Choose Bob or Coils under Hair and Jacket under Clothing. Set height to 181 under Body. Switch between Rowan and Vale. Reset one group and undo it.
4. Choose **Files → Save a copy**. Keep the `.sitterlight` extension. Export both GLBs into new files. The static file carries the clothed character at rest. The rigged version adds a skin and two facial targets. See [movement and visual limits](design.md). The project retains the editable history.
5. Close and reopen offline. The latest local draft should return. Open the copy to compare. Try a damaged copy and confirm the current character remains editable. Use **Restore previous save** to recover the preceding local version when available. To check an exported study independently, run `cargo run --locked -p headless -- validate /path/to/Study.sitterlight`.

If the private working file becomes unreadable, startup attempts to validate its predecessor. A recovered draft stays in memory until you save a separate copy. The unreadable original and the recovery file are preserved.

The app keeps one working project. Each committed edit, variation change or open saves to a private `current.sitterlight`. The shared writer validates the last observed fingerprint, stages a replacement and keeps one `.bak` recovery copy. Opening a document imports validated bytes without writing to the selected source. Retain separate named copies before switching studies. If a save fails, the app marks the draft unsaved, keeps it in memory and blocks new/open until the conflict is resolved. Use Save a copy before quitting. System deletion of app data, uninstall and process termination can discard private or unsaved work. External document providers control replacement, permissions and durability for copies. See [file semantics](core.md).

## Verify the bridge

Run from the repository root with Rust 1.100.1, a C compiler, JDK 21 and Vulkan or Metal. The C/JNI shell probe targets Linux. On Ubuntu use the Mesa Vulkan ICD if no GPU is available.

```sh
cargo fmt --manifest-path mobile/bridge/Cargo.toml --all --check
cargo clippy --manifest-path mobile/bridge/Cargo.toml --locked --all-targets -- -D warnings
cargo test --manifest-path mobile/bridge/Cargo.toml --locked
# Optional software driver selection on Ubuntu
export VK_DRIVER_FILES="$(find /usr/share/vulkan/icd.d -name 'lvp_icd*.json' -print -quit)"
test -f "$VK_DRIVER_FILES"
cargo test --manifest-path mobile/bridge/Cargo.toml --locked -- --include-ignored --nocapture
bash mobile/bridge/tests/run.sh
```

The Rust, C, JVM and Swift probes use [Rowan](../fixtures/rowan.sitterlight) and its expected [replay fingerprint](core.md). A different digest, malformed native packet, stale overwrite, missing RGBA row or unexpected GLB header fails the corresponding probe.

## Android

Use an x86-64 Linux build host, rustup, Node 26.15.1, Temurin 21.0.13.1+2, Android command-line tools and an SDK in `ANDROID_HOME`. Accept the SDK licenses from Google for your environment. Install the pinned SDK components and run the complete native package check.

```sh
"$ANDROID_HOME/cmdline-tools/latest/bin/sdkmanager" 'platforms;android-37.0' 'build-tools;37.0.0' 'ndk;30.0.16248370' 'platform-tools'
bash mobile/android/build.sh
"$ANDROID_HOME/platform-tools/adb" install -r mobile/android/app/build/outputs/apk/debug/app-debug.apk
"$ANDROID_HOME/platform-tools/adb" shell am start -n studio.sitterlight/.StudioActivity
"$ANDROID_HOME/platform-tools/adb" logcat -s Sitterlight
```

The script checks the wrapper JAR and distribution hash, builds the host JNI library, cross-links ARM64 and x86-64 libraries at API level 30, runs JVM unit tests, assembles the debug APK and checks its ELF machine IDs, JNI symbol and notices. The APK targets API 37 and runs on API 30 or later. A debug key is used for local development. The Android workflow retains the debug APK. Installing and testing on a connected device or emulator is a separate step.

For a JVM-only check on a Linux SDK host run the commands below. Android uses the Gradle plugin's bundled Kotlin support. Review `mobile/android/app/gradle.lockfile` after intentional dependency changes with `./gradlew :app:dependencies --write-locks` in the Android directory.

```sh
cargo build --manifest-path mobile/bridge/Cargo.toml --locked
(cd mobile/android && ./gradlew --no-daemon :app:testDebugUnitTest)
```

## iOS

On an Apple silicon Mac install Xcode 26.6 (17F113), the iOS 26.5 runtime, rustup and Node 26.15.1. The build scripts target iOS 17 and later. They invoke the selected Xcode compiler directly. No provisioning profile is required for Simulator.

```sh
export DEVELOPER_DIR=/Applications/Xcode_26.6.app/Contents/Developer
bash mobile/ios/test.sh
bash mobile/ios/build.sh simulator
bash mobile/ios/simulator.sh
# Optional unsigned ARM64 device bundle for subsequent signing
bash mobile/ios/build.sh device
```

The Swift host probe also runs with Swift 6.4.4 on Linux. Pass `--render` to exercise GPU transfer on a host with a working adapter. The simulator script creates a temporary iPhone 17, installs the app, launches it, checks for the first private draft and a live process, captures `mobile/ios/target/simulator.png`, then shuts down and deletes only that temporary device. The app writes preview and initialization diagnostics only for this simulator probe. The test requires a 1 MiB rendered frame. It fails on an unavailable preview or missing diagnostic. The workflow retains the screenshot. Inspect the image and perform the interaction walkthrough separately. For manual testing install `mobile/ios/target/iphonesimulator/Sitterlight.app` with `xcrun simctl install booted mobile/ios/target/iphonesimulator/Sitterlight.app`. Device signing, distribution, entitlements and store publication remain separate.

## Boundary and ownership

The [C header](../mobile/bridge/include/sitterlight.h) and [JNI entry](../mobile/bridge/src/ffi.rs) provide a synchronous, stateless version 1 protocol. The app passes an immutable encoded project of up to 2 MiB and a UTF-8 JSON operation of up to 4,096 bytes. Requests are trusted app instructions. Never accept a store path or operation from an imported project. All project bytes are untrusted and verified against the shared versioned recording before use.

| Operation | Result |
| --- | --- |
| `new` with empty project bytes | Fresh document |
| `normalize` | Validated, upgraded editable document |
| `view` | JSON with name, fingerprint, ordered controls, values, options, poses, variations, current index and undo/redo availability |
| `apply` with a `command` | New document after one edit, reset, fork, rename, select, undo or redo |
| `store` with local `path` and optional previous fingerprint `expected` | Saved fingerprint. Omitting the prior value requires a new destination |
| `render` with `width` and `height` in 1–1024 | Tightly packed opaque RGBA8 rows from the top left. Optional camera fields are yaw and pitch in radians, zoom, body, clay, light, preview index and a temporary drag value |
| `export` with optional `rigged` | Binary GLB of the active rest character |

Call `sl_version()` before `sl_request_v1`. The C caller owns both input allocations until the call returns. Null is permitted only for a zero-length project. A returned `SlBuffer` has status 0 for success or 1 for UTF-8 error text. Copy the bytes then pass the entire unchanged result to `sl_free_v1` exactly once, including on errors. Do not release the pointer with a system allocator. The C boundary validates size and nullability before the two borrowed slices and catches Rust unwinding. It cannot validate arbitrary non-null addresses. JNI uses `studio.sitterlight.Bridge.requestV1` and byte arrays with a one-byte status prefix. JNI references stay within the current call and JVM owns the returned array. The Rust JNI wrapper converts boundary errors to Java exceptions. Breaking layout or packet changes require new symbols and a version check.

SwiftUI and the Android activity serialize document changes on their UI threads. Import reads at most 2 MiB plus an overflow check before replacing any live state. Preview work borrows an immutable project snapshot on a serial Swift actor or Android handler thread. Requests coalesce after 85 ms, with cancellation or generation checks dropping obsolete results. No idle render loop runs. A simulator run ended with SIGABRT after creating its draft and before reporting preview pixels. A local Swift probe on a 256 KiB calling stack also crashed, including during runs without rendering. These observations alone do not establish that both failures had the same cause. iOS now checks for a Metal device, and the bridge runs each operation on a joined thread with an 8 MiB stack so it does not rely on a host callback's stack. Each snapshot currently initializes a wgpu device, renders offscreen and reads back the pixels. Swift copies the Rust buffer to Data, then creates a CGImage. Android copies the JNI packet into a byte array and into a Bitmap. This adds latency and memory traffic. Preview failure leaves editing and file operations available. Large exports and synchronous draft saves can delay the UI. Use platform accessibility tools to verify focus, gesture alternatives, dynamic text and screen reader announcements on actual devices.

## Evidence and pins

Local checks on 2026-12-21 used Linux ARM64, Rust 1.100.1 and Mesa software Vulkan. Eight bridge integration tests passed, including unaligned row transfer. The real C and JNI probes passed. The Swift host test exercised replay, editing, GLB, validation, save conflicts and recovery. Both Kotlin JUnit tests passed against the actual JNI library with Temurin 27.0.1.1+4 and standalone Kotlin 2.5.0. The Activity type-checked with Android 17 Robolectric stubs. SwiftUI syntax parsed on Linux. Rust checked both Android targets and both iOS targets. Gradle resolved the locked JVM graph and the wrapper hashes matched. The host lacks an x86-64 Android NDK and Xcode. These checks provide no device, APK assembly, SwiftUI type-check, Simulator launch or distribution evidence. Consult the hosted workflows separately.

One diagnostic transfer of 512 × 512 pixels (1,048,576 bytes) took 177.10 ms through Java JNI and 171.43 ms through Swift on this host. The calls included device setup, rendering, readback and FFI transfer in debug builds. They used different edited states. The samples cannot rank platforms or establish performance thresholds. Mobile diagnostics record transfer time in the application console. Physical GPU timing, sustained responsiveness, energy and native-view compositing costs remain unmeasured.

Version and source checks on 2026-12-21 used the following upstream records.

- [Gradle](https://services.gradle.org/versions/current) 9.9.4 and its [wrapper digest](https://services.gradle.org/distributions/gradle-9.9.4-wrapper.jar.sha256). The unmodified generated launchers and JAR carry Gradle's Apache 2.0 terms.
- [Android Gradle plugin](https://developer.android.com/build/releases/gradle-plugin) 9.5.3, [Android NDK](https://developer.android.com/ndk/downloads) r30 and [hosted SDK inventory](https://github.com/actions/runner-images/blob/main/images/ubuntu/Ubuntu2404-Readme.md). The API 37.0 platform and 37.0.0 build tools are pinned. SDK tools are developer prerequisites.
- [Temurin 21.0.13.1+2](https://github.com/adoptium/temurin21-binaries/releases/tag/jdk-21.0.13.1%2B2) uses the [setup-java v6.3.0 patch and build notation](https://github.com/actions/setup-java/blob/v6.3.0/src/distributions/temurin/installer.ts) `21.0.13+1.2`. [Apple SDK and Xcode selection](https://github.com/actions/runner-images/blob/main/images/macos/macos-26-arm64-Readme.md) pins Xcode 26.6 and the iOS 26.5 SDK. The Xcode 27.2 toolchain passed Swift tests and compiled the app. The [hosted iOS 27.2 run](https://github.com/intrepion/clean-room-Character-Creator-5-rust-OpenAI-GPT-6.3-Astra-Ultra/actions/runs/50867264101) took over three minutes to install and launch after boot, then the process exited before the draft check. CI now uses macOS 26 and waits through the first boot load spike before launching. Reassess when the [upstream runner regression](https://github.com/actions/runner-images/issues/15553) has been resolved.
- The [JNI crate](https://crates.io/crates/jni/0.22.5) supports MIT or Apache 2.0. Each mobile package includes target-specific Rust notices from the [locked dependency generator](../web/scripts/notices.mjs). The Android app also includes Apache 2.0 notices for [Kotlin standard library 2.2.10](https://repo.maven.apache.org/maven2/org/jetbrains/kotlin/kotlin-stdlib/2.2.10/kotlin-stdlib-2.2.10.pom) and [JetBrains annotations](https://repo.maven.apache.org/maven2/org/jetbrains/annotations/13.0/annotations-13.0.pom). [JUnit 4](https://repo.maven.apache.org/maven2/junit/junit/4.13.2/junit-4.13.2.pom) (EPL 1.0) and [JSON-Java](https://repo.maven.apache.org/maven2/org/json/json/20261213/json-20261213.pom) (public domain) are test-only. Original app code, layout and text use the repository MIT license. Fonts and system icons come from native platforms at runtime. See [provenance](provenance.md).

## Simulator rendering constraint

The [iOS 26.5 launch trace](https://github.com/intrepion/clean-room-Character-Creator-5-rust-OpenAI-GPT-6.3-Astra-Ultra/actions/runs/50871664746/job/157019861629) showed Metal terminating the app in `MTLSimDevice newIndirectCommandBufferWithDescriptor` after a successful project save. In the pinned [wgpu-hal 31.0.1 Metal backend](https://docs.rs/crate/wgpu-hal/31.0.1/source/src/metal/mod.rs), strict WebGPU compliance disables that optional probe during device creation. Use this flag only for iOS Simulator snapshots. The app needs only direct draws. Retain the same Metal renderer and pixel checks. Recheck the constraint with each wgpu or Simulator upgrade.

The [strict feature test](https://github.com/intrepion/clean-room-Character-Creator-5-rust-OpenAI-GPT-6.3-Astra-Ultra/actions/runs/50875734265/job/157033998253) saved the document and reported no compatible adapter on the hosted iPhone 17 Simulator. Only on iOS Simulator, a missing adapter after the strict request selects a software preview. It projects the shared posed mesh using the same camera, depth tests triangles and shades vertex colors. Its lighting and material approximation differ from the GPU shader. The Simulator still has to deliver a full image and the saved file has to replay to the expected fingerprint. Physical devices keep the normal wgpu path. Remove this fallback once a compatible hosted runtime reliably supports the same adapter.

## Android launch evidence

The [hosted API 30 emulator run](https://github.com/intrepion/clean-room-Character-Creator-5-rust-OpenAI-GPT-6.3-Astra-Ultra/actions/runs/50874029177/job/157028079763) installed and started the x86-64 APK. The [captured window](evidence/android-launch.png) shows the loaded portrait. The system reported a cold launch of 1,512 ms. The debug build logged a 1,048,576-byte transfer taking 1,276 ms including software rendering. The process stayed alive and the saved file replayed to the same Untitled fingerprint as the native CLI. These single emulator samples give no physical-device performance estimate. See [reproduction instructions](android-emulator.md).
