# Provenance and tools

The repository's [MIT license](../LICENSE) covers the original Sitterlight work. Keep its notice with copies. Preserve all applicable third-party terms when packaging a build. The authoring date for this initial inventory is 2026-12-21.

| Work | Source and authoring tools | Distribution |
| --- | --- | --- |
| Anatomical forms, garment sections, hands, facial detail and hair | Original Sitterlight work authored in Rust by Codex for this repository. See graphics/src/body.rs and head.rs | MIT |
| Material palettes, procedural surface grain, view transforms and lighting | Original Rust, WGSL and deterministic PNG generation in graphics/src | MIT |
| Interface text, layout, line art, mark and icon generation | Original Rust, Astro, SVG and TypeScript in the desktop and web clients | MIT |
| Character studies and evidence | Original edits in Sitterlight with Chromium and the native executable, captured via Playwright and X11 | MIT for original work, font licenses below |
| Desktop type | Adwaita Sans, bundled under desktop/raw/fonts | SIL Open Font License, retain accompanying license |
| Web type | Inter Variable from @fontsource-variable/inter | SIL Open Font License, retain web notices |
| Validator and Blender | Independent testing tools. No model data imported from either | Development tools only |

No reference application code, characters, textures, meshes, formulas, extracted data or binaries entered the build. Research references are catalogued separately.

## Tool selection

Checked the [stable channel](https://static.rust-lang.org/dist/channel-rust-stable.toml) and [Rust release](https://blog.rust-lang.org/2026/11/27/Rust-1.100.1/) for Rust 1.100.1 and [Node LTS](https://nodejs.org/en/blog/release/v26.15.1) for Node 26.15.1 with npm 11.21.3. Stable Rust also supplies the Wasm target. Only coverage uses nightly-2026-12-18 for branch instrumentation.

Checked published [Rust registry](https://index.crates.io/) metadata for wgpu 31.0.1, winit 0.30.13, wasm-bindgen 0.2.130, glam 0.34.4, png 0.18.1, bytemuck 1.25.2, serde 1.0.230, serde_json 1.0.157 and pollster 1.0.3. The direct versions and resolved transitive checksums live in the corresponding manifests and lockfiles. Use the matching wasm-bindgen CLI. Winit prereleases were excluded. The production TypeScript dependency graph is locked in web/package-lock.json.

The [npm validator](https://www.npmjs.com/package/gltf-validator) is pinned to 2.0.0-dev.3.10, the published npm release, for independent testing only. Blender 5.3.1's Linux download is pinned to its [published digest](https://download.blender.org/release/Blender5.3/blender-5.3.1.sha256). GitHub workflow actions reference release commit IDs. Verify the corresponding upstream versions and licenses again when updating lockfiles.

Generate Rust notices after building for each actual platform. For a local desktop build with Node installed, run the following at the repository root.

```sh
node web/scripts/notices.mjs desktop/raw/Cargo.toml "$(rustc -vV | sed -n 's/^host: //p')" > desktop/raw/target/notices.txt
```

Keep the root license, generated notices and font license beside the native executable. The static build generates its own notices. License discovery and coverage limitations are documented with the component checks.

## Milestone 2 update · 2026-12-22

The anatomical revisions, hair guides, strand distributions, garment panels, rig weights and shaders are original Rust and WGSL work under this repository’s MIT license. The [comparison images](portraits.md) come from Playwright driving the local production editor with existing project fixtures. Chromium laid out the paired screenshots and Sharp encoded the crops as JPEGs. No new external assets or dependencies were introduced.
