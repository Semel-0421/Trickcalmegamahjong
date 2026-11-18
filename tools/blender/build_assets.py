"""Build the 3D table assets: tile.glb, riichi_stick.glb, table.glb.

    blender -b -P tools/blender/build_assets.py -- client/public/models [--preview <dir>]

Everything is generated from code, no imported art, so the repo stays free of ripped assets.
Coordinates follow the client scene: 1 unit = one tile width, scene +z (my seat) = Blender -Y,
scene +y (up) = Blender +Z. The glTF exporter converts Blender Z-up to glTF Y-up.

Design: a compact automatic table in the spirit of commercial 全自動麻雀卓 (sunken wall slots,
central score panel, per-seat stick trays, wooden cabinet frame) dressed with Trickcal motifs:
world-tree green felt, warm walnut frame, elif-gold trim and sprout corner caps.
"""
import math
import os
import sys

import bmesh
import bpy
from mathutils import Euler, Vector

# ---- palette -------------------------------------------------------------------------------
FELT = (0.012, 0.075, 0.06, 1)
FELT_DARK = (0.006, 0.04, 0.034, 1)
WALNUT = (0.16, 0.085, 0.055, 1)
GOLD = (0.85, 0.62, 0.17, 1)
IVORY = (0.96, 0.9, 0.76, 1)
TILE_BACK = (0.1, 0.42, 0.3, 1)  # world-tree green
PANEL = (0.03, 0.05, 0.05, 1)
RED = (0.78, 0.12, 0.16, 1)
SPROUT = (0.35, 0.72, 0.38, 1)

TILE_W, TILE_H, TILE_T = 1.0, 1.4, 0.7


def mat(name, color, rough=0.6, metal=0.0, emit=None, emit_strength=0.0):
    m = bpy.data.materials.get(name) or bpy.data.materials.new(name)
    m.use_nodes = True
    bsdf = m.node_tree.nodes["Principled BSDF"]
    bsdf.inputs["Base Color"].default_value = color
    bsdf.inputs["Roughness"].default_value = rough
    bsdf.inputs["Metallic"].default_value = metal
    if emit:
        bsdf.inputs["Emission Color"].default_value = emit
        bsdf.inputs["Emission Strength"].default_value = emit_strength
    m.diffuse_color = color
    return m


def make_object(name, bm, materials):
    # mirroring z (scene -> Blender) flips winding; fix it before export
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    for m in materials:
        mesh.materials.append(m)
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(obj)
    return obj


def add_box(bm, center, size, slot=0, bevel=0.0, segments=2):
    """Box in scene coordinates (x, y_up, z_toward_me). Returns the new faces."""
    cx, cy, cz = center
    sx, sy, sz = size
    before = set(bm.faces)
    res = bmesh.ops.create_cube(bm, size=1.0)
    verts = res["verts"]
    for v in verts:
        v.co = Vector((cx + v.co.x * sx, -(cz + v.co.y * sz), cy + v.co.z * sy))
    if bevel > 0:
        edges = list({e for v in verts for e in v.link_edges})
        bmesh.ops.bevel(bm, geom=edges, offset=bevel, segments=segments, profile=0.5, affect="EDGES")
    # bevel replaces the original faces, so tag everything this box added
    faces = [f for f in bm.faces if f not in before]
    for f in faces:
        f.material_index = slot
    return faces


def add_cyl(bm, center, radius, height, slot=0, verts=24, scale_xy=(1, 1)):
    cx, cy, cz = center
    res = bmesh.ops.create_cone(
        bm, cap_ends=True, cap_tris=False, segments=verts, radius1=radius, radius2=radius, depth=height,
    )
    for v in res["verts"]:
        v.co = Vector((cx + v.co.x * scale_xy[0], -(cz + v.co.y * scale_xy[1]), cy + v.co.z))
    for f in {f for v in res["verts"] for f in v.link_faces}:
        f.material_index = slot


def rotate_seat(x, z, k):
    """Rotate a scene (x, z) point to seat k (0 = my side, 1 = right, ...)."""
    for _ in range(k):
        x, z = z, -x
    return x, z


def tri_count(obj):
    depsgraph = bpy.context.evaluated_depsgraph_get()
    mesh = obj.evaluated_get(depsgraph).to_mesh()
    mesh.calc_loop_triangles()
    n = len(mesh.loop_triangles)
    obj.evaluated_get(depsgraph).to_mesh_clear()
    return n


# ---- tile ----------------------------------------------------------------------------------
def build_tile():
    """Ivory front (print on glTF +z), world-tree green back. Slots: 0 face, 1 ivory, 2 back."""
    bm = bmesh.new()
    res = bmesh.ops.create_cube(bm, size=1.0)
    for v in res["verts"]:
        v.co = Vector((v.co.x * TILE_W, v.co.y * TILE_T, v.co.z * TILE_H))
    # a loop at the thickness middle so the sides split into ivory (front) and green (back)
    geom = list(bm.verts) + list(bm.edges) + list(bm.faces)
    bmesh.ops.bisect_plane(bm, geom=geom, plane_co=(0, 0, 0), plane_no=(0, 1, 0))
    edges = [e for e in bm.edges if not all(abs(v.co.y) < 1e-6 for v in e.verts)]
    bmesh.ops.bevel(bm, geom=edges, offset=0.07, segments=2, profile=0.5, affect="EDGES")
    bmesh.ops.triangulate(bm, faces=list(bm.faces))
    front = []
    for f in bm.faces:
        c = f.calc_center_median()
        if f.normal.y < -0.99:
            f.material_index = 0
            front.append(f)
        elif c.y < 0:
            f.material_index = 1
        else:
            f.material_index = 2
    # UV on the flat front face only: the whole atlas cell maps to it (v up, like the atlas)
    uv = bm.loops.layers.uv.new("UVMap")
    xs = [v.co.x for f in front for v in f.verts]
    zs = [v.co.z for f in front for v in f.verts]
    x0, x1, z0, z1 = min(xs), max(xs), min(zs), max(zs)
    for f in bm.faces:
        for loop in f.loops:
            p = loop.vert.co
            loop[uv].uv = ((p.x - x0) / (x1 - x0), (p.z - z0) / (z1 - z0)) if f.material_index == 0 else (0, 0)
    return make_object("tile", bm, [
        mat("tile_face", IVORY, 0.45),
        mat("tile_ivory", IVORY, 0.5),
        mat("tile_back", TILE_BACK, 0.4),
    ])


# ---- riichi stick (1000 points) --------------------------------------------------------------
def build_stick():
    """4.0 x 0.42 x 0.42, lying along x. Slots: 0 ivory body, 1 gold caps, 2 red dot."""
    bm = bmesh.new()
    L, T = 4.0, 0.42
    res = bmesh.ops.create_cube(bm, size=1.0)
    for v in res["verts"]:
        v.co = Vector((v.co.x * L, v.co.y * T, v.co.z * T))
    geom = list(bm.verts) + list(bm.edges) + list(bm.faces)
    for sign in (-1, 1):
        cut = bmesh.ops.bisect_plane(bm, geom=list(bm.verts) + list(bm.edges) + list(bm.faces),
                                     plane_co=(sign * 1.62, 0, 0), plane_no=(1, 0, 0))
    edges = [e for e in bm.edges if not all(abs(abs(v.co.x) - 1.62) < 1e-6 for v in e.verts)]
    bmesh.ops.bevel(bm, geom=edges, offset=0.06, segments=1, profile=0.5, affect="EDGES")
    for f in bm.faces:
        f.material_index = 1 if abs(f.calc_center_median().x) > 1.62 else 0
    # gold ring + red dot on top (the 1000-point mark), a coin of Elif's gold
    add_cyl(bm, (0, T / 2 + 0.005, 0), 0.17, 0.012, slot=1, verts=20)
    add_cyl(bm, (0, T / 2 + 0.014, 0), 0.115, 0.012, slot=2, verts=20)
    bmesh.ops.triangulate(bm, faces=list(bm.faces))
    return make_object("riichi_stick", bm, [
        mat("stick_body", IVORY, 0.4), mat("stick_gold", GOLD, 0.35, 0.35), mat("stick_red", RED, 0.4),
    ])


# ---- table -----------------------------------------------------------------------------------
def build_table():
    """Top at y = 0. 1 unit = 21 mm. Outer 940 mm (REXX3) => half 22.4.

    The published spec has no inner-felt size; the rail is taken as 55 mm,
    so the felt half is 19.8. Wall ring 12.6, hands 16.2 (see layout.ts).
    """
    bm = bmesh.new()
    S = {"felt": 0, "dark": 1, "wood": 2, "gold": 3, "panel": 4, "sprout": 5, "glow": 6}
    HALF, OUT = 19.8, 22.4
    # felt slab and cabinet
    add_box(bm, (0, -0.15, 0), (2 * HALF, 0.3, 2 * HALF), S["felt"])
    add_box(bm, (0, -1.6, 0), (2 * OUT - 1.0, 2.6, 2 * OUT - 1.0), S["wood"], bevel=0.25)
    # frame: four bars around the felt, top y = 0.6
    bar = OUT - HALF
    mid = (OUT + HALF) / 2
    add_box(bm, (0, 0.0, -mid), (2 * OUT, 1.2, bar), S["wood"], bevel=0.12)
    add_box(bm, (0, 0.0, mid), (2 * OUT, 1.2, bar), S["wood"], bevel=0.12)
    add_box(bm, (-mid, 0.0, 0), (bar, 1.2, 2 * HALF), S["wood"], bevel=0.12)
    add_box(bm, (mid, 0.0, 0), (bar, 1.2, 2 * HALF), S["wood"], bevel=0.12)
    # gold inlay along the inner edge of the frame
    for k in range(4):
        x, z = rotate_seat(0, HALF + 0.02, k)
        horizontal = k % 2 == 0
        add_box(bm, (x, 0.62, z), (2 * HALF if horizontal else 0.16, 0.05, 0.16 if horizontal else 2 * HALF), S["gold"])
    # sunken wall slots: the automatic table lifts the walls out of these
    for k in range(4):
        x, z = rotate_seat(0, 12.6, k)
        horizontal = k % 2 == 0
        add_box(bm, (x, 0.012, z), (18.8 if horizontal else 2.0, 0.03, 2.0 if horizontal else 18.8), S["dark"])
    # per-seat stick tray with a groove for the riichi stick
    for k in range(4):
        x, z = rotate_seat(0, 18.4, k)
        horizontal = k % 2 == 0
        w, d = (11.0, 1.7) if horizontal else (1.7, 11.0)
        add_box(bm, (x, 0.012, z), (w, 0.024, d), S["dark"])
        gx, gz = (4.4, 0.5) if horizontal else (0.5, 4.4)
        add_box(bm, (x, 0.03, z), (gx, 0.03, gz), S["panel"])
        for sign in (-1, 1):
            ex, ez = rotate_seat(sign * 5.6, 14.7, k)
            add_box(bm, (ex, 0.03, ez), (0.12 if horizontal else 1.7, 0.04, 1.7 if horizontal else 0.12), S["gold"])
    # central score panel with a gold ring and a soft glowing line (the table's display)
    add_box(bm, (0, 0.04, 0), (10.5, 0.08, 10.5), S["panel"], bevel=0.08, segments=1)
    for k in range(4):
        x, z = rotate_seat(0, 5.4, k)
        horizontal = k % 2 == 0
        add_box(bm, (x, 0.09, z), (10.7 if horizontal else 0.16, 0.04, 0.16 if horizontal else 10.7), S["gold"])
        gx, gz = rotate_seat(0, 4.7, k)
        add_box(bm, (gx, 0.09, gz), (9.0 if horizontal else 0.06, 0.02, 0.06 if horizontal else 9.0), S["glow"])
    # world-tree sprout caps on the four corners of the frame
    for k in range(4):
        x, z = rotate_seat(OUT - 0.9, OUT - 0.9, k)
        add_cyl(bm, (x, 0.64, z), 0.85, 0.12, S["gold"], verts=16)
        add_cyl(bm, (x, 0.72, z), 0.55, 0.12, S["sprout"], verts=16)
        add_cyl(bm, (x, 0.8, z), 0.22, 0.12, S["gold"], verts=12)
    bmesh.ops.triangulate(bm, faces=list(bm.faces))
    return make_object("table", bm, [
        mat("table_felt", FELT, 1.0), mat("table_felt_dark", FELT_DARK, 1.0), mat("table_wood", WALNUT, 0.45),
        mat("table_gold", GOLD, 0.4, 0.35), mat("table_panel", PANEL, 0.25),
        mat("table_sprout", SPROUT, 0.6), mat("table_glow", (1, 0.8, 0.4, 1), 0.5, 0, (1, 0.75, 0.35, 1), 2.0),
    ])


# ---- export / preview --------------------------------------------------------------------------
def fresh_scene():
    if bpy.app.background:
        bpy.ops.wm.read_factory_settings(use_empty=True)
    else:
        scene = bpy.data.scenes.new("TrickcalAssets")
        bpy.context.window.scene = scene


def export(obj, path):
    bpy.ops.object.select_all(action="DESELECT")
    obj.select_set(True)
    bpy.context.view_layer.objects.active = obj
    bpy.ops.export_scene.gltf(
        filepath=path, export_format="GLB", use_selection=True, export_apply=True, export_yup=True,
        export_cameras=False, export_lights=False,
    )
    print(f"{os.path.basename(path)}: {os.path.getsize(path)} bytes, {tri_count(obj)} tris")


def preview(out_dir, objs):
    """Render the table from the game camera and a tile close-up (needs a GPU-less engine: Workbench)."""
    scene = bpy.context.scene
    scene.render.engine = "BLENDER_EEVEE" if "BLENDER_EEVEE" in bpy.types.RenderSettings.bl_rna.properties["engine"].enum_items else "BLENDER_WORKBENCH"
    scene.render.resolution_x, scene.render.resolution_y = 1280, 720
    scene.view_settings.view_transform = "Standard"
    scene.world = bpy.data.worlds.new("w")
    scene.world.use_nodes = True
    scene.world.node_tree.nodes["Background"].inputs[0].default_value = (0.05, 0.1, 0.09, 1)
    sun = bpy.data.objects.new("sun", bpy.data.lights.new("sun", "SUN"))
    sun.data.energy = 3.0
    sun.rotation_euler = Euler((math.radians(50), 0, math.radians(20)))
    scene.collection.objects.link(sun)
    cam = bpy.data.objects.new("cam", bpy.data.cameras.new("cam"))
    scene.collection.objects.link(cam)
    scene.camera = cam

    def shot(name, loc, look, lens=50):
        cam.location = loc
        cam.data.lens = lens
        direction = Vector(look) - Vector(loc)
        cam.rotation_euler = direction.to_track_quat("-Z", "Y").to_euler()
        scene.render.filepath = os.path.join(out_dir, name)
        bpy.ops.render.render(write_still=True)

    table, tile, stick = objs
    # sample tiles on the table like the client: my hand standing, some river tiles flat
    for i in range(13):
        t = tile.copy()
        t.location = (-6 + i, -16.2, 0.7)
        scene.collection.objects.link(t)
    for i in range(6):
        t = tile.copy()
        t.location = (-3.75 + i * 1.5, -6.4, 0.35)
        t.rotation_euler = Euler((math.radians(90), 0, 0))
        scene.collection.objects.link(t)
    s = stick.copy()
    s.location = (0, -18.4, 0.21)
    scene.collection.objects.link(s)
    shot("table.png", (0, -34, 42), (0, -5, 0), 34)  # same view as the web camera
    for o in list(scene.objects):
        if o.name.startswith(("tile.", "riichi_stick.")):
            scene.collection.objects.unlink(o)
    shot("top.png", (0, -0.01, 45), (0, 0, 0), 29.4)
    shot("tile.png", (0.9, -2.2, 1.1), (0, 0, 0.7), 60)
    shot("stick.png", (0, -18.4 - 3.2, 2.2), (0, -18.4, 0.2), 70)


def main():
    argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    out_dir = argv[0] if argv else "client/public/models"
    preview_dir = argv[argv.index("--preview") + 1] if "--preview" in argv else None
    os.makedirs(out_dir, exist_ok=True)
    fresh_scene()
    tile, stick, table = build_tile(), build_stick(), build_table()
    export(tile, os.path.join(out_dir, "tile.glb"))
    export(stick, os.path.join(out_dir, "riichi_stick.glb"))
    export(table, os.path.join(out_dir, "table.glb"))
    if preview_dir:
        os.makedirs(preview_dir, exist_ok=True)
        preview(preview_dir, (table, tile, stick))


main()
