"""Placeholder standing of 다야(퓨어샤인), built as separate mesh parts on an armature.

Original geometry only (no ripped game meshes). Parts are parented to bones so
idle motion can move hair, skirt, arms and head independently.

    blender -b -P tools/blender/build_daya_pureshine.py -- client/public/models/apostles
"""
import math
import os
import sys

import bpy
from mathutils import Vector

OUT_NAME = "daya_pureshine.glb"

# Unofficial palette: gold hair, white dress, diamond pink accents.
SKIN = (0.96, 0.82, 0.74, 1)
HAIR = (0.95, 0.78, 0.28, 1)
DRESS = (0.97, 0.96, 0.98, 1)
PINK = (0.93, 0.45, 0.62, 1)
GOLD = (0.9, 0.72, 0.28, 1)
SHOE = (0.85, 0.25, 0.4, 1)
EYE = (0.25, 0.45, 0.85, 1)


def out_dir():
    if "--" in sys.argv:
        args = sys.argv[sys.argv.index("--") + 1 :]
        if args:
            return args[0]
    return os.path.join("client", "public", "models", "apostles")


def reset():
    bpy.ops.wm.read_factory_settings(use_empty=True)


def mat(name, color, rough=0.45, metal=0.0):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    bsdf = m.node_tree.nodes.get("Principled BSDF")
    if bsdf:
        bsdf.inputs["Base Color"].default_value = color
        bsdf.inputs["Roughness"].default_value = rough
        if "Metallic" in bsdf.inputs:
            bsdf.inputs["Metallic"].default_value = metal
    return m


def soften(obj):
    """Round cube corners so limb parts read as volumes, not raw boxes."""
    width = min(obj.dimensions) * 0.16
    if width < 0.006:
        return len(obj.data.vertices)
    mod = obj.modifiers.new("bevel", "BEVEL")
    mod.width = width
    mod.segments = 2
    mod.limit_method = "ANGLE"
    mod.angle_limit = math.radians(30)
    bpy.context.view_layer.objects.active = obj
    obj.select_set(True)
    bpy.ops.object.modifier_apply(modifier=mod.name)
    for poly in obj.data.polygons:
        poly.use_smooth = True
    obj.data.update()
    return len(obj.data.vertices)


def box(name, size, loc, material, collection):
    bpy.ops.mesh.primitive_cube_add(size=1, location=loc)
    obj = bpy.context.active_object
    obj.name = name
    obj.scale = size
    bpy.ops.object.transform_apply(scale=True)
    obj.data.materials.append(material)
    if obj.users_collection:
        for c in list(obj.users_collection):
            c.objects.unlink(obj)
    collection.objects.link(obj)
    return obj


def bone(arm, name, head, tail, parent=None):
    b = arm.edit_bones.new(name)
    b.head = Vector(head)
    b.tail = Vector(tail)
    if parent:
        b.parent = arm.edit_bones[parent]
    return b


def build():
    reset()
    col = bpy.data.collections.new("daya_pureshine")
    bpy.context.scene.collection.children.link(col)

    mats = {
        "skin": mat("daya_skin", SKIN, 0.55),
        "hair": mat("daya_hair", HAIR, 0.35, 0.05),
        "dress": mat("daya_dress", DRESS, 0.4),
        "pink": mat("daya_pink", PINK, 0.35),
        "gold": mat("daya_gold", GOLD, 0.25, 0.4),
        "shoe": mat("daya_shoe", SHOE, 0.4),
        "eye": mat("daya_eye", EYE, 0.2),
    }

    # Armature: Y-up-friendly Blender Z-up standing figure, about 1.7 units tall.
    bpy.ops.object.armature_add(enter_editmode=True, location=(0, 0, 0))
    arm_obj = bpy.context.active_object
    arm_obj.name = "Armature"
    arm = arm_obj.data
    arm.name = "daya_armature"
    arm.edit_bones.remove(arm.edit_bones[0])

    bone(arm, "pelvis", (0, 0, 0.92), (0, 0, 1.02))
    bone(arm, "spine", (0, 0, 1.02), (0, 0, 1.22), "pelvis")
    bone(arm, "chest", (0, 0, 1.22), (0, 0, 1.40), "spine")
    bone(arm, "neck", (0, 0, 1.40), (0, 0, 1.48), "chest")
    bone(arm, "head", (0, 0, 1.48), (0, 0, 1.68), "neck")
    bone(arm, "hair_L", (-0.08, 0.02, 1.62), (-0.22, 0.04, 1.15), "head")
    bone(arm, "hair_R", (0.08, 0.02, 1.62), (0.22, 0.04, 1.15), "head")
    bone(arm, "bangs", (0, -0.08, 1.64), (0, -0.12, 1.50), "head")

    for side, sx in (("L", -1), ("R", 1)):
        bone(arm, f"shoulder_{side}", (sx * 0.08, 0, 1.36), (sx * 0.18, 0, 1.36), "chest")
        bone(arm, f"upper_arm_{side}", (sx * 0.18, 0, 1.36), (sx * 0.18, 0, 1.12), f"shoulder_{side}")
        bone(arm, f"forearm_{side}", (sx * 0.18, 0, 1.12), (sx * 0.18, 0, 0.92), f"upper_arm_{side}")
        bone(arm, f"hand_{side}", (sx * 0.18, 0, 0.92), (sx * 0.18, 0, 0.82), f"forearm_{side}")
        bone(arm, f"thigh_{side}", (sx * 0.08, 0, 0.92), (sx * 0.09, 0, 0.52), "pelvis")
        bone(arm, f"shin_{side}", (sx * 0.09, 0, 0.52), (sx * 0.09, 0, 0.12), f"thigh_{side}")
        bone(arm, f"foot_{side}", (sx * 0.09, 0, 0.12), (sx * 0.09, -0.08, 0.04), f"shin_{side}")
        bone(arm, f"skirt_{side}", (sx * 0.06, 0, 0.98), (sx * 0.16, 0, 0.72), "pelvis")
    bone(arm, "skirt_F", (0, -0.04, 0.98), (0, -0.12, 0.70), "pelvis")
    bone(arm, "skirt_B", (0, 0.04, 0.98), (0, 0.10, 0.72), "pelvis")
    bone(arm, "bow", (0, 0.06, 1.38), (0, 0.14, 1.32), "chest")

    bpy.ops.object.mode_set(mode="OBJECT")

    parts = []

    def add(name, size, loc, material, bone_name):
        obj = box(name, size, loc, mats[material], col)
        obj.parent = arm_obj
        obj.parent_type = "BONE"
        obj.parent_bone = bone_name
        # Keep world location after bone parent: use bone-relative via matrix.
        # Simpler: parent with keep transform.
        parts.append(obj)
        return obj

    # Parent with keep-transform so boxes stay where placed.
    def place(name, size, loc, material, bone_name):
        obj = box(name, size, loc, mats[material], col)
        obj.parent = arm_obj
        obj.parent_type = "BONE"
        obj.parent_bone = bone_name
        bone_mat = arm_obj.pose.bones[bone_name].matrix
        # After setting parent_type BONE, Blender uses the bone matrix.
        # Re-set matrix_parent_inverse so the mesh stays at loc.
        obj.matrix_parent_inverse = (arm_obj.matrix_world @ bone_mat).inverted()
        parts.append((name, bone_name))
        return obj

    # Body parts (world positions, then bind).
    specs = [
        ("pelvis", (0.16, 0.12, 0.10), (0, 0, 0.96), "dress", "pelvis"),
        ("spine", (0.14, 0.11, 0.18), (0, 0, 1.12), "dress", "spine"),
        ("chest", (0.20, 0.12, 0.16), (0, 0, 1.32), "dress", "chest"),
        ("neck", (0.06, 0.06, 0.08), (0, 0, 1.44), "skin", "neck"),
        ("head", (0.16, 0.15, 0.18), (0, 0, 1.58), "skin", "head"),
        ("bangs", (0.16, 0.06, 0.08), (0, -0.08, 1.66), "hair", "bangs"),
        ("hair_L", (0.08, 0.08, 0.42), (-0.16, 0.02, 1.38), "hair", "hair_L"),
        ("hair_R", (0.08, 0.08, 0.42), (0.16, 0.02, 1.38), "hair", "hair_R"),
        ("eye_L", (0.035, 0.02, 0.03), (-0.045, -0.08, 1.60), "eye", "head"),
        ("eye_R", (0.035, 0.02, 0.03), (0.045, -0.08, 1.60), "eye", "head"),
        ("bow", (0.12, 0.06, 0.08), (0, 0.08, 1.36), "pink", "bow"),
        ("gem", (0.05, 0.04, 0.05), (0, -0.08, 1.28), "gold", "chest"),
    ]
    for side, sx in (("L", -1), ("R", 1)):
        specs += [
            (f"shoulder_{side}", (0.08, 0.08, 0.08), (sx * 0.14, 0, 1.36), "dress", f"shoulder_{side}"),
            (f"upper_arm_{side}", (0.07, 0.07, 0.22), (sx * 0.18, 0, 1.24), "skin", f"upper_arm_{side}"),
            (f"forearm_{side}", (0.06, 0.06, 0.18), (sx * 0.18, 0, 1.02), "skin", f"forearm_{side}"),
            (f"hand_{side}", (0.05, 0.04, 0.08), (sx * 0.18, 0, 0.88), "skin", f"hand_{side}"),
            (f"cuff_{side}", (0.075, 0.075, 0.04), (sx * 0.18, 0, 1.14), "pink", f"forearm_{side}"),
            (f"thigh_{side}", (0.08, 0.08, 0.36), (sx * 0.085, 0, 0.72), "skin", f"thigh_{side}"),
            (f"shin_{side}", (0.065, 0.065, 0.36), (sx * 0.09, 0, 0.32), "skin", f"shin_{side}"),
            (f"shoe_{side}", (0.07, 0.12, 0.06), (sx * 0.09, -0.03, 0.06), "shoe", f"foot_{side}"),
            (f"skirt_{side}", (0.10, 0.06, 0.26), (sx * 0.12, 0, 0.84), "dress", f"skirt_{side}"),
        ]
    specs += [
        ("skirt_F", (0.18, 0.06, 0.28), (0, -0.08, 0.82), "dress", "skirt_F"),
        ("skirt_B", (0.16, 0.06, 0.26), (0, 0.07, 0.84), "dress", "skirt_B"),
    ]

    meshes = []
    vert_before = 0
    vert_after = 0
    for name, size, loc, material, bone_name in specs:
        obj = box(name, Vector(size), loc, mats[material], col)
        vert_before += len(obj.data.vertices)
        bpy.ops.object.select_all(action="DESELECT")
        vert_after += soften(obj)
        meshes.append((obj, bone_name))
    print(f"postprocess bevel verts {vert_before} -> {vert_after}")

    # Bind with automatic weights-like hard parent (one bone per part).
    for obj, bone_name in meshes:
        world = obj.matrix_world.copy()
        obj.parent = arm_obj
        obj.parent_type = "BONE"
        obj.parent_bone = bone_name
        obj.matrix_world = world

    # Idle: gentle sway so parts move independently (24 frames, loop).
    scene = bpy.context.scene
    scene.frame_start = 1
    scene.frame_end = 24
    arm_obj.animation_data_create()
    action = bpy.data.actions.new("idle")
    arm_obj.animation_data.action = action

    def key_bone(name, frame, rot_euler):
        pb = arm_obj.pose.bones[name]
        pb.rotation_mode = "XYZ"
        pb.rotation_euler = rot_euler
        pb.keyframe_insert("rotation_euler", frame=frame)

    sway = [
        ("chest", 0.04),
        ("head", 0.06),
        ("hair_L", 0.12),
        ("hair_R", -0.12),
        ("bangs", 0.05),
        ("skirt_F", 0.08),
        ("skirt_B", -0.06),
        ("skirt_L", 0.07),
        ("skirt_R", -0.07),
        ("upper_arm_L", 0.05),
        ("upper_arm_R", -0.05),
        ("bow", 0.1),
    ]
    for frame, phase in ((1, 0.0), (12, 1.0), (24, 0.0)):
        scene.frame_set(frame)
        for name, amp in sway:
            ang = amp * math.sin(phase * math.pi)
            axis = (ang, 0, 0) if name.startswith("skirt") or name == "bow" else (0, ang, 0)
            if name.startswith("hair"):
                axis = (0, 0, ang)
            key_bone(name, frame, axis)

    if action:
        action.use_fake_user = True

    # Preview stills: rest pose and mid-idle, so part motion is visible.
    preview_dir = os.path.join(os.path.dirname(os.path.dirname(os.path.dirname(__file__))), ".superpowers", "sdd", "ui-3d-table")
    os.makedirs(preview_dir, exist_ok=True)
    cam_data = bpy.data.cameras.new("preview_cam")
    cam_data.lens = 50
    cam = bpy.data.objects.new("preview_cam", cam_data)
    bpy.context.scene.collection.objects.link(cam)
    target = Vector((0, 0, 0.9))
    cam.location = Vector((1.6, -2.4, 1.35))
    cam.rotation_euler = (target - cam.location).to_track_quat("-Z", "Y").to_euler()
    scene.camera = cam
    scene.render.engine = "BLENDER_WORKBENCH"
    scene.render.resolution_x = 720
    scene.render.resolution_y = 960
    scene.render.image_settings.file_format = "PNG"
    scene.display.shading.light = "STUDIO"
    scene.display.shading.color_type = "MATERIAL"
    for frame, label in ((1, "rest"), (12, "idle")):
        scene.frame_set(frame)
        scene.render.filepath = os.path.join(preview_dir, f"daya-pureshine-{label}.png")
        bpy.ops.render.render(write_still=True)
        print("preview", scene.render.filepath)

    # Sanity: every mesh stays near the figure after bone parenting.
    stray = []
    for obj, bone_name in meshes:
        z = obj.matrix_world.translation.z
        if z < -0.2 or z > 2.4:
            stray.append((obj.name, bone_name, round(z, 3)))
    print("stray_parts", stray or "none")
    print("bones", len(arm_obj.data.bones), "action", action.name if action else None)

    dest = out_dir()
    os.makedirs(dest, exist_ok=True)
    path = os.path.join(dest, OUT_NAME)
    bpy.ops.object.select_all(action="DESELECT")
    arm_obj.select_set(True)
    for obj, _ in meshes:
        obj.select_set(True)
    bpy.context.view_layer.objects.active = arm_obj
    bpy.ops.export_scene.gltf(
        filepath=path,
        export_format="GLB",
        use_selection=True,
        export_animations=True,
        export_yup=True,
    )
    print("wrote", path, "parts", len(meshes))


if __name__ == "__main__":
    build()
