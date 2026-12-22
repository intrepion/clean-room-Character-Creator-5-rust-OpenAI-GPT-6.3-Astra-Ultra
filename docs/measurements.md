# Reproducing Sitterlight measurements

Use a clean checkout, the pinned Rust tools and a trusted machine. The runner builds in release mode with the independent [research lockfile](../research/Cargo.lock). Cargo needs a populated cache for offline builds. Use Bash from the repository root. The default suite builds the editor libraries, runs the workloads, then measures independent command-line builds. A test run can take several minutes. Each output directory must be new. Relative destinations are rooted at the checkout.

```sh
bash scripts/measure.sh results/run-a
bash scripts/measure.sh results/quick --smoke
bash scripts/measure.sh results/with-gpu --studio-smoke
bash scripts/measure.sh results/edit-a --only edit --samples 100
bash scripts/measure.sh results/render-a --only render --samples 100
bash scripts/measure.sh results/drag-a --only full --samples 100
bash scripts/measure.sh results/build-a --only build
bash scripts/measure.sh results/loopback-a --only sync
```

Open `results/run-a/index.html` in a browser, including offline. On macOS run `open results/run-a/index.html`, on desktop Linux run `xdg-open results/run-a/index.html`, and in PowerShell run `Start-Process results/run-a/index.html`. Pick a workload to inspect per-round durations, stutters and process counters. Expand the metadata to inspect hardware, tools, configuration, source inventory and missing capabilities. The document embeds data and a small original viewer. It loads no external scripts, fonts, images or analytics. Each run writes a machine-readable `summary.json` and the underlying `raw.json`.

## Workload version 1

All operations use [Rowan](../fixtures/rowan.sitterlight). The fixture digest, version and final canonical project fingerprints travel with the raw data. Bump the workload version when changing the input sequence, timing boundaries, output checks or interpretation of fields. Never compare two changed workloads under the same version.

| Selector | One timed observation | Output check |
| --- | --- | --- |
| `edit`, `command` | The same 32 jaw values through direct edits and typed command dispatch. The reported unit is one edit. | Equal project fingerprints |
| `extended`, `limits` | 1,024 edits with bounded undo, or 128 edits after filling the 16 variations and 64 undo slots | Stable final fingerprints |
| `replay`, `encode` | Validate and replay the fixture, or serialize the working project | Decode after encoding and compare fingerprints |
| `save`, `load` | Replace a pre-existing study with backup and conflict detection, or load a locally saved study | Read-back fingerprint and saved file length |
| `startup`, `idle` | Launch another runner process and replay, or observe a 20 ms parked thread | Check child output. Idle is a control for process overhead. |
| `mesh`, `export` | Generate the original anatomy or package a binary glTF | Geometry buffer sizes and GLB digest |
| `input` | Hit-test the visible desktop jaw track, press, drag to 20% and release | Jaw −60 and the same fingerprint as the rendered edit |
| `render` | Draw the unchanged model through the shared scene pipeline with warm geometry, excluding UI | Same document as replay |
| `full` | Drag, commit, run desktop layout, upload overlay data, update geometry and finish the GPU frame | Input parity, UI and glyph upload counts |
| `resize` | Recreate offscreen color and depth targets at 1024 × 700 and draw the resized editor | Same document as replay |
| `first-frame` | Open a new adapter, device, pipelines and atlas, render the first studio frame and wait for completion | Document check and uploaded bytes |
| `build` | One private copy of the tracked root manifests, sources and fixtures. Run clean release CLI build, append a comment to its private source, rebuild with Cargo incremental compilation enabled, then run release workspace tests. | Replay the fixture with the resulting binary after each step. Record its bytes. |
| `sync` | Four simultaneous private clients each publish and read one project through the actual Connect/JSON endpoint. One observation is this entire eight-request batch including thread creation. | Compare the accepted revision, document and fingerprints. Count HTTP request and response bytes including headers. |

The wrapper includes sync in the full run when the optional server workspace exists. The loopback test launches a fresh service per observation on a kernel-assigned 127.0.0.1 port. It ignores configured credentials and database paths. Each process generates its own short-lived token and uses a scratch SQLite database. Startup, migrations, token generation and process shutdown are outside the timed interval. A direct connection avoids external proxies. The client uses connection-delimited HTTP/1.0, omits TLS on this local endpoint, requests no redirects and bounds reply size. The trusted binary override `SITTERLIGHT_BENCH_SERVER` may point to another locally built Sitterlight release for integration tests. Only the binary digest goes into the report. Keep this override unset for comparable checkout measurements.

The renderer uses the same Rust desktop controls and raw wgpu content and overlay paths as the app. It uses one reusable offscreen target at 1280 × 800 with multisampled scene attachments and a cached key-light depth map, no presentation, VSync, readback or screenshot pass. The timed interval includes GPU completion. A setup frame restores the same warm scene before each render, drag or resize. No OS event delivery or display scanout is measured. Driver caches may survive a fresh device. Use [desktop evidence](desktop.md) and independent GLB checks for visible correctness. Unsupported adapters produce an availability reason in a mixed run. A requested graphics-only measurement fails explicitly.

## Sampling and comparison

Regular runs use two untimed warm-ups and 20 measured rounds. Choose 2 through 1,000 with `--samples`. Build observations use at most three measured cycles, each with a new target directory and source copy. Smoke uses one warm-up and three observations and skips builds. Hosted smoke is CPU-only. `--studio-smoke` includes the optional graphics path. Each non-build round rotates the starting workload. Fresh project and scratch data prevent one trial's edits and backups from becoming another's starting point. Warm caches, OS scheduling and thermal effects still couple samples.

The runner reports elapsed nanoseconds per operation, arithmetic mean, median, sample variance in ns² and a two-sided 95% confidence interval for the mean. It uses conservative rounded Student t critical values from the [NIST table](https://www.itl.nist.gov/div898/handbook/eda/section3/eda3672.htm) with degrees of freedom rounded down after ten. A wide interval or negative lower endpoint signals substantial uncertainty. The nearest-rank p95, p99 and p99.9 require at least 20, 100 and 1,000 observations respectively. The viewer's throughput is the inverse mean. A stutter is a measured scene, interaction or resize frame over 33⅓ ms.

Run the same command on each revision, using fresh destinations. For example, collect the first command on a baseline checkout, switch to the candidate revision after saving unrelated work, then run the second and third commands. Both revisions must support the same workload.

```sh
bash scripts/measure.sh results/rev-a --only full --samples 100
bash scripts/measure.sh results/rev-b --only full --samples 100
bash scripts/measure.sh compare results/rev-a results/rev-b results/comparison
```

Use equal numbers of baseline-first and candidate-first trials on the same machine. Keep the display configuration, power source, storage type for temporary files, compiler flags, background load and driver settings constant. Repeat clean processes after thermal recovery. The comparator reads bounded raw files, recomputes statistics and reports the change in median as a percentage of the baseline. It requires identified clean revisions, matching recorded environment and run class, input digest, warm-ups, ordering, operation counts, state fingerprints and exported GLB digests. Git status excludes `results/` so retaining the first trial allows another clean measurement. Git revisions may be SHA-1 or SHA-256. Input validation does not establish the authenticity of a report.

Use the following provisional design budgets for a controlled hardware run at the specified resolution. Target p95 below 16.67 ms for warm scene drawing, 33.33 ms for a complete edit frame, 5 ms for desktop input processing, 100 ms for a local save and 1 s for an export. These are design targets. Establish regression thresholds only after independent repeated controlled baseline trials. Investigate persistent misses with profiling in separate runs before changing execution strategy. Keep the same fingerprints, fixture outputs and acceptance checks after optimization.

## Evidence and limits

The [retained local smoke](../results/2026-12-21-studio-smoke/index.html) includes [raw observations](../results/2026-12-21-studio-smoke/raw.json) and a [summary](../results/2026-12-21-studio-smoke/summary.json) from revision `14f0f9a`. It exercised 17 workloads with three observations each on an Apple M1 Pro running Linux ARM64 with Mesa OpenGL. All three full interactive frames exceeded 33⅓ ms in that run. Other builds were running concurrently. The run establishes that the harness and controls operated, and cannot establish a stable performance baseline. The service adapter was added later.

Linux counters include process CPU ticks, end-of-observation RSS in KiB and kernel-reported physical read and write bytes. A zero can reflect the clock resolution or memory-backed storage. These counters exclude child processes and can include instrumentation overhead outside the wall timer. The network counter excludes TCP framing. The project inventory records the root dependency tree when cached, runner and CLI sizes, tracked handwritten lines by extension, generated Cargo and npm lockfile lines, approximate Rust function count, largest Rust file and last Git change size. These are limited complexity and maintenance indicators. They exclude untracked generated bindings. Inspect environment flags and Git status for private paths before sharing results.

Unavailable metrics include separate GPU timestamp queries, allocator events, energy consumption, linker-only time, user maintenance hours, WAN latency and real display input-to-photon latency. Process counters and power-source detection may be absent on non-Linux hosts. The current editor is bounded to 16 variations per project. Collection-scale testing belongs to a library feature if one is introduced. Separate hardware from software renderers, hosted runs from local runs and coverage or profiling from release performance. The wrapper refuses recognized instrumentation flags. Record any additional hardware, binary or scheduler controls outside the generated report.

## Verification and cleanup

```sh
cargo test --locked --manifest-path research/Cargo.toml
cargo test --locked --manifest-path research/Cargo.toml --test runner -- --ignored
cargo test --locked --manifest-path research/Cargo.toml --features studio --test studio -- --ignored
bash scripts/test-measure.sh
bash scripts/test-clean.sh
bash scripts/coverage.sh
bash scripts/clean.sh
bash scripts/clean.sh --apply
```

When the service workspace is present, build and test the private loopback adapter on Linux or macOS.

```sh
cargo build --locked --release --manifest-path server/Cargo.toml
SITTERLIGHT_BENCH_SERVER="$PWD/server/target/release/sitterlight-server" \
  cargo test --locked --manifest-path research/Cargo.toml --features sync --test sync -- --ignored
```

The [coverage script](../scripts/coverage.sh) uses the [isolated nightly tools](core.md#verification-and-coverage). The default-feature runner has [independent per-file line and branch floors](../scripts/research-floors.json). Missing source files or measurements fail the gate. The host floor allows Linux runners without power-supply and scaling-governor files. Review that allowance when host probes or CI hardware change. The feature-gated `studio.rs` and `sync.rs` adapters need external GPU or process capabilities and have separate integration tests. Their coverage is unmeasured. The embedded HTML template, generated artifacts, tests and shell scripts are outside LLVM's Rust source scope. The scheduled hosted smoke retains raw reports separately from local evidence. Cleanup previews known generated directories first, then removes only the listed build outputs on `--apply`. It preserves this repository's retained results, lockfiles and project files.

## Reducing the cost of a facial edit

On 2026-12-21, the 32-control build spent most of its interactive frame rebuilding the model. Each skull ring recomputed the same cross section 208 times. Eleven rows of each eyelid also repeated the same corneal contact calculations. The change reuses those values within one mesh build. It preserves sampling density, triangle order, normal calculation, floating-point precision and the state model. No data survives between edits.

| Local release observation | Before, `f81f8ce` | After, `b8b877e` | Median change |
| --- | ---: | ---: | ---: |
| Jaw drag through completed frame, 50 observations | [18.13 ms](../results/drag-v1-before-full/summary.json) | [15.65 ms](../results/drag-v1-after-full/summary.json) | −13.7% |
| Rebuild Rowan geometry, 50 observations | [16.72 ms](../results/drag-v1-before-mesh/summary.json) | [13.87 ms](../results/drag-v1-after-mesh/summary.json) | −17.0% |

The [interactive comparison](../results/drag-v1-comparison/index.html) shows per-round observations. A second check alternated saved release binaries in two balanced blocks, before/after/after/before and after/before/before/after. All four pairs favored reuse. Across the [eight fresh processes](../results/drag-v1-evidence/balanced-runs.json) with 30 frames each, the original medians ranged from 16.87 to 17.54 ms and the revised medians from 14.92 to 15.69 ms. Each binary's SHA-256 identifies its source revision in the supplemental file because the working checkout stayed on the candidate. The primary comparison used clean checkouts at both actual revisions.

These observations used CPUs 2–5 on the same Linux ARM64 laptop, mains power, the performance governor, Mesa OpenGL, 1280 × 800 offscreen and two warm-ups. Other activity included browser tests. This is a local measurement with no regression threshold. The selected backend and operating system can affect both timing and pixel hashes. The [original](../results/drag-v1-before-export/raw.json) and [revised](../results/drag-v1-after-export/raw.json) exports have matching hashes. Three export samples suffice for this identity check. They do not establish a reliable performance estimate.

To repeat on Linux, use separate clean source directories for the two revisions. In each one set `side=before` or `side=after`, and choose the same CPU affinity mask available on the measurement host.

```sh
cargo build --manifest-path research/Cargo.toml --release --locked --features studio
for operation in full mesh export; do
  count=50
  if [ "$operation" = export ]; then count=3; fi
  taskset -c 2-5 research/target/release/sitterlight-research \
    "target/reports/$side-$operation" --only "$operation" --samples "$count"
done
CARGO_TARGET_DIR="$PWD/research/target" cargo build --manifest-path graphics/Cargo.toml \
  --release --locked --example inspect
```

From the combined checkout, set `BEFORE` and `AFTER` to the two absolute checkout paths. Choose new output directories for further trials. The parity script compares all bytes of three static GLBs, one rigged GLB and five PNGs on the same adapter. The outputs include the edited jaw, both eyelids closed, a smile, a reaching pose, and alternate skin, hair and garment inputs. All nine files [matched byte for byte](../results/drag-v1-evidence/verified-output.sha256) on this host.

```sh
bash scripts/measure.sh compare "$BEFORE/target/reports/before-full" \
  "$AFTER/target/reports/after-full" results/drag-repeat
bash research/tests/parity.sh "$BEFORE/research/target/release/examples/inspect" \
  "$AFTER/research/target/release/examples/inspect"
```

## Integrated suite on 2026-12-21

Revision `59045bc` ran `bash scripts/measure.sh target/reports/full-session` with a clean worktree. The [interactive report](../results/2026-12-21-complete/index.html), [raw samples](../results/2026-12-21-complete/raw.json) and [summary](../results/2026-12-21-complete/summary.json) retain all 369 observations across 21 workloads. It used the Linux ARM64 M1 Pro laptop with Mesa GL and external power at 1280 × 800. No frame was presented to a display. The same checkout hosted four concurrent local service clients. These individual observations were taken on a development machine with other activity. Use dedicated repeated sessions for release thresholds.

| Workload | Observations | Median in ms | p95 in ms |
| --- | ---: | ---: | ---: |
| Scene without UI | 20 | 0.941 | 1.029 |
| Complete jaw edit and draw | 20 | 15.528 | 15.803 |
| Mesh generation | 20 | 13.380 | 13.574 |
| Save with backup | 20 | 0.041 | 0.048 |
| Static GLB | 20 | 19.935 | 20.085 |
| Clean CLI build | 3 | 2924.143 | Insufficient samples |

The empirical p95 uses the 19th ordered value in a 20-sample set. It cannot estimate rare stutters reliably. The suite has no energy, allocation tracker, separated host linker, GPU timestamp query or physical display latency measurement. The interactive viewer labels unsupported quantities and the raw environment identifies the backend.

## Revised portraits on 2026-12-21

The [interactive portrait report](../results/2026-12-21-portraits/index.html), [raw samples](../results/2026-12-21-portraits/raw.json) and [summary](../results/2026-12-21-portraits/summary.json) cover the clean `164295e` checkout with the previously built local server supplied through `SITTERLIGHT_BENCH_SERVER`. Its digest is in the report. All 21 workloads ran for 369 observations. The 20 full jaw edit frames measured 16.765 ms at the median and 17.083 ms at p95. The unchanged scene had a p95 of 1.106 ms. The same Linux ARM64 M1 Pro and Mesa OpenGL setup used offscreen 1280 × 800 surfaces without VSync. The portrait mesh and GLB bytes changed. These results describe a separate workload output and should not be compared as an optimization trial.

## Portrait rendering

At revision `1332fbd`, each workload ran separately for 50 observations on Linux ARM64 with an Apple M1 Pro, Mesa OpenGL and a 1280 × 800 offscreen target. The release builds used the default flags. Open each HTML report locally for the complete distribution. The adjacent raw JSON records the fixture, toolchain, environment, state hashes and per-sample counters.

| Workload | Median | p95 | Evidence |
| --- | ---: | ---: | --- |
| Warm render, cached shadow | 1.33 ms | 1.71 ms | [Report](../results/2026-12-22-portraits/render/index.html) · [Raw](../results/2026-12-22-portraits/render/raw.json) |
| Full jaw edit with shadow refresh, overlay and GPU completion | 29.88 ms | 30.84 ms | [Report](../results/2026-12-22-portraits/full/index.html) · [Raw](../results/2026-12-22-portraits/full/raw.json) |
| Generate mesh | 25.61 ms | 26.17 ms | [Report](../results/2026-12-22-portraits/mesh/index.html) · [Raw](../results/2026-12-22-portraits/mesh/raw.json) |
| Static GLB | 31.82 ms | 33.00 ms | [Report](../results/2026-12-22-portraits/export/index.html) · [Raw](../results/2026-12-22-portraits/export/raw.json) |

The mesh fixture occupied 11,294,576 vertex and index bytes. The full edit included a 38,464-byte overlay upload. The static export was 12,052,848 bytes. Separate [rigged downloads](portraits.md) include expression targets and vary with hairstyle. These local runs meet the provisional frame and static export targets here. They do not establish a regression threshold or estimate p99 or p99.9. The geometry changed intentionally, so keep earlier output benchmarks separate. The [lighting decision](adr/0004-portrait-lighting.md) explains memory and transfer costs.

To repeat in fresh output directories, run the following from the project root.

```bash
for op in full render mesh export; do
  bash scripts/measure.sh "results/portrait-repeat-$op" --only "$op" --samples 50
done
```

## Facial and fabric detail

Revision `9829921` includes the new surfaces, shader and mesh generation changes. Each row is a separate locked release run with 50 observations on Linux ARM64, Apple M1 Pro, Mesa OpenGL at 1280 × 800. Use the commands above with fresh directories. The reports capture the clean tree, input and state fingerprints, environment and individual observations.

| Workload | Median | p95 | Evidence |
| --- | ---: | ---: | --- |
| Full edit | 32.06 ms | 32.71 ms | [Report](../results/2026-12-22-surfaces/full/index.html) · [Raw](../results/2026-12-22-surfaces/full/raw.json) |
| Cached render | 1.41 ms | 1.77 ms | [Report](../results/2026-12-22-surfaces/render/index.html) · [Raw](../results/2026-12-22-surfaces/render/raw.json) |
| Generate mesh | 25.49 ms | 25.95 ms | [Report](../results/2026-12-22-surfaces/mesh/index.html) · [Raw](../results/2026-12-22-surfaces/mesh/raw.json) |
| Static GLB | 34.64 ms | 34.96 ms | [Report](../results/2026-12-22-surfaces/export/index.html) · [Raw](../results/2026-12-22-surfaces/export/raw.json) |

The p95 full edit fits the provisional 33.33 ms budget on this computer. This leaves little margin for other work. Driver timing, software rasterizers, phones and input-to-display latency are separate questions. The sample size does not resolve p99 or p99.9. Prior art revisions intentionally generate different meshes and GLBs, so those workloads are unsuitable for a direct regression comparison.

After measuring mesh generation, we reused brow and sleeve samples, skipped exponential evaluations that round to zero, reserved whole patch buffers, generated indices in rows and removed one redundant pass over freshly zeroed normals. The last two optimization commits reproduced byte-identical rigged exports for all five studies. The end-to-end numbers above include the full set of changes.

## Strands and garment motion

The clean release at `e91bef7` ran 50 observations per workload on 2026-12-22. This is Linux ARM64 on an Apple M1 Pro using Mesa OpenGL at 1280 × 800 offscreen with VSync off. Each report embeds the samples, toolchain, state hashes, uncertainty estimates and unavailable counters.

| Workload | Median | p95 | Evidence |
| --- | ---: | ---: | --- |
| Full jaw edit through GPU completion | 28.82 ms | 31.15 ms | [Report](../results/2026-12-22-drape/full/index.html) · [Raw](../results/2026-12-22-drape/full/raw.json) |
| Warm render with a cached shadow | 2.11 ms | 2.23 ms | [Report](../results/2026-12-22-drape/render/index.html) · [Raw](../results/2026-12-22-drape/render/raw.json) |
| Fresh mesh | 27.17 ms | 27.34 ms | [Report](../results/2026-12-22-drape/mesh/index.html) · [Raw](../results/2026-12-22-drape/mesh/raw.json) |
| Static GLB | 37.77 ms | 39.31 ms | [Report](../results/2026-12-22-drape/export/index.html) · [Raw](../results/2026-12-22-drape/export/raw.json) |

The full edit met the 33.33 ms provisional p95 budget here. This measures the Rowan jaw drag. A body edit can invalidate the garment cache and incur the full mesh cost. These samples do not resolve p99 or p99.9, display latency, browser or phone performance. Regenerate the four reports on an equivalent machine with the following commands. Adjust CPU affinity to match the machine and record any changes.

```sh
export CARGO_TARGET_DIR="$PWD/desktop/raw/target" WGPU_BACKEND=gl
for op in mesh full render export
do
  taskset -c 2-5 bash scripts/measure.sh "results/drape-repeat/$op" --only "$op" --samples 50
done
```

An earlier exploratory run of 28 edits [without reuse](../results/2026-12-22-drape/trials/without/index.html) at `7d822b2` measured 35.11 ms at the median and 37.06 ms at p95. A [working copy with reuse](../results/2026-12-22-drape/trials/with/index.html) measured 26.91 and 28.21 ms. Five native rigged files matched byte for byte across this change. A public mesh test now compares cached and fresh vertices and indices after edits and pose changes. The trial was unbalanced, included a dirty tree and preceded the final surface changes. Use it to understand the [cache decision](adr/0006-strands-and-drape.md), never as a regression threshold. The new art also changes the mesh and GLB digests from the previous release.
