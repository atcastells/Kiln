import bpy, sys
from mathutils import Matrix, Vector
a = sys.argv[sys.argv.index("--") + 1:]
out, src = a[0], a[1]
bpy.ops.wm.open_mainfile(filepath=src)
rig = next(o for o in bpy.context.scene.objects if o.type == "ARMATURE")
e = bpy.data.objects.new("anchor_hand_l", None)
bpy.context.scene.collection.objects.link(e)
e.parent = rig; e.parent_type = "BONE"; e.parent_bone = "hand_l"
bpy.context.view_layer.update()
want = Matrix.Translation(Vector((0.305, 0.0, 0.55)))
bone = rig.data.bones["hand_l"]
# the child of a bone sits in the frame of the bone's tail, at rest
tail = rig.matrix_world @ bone.matrix_local @ Matrix.Translation(Vector((0, bone.length, 0)))
e.matrix_parent_inverse = Matrix.Identity(4)
e.matrix_basis = tail.inverted() @ want
bpy.context.view_layer.update()
print("WORLD", tuple(round(x, 4) for x in e.matrix_world.translation))
bpy.ops.export_scene.gltf(filepath=out, export_format="GLB", export_animations=True, export_animation_mode="ACTIONS")
