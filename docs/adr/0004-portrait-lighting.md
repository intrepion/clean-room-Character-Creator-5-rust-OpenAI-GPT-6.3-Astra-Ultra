# ADR 4 · Portrait lighting and fine geometry

Accepted for issue #2. This updates the rendering budget in [ADR 1](0001-original-surfaces.md).

## Decision

Keep the editable project independent of generated geometry. Use the same Rust surfaces for picking, GLB export, pose inspection and all clients. Change the sampling density over the central face. Place upper and lower lips on one contact curve. Sample the lid edges against the same corneal surface through a blink. Use a fixed sequence of guide curves, curl roots and strand variation so that expression targets keep their vertex correspondence. Join the upper sleeves to the armholes in both position and skin weights.

Studio lighting uses an orthographic depth map from the key light, with a smaller world-space footprint for portraits. A filtered depth comparison softens shadows. Orbit and resize reuse this map. Rebuild it after a change to the character, pose, light or shadow framing. Four samples per pixel retain coverage at the brows, eyelashes and flyaway hairs. A colour resolve directly feeds the presentation or offscreen target before any desktop overlay. Full-scene supersampling would also increase fragment work on smooth skin. Prepainted shadows would remain fixed across lights and hairstyles.

The shader uses object-space pigment fields, fine roughness variation, a wider red diffuse response near the light boundary and two highlight widths. The eye has a moving highlight plus a small reflection in its vertex colours. Clay removes pigment and material-specific highlights. External viewers receive the mesh, vertex colour, grain texture, material roughness and optional skeleton and morphs. They supply their own light, shadows and shader. The iOS Simulator software fallback keeps the shared geometry and its simpler lighting.

## Cost and limits

The interactive GPU path uses one device, one 192-byte uniform update per frame, a cached 1536 × 1536 Depth24Plus texture and up to one extra depth-only draw. At 1280 × 800, the multisampled scene has 4,096,000 colour and 4,096,000 depth samples. The four-byte colour format accounts for 15.625 MiB before alignment or tiling. Depth24Plus storage, compression and transient allocations depend on the backend. Both multisampled attachments are discarded after resolving. There is no interactive readback or additional mesh upload for shadows. Offscreen evidence and the native bridge have separate readback costs.

See [the measurements](../measurements.md#portrait-rendering) for observed frame costs. We measured the completed pipeline, including shadow regeneration during a shape edit, and warm reuse on repeated draws. The timer cannot isolate depth, resolve or driver memory costs. Grazing light can expose shadow bias, and close-ups may show individual hair strips or stepped edges. Older projects retain their parameters and fingerprints. Opening them recomputes their appearance. Keep previous GLB exports for a frozen copy of the old geometry.
