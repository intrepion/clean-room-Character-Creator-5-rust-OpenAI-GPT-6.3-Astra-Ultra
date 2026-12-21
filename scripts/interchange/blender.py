"""Check a standalone Sitterlight delivery copy in Blender's own importer."""
from pathlib import Path
import sys
import bpy

path, height = sys.argv[sys.argv.index("--") + 1:]
bpy.ops.wm.read_factory_settings(use_empty=True)
assert bpy.ops.import_scene.gltf(filepath=str(Path(path).resolve())) == {"FINISHED"}
actors = [obj for obj in bpy.context.scene.objects if obj.type == "MESH"]
points = [obj.matrix_world @ v.co for obj in actors for v in obj.data.vertices]
ground = min(p.z for p in points)
crown = max(p.z for p in points)
assert abs(ground) < 0.001 and abs(crown - float(height)) < 0.02, (ground, crown)
assert {m.name for m in bpy.data.materials} >= {"Skin", "Eyes", "Hair", "Lips", "Wardrobe"}
assert any(image.has_data for image in bpy.data.images)
assert any(obj.data.color_attributes and obj.data.uv_layers for obj in actors)
print(f"Blender imported {len(points)} vertices from {path} at {crown:.4f} m")
