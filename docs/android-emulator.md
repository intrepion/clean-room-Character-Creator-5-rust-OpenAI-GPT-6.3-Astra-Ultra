# Android debug launch probe

The [Android workflow](../.github/workflows/android.yml) runs on a fresh GitHub-hosted Ubuntu 24.04 x86-64 runner. It uploads the tested debug APK before the launch step. A separate `android-emulator` artifact retains the probe evidence even when a later check fails. The emulator checks one x86-64 configuration. Physical-device behavior, ARM64 execution, signing for release and store distribution require separate verification.

## Reproduce the check

Use an isolated Linux x86-64 environment with Rust from `rust-toolchain.toml`, the Java and Node versions from the workflow, GNU coreutils, `file`, unzip and the preinstalled Android SDK. Set `ANDROID_HOME` to its root. The [mobile build instructions](mobile.md) list the pinned SDK, build tools and NDK. The SDK must already be licensed for the packages below. Leave emulator port 5554 free. Run from the checkout root.

```bash
bash mobile/android/build.sh
bash scripts/android-emulator.sh
```

The script requests the stable emulator and API 30 AOSP x86-64 image through the SDK's [sdkmanager](https://developer.android.com/tools/sdkmanager). It supplies no license answers. The Google [SDK repository](https://dl.google.com/android/repository/repository2-3.xml) and [AOSP image index](https://dl.google.com/android/repository/sys-img/android/sys-img2-3.xml) listed Emulator 37.3.10 and image revision 11 on 2026-12-21. Installation uses package names because these packages lack a revision selector. The probe checks both installed package identities and revisions in SDK Manager’s `package.xml` before launch. The [first hosted run](https://github.com/intrepion/clean-room-Character-Creator-5-rust-OpenAI-GPT-6.3-Astra-Ultra/actions/runs/50872092921) showed the bundled image’s `source.properties` still reported 10. The upstream index names `x86_64-30_r11.zip`. Review upstream changes before updating the pins. The [hosted image inventory](https://github.com/actions/runner-images/blob/main/images/ubuntu/Ubuntu2404-Readme.md) documents the existing SDK tools.

[avdmanager](https://developer.android.com/tools/avdmanager) creates a disposable Pixel 2 profile under an isolated AVD directory. The [SDK emulator executable](https://developer.android.com/studio/run/emulator-commandline) provides explicit port, snapshot and acceleration controls. Android now recommends its newer CLI. Review this choice when the runner changes SDK tools. The probe uses [SwiftShader](https://developer.android.com/studio/run/emulator-acceleration) and requires KVM. The [initial boot attempt](https://github.com/intrepion/clean-room-Character-Creator-5-rust-OpenAI-GPT-6.3-Astra-Ultra/actions/runs/50873176602) confirmed that Emulator 37.3.10 rejects unaccelerated boot. On a disposable [GitHub-hosted Linux runner](https://github.blog/changelog/2024-04-02-github-actions-hardware-accelerated-android-virtualization-now-available/), the workflow temporarily assigns the KVM device to the runner user if required and restores the previous owner on exit. The emulator and app run without sudo. For a local run, use an account that already has KVM access. Boot has a 15-minute deadline and the workflow bounds the full probe at 24 minutes. The script never changes device permissions or installs host services.

## Read the evidence

Each run creates a fresh directory under `target/android-emulator/`. The script directs [adb](https://developer.android.com/tools/adb) to `emulator-5554` and refuses an occupied serial. Check `install.txt` and `start.txt` for installation and the timed activity launch. After ten seconds, `foreground.txt` must report the resumed StudioActivity and `launch.png` must be a PNG. Inspect the image for the actual portrait and `logcat.txt` for the application's RGBA transfer report or a preview failure. A launch pass alone does not certify rendering quality.

The probe extracts the app's private `files/current.sitterlight` using the debug package's `run-as`. The shared headless reader replays that file and compares its fingerprint and controls with a fresh Untitled character. `replay.txt` and `expected.txt` should match. The app PID must stay unchanged through this check. Review `sdk.log`, `emulator.log`, `activities.txt` and `logcat.txt` if launch fails. A failure before boot can leave only partial evidence. Only synthetic first-launch work belongs in this artifact.
