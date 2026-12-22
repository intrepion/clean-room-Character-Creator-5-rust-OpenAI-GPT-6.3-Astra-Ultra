# Acceptance and verification

Use a fresh browser profile and a clean desktop project directory. The engine's own tests cannot substitute for a working application. Change the model through actual controls, retain independent evidence and check the saved project in another host. The [desktop](desktop.md) and [web](web.md) pages include exact commands and gestures.

## Strands and garment motion

The [five-character walkthrough](drape.md) records paired views, export sizes and camera settings. On 2026-12-22 the Linux ARM64 run passed 139 graphics tests including 19 actual frame tests on Mesa software Vulkan, the per-file coverage gate and 14 desktop tests. The head, body and rig reached all measured lines and branches. The [current floors](../scripts/graphics-floors.json) include partial coverage of export, renderer and view code. WGSL has image checks without source coverage.

The material test follows each fabric coordinate through Rest, Open arms and Reach for all three garments. A separate GPU test aligns the same patch of sleeve across a rotation, then compares local yarn contrast. Other tests cover hem lift, shared armhole vertices, hair width and outline, highlight separation, expression topology, nasal pore relief and crease contrast. Fresh and cached mesh bytes agree through changes to the jaw, body, hair, skin and pose.

The unsigned Linux ARM64 package ran through the Xvfb editor walkthrough using Mesa Vulkan. Edits, undo, comparison, orbit, save, relaunch and render-only replay completed with fingerprint `3fa9554a3a6ad146359baba12a706cf8b72b5b4823ceaa3b596c31fa532a326f`. Chromium opened the production build with WebGPU and separately with WebGL2. A local same-origin production upgrade from `a5d07f2` kept Gale's edited nose width at 75 and the identical 4,418-byte project on cold offline reopen. Handset performance and physical-device appearance remain unverified.

## Face and fabric

The [2026-12-22 study](surfaces.md) includes camera steps, unchanged files and independent validator results. The Linux ARM64 run passed 90 graphics tests including 12 GPU tests, the graphics coverage gate, 14 desktop tests and all 17 Chromium tests with the loopback server. The 512 × 512 pale-skin test retained a bright cheek with zero of the 4,860 sampled pixels clipped in red. The test allows a small tolerance across drivers.

An unsigned ARM64 package ran the desktop walkthrough under Xvfb and Mesa Vulkan. Editing, undo, comparison, orbit, save, restart and replay passed with fingerprint `3fa9554a3a6ad146359baba12a706cf8b72b5b4823ceaa3b596c31fa532a326f`. The browser study used software WebGPU and exercised WebGL2 separately. An upgrade from the previous production build at the same local origin preserved a 4,418-byte edited Gale project and nose width 75 on a cold offline reopen. These results do not establish performance on physical phones.

## Initial evidence · 2026-12-21

| Scenario | How to repeat | Observed result |
| --- | --- | --- |
| A · Distinct humans | Start twice. On one face reduce jaw width to −58 and add cheek definition. On another increase jaw width to 48 and broaden the nose. Vary height, build, eyes, outfit and hair. Compare in front, profile and clay. | [Eden](evidence/web-eden.png) and [Linden](evidence/web-linden-offline.png) are different meshes. The [full body](evidence/desktop-body.png) is editable. Visual realism remains below the target. |
| B · Correct an edit | Drag the jaw, undo, redo and inspect the profile. Reset a different group. | Desktop Xvfb captured the original pixels again after undo. Chromium checked that a skin reset retained a jaw edit and one drag produced one undo. |
| C · Variations | Create a copy, edit it and toggle Compare. | [Second desktop variation](evidence/desktop-compare-source.png). Xvfb matched the first character's pixels on comparison. Expression checks belong to the posing milestone. |
| D · Disconnected use | Save both projects, close the tabs, disable network access, reopen using the installed service worker and download each project again. Import a malformed copy. | Both documents were identical after reload. The headless CLI and desktop replay reproduced the browser fingerprints below. Desktop closed and reopened the saved file with matching viewport pixels. Invalid input left the current character editable. |
| E · Delivery | Export each active character while offline. Run the standalone validator. Open the GLB in a new Blender scene. | The two WebGPU downloads and a separate native export had zero validator errors or warnings. The [Blender job](https://github.com/intrepion/clean-room-Character-Creator-5-rust-OpenAI-GPT-6.3-Astra-Ultra/actions/runs/50863863732) independently imported generated 191 cm and 158 cm test models and decoded the packed images. The first model measured 1.9269 m including hair and the shaved model measured 1.5800 m. |

Evidence was captured on Linux ARM64 with Chromium software rendering and Xvfb with Mesa Vulkan. [Touch evidence](evidence/web-touch.png) is emulation. The Blender job ran on hosted Linux x86-64. These checks do not establish a performance ranking, visual equivalence with another editor, physical-device results or a production release.

## Reproduce the two authored studies

The following editable files were saved from the UI after 26 ordered actions each. The final outputs were saved again after offline reopening.

```sh
cargo run --locked -p headless -- replay fixtures/studies/Eden.sitterlight
cargo run --locked -p headless -- replay fixtures/studies/Linden.sitterlight
cargo run --locked --manifest-path desktop/raw/Cargo.toml -- --render-only fixtures/studies/Eden.sitterlight
cargo run --locked --manifest-path desktop/raw/Cargo.toml -- --render-only fixtures/studies/Linden.sitterlight
```

| Study | Expected fingerprint |
| --- | --- |
| Eden | `2926d3c8a3cbb92d88492d9cc929c6397bda532bc3040f44baed4dbe0433c2a4` |
| Linden | `12ba2505f1aa23ff2b3a36be2001f4afcbc7f0131d5f6e7e477dadf1846e24ae` |

For an interactive check, open either project, switch views, undo the last garment edit and save a separate copy. Export to an unused path. You can check the following test model with Blender 5.3.1 and the standalone validator. Use an empty directory for the GLB to avoid accidentally resolving adjacent resources.

```sh
npm ci --prefix scripts/interchange --ignore-scripts
cargo run --locked --manifest-path graphics/Cargo.toml --example inspect -- graphics/target/proof.glb height=191 jaw=-20 asymmetry=75
node scripts/interchange/check.mjs graphics/target/proof.glb
blender --background --factory-startup --offline-mode --python-exit-code 1 --python scripts/interchange/blender.py -- graphics/target/proof.glb 1.91
```

## Regression strategy

Run a failing behavioral test before changing a public operation. For a new control, test its range, invalid input, a real visual or material change, undo, saved replay and export. After changing topology, repeat the extreme combinations, silhouette and clothing inspection at front, rear and profile. Use real WebGPU and fallback WebGL2 in Chromium. Keep frame and replay checks distinct. Rerun upgrades and multi-tab edits after touching storage.

The [quality guide](quality.md) explains per-file floors, exclusions and audits. [Core](core.md) includes compatibility and checkpoint failure diagnostics. Cross-platform CI compiles and tests desktop code on Windows, macOS and Linux. Only Linux runs the graphical desktop harness. Performance, physical-device and visual realism claims require separate evidence.

## Movement and new facial controls · 2026-12-21

Start with a fresh studio. Increase Eye tilt, reduce Nose length and Brow depth and choose Bob and Jacket. Review [Robin in portrait](evidence/Robin-front.png) and [in Reach](evidence/Robin-reach.png). For a different result, increase nose length, lower the eye tilt, choose Coils and Crew and preview [Gale smiling](evidence/Gale-smile.png). To load the exact slider settings, open [Robin](../fixtures/studies/Robin.sitterlight) or [Gale](../fixtures/studies/Gale.sitterlight) and select the pose. The originals were created by editing a blank project in Chromium on Linux ARM64 through the real inspector and switching to WebGPU offline after closing each tab. The downloaded projects matched byte for byte before and after the offline restart. The native replay matched the browser for each.

| Study | Expected fingerprint |
| --- | --- |
| Robin | `8269e2af5011eea4a55e45a82b3448460cca49d2d1721904eabd604cf080f155` |
| Gale | `028309b609d8e5e138fa332d49b440fbeca046a6e10261d07c3ca9a47fa5dcfb` |

Both rigged downloads passed glTF Validator with no errors or warnings. To check joint and expression deformation in Blender, run the following from the repository root.

```sh
cargo run --locked --manifest-path graphics/Cargo.toml --example inspect -- graphics/target/figure-rig.glb height=174 hair=3 garment=2 lid_tilt=42 rigged=1
node scripts/interchange/check.mjs graphics/target/figure-rig.glb
blender --background --factory-startup --offline-mode --python-exit-code 1 --python scripts/interchange/blender.py -- graphics/target/figure-rig.glb 1.74
```

## Independent verification after integration

The [Blender 5.3.1 job](https://github.com/intrepion/clean-room-Character-Creator-5-rust-OpenAI-GPT-6.3-Astra-Ultra/actions/runs/50867671692/job/157005935508) imported the 174 cm rig as 159,181 vertices with a 1.7493 m crown including hair. The importer created a separate hidden Icosphere for rig editing. Scale checks use the colored, UV-mapped character. The Blink and Smile keys moved vertices by up to 7.1 and 7.8 mm, respectively, and reset to rest. Rotating UpperArm.L moved the sleeve by 264.7 mm.

The packaged Linux ARM64 executable at `6cfa414` passed the X11 smoke test after ZIP extraction. The offline replay of Robin and Gale reproduced their recorded fingerprints. The [debug APK](https://github.com/intrepion/clean-room-Character-Creator-5-rust-OpenAI-GPT-6.3-Astra-Ultra/actions/runs/50867710752) compiled for ARM64 and x86-64 and included both Rust libraries and their notices. No Android device or emulator run is implied. Hosted artifacts expire according to GitHub retention settings.

The combined browser and loopback suite exercised 17 tests in local Chromium. The new checks cover pausing the Wasm response, retaining original project bytes through two edits after migration, restoring an inactive damaged slot to a separate copy, retrying after a lost response, server conflicts and token clearing. For a local repeat use the [server guide](service.md).

## Portrait detail

After checking a profile and a front portrait in the same light, we reshaped the outer ear, its recessed bowl, lip contour, shoulders and zipper. Hair now affects falloff over the forehead. Compare [Gale in profile](evidence/Gale-profile.png), [Gale smiling](evidence/Gale-smile.png) and [Robin in the front view](evidence/Robin-front.png). These images came from Chromium with the production Wasm editor. Repeating the original input sequences and offline saves gave identical project bytes. Both new rigged GLBs again returned zero validator errors and warnings.

The shape tests measure ear depth and the recessed canal on both sides. They check the hairline against the shaved version of the same face, distinguish the crop from the bob at the nape and check the jacket fastener at three sizes. The head and body modules now exercise all measured runtime lines and branches. Other graphics code has separate lower measured floors. This remains a stylized figure. Check the ears, hairline and collar in profile before using an export.

The earlier performance comparison concerns the optimization at the revisions stated there. Artistic changes intentionally affect the mesh and rendered pixels. Re-establish timing baselines with matching inputs and outputs for future optimization work.

## Verify the variation in the saved project

In the [Linux X11 run for b1ddb53](https://github.com/intrepion/clean-room-Character-Creator-5-rust-OpenAI-GPT-6.3-Astra-Ultra/actions/runs/50885722857/job/157068698961), a debug session changed the original character after the scripted input missed New variation. Compare still showed the previous appearance and the screenshot check passed. The packaged release in the same job recorded the intended second character.

The window check now captures the naming dialog and requires the six saved commands in order. These are a jaw edit, Undo, Redo, creation of Aspen, a new jaw edit and a skin edit. The expected final fingerprint is `3fa9554a3a6ad146359baba12a706cf8b72b5b4823ceaa3b596c31fa532a326f`. The replay must reproduce it. When a check fails, inspect the first different command alongside the screenshots before assuming a renderer or replay fault.

## Matched studies and rapid edits

The [Milestone 2 comparison](portraits.md) covers portraits, full-body poses, offline reopening and rigged exports. On 2026-12-22, 50 graphics tests including five rendered-frame tests, 14 desktop controls tests and 17 Chromium tests passed locally. The desktop harness now waits for the expected viewport changes during undo, resumption, framing and comparison. A separate regression test presses the Skin tab and its second slider before any redraw. It verifies the jaw remains unchanged.
