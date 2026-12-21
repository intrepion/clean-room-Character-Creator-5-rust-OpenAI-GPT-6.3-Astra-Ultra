# Working on Sitterlight

Build original, offline-first human authoring tools. Keep reference research in docs/research.md and implement from the independent behavior and visual requirements. Track asset authorship, tools and distribution terms. Do not pull character assets into the repository.

Start from current main with an issue and a codex/<issue>-<topic> branch. Use focused commits, a linked draft PR and successful applicable checks on its exact head before merging. Lock every workspace. Keep UI, GPU, time and I/O outside the deterministic engine. Desktop draws directly with wgpu and winit.

Use test-first changes at the approved public interfaces. Character and Project commands check editing and replay, not appearance. Storage and CLI round trips check validation and recovery. Inspect the shared mesh, render real frames and independently open exports to catch geometry and portability errors. Exercise actual application controls and offline restarts on desktop and web to catch integration and data-loss regressions. Record observed evidence and unverified platforms separately.
