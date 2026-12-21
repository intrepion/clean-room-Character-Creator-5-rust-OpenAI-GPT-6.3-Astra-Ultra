# Rest-pose delivery and facial targets

Accepted for issue #2. A preview should reveal deformation problems without baking expression into identity or affecting undo, save, comparison or replay. The renderer evaluates a temporary preview. Exports always start in the neutral rest pose. A separate static choice keeps interchange small for viewers without skinning.

Sitterlight generates a tree of pelvis, spine, chest, neck, head and three joints per limb. The source skeleton follows height, limb proportions, shoulder and hip breadth. Adjacent bone influences vary over each joint. The renderer uses the same weights when checking arm motion. Blink reshapes the lid and visible eye surfaces. Smile displaces the mouth corners and neighboring cheek tissue. Both share vertex order with the rest mesh. The GLB stores position and normal deltas with zero initial weights.

In Blender, import the rigged GLB in an empty scene. Select the mesh and set the Blink and Smile shape keys to 1 independently. Restore zero. Select the armature and rotate UpperArm.L in pose mode. The [interchange check](../../scripts/interchange/blender.py) measures actual vertex motion, rest recovery and scale in the importer.

This compact rig omits finger controls, independent eye or jaw joints, cloth simulation, per-angle corrective targets and retargeting profiles. Shoulder creasing, sleeve intersections and hair passing through the collar can occur. Inspect extremes before delivery. Reimporting edited external meshes into the parametric project is outside this format.
