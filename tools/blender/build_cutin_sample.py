"""Seated cut-in sample of 다야(퓨어샤인), modeled from the 2D pose silhouette.

Original meshes only. Reference: asset-work/daya-pureshine/motion/poses/00.png
"""
import os
import sys

import bpy
from mathutils import Vector


def out_dir():
    if "--" in sys.argv:
        args = sys.argv[sys.argv.index("--") + 1 :]
        if args:
            return args[0]
    return r"D:\Trickcalmegamahjong\asset-work\daya-pureshine\samples\cutin-3d"


def mat(name, color, rough=0.45, metal=0.0):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    bsdf = m.node_tree.nodes.get("Principled BSDF")
    if bsdf:
        bsdf.inputs["Base Color"].default_value = (*color, 1)
        bsdf.inputs["Roughness"].default_value = rough
        if "Metallic" in bsdf.inputs:
            bsdf.inputs["Metallic"].default_value = metal
    return m


def add(kind, name, loc, scale, material, rot=(0, 0, 0)):
    op = {
        "uv": bpy.ops.mesh.primitive_uv_sphere_add,
        "ico": bpy.ops.mesh.primitive_ico_sphere_add,
        "cube": bpy.ops.mesh.primitive_cube_add,
    }[kind]
    op(location=loc, rotation=rot)
    obj = bpy.context.active_object
    obj.name = name
    obj.scale = scale
    bpy.ops.object.shade_smooth()
    obj.data.materials.append(material)
    return obj


def build():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    hair = mat("hair", (0.78, 0.82, 0.88), 0.35)
    skin = mat("skin", (0.96, 0.80, 0.74), 0.5)
    dress = mat("dress", (0.62, 0.82, 0.95), 0.4)
    bow = mat("bow", (0.45, 0.72, 0.95), 0.35)
    gold = mat("gold", (0.95, 0.78, 0.28), 0.25, 0.45)
    eye = mat("eye", (0.95, 0.78, 0.2), 0.2, 0.2)
    blush = mat("blush", (0.95, 0.55, 0.6), 0.6)
    glove = mat("glove", (0.96, 0.96, 0.98), 0.4)
    horn = mat("horn", (0.85, 0.9, 0.95), 0.15, 0.15)

    # Head and face, seated bust matching pose 00.
    add("uv", "head", (0, 0, 1.15), (0.38, 0.36, 0.36), skin)
    add("uv", "eye.L", (-0.12, -0.34, 1.18), (0.06, 0.03, 0.07), eye)
    add("uv", "eye.R", (0.12, -0.34, 1.18), (0.06, 0.03, 0.07), eye)
    add("uv", "blush.L", (-0.20, -0.30, 1.08), (0.05, 0.02, 0.035), blush)
    add("uv", "blush.R", (0.20, -0.30, 1.08), (0.05, 0.02, 0.035), blush)
    add("uv", "ear.L", (-0.36, -0.02, 1.12), (0.05, 0.03, 0.09), skin)
    add("uv", "ear.R", (0.36, -0.02, 1.12), (0.05, 0.03, 0.09), skin)

    add("uv", "hair_cap", (0, 0.06, 1.32), (0.42, 0.38, 0.18), hair)
    for i, x in enumerate((-0.16, -0.05, 0.05, 0.16)):
        add("uv", f"bangs.{i}", (x, -0.16, 1.42), (0.07, 0.06, 0.10), hair)
    add("uv", "hair.L", (-0.52, 0.08, 0.55), (0.12, 0.14, 0.48), hair)
    add("uv", "hair.R", (0.52, 0.08, 0.55), (0.12, 0.14, 0.48), hair)
    add("ico", "horn.L", (-0.22, -0.02, 1.58), (0.10, 0.10, 0.10), horn)
    add("ico", "horn.R", (0.22, -0.02, 1.58), (0.10, 0.10, 0.10), horn)
    add("uv", "flower", (0.0, -0.06, 1.64), (0.07, 0.07, 0.03), glove)
    add("ico", "flower_star", (0.0, -0.10, 1.66), (0.035, 0.035, 0.035), gold)

    add("uv", "torso", (0, 0.0, 0.62), (0.26, 0.16, 0.18), dress)
    add("uv", "skirt", (0, 0.02, 0.40), (0.32, 0.22, 0.12), dress)
    add("uv", "bow.L", (-0.09, -0.14, 0.78), (0.07, 0.03, 0.05), bow)
    add("uv", "bow.R", (0.09, -0.14, 0.78), (0.07, 0.03, 0.05), bow)
    add("ico", "bow_star", (0, -0.16, 0.78), (0.04, 0.04, 0.04), gold)

    add("uv", "arm.L", (-0.28, -0.22, 0.58), (0.07, 0.07, 0.16), skin, (1.1, 0, 0.3))
    add("uv", "arm.R", (0.28, -0.22, 0.58), (0.07, 0.07, 0.16), skin, (1.1, 0, -0.3))
    add("uv", "glove.L", (-0.14, -0.42, 0.38), (0.09, 0.07, 0.06), glove)
    add("uv", "glove.R", (0.14, -0.42, 0.38), (0.09, 0.07, 0.06), glove)

    dest = out_dir()
    os.makedirs(dest, exist_ok=True)
    glb = os.path.join(dest, "daya-cutin-sample.glb")
    bpy.ops.export_scene.gltf(filepath=glb, export_format="GLB", export_yup=True)

    scene = bpy.context.scene
    cam_data = bpy.data.cameras.new("cam")
    cam_data.lens = 60
    cam = bpy.data.objects.new("cam", cam_data)
    scene.collection.objects.link(cam)
    target = Vector((0, 0, 0.95))
    cam.location = Vector((0.0, -3.6, 1.15))
    cam.rotation_euler = (target - cam.location).to_track_quat("-Z", "Y").to_euler()
    scene.camera = cam
    world = bpy.data.worlds.new("w")
    scene.world = world
    world.use_nodes = True
    bg = world.node_tree.nodes.get("Background")
    if bg:
        bg.inputs[0].default_value = (0.06, 0.12, 0.10, 1)
    key = bpy.data.lights.new("key", "AREA")
    key.energy = 250
    key_obj = bpy.data.objects.new("key", key)
    key_obj.location = (1.2, -1.5, 2.4)
    scene.collection.objects.link(key_obj)
    scene.render.engine = "BLENDER_EEVEE"
    scene.render.resolution_x = 720
    scene.render.resolution_y = 720
    scene.render.filepath = os.path.join(dest, "daya-cutin-sample.png")
    scene.render.image_settings.file_format = "PNG"
    bpy.ops.render.render(write_still=True)
    print("wrote", glb)


if __name__ == "__main__":
    build()
