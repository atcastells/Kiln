"""The K019 test colonist: body, hair and top of a modular character, each its own .blend.

    blender --background --factory-startup --python rig_colonist.py -- OUT_DIR [shifted]

Body: rigid rig of 9 bones, one mesh per segment weighted 1.0 to one bone, feet on the
origin, facing -Y (glTF +Z). Head carries a 32x32 face from a 2-cell expression atlas
(64x32, nearest filtering). Actions idle and walk. Hair: a rigid mesh, no rig, in the
body frame. Top: a shirt skinned to the same bone names (torso, arm_l, arm_r).
`shifted` moves the top's torso bone 5 cm sideways: a top that does not fit the body.
"""
import math, os, sys
import bpy
from mathutils import Vector

ARGS = sys.argv[sys.argv.index("--") + 1:]
OUT = ARGS[0]
SHIFTED = "shifted" in ARGS[1:]
BONES = {  # name: (head, tail, parent), Blender axes (Z up)
    "pelvis": ((0, 0, 0.55), (0, 0, 0.7), None),
    "torso": ((0, 0, 0.7), (0, 0, 1.05), "pelvis"),
    "head": ((0, 0, 1.05), (0, 0, 1.5), "torso"),
    "arm_l": ((0.27, 0, 1.03), (0.3, 0, 0.66), "torso"),
    "hand_l": ((0.3, 0, 0.66), (0.31, 0, 0.55), "arm_l"),
    "arm_r": ((-0.27, 0, 1.03), (-0.3, 0, 0.66), "torso"),
    "hand_r": ((-0.3, 0, 0.66), (-0.31, 0, 0.55), "arm_r"),
    "leg_l": ((0.1, 0, 0.55), (0.1, 0, 0.0), "pelvis"),
    "leg_r": ((-0.1, 0, 0.55), (-0.1, 0, 0.0), "pelvis"),
}


def reset():
    bpy.ops.wm.read_factory_settings(use_empty=True)


def mat(name, color):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    m.node_tree.nodes["Principled BSDF"].inputs["Base Color"].default_value = (*color, 1)
    m.node_tree.nodes["Principled BSDF"].inputs["Roughness"].default_value = 0.9
    return m


def boxmesh(name, c, s, material):
    """An axis-aligned box mesh object with a simple per-face UV."""
    bpy.ops.mesh.primitive_cube_add(size=1, location=c)
    o = bpy.context.active_object
    o.name = name
    o.scale = s
    bpy.ops.object.transform_apply(location=True, rotation=False, scale=True)
    o.data.materials.append(material)
    return o


def rig_object(shift=None):
    """The armature; `shift` names a bone moved 5 cm along X."""
    arm = bpy.data.armatures.new("rig")
    rig = bpy.data.objects.new("rig", arm)
    bpy.context.scene.collection.objects.link(rig)
    bpy.context.view_layer.objects.active = rig
    bpy.ops.object.mode_set(mode="EDIT")
    for name, (h, t, p) in BONES.items():
        b = arm.edit_bones.new(name)
        b.head, b.tail = Vector(h), Vector(t)
        if name == shift:
            b.head.x += 0.05
            b.tail.x += 0.05
        if p:
            b.parent = arm.edit_bones[p]
    bpy.ops.object.mode_set(mode="OBJECT")
    return rig


def skin(o, rig, bone):
    o.vertex_groups.new(name=bone).add(list(range(len(o.data.vertices))), 1.0, "REPLACE")
    o.parent = rig
    o.modifiers.new("Armature", "ARMATURE").object = rig


def face_atlas():
    """64x32: neutral face in the left cell, tense face in the right one."""
    w, h = 64, 32
    img = bpy.data.images.new("face_atlas", w, h, alpha=False)
    skin_c, ink = (0.85, 0.66, 0.52, 1), (0.1, 0.07, 0.06, 1)
    px = [skin_c] * (w * h)
    def put(x, y, c):
        px[y * w + x] = c
    for cell in (0, 1):
        ox = cell * 32
        for x in (10, 11, 20, 21):          # eyes, 2x3 pixels each
            for y in (15, 16, 17):
                put(ox + x, y, ink)
        brow_y = 20 if cell == 0 else 19     # tense: brows lower and tilted
        for x in range(9, 13):
            put(ox + x, brow_y + (1 if cell and x > 10 else 0), ink)
        for x in range(19, 23):
            put(ox + x, brow_y + (1 if cell and x < 21 else 0), ink)
        for x in range(13, 19):              # mouth
            put(ox + x, 9 if cell == 0 else 10, ink)
    img.pixels = [v for c in px for v in c]
    path = os.path.join(OUT, "face_atlas.png")
    img.filepath_raw = path
    img.file_format = "PNG"
    img.save()
    return img


def face_material(img):
    m = bpy.data.materials.new("Face")
    m.use_nodes = True
    nt = m.node_tree
    tex = nt.nodes.new("ShaderNodeTexImage")
    tex.image = img
    tex.interpolation = "Closest"
    nt.links.new(tex.outputs["Color"], nt.nodes["Principled BSDF"].inputs["Base Color"])
    nt.nodes["Principled BSDF"].inputs["Roughness"].default_value = 0.9
    return m


def body():
    reset()
    rig = rig_object()
    skin_m, cloth, boot = mat("Skin", (0.85, 0.66, 0.52)), mat("Uniform", (0.33, 0.36, 0.22)), mat("Boots", (0.08, 0.08, 0.09))
    segs = [
        ("pelvis_mesh", (0, 0, 0.62), (0.3, 0.2, 0.16), cloth, "pelvis"),
        ("torso_mesh", (0, 0, 0.88), (0.4, 0.22, 0.38), cloth, "torso"),
        ("arm_l_mesh", (0.285, 0, 0.85), (0.1, 0.11, 0.38), cloth, "arm_l"),
        ("hand_l_mesh", (0.305, 0, 0.6), (0.1, 0.1, 0.11), skin_m, "hand_l"),
        ("arm_r_mesh", (-0.285, 0, 0.85), (0.1, 0.11, 0.38), cloth, "arm_r"),
        ("hand_r_mesh", (-0.305, 0, 0.6), (0.1, 0.1, 0.11), skin_m, "hand_r"),
        ("leg_l_mesh", (0.1, 0, 0.3), (0.13, 0.15, 0.5), cloth, "leg_l"),
        ("leg_r_mesh", (-0.1, 0, 0.3), (0.13, 0.15, 0.5), cloth, "leg_r"),
        ("boot_l_mesh", (0.1, -0.02, 0.04), (0.14, 0.2, 0.08), boot, "leg_l"),
        ("boot_r_mesh", (-0.1, -0.02, 0.04), (0.14, 0.2, 0.08), boot, "leg_r"),
        ("neck_mesh", (0, 0, 1.08), (0.1, 0.1, 0.08), skin_m, "head"),
    ]
    for name, c, s, m, bone in segs:
        skin(boxmesh(name, c, s, m), rig, bone)
    # head: 10-sided prism; the front faces carry the face cell of the atlas
    bpy.ops.mesh.primitive_cylinder_add(vertices=10, radius=0.17, depth=0.4, location=(0, 0, 1.3))
    head = bpy.context.active_object
    head.name = "head_mesh"
    head.rotation_euler = (0, 0, math.radians(90))   # a vertex at -Y: the face looks forward
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    img = face_atlas()
    head.data.materials.append(skin_m)
    head.data.materials.append(face_material(img))
    uv = head.data.uv_layers.active.data
    for poly in head.data.polygons:
        n = poly.normal
        if len(poly.vertices) == 4 and n.y < -0.5:          # the two front quads
            poly.material_index = 1
            for li in poly.loop_indices:
                co = head.data.vertices[head.data.loops[li].vertex_index].co
                u = (co.x + 0.17) / 0.34                     # left cell of the atlas: u in [0, 0.5]
                v = (co.z - 1.1) / 0.4
                uv[li].uv = (u * 0.5, v)
    skin(head, rig, "head")

    rig.animation_data_create()
    def action(name, frames):
        a = bpy.data.actions.new(name)
        a.use_fake_user = True
        rig.animation_data.action = a
        for frame, poses in frames:
            for bone in BONES:
                pb = rig.pose.bones[bone]
                pb.rotation_mode = "XYZ"
                pb.rotation_euler = (poses.get(bone, 0.0), 0, 0)
                pb.keyframe_insert("rotation_euler", frame=frame)
    sw = math.radians(28)
    action("idle", [(1, {}), (30, {"torso": math.radians(2), "head": math.radians(-3)}), (60, {})])
    action("walk", [(1, {"leg_l": sw, "leg_r": -sw, "arm_l": -sw, "arm_r": sw}),
                    (12, {"leg_l": -sw, "leg_r": sw, "arm_l": sw, "arm_r": -sw}),
                    (24, {"leg_l": sw, "leg_r": -sw, "arm_l": -sw, "arm_r": sw})])
    bpy.ops.wm.save_as_mainfile(filepath=os.path.join(OUT, "body.blend"))


def hair():
    reset()
    m = mat("Hair", (0.55, 0.22, 0.1))
    bpy.ops.mesh.primitive_cylinder_add(vertices=10, radius=0.18, depth=0.12, location=(0, 0.01, 1.48))
    o = bpy.context.active_object
    o.name = "hair_mesh"
    o.data.materials.append(m)
    boxmesh("fringe", (0, -0.15, 1.42), (0.26, 0.04, 0.06), m)
    bpy.ops.wm.save_as_mainfile(filepath=os.path.join(OUT, "hair.blend"))


def top():
    reset()
    rig = rig_object("torso" if SHIFTED else None)
    m = mat("Jacket", (0.2, 0.35, 0.55))
    for name, c, s, bone in [("jacket_torso", (0, 0, 0.88), (0.44, 0.26, 0.42), "torso"),
                             ("jacket_arm_l", (0.285, 0, 0.9), (0.13, 0.14, 0.28), "arm_l"),
                             ("jacket_arm_r", (-0.285, 0, 0.9), (0.13, 0.14, 0.28), "arm_r")]:
        skin(boxmesh(name, c, s, m), rig, bone)
    bpy.ops.wm.save_as_mainfile(filepath=os.path.join(OUT, "top.blend"))


os.makedirs(OUT, exist_ok=True)
body()
hair()
top()
print("colonist: body.blend hair.blend top.blend face_atlas.png ->", OUT)
