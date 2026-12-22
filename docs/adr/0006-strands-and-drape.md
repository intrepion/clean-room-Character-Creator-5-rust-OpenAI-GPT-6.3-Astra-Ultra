# ADR 6 · Fibre direction and pose-dependent tailoring

Accepted for #2. Extends [ADR 5](0005-face-and-fabric.md). See [paired views](../drape.md) and [timings](../measurements.md#strands-and-garment-motion).

## Following a material point

A highlight that follows only the scalp normal makes a broad lock look solid. Deriving an axis from its painted color broke the reflection at triangle edges. On a moving arm, sampling the final surface position made the sleeve slide through a fixed knit pattern.

Add one packed `Snorm16x4` attribute to the shared vertex. Each swept strip carries the normalized tangent of its centreline, shared across the row. A fourth coordinate spans the strip and retains the same fibre identity as the tips taper. Three scales of filtered pigment and two shifted highlights follow that local frame. The hairline, part and curl tips have fine, separate geometry. The long cut samples the collar and shoulders to place the ends at rest. This is a fit to the garment, with no moving hair solver.

Cloth uses the same slot for three rest coordinates at 1/16 mm precision. The renderer projects the knit or twill from those coordinates and computes projection weights in the pattern's frame. Both arms and the torso keep a common vertex order. In Reach and Open arms the raised side pulls on the hem, moves the armhole and changes the direction of folds across the front. Interpolating the posed attachment preserves shoulder volume. A broader elbow blend reduces inversion in the bend. This approach suits fixed inspection poses. Arbitrary poses, gravity and cloth collisions remain unsolved.

## Face and light

The underlying geometry changes the orbital rim, outer lid, brow tips, nostril edges, cheek, jaw, chin, lips, ear folds and nape. Two offset fields of recessed pores interact with local lighting. Narrow age-dependent creases follow larger folds on the brow and under the eyes. A stronger key relative to the fill reveals more shape. The same shadow depth map separates narrow contact shadows from broader ones under the chin and hair. There are now 36 depth comparisons per visibility evaluation, up from 12. There are no new passes, texture allocations, uniform fields, readbacks or draw calls. Vertex stride increases from 40 to 48 bytes, including on materials that leave the slot unused.

## Cost and portability

A scene retains one unscaled rest pattern and its neckline. Copy it before fitting the neck, which depends on the jaw. Rebuild when any of 11 body, wardrobe or color inputs change. Full arm poses also build the moved pattern and transfer the rest coordinates. This spends CPU memory and a copy per rebuild to avoid repeating garment construction for face edits. Fresh generation remains available through the existing mesh and export functions. Keep the cache outside the saved state and the engine.

Both GLBs embed three original 128 × 128 grayscale PNGs for surface grain, directional hair and either knit or twill. They also carry the revised mesh and vertex colors. The rigged version includes the elbow weights, 17 joints and two expressions. Studio glints, soft shadows, pore lighting, pose-specific folds and volume corrections depend on editor code. A standard viewer supplies its own light and joint interpolation. Export always uses rest. Reopening an old project refits the character with the current surfaces. Preserve any previous export that must retain its exact topology.

All new material functions, textures and geometry were authored for Sitterlight in WGSL and Rust. The comparison views are captures of this repository's editors and original projects. The [provenance and MIT notice](../provenance.md) still apply. No new dependencies or external character data were added.
