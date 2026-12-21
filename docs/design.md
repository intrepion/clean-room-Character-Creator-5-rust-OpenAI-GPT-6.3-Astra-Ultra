# Sitterlight design

Sitterlight opens in a portrait studio with a clothed adult ready for editing. The charcoal frame, copper selections, muted backdrop and direct numeric adjustments keep the face and silhouette prominent. A person should remain recognizable under clay shading and from the side. Changing age, skin tone and hair must also work independently.

## First editing session

1. Select a region in the viewport or find it in the inspector. Drag a control to preview. Releasing commits one edit. Typed values allow exact corrections.
2. Set body proportions. Switch between portrait, full body, profile and front. Check skin in different lights and use clay to inspect the underlying geometry.
3. Review modified controls, undo a gesture, reset a group or fork a variation. Compare under the same camera and lighting.
4. Save a local project. Export a static GLB for use outside Sitterlight. Inspect that file in another tool before relying on its appearance. Continue editing the original project offline.

## Responsibility boundaries

The [domain and document specification](core.md) defines validated integer commands, replay, migrations and the canonical fingerprint. The GPU, browser, desktop shell, files and timers remain outside the engine. Rendering and export use the same authoring data. See [ADR 1](adr/0001-original-surfaces.md) and [ADR 2](adr/0002-local-projects.md).

The graphics workspace builds the figure with a vertical axis in millimetres, then scales it to the requested standing height in metres. Height refers to the bare head. Hair can add a small amount to total bounds. The front faces +Z. The pose stands at the origin with feet on the floor. The portrait camera looks toward the face. The shader combines directional, ambient, fill and edge lighting with material-specific highlights. Portrait inspection and camera changes reuse vertex and index buffers. Changes to geometry re-evaluate the mesh on the CPU and upload vertices. Changes in topology can reallocate buffers.

## Scope and visual limitations

The first version has one neutral base and 28 controls. There are six colors each for the irises, hair and sweater, two short hair shapes and a shaved option. Individual controls cover a subset of possible facial and body landmarks. The asymmetry slider adjusts several paired features together. Fingers follow the hand, with no separate finger controls.

The current result is visibly stylized. Closely inspect the hairline, ears, shoulder joints, collar, eyelids and waist before using a character in production. Layered surfaces can intersect or reveal seams, especially at combinations of limits. There is no hidden full anatomical body beneath the clothing. This mesh is unsuitable for watertight printing. The eye and lip surfaces are shaped patches. Hair uses curved strips. The first shader approximates soft skin. It has no true subsurface transport, strand simulation or cast shadows. Angular highlights, highlights painted in the iris and differences in color management affect appearance in external viewers.

[Milestone 2](https://github.com/intrepion/clean-room-Character-Creator-5-rust-OpenAI-GPT-6.3-Astra-Ultra/issues/2) covers further anatomical refinement, posing, expressions and rigged delivery. The current static GLB carries geometry, colors, surface variation and materials. It contains no editable project history. Never overwrite the authoring project with the export.
