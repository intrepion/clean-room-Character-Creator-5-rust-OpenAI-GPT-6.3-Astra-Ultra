# ADR 5 · Facial detail, hair and cloth

Accepted for #2. Extends [the portrait lighting decision](0004-portrait-lighting.md) and [original surfaces](0001-original-surfaces.md). All additional shapes, material functions, tests and editor captures are original Sitterlight work under the project license. No new libraries, downloads or character assets are required.

## Which details travel with a model

The same Rust mesh drives studio rendering, picking and both GLB formats. The nose uses continuous relief and pigment for the alar rim, septum and two shaded recesses. A dark patch above the nose previously showed a hard edge in profile. The upper and lower lip share a line in front of the cheek until the ends taper away. The temple now eases into the orbital rim. The eye adds a medial fold, a curved strip at the lower tear line and subtle vessels. Brow roots sample the triangles already built beneath them. Eyelid and iris sampling stays in correspondence for expression targets.

Hair follows a grid of forehead and temple offsets. Roots, fine strands near the ears and hair along the part use fixed placement so expressions keep the same vertices. A joined cuff, shoulder binding, shaped collar, zipper teeth, pull ring, pocket openings and folds use the cloth surface and existing skin weights. Folds are authored at rest and follow the rig. They do not react to gravity or solve collisions.

The GLB includes these shapes, vertex colors, its existing fine grain map, material roughness and optionally a skeleton and expression targets. External viewers supply their own environment, shader and exposure. The project stores the same 32 controls. Keep a prior GLB to retain the exact older appearance. Reopening a project uses the current geometry, including changed vertex counts.

## Which details belong to the studio

A 224-byte uniform update replaces the 192-byte update from ADR 4. The extra two vectors carry the transform back to anatomical space, the age and warmth settings, eye placement and scale, asymmetry and garment selection. They let texture frequencies follow height and let the reflection distinguish the cornea from the inner corner. The update adds no render passes, textures, copies or readbacks. The existing key-light map and four-sample color resolve remain in use.

- Two irregular fields of pigment mix with pore relief. Concentration and specular response vary across the face. Lip furrows break up the gloss. Clay disables these material effects.
- A rectangular studio reflection follows the view across the curved cornea. The key still produces its own highlight. Compress high values smoothly to retain detail on pale complexions.
- Broad highlights follow the locks. Estimating fibre direction from color derivatives produced visible triangular bands under rotation, so we discarded that approach.
- A triplanar pattern adds knit and twill to clothing. Fade high frequencies at a distance. This approximation can slide on a moving elbow and can appear on the zipper when inspected very closely.

See [measurements](../measurements.md#facial-and-fabric-detail) and [paired views](../surfaces.md). This remains an approximation of skin scatter and strand reflection, with visible seams possible near the nape, eyelids or extreme combinations of controls.
