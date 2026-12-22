# Sitterlight on the desktop

Start at the repository root after installing Rust through rustup. The repository selects Rust 1.100.1. The first locked build fetches dependencies. Editing, reopening and GLB export work without network access.

## Build and start

**Linux.** Install a C linker, X11 or Wayland, a graphics driver and a Vulkan loader. On Ubuntu 24.04 the following packages also support the software rendering checks.

```sh
sudo apt-get update
sudo apt-get install build-essential pkg-config libx11-6 libxkbcommon-x11-0 libwayland-client0 libvulkan1 mesa-vulkan-drivers xvfb xauth xdotool imagemagick
cargo build --locked --manifest-path desktop/raw/Cargo.toml
cargo run --locked --manifest-path desktop/raw/Cargo.toml
```

**macOS.** Install the Xcode command line tools and use the system Metal driver.

```sh
xcode-select --install
cargo build --locked --manifest-path desktop/raw/Cargo.toml
cargo run --locked --manifest-path desktop/raw/Cargo.toml
```

**Windows.** Install the Visual Studio C++ desktop workload with MSVC and Windows SDK. Use a short directory in PowerShell for generated artifacts. Deep checkout paths combined with Cargo's generated paths can exceed the MSVC linker's path limit.

```powershell
$env:CARGO_TARGET_DIR = Join-Path $env:TEMP 'sl-target'
cargo build --locked --manifest-path desktop/raw/Cargo.toml
cargo run --locked --manifest-path desktop/raw/Cargo.toml
```

Open the shared fixture in the editor or render the verified final character in a one-frame window without the overlay.

```sh
cargo run --locked --manifest-path desktop/raw/Cargo.toml -- fixtures/rowan.sitterlight
cargo run --locked --manifest-path desktop/raw/Cargo.toml -- --render-only fixtures/rowan.sitterlight
```

The second command validates and replays the ordered project in storage before requesting a window and printing the final fingerprint. Its expected value is `500b9782582dd9fa7e39bde664f463166676df8f27315ca485571d9379dce87e`. The [headless tool](core.md) checks a replay without graphics. Make a copy of a fixture before saving changes.

## Walkthrough

1. Start without arguments. Drag **Jaw width** right to change the lower face. Choose **Profile** and drag **Chin depth**. Use **Undo**, **Redo**, and the small circular arrow beside a value to recover. The top **Reset** restores just the selected group. **Edited** lists changed controls across groups.
2. Click a number to enter an exact value. Choose **Body** to adjust height in centimetres and shoulder width. Use **Hair**, **Skin**, **Eyes** and **Clothing** for style and material choices. Select **Portrait** and cycle the top-left light. **Clay** isolates geometry and **Ortho** removes perspective.
3. Click the title **Untitled** and name the current variation Rowan. Choose **New variation**, enter Aspen, then change pigmentation and jaw width. **Compare** toggles the copied baseline at the same camera and lighting. The variant counter cycles the project's independent variations and refreshes the comparison baseline with the previously displayed character.
4. Choose **Save**, enter an unused project name and press Enter. Close the application and reopen offline. Choose **Open** and select the saved file. The dialog lists up to five recent local projects or recovery drafts. You can also type a path or drop a project onto the window.
5. Choose **Export GLB** and enter a fresh file name. The static figure contains geometry, vertex colors and a texture. Studio lighting, clay mode and editable history stay out of this file. Keep the `.sitterlight` project to continue editing.

## Input

| Gesture | Result |
| --- | --- |
| Drag horizontally on the figure | Select and adjust an anatomical feature in one undo operation |
| Drag empty space or right-drag | Orbit the camera |
| Middle-drag | Pan |
| Wheel over the model or + and − | Zoom |
| Wheel over the inspector, Page Up, Page Down, Prev or Next | Browse controls |
| F, B, C | Frame portrait, frame body, toggle comparison |
| Tab, Shift+Tab, Enter or Space | Focus and activate a control |
| Arrow keys on a slider | Adjust by one, or ten with Shift |
| Ctrl+F, Ctrl+Z, Ctrl+Shift+Z | Search, undo, redo |
| Ctrl+N, Ctrl+O, Ctrl+S, Ctrl+Shift+S, Ctrl+E, Ctrl+Q | New, open, save, save as, export, quit |
| Ctrl+plus or Ctrl+minus | Change UI scale within window limits |
| Escape | Cancel an unfinished edit, dismiss a dialog or leave comparison |

Command works as the shortcut modifier on macOS. A single touch follows the left pointer path. The editor scales logical coordinates with DPI and available space. Focus rings and AccessKit nodes use the same rectangles as pointer input. Camera changes are immediate and idle windows do not animate. The initial interface is in English. Complex script shaping, full text selection, clipboard editing, multitouch gestures and platform screen-reader sessions still require work or verification.

## Local files and recovery

The default project folder is `Sitterlight` in your home directory. Set `SITTERLIGHT_HOME` to choose another directory. Opening a path on the command line starts in that file's parent folder. Relative file names use the project folder shown in the prompt. Type an absolute path to use a different location.

Completed edits are checkpointed into a session-specific `Draft-*.sitterlight` in that folder. The editor retains drafts after a successful manual save. Choose **Open** to restore one, then save under a new name. Each manual replacement also keeps the previous version at `<file>.bak`. A lock sidecar coordinates writes. Changing a file in another window makes the older writer offer a separate copy. A damaged document fails before the active project changes. If checkpointing fails, keep the window open and use Save As in a writable location. GLB exports require an unused path.

## Reproduce checks

```sh
cargo fmt --manifest-path desktop/raw/Cargo.toml --all --check
cargo clippy --locked --manifest-path desktop/raw/Cargo.toml --all-targets -- -D warnings
cargo test --locked --manifest-path desktop/raw/Cargo.toml --all-targets
```

On Linux, run the interaction test in a **private X server**. It injects keyboard and pointer events, creates a temporary project, verifies the output and compares the rendered subject after undo, restart and comparison.

```sh
cd desktop/raw
cargo build --locked
export VK_DRIVER_FILES="$(find /usr/share/vulkan/icd.d -name 'lvp_icd*.json' -print -quit)"
test -f "$VK_DRIVER_FILES"
WGPU_BACKEND=vulkan SITTERLIGHT_TRACE=1 xvfb-run -a -s '-screen 0 1440x960x24' timeout 120 bash tests/smoke.sh
```

Inspect `desktop/raw/target/evidence/` for PNGs, the saved variation, replay fingerprint and upload counters. The CI artifact is named `desktop-frames-and-replay`. The local Linux ARM64 run on 2026-12-21 used Xvfb, Mesa software Vulkan and a 1280 × 800 window. In that run, the initial UI draw submitted 37,440 instance bytes and 8,383 glyph bytes. The next unchanged UI draw submitted 37,440 instance bytes and no glyphs. These are upload counts from a debug run. GPU performance and physical-device measurements remain unverified.

## Implementation and provenance

The editor uses one winit window, one shared wgpu device and one presentation surface. After the content renderer, a single instanced draw in the final pass loads the existing color target. The overlay needs no scene copies or readbacks. The glyph atlas uses one 2048 × 2048 R8 texture (4 MiB), with new masks uploaded as needed. Fontdue provides glyph metrics and masks only. Rust code owns geometry, paths, labels, hit tests, keyboard focus, model commands and dialog behavior. The original copper profile emblem and category icons are coordinate paths in `desktop/raw/src/layout.rs`, distributed under the project MIT license.

Direct versions were checked against the [Cargo registry index](https://index.crates.io/config.json) on 2026-12-21. The desktop lockfile records transitive versions and checksums. Preserve these dependencies' license and attribution files with packaged builds.

| Dependency | Purpose and costs | License options |
| --- | --- | --- |
| winit 0.30.13 | Windowing and native events, platform dependencies | Apache-2.0 |
| wgpu 31.0.1 | Shared GPU backend, driver and shader compilation costs | MIT or Apache-2.0 |
| fontdue 0.9.5 | CPU font parsing and rasterization on cache misses | MIT, Apache-2.0 or Zlib |
| accesskit 0.25.2, accesskit_winit 0.34.3 | Native accessibility bridge including Linux D-Bus dependencies | MIT or Apache-2.0 for accesskit, Apache-2.0 for the winit adapter |
| bytemuck 1.25.2 | Typed instance uploads, derive macro at build time | MIT, Apache-2.0 or Zlib |
| pollster 1.0.3 | Wait for graphics initialization at startup | MIT or Apache-2.0 |
| tempfile 3.27.0 | Isolated file tests and storage staging | MIT or Apache-2.0 |

The bundled [Adwaita Sans](https://gitlab.gnome.org/GNOME/adwaita-fonts) font is unmodified from Arch Linux ARM `adwaita-fonts 51.0-2`. The 879,796-byte font has SHA-256 `8381c33b9a44f066f2b99dba3d416a2342891e28c956a35dfd8d16ee2987e6d4`. Its authors, copyright notices and SIL OFL 1.1 terms are in [fonts/OFL.txt](../desktop/raw/fonts/OFL.txt). Include that file in every desktop distribution.
