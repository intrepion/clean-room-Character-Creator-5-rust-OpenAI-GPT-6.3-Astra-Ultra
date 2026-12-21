# The Sitterlight browser studio

## Build and run

Use Rust 1.100.1 via rustup, Node 26.15.1 LTS and npm 11.21.3. From the repository root on macOS, Linux or Windows PowerShell, run each line in turn.

```sh
cd web
rustup show active-toolchain
cargo install --locked --root target/tools --version 0.2.130 --bin wasm-bindgen wasm-bindgen-cli
npm ci
npm audit
npm run build
npm run preview
```

Open the printed loopback URL. Use a secure context such as localhost or HTTPS, because file URLs cannot provide this offline installation. On a fresh visit, open **Controls and shortcuts** to check for **Ready to open offline**. Chromium can then install the app through its browser menu. After disconnecting, reload from that same address or open the installed application.

The build script checks the CLI version and accepts a matching executable on PATH when the local copy is absent. The Rust crate and CLI must move together. Vite bundles the Wasm URL, page scripts, style and Inter font. The postbuild script creates the install icons, manifest, notices and service worker. The renderer tries WebGPU, then uses a fresh canvas for WebGL2. Without either backend, project editing and downloads still run in Wasm.

## Walkthrough

1. Open the project name above the portrait. Type **Ember** and choose **Create variation**.
2. On Face set Jaw width to −60, Cheekbones to 20 and Chin depth to 12. Use **Profile** and **Front**. Drag across a feature to adjust it and use Undo once to undo the entire drag. Shift slows the adjustment.
3. In Eyes choose Jade and set Brow height to −10. In Hair choose Crop and Copper. In Skin set Pigmentation to −18 and Age to 26. Set Shoulder width in Body to −38, then choose Wine in Clothing.
4. Press **F** to frame a portrait or **B** to frame the figure. Drag the background or Alt-drag anywhere to orbit. Use the wheel or pinch to zoom, middle-drag to pan or focus the canvas and use arrows. **Compare** previews the first variation from the current camera angle. From the first variation it previews the second, or the original base if there is only one. Press **C** to return.
5. Wait for **Saved locally**, download an editable project with **Save** and a static textured GLB with **Export**. Open a fresh project from the name menu and try the opposite controls. Reopen Ember from the folder icon. Reload offline and check its values.

The small search field searches across categories. The filter to its right isolates modified values. Individual slider double-clicks restore defaults. **Reset** restores the whole current category. A previous local save can be recovered as a separate copy from Open. The project codec checks size, version, ordered inputs and replay checkpoints before opening imports. The file picker always stages valid imports as new copies.

## Persistence and updates

Each edit requests an IndexedDB transaction that preserves the prior bytes, advances a revision and selects the active project together. A stale tab saves a separate project and shows a conflict message. Writes are serialized per tab. A rejected write keeps edits in memory and warns before leaving. Use **Save** to download before clearing browser data, changing origins or paths, or closing after a quota failure. Browser site data can be evicted. Active projects are scoped by origin and configured base path, separate from CacheStorage.

When a stored project needs a format upgrade, **Open project → Download pre-upgrade original** retrieves its exact original bytes. The archive stays in this browser with that project across edits, independently of **Recover previous save as a copy**. Use **Save** for the current version. Download both before clearing site data.

If a different local project fails to open, the editor checks that project’s previous save and original archive. Choose **Recover … as a copy** to open the first valid backup in a new slot. Both the failed project and the current project remain in the library.

The service worker precaches the local release, including Wasm, font, manifest, icons and notices. It activates after tabs using the previous worker close. Activation removes only retired caches for this scope. Test failures after an upgrade should be investigated with a project download in hand. Clearing all site data also deletes local projects.

## Checks and GitHub Pages

From `web/` after installing prerequisites, run the following.

```sh
cargo fmt --check
cargo clippy --locked --target wasm32-unknown-unknown --release -- -D warnings
npm run format:check
npx playwright install --with-deps chromium
npm run build
npm test
```

For an existing Chromium build, set `PLAYWRIGHT_CHROMIUM_EXECUTABLE_PATH` to its absolute path. Tests serve the production files on 127.0.0.1 port 4392. They include a real worker upgrade against an isolated loopback server, offline reload, keyboard, mouse, emulated touch, fallback rendering, multi-tab conflicts and independent downloads. Graphics tests use Chromium software backends. Desktop Chromium emulation does not establish mobile hardware compatibility.

Repeat both build and tests using the repository path. With a Bash shell in web, run

```bash
export BASE_PATH="/$(basename "$(git rev-parse --show-toplevel)")/"
npm run build
npm test
npm run preview
```

With PowerShell, run

```powershell
$env:BASE_PATH = "/" + (Split-Path -Leaf (git rev-parse --show-toplevel)) + "/"
npm run build
npm test
npm run preview
```

If your local checkout has a different name, use the GitHub repository name. Reset `BASE_PATH` to `/` for root hosting.

Choose **GitHub Actions** as the source in Settings → Pages. Restrict the github-pages environment to main. The [workflow](../.github/workflows/web.yml) gets the repository name from GitHub, tests both paths, uploads only the tested subpath dist on main and serializes deployments. A separate read-only job verifies the published startup and offline reload. To roll back, revert through a reviewed PR, retain compatible project readers and let the tested main build deploy. Confirm the new worker activates after closing previous tabs. Never upload user projects with release files.

## Sources, tools and costs

Verified 2026-12-21 against [Node releases](https://nodejs.org/dist/index.json), the [npm registry](https://registry.npmjs.org/astro/latest), the [Cargo registry](https://index.crates.io/wa/sm/wasm-bindgen), and each action's GitHub release tag and commit. The manifests and locks pin Astro 7.5.2, Playwright 1.66.1, TypeScript 7.1.2, wasm-bindgen 0.2.130 and wgpu 31.0.1. The css-what 8.1.0 build-tool override removes vulnerable selector parsing in Astro's SVGO chain. Revisit it when the upstream range includes a patched release. Check both hosting paths and rerun npm audit before removing it.

The portrait emblem and line icons are original SVG paths under the repository MIT license. Sharp rasterizes the emblem at build time. [Inter](https://fontsource.org/fonts/inter) variable Latin is locally bundled via Fontsource 5.3.2 under OFL-1.1, around 48 KiB. Other scripts and characters fall back to system fonts. The browser does not fetch external fonts. The help link serves the repository, Cargo and font notices generated alongside each distribution. The two GPU backends increase Wasm download and offline cache size. Interaction renders on demand and preview samples stay outside the undo log. The application currently uses English text. Screen reader, physical touch, installed-shell and additional browser testing remain separate from the Chromium checks.
