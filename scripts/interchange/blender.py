"""Check a standalone Sitterlight delivery copy in Blender's own importer."""
from pathlib import Path
import sys
import bpy

path, height = sys.argv[sys.argv.index("--") + 1:]
bpy.ops.wm.read_factory_settings(use_empty=True)
assert bpy.ops.import_scene.gltf(filepath=str(Path(path).resolve())) == {"FINISHED"}
bpy.context.view_layer.update()
# Importing a skeleton can create extra meshes used as bone widgets. Measure
# the delivered, bound geometry separately from Blender's editor helpers.
meshes = [obj for obj in bpy.context.scene.objects if obj.type == "MESH"]
print("Imported meshes", [(obj.name, len(obj.data.vertices), obj.visible_get()) for obj in meshes])
actors = [obj for obj in meshes if obj.data.uv_layers and obj.data.color_attributes]
assert len(actors) == 1, "expected one colored, textured character mesh"
points = [obj.matrix_world @ v.co for obj in actors for v in obj.data.vertices]
ground = min(p.z for p in points)
crown = max(p.z for p in points)
assert abs(ground) < 0.001 and abs(crown - float(height)) < 0.02, (ground, crown)
assert {m.name for m in bpy.data.materials} >= {"Skin", "Eyes", "Hair", "Lips", "Wardrobe"}
# Blender can defer decoding packed images until pixels are requested.
images = [node.image for material in bpy.data.materials
          if material.node_tree for node in material.node_tree.nodes
          if node.type == "TEX_IMAGE" and node.image is not None]
assert images, "no material references an embedded image"
for image in images:
    assert tuple(image.size) == (128, 128), (image.name, tuple(image.size))
    assert image.pixels[0] > 0.5, "could not decode surface grain"
    assert image.has_data and image.packed_file, "expected packed image"
print(f"Blender imported {len(points)} vertices from {path} at {crown:.4f} m")

if Path(path).stem.endswith("-rig"):
    rig, = [obj for obj in bpy.context.scene.objects if obj.type == "ARMATURE"]
    assert len(rig.pose.bones) >= 17
    actor, = actors
    print("Deformation bones", list(rig.pose.bones.keys()))
    assert any(mod.type == "ARMATURE" and mod.object == rig for mod in actor.modifiers)
    keys = actor.data.shape_keys.key_blocks

    def snapshot():
        bpy.context.view_layer.update()
        evaluated = actor.evaluated_get(bpy.context.evaluated_depsgraph_get())
        return [v.co.copy() for v in evaluated.data.vertices]

    rest = snapshot()

    def displacement():
        return max((a - b).length for a, b in zip(rest, snapshot(), strict=True))

    for name in ("Blink", "Smile"):
        keys[name].value = 1.0
        delta = displacement()
        assert 0.001 < delta < 0.03, (name, delta)
        keys[name].value = 0.0
        assert displacement() < 0.00001
        print(f"{name} moved the face by {delta:.4f} metres")
    bone = rig.pose.bones["UpperArm.L"]
    bone.rotation_mode = "XYZ"
    bone.rotation_euler.z = 0.37
    delta = displacement()
    assert delta > 0.03, ("arm", delta)
    print(f"Upper arm rotation moved the sleeve by {delta:.4f} metres")
