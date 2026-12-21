# Sitterlight

An offline studio for shaping original 3D human characters. Adjust the silhouette, sculpt the face, inspect the result in clay, compare variations and export a textured GLB. The initial parametric figures are stylized. [Current limitations](docs/design.md) include the hair, garment seams and simplified anatomy.

![A human character edited in the Sitterlight studio](docs/evidence/Robin-front.png)

## Start creating

Try the [hosted studio](https://intrepion.github.io/clean-room-Character-Creator-5-rust-OpenAI-GPT-6.3-Astra-Ultra/). For local builds use [rustup](https://rustup.rs/) for the pinned Rust 1.100.1 toolchain. Run commands from this repository. A first build needs network access. After installation, the local workflow needs no account.

- **Windows** requires the Visual Studio C++ desktop workload and Windows SDK. In PowerShell set `$env:CARGO_TARGET_DIR = Join-Path $env:TEMP 'sl-target'` to avoid long linker paths. Remove this override before building the web client using `Remove-Item Env:CARGO_TARGET_DIR`.
- **macOS** requires the command line tools. Run `xcode-select --install` if missing.
- **Ubuntu Linux** needs a linker and a working Vulkan or OpenGL driver. On Ubuntu 24.04 run `sudo apt-get update && sudo apt-get install build-essential pkg-config libx11-6 libxkbcommon-x11-0 libwayland-client0 libvulkan1 mesa-vulkan-drivers`.

### Desktop

```sh
rustup show active-toolchain
cargo run --locked --manifest-path desktop/raw/Cargo.toml
```

Drag a feature, or adjust **Jaw width**. Press **B** to see the body, **F** for a portrait and **C** to compare. Try **Undo**, then save under a new name. Reopen the project and choose **Export GLB** for a static model. Cycle **Pose** to check expressions and arm movement. Choose the rigged export for editable joints and expression targets. Default files are in the Sitterlight directory under your home folder. [Desktop instructions](docs/desktop.md) cover keyboard navigation, recovery drafts, saved variations and build prerequisites.

To inspect a finished study, run the first command. The second command renders one verified view without the interface.

```sh
cargo run --locked --manifest-path desktop/raw/Cargo.toml -- fixtures/studies/Linden.sitterlight
cargo run --locked --manifest-path desktop/raw/Cargo.toml -- --render-only fixtures/rowan.sitterlight
```

### Native mobile clients

See [mobile setup and device testing](docs/mobile.md) for pinned toolchains, ABI ownership, file pickers, accessibility and the cost of transferring frames. The Android build uses Linux x86-64 with the Android SDK and JDK 21. Install the resulting debug APK on a connected test device or emulator. The [isolated Android launch test](docs/android-emulator.md) also checks the private draft against a native replay.

```sh
cargo test --locked --manifest-path mobile/bridge/Cargo.toml
bash mobile/android/build.sh
adb install -r mobile/android/app/build/outputs/apk/debug/app-debug.apk
```

On Apple silicon with Xcode and the iOS simulator runtime, use the following commands. The simulator script checks the launch and draft and saves a screenshot before deleting the temporary simulator.

```sh
bash mobile/ios/test.sh
bash mobile/ios/build.sh simulator
bash mobile/ios/simulator.sh
```

### Browser and offline installation

Install Node 26.15.1 LTS with npm 11.21.3. The Rust toolchain file selects the Wasm target. In a new terminal from the repository root, run these commands.

```sh
cd web
cargo install --locked --root target/tools --version 0.2.130 --bin wasm-bindgen wasm-bindgen-cli
npm ci
npm run build
npm run preview
```

Open the loopback URL shown in the terminal. Wait for **Ready to open offline** under help, then install through the browser menu. Projects autosave in the browser. Use **Save** for a portable editable copy, especially before clearing browser data. WebGPU is preferred with WebGL2 fallback. Project downloads and GLB export remain available without graphics. See [web setup and deployment](docs/web.md) for subpath builds, service worker upgrades, rollback and published checks.

### Optional private sync

Local editing and file export work with the service stopped. For manual revision exchange open the local web preview at `http://127.0.0.1:4321/`. Start the loopback server from a second terminal. Keep the token private and store it securely for subsequent sessions.

```sh
cargo test --locked --manifest-path server/Cargo.toml
cargo build --locked --manifest-path server/Cargo.toml --release
umask 077
mkdir -p "$HOME/.sitterlight"
token=$(server/target/release/sitterlight-server --new-token)
printf '%s\n' "$token"
SITTERLIGHT_CREDENTIALS="alice:$token" SITTERLIGHT_DB="$HOME/.sitterlight/vault.sqlite3" server/target/release/sitterlight-server
unset token
```

Click the project name and select **Private sync**. Enter a project ID and the token, then choose **Publish**. Use **History** to open an earlier revision as a separate copy. Stop the server with Ctrl+C. See [private sync](docs/service.md) for Windows PowerShell, conflict handling, coverage, the protocol, backups and private deployment. The hosted static editor does not include a server.

### Headless and file validation

```sh
cargo run --locked -p headless -- controls
cargo run --locked -p headless -- create study.sitterlight Rowan height=181 jaw=-16 iris=3
cargo run --locked -p headless -- validate study.sitterlight
cargo run --locked -p headless -- replay fixtures/studies/Eden.sitterlight
```

The create command refuses an existing destination. The [core guide](docs/core.md) covers recording, conflicts, recovery and migration. To inspect a GLB in another program, see the [acceptance walkthrough](docs/testing.md).

## Check a checkout

```sh
cargo fmt --all --check
cargo clippy --locked --all-targets --workspace -- -D warnings
cargo test --locked --workspace
cargo test --locked --manifest-path graphics/Cargo.toml
cargo test --locked --manifest-path desktop/raw/Cargo.toml
cargo test --locked --release -p storage --test stability -- --ignored
```

For a live graphics device or Mesa software Vulkan, run `cargo test --locked --manifest-path graphics/Cargo.toml --test render -- --ignored`. The [native test guide](docs/desktop.md) explains the isolated Xvfb walkthrough. For the web client, after building, run the following in `web/`.

```sh
npm audit
npx playwright install chromium
npm test
```

Linux developers can run the following in Bash at the root with Python 3, Node and rustup. The client coverage command needs a JDK, a C compiler and the [Linux graphical test prerequisites](docs/quality.md#client-coverage).

```sh
rustup toolchain install nightly-2026-12-18 --profile minimal --component llvm-tools-preview
cargo install --locked --version 0.9.4 cargo-llvm-cov --root target/tools
cargo install --locked --version 27.1.0 cargo-mutants --root target/tools
cargo install --locked --version 0.22.3 cargo-deny --root target/tools
bash scripts/coverage.sh
bash scripts/mutation.sh
bash scripts/audit.sh
bash scripts/test-clean.sh
python3 -B -m unittest discover -s scripts -p 'test_*.py'
bash server/coverage.sh
rustup component add llvm-tools-preview
xvfb-run -a -s '-screen 0 1440x960x24' bash scripts/client-coverage.sh
bash scripts/clean.sh
```

Cleanup defaults to a preview. Use `bash scripts/clean.sh --apply` for the listed build directories. It skips symlinked paths and detected projects. It preserves lockfiles, tools, test evidence, measurements and dependencies. Rebuild before previewing the site again.

## Measurements and unsigned packaging

Use Bash with a working local GPU for the complete suite. The release runner also starts an isolated loopback server. Each output directory must be new. For a small smoke run without graphics or networking, use the second command.

```sh
bash scripts/measure.sh results/run-a
bash scripts/measure.sh results/quick --smoke
bash scripts/measure.sh results/render --only render --samples 100
bash scripts/measure.sh results/drag --only full --samples 100
bash scripts/measure.sh results/server --only sync
```

For a comparison, switch to the other revision in a clean checkout, then run the commands below with the same hardware, backend and workload. Open the self-contained report using `xdg-open results/comparison/index.html` on Linux, `open results/comparison/index.html` on macOS or `Start-Process results/comparison/index.html` in PowerShell. The [measurement guide](docs/measurements.md) explains the locked commands, budgets, sample sizes, limitations and [measured slider optimization](results/drag-v1-comparison/index.html).

```sh
bash scripts/measure.sh results/run-b
bash scripts/measure.sh compare results/run-a results/run-b results/comparison
```

Use Python 3 and the pinned Node and Rust toolchains for an unsigned ZIP of the desktop executable and notices. On Windows use `py -3` in place of `python3`. [Release instructions](docs/release.md) cover verification, platform differences, artifact handling and rollback.

```sh
python3 -B scripts/package_desktop.py target/deliveries/sitterlight.zip
python3 -m zipfile -t target/deliveries/sitterlight.zip
```

## Project guide

[Design](docs/design.md) · [Glossary](GLOSSARY.md) · [Testing and screenshots](docs/testing.md) · [Decisions](docs/adr/) · [Provenance](docs/provenance.md) · [Quality](docs/quality.md) · [Contributor guide](AGENTS.md)

Deployment uses only the tested static web output from main. Publishing the site never publishes a user's local projects. Signing, store distribution and server hosting are separate operations. The repository is MIT licensed. Retain applicable font and library notices when distributing builds.
