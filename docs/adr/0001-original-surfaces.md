# ADR 1 · Original parameterized surfaces

Accepted 2026-12-21 for milestone 1.

Use authored anatomical cross sections, smooth interpolation, local offsets and attached surface patches. Each anatomical control affects a region in a shared coordinate system. The Rust graphics crate evaluates the result for rendering, ray picking and GLB delivery. It accepts a validated engine character.

A hand-authored parametric base gives us ownership of every vertex, consistent deformation across hosts and a compact offline distribution. Imported commercial models or scans would introduce provenance and redistribution dependencies. Unrestricted mesh editing would require its own selection, topology, repair and migration system. The initial method trades freedom and fidelity for predictable editing.

Keep most sample grids fixed. Changes to hair can change topology. The geometry is derived data and excluded from state hashes. Revision changes to shape rules should have comparison evidence and a documented impact on old projects. Any incompatible interpretation needs a new rules version.

One shared wgpu scene draws the background and figure using a depth attachment. Desktop adds one overlay pass to the same surface. Web uses accessible HTML around a canvas. The renderer uploads an additional 112-byte uniform block per frame. Offscreen evidence explicitly reads pixels back. Interactive presentation has no frame readback. Evaluate more complex rendering and deformation techniques against controlled visual and performance fixtures first.
