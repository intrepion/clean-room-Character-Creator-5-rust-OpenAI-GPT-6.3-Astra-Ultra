# Local projects and replay

The Rust workspace has three packages. `engine` accepts ordered commands and contains all control ranges. `storage` decodes bounded documents and offers native file operations. `headless` exposes the same rules from the terminal without linking a GPU or window system.

## Try a character from the terminal

Run these commands at the repository root. Choose an unused destination for the create step. The commands work in a POSIX shell and PowerShell with Rust installed through rustup.

```sh
cargo run --locked -p headless -- controls
cargo run --locked -p headless -- scenario Rowan height=181 jaw=-16 iris=3
cargo run --locked -p headless -- create study.sitterlight Rowan height=181 jaw=-16 iris=3
cargo run --locked -p headless -- validate study.sitterlight
cargo run --locked -p headless -- replay fixtures/rowan.sitterlight
cargo run --locked -p headless -- validate fixtures/legacy/portrait-v0.sitterlight
```

The scenario, create, validate and replay commands for the first study should all print the following output.

```text
500b9782582dd9fa7e39bde664f463166676df8f27315ca485571d9379dce87e Rowan
height=181
jaw=-16
iris=3
```

The CLI prints nondefault settings for the active variation. Creating a project always refuses to overwrite an existing file. Both validation and replay reconstruct the state from the recording. Invalid input returns a failure exit code. A change to the first recorded value in an otherwise valid copy should report the first affected checkpoint. In the fixture this is checkpoint 2 because the name changed first.

## Editing and compatibility

The engine executes one command on demand. Model values are signed 16-bit integers. Height is in whole centimeters. Continuous shape and material controls use normalized units from −100 through 100. Palette and style choices use zero-based indices. Hosts should keep transient changes on a cloned character while dragging and commit the final validated integer with one edit. Camera, lighting, navigation and cached geometry remain outside the document.

Each variation owns its character and 64 reversible changes, including region resets. Editing after undo clears only the active variation's redo stack. A fork copies the visible character with empty history. Forking, renaming and switching the active variation are recorded but do not consume modeling undo entries. At most 16 variations can be stored. Names must be distinct, 1–64 UTF-8 bytes, with no leading or trailing whitespace and no control characters. Comparisons use exact UTF-8 bytes.

A `.sitterlight` file is a UTF-8 JSON document capped at 2 MiB. New writes use format 2, rules 2 and log 1. The earlier 1/1/1 tuple is accepted. Each initial character contains either 28 values with four implied zeroes or all 32 values. New writes include all 32. The recording includes a starting state, its checkpoint and ordered command/checkpoint pairs. At every 512th committed change the engine rolls the recording into a new starting state including all variation histories. This bounds replay work. Older commands outside the snapshot are no longer individually available. Keep separate project copies if a complete sequence of intermediate versions is important.

The decoder checks every stored control, structural limits, commands, checkpoints and the final fingerprint before returning a project. It never mutates the open character. The synthetic pre-release format 0 fixture exercises migration of a name and up to 256 ordered edits. Migration only constructs an in-memory project. Save it to a new filename. Unsupported formats are rejected.

### Fingerprint byte order

The SHA-256 digest is printed in lowercase hexadecimal. Feed these fields in order without padding.

1. ASCII `Sitterlight`, a zero byte and an encoding byte. Use `01` and the original 28 fields if every character including history uses a hairstyle from 0 to 2 and has zero for the last four controls. Otherwise use `02` and all 32 fields throughout. This preserves pre-upgrade checkpoints.
2. Active variation index and variation count, each one byte.
3. Each variation in insertion order. Write the one-byte name length in bytes, UTF-8 name, one-byte undo count and one-byte redo count.
4. Within that variation, write its current character, then the undo stack and then the redo stack, each from bottom to top. Encode each character in [CONTROLS declaration order](../crates/engine/src/lib.rs) using signed little-endian 16-bit values.

The digest includes undo and redo because losing those edits is a divergence. It excludes the command envelope and the host's presentation state. It detects differences and provides no proof of authorship.

## Saving and recovery

For an older project, the desktop editor requests a new filename. The original remains byte-for-byte intact. For a native save supply `None` for a fresh file or the last loaded or saved fingerprint for a replacement. On replacement the writer takes an advisory lock on a persistent `.lock` sidecar and checks the current revision. It stages and syncs same-directory temporary files, replaces the `.bak` recovery file first, then atomically replaces the project. The recovery file stores the prior document and identifies its successor. The next save refuses an unrelated backup. Cooperating writers must use the same path. Directory metadata durability across sudden power loss is filesystem dependent. Avoid editing through symbolic links or in a directory controlled by another user.

If a write fails, keep the unsaved project open and save to an unused filename. If the main file cannot be read, validate its recovery copy, for example with `cargo run --locked -p headless -- validate study.sitterlight.bak`. Open the recovery document with the shared decoder and save it separately. Never remove the lock file while a writer is active. Browser hosts use the same in-memory document bytes and provide their own durable storage and conflict detection.

## Verification and coverage

```sh
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo build --locked --target wasm32-unknown-unknown -p engine -p storage
```

For the Linux coverage gate use Python 3, Bash and the pinned instrumentation tools. Keep the production build on the repository's stable Rust.

```sh
rustup toolchain install nightly-2026-12-18 --profile minimal --component llvm-tools-preview
cargo install --locked --version 0.9.4 cargo-llvm-cov --root target/tools
bash scripts/coverage.sh
```

The script exercises the gate against synthetic failures and writes `target/reports/core.json`. The GitHub workflow retains this report. Compare raw counts to [the per-file floors](../scripts/core-floors.json) as exact fractions. A missing source, unexpected source, duplicate report, zero count or lower fraction fails the job. Raise floors with measured improvements. Review any new zero-branch file explicitly before admitting it.

Initial Linux ARM64 measurements on 2026-12-21 used the locked workspace with branch instrumentation. LLVM reported 451 of 461 lines and 104 of 104 branches covered. The ten lines in the constant control constructor are evaluated at compile time and remain in the denominator. Runtime tests exercise both endpoints and invalid values for every declared control. Review the floor when the registry or instrumentation changes. All five handwritten production source files are included. The root gate excludes test harnesses, dependencies, generated derive code and separately built client workspaces. Other platforms have no coverage measurement here.

## Sources and licenses

Version checks on 2026-12-21 used the official [Rust stable manifest](https://static.rust-lang.org/dist/channel-rust-stable.toml), [dated nightly manifest](https://static.rust-lang.org/dist/2026-12-18/channel-rust-nightly.toml), [crates.io index](https://index.crates.io/config.json), and GitHub tag refs for [checkout](https://github.com/actions/checkout/releases/tag/v7.0.1) and [upload-artifact](https://github.com/actions/upload-artifact/releases/tag/v7.0.2). The nightly is isolated to experimental branch coverage with cargo-llvm-cov 0.9.4.

Serde 1.0.230 and serde_json 1.0.157 encode documents. RustCrypto sha2 0.11.3 computes fingerprints. tempfile 3.27.0 provides same-directory staging on native hosts. Each direct dependency offers MIT or Apache-2.0. The root lockfile pins transitive sources and checksums. Use `cargo metadata --locked --format-version 1` to inventory declared licenses and upstream repositories. Retain corresponding copyright and license notices when packaging, including Unicode-3.0 for unicode-ident where applicable. Both fixtures were created for this project using original parameter choices. They use the repository MIT license.
