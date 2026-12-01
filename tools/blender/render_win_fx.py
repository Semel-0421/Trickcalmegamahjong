"""Render the win-tier (mangan and up) effect layers as transparent PNG sequences.

    blender -b -P tools/blender/render_win_fx.py -- <out_dir> --tier t1|t2|t3|t4|all [--preview]

Output: <out_dir>/<tier>/<layer>/####.png (+ <tier>/meta.json for pack_fx_sheets.py).
Layers: back (pillar, rays, table rings), front (tile edge glow, flash, sparks, falling light),
stamp (3D grade text; t2 renders two variants: stamp = haneman, stamp_b = baiman).
Design 27 section 6a: square frames, every effect is centred on the winning tile. The tile
itself is NOT rendered (the game draws it). Anchor = (0.5, 0.7) of the frame (x from the left,
y from the top) = tile centre; the tile is 2 x 2.8 world units in a 16 unit wide frame, so the
client scales a sheet by `scale` = frame width / tile width = 8.
Camera: perspective (85 mm), 30 degrees above the table, shifted so the tile centre lands on the
anchor. Table plane rings are flat on z=0 and read as ellipses; everything else lives on a
camera-facing plane through the tile centre (undistorted, so the glow rectangle matches the
game's tile exactly). Cel look = constant colour ramps; glows are emission; Freestyle outlines
the stamp only. T4 additive layers are white so the client can tint them with the theme colour.
"""
import json
import math
import os
import random
import sys

import bpy
from bpy_extras.object_utils import world_to_camera_view
from mathutils import Vector

FPS, STAMP_FRAMES, RES = 24, 18, 1280  # RES: supersampled, pack_fx_sheets.py downsamples (Lanczos)
FRAME_UNITS, TILE_W, TILE_H = 16.0, 2.0, 2.8  # frame width / tile size in world units
ANCHOR = (0.5, 0.7)
ELEV, LENS = 30.0, 85.0
TC = TILE_H / 2  # tile centre height above the table
FONTS = [os.environ.get("WINFX_FONT", ""), "C:/Windows/Fonts/YuGothB.ttc", "C:/Windows/Fonts/BIZ-UDGothicB.ttc",
         "C:/Windows/Fonts/msgothic.ttc", "C:/Windows/Fonts/meiryob.ttc"]
T0 = (0, 0, 0, 0)


def pal(white):
    """Cel colour stops (position, rgba) for each effect; white = T4 tintable set.

    Additive layers: the outer stops fade in alpha only, with a pale gold colour (never a dark orange: dim
    orange over a dark table reads as brown). pack_fx_sheets.py also cuts the dim toe and adds the bloom.
    """
    if white:
        w = lambda a: (1, 1, 1, a)
        c = lambda a: (1, .97, .88, a)  # slight warm core so the untinted sheet is not grey
        return dict(
            glow=[(0, T0), (.07, c(1)), (.2, c(.85)), (.42, w(.5)), (.7, w(.22)), (1, (1, 1, 1, 0))],
            pillar=[(0, T0), (.06, w(.3)), (.2, w(.6)), (.4, w(.75)), (.75, c(.95))],
            ray=[(0, T0), (.08, w(.4)), (.3, w(.8)), (.6, c(1))],
            ring=[(0, T0), (.78, T0), (.8, w(.7)), (.88, c(1)), (.95, c(1)), (.985, w(.5)), (1, T0)],
            spark=[(0, T0), (.25, c(1)), (.6, c(1))],
            flash=[(0, c(1)), (.35, c(.9)), (.6, w(.5)), (.85, w(.2)), (1, (1, 1, 1, 0))],
            dot=[(0, c(1)), (.55, w(.8)), (.85, (1, 1, 1, 0))])
    return dict(
        glow=[(0, T0), (.07, (1, .95, .7, 1)), (.2, (1, .82, .3, 1)), (.42, (1, .72, .28, .75)),
              (.7, (1, .66, .26, .32)), (1, (1, .62, .24, 0))],
        pillar=[(0, T0), (.06, (1, .66, .24, .35)), (.2, (1, .74, .24, .7)), (.4, (1, .86, .38, .95)),
                (.7, (1, .96, .7, 1))],
        ray=[(0, T0), (.08, (1, .68, .22, .5)), (.3, (1, .84, .32, .9)), (.6, (1, .96, .7, 1))],
        ring=[(0, T0), (.78, T0), (.8, (1, .84, .42, .8)), (.88, (1, .93, .55, 1)), (.95, (1, 1, .92, 1)),
              (.985, (1, .88, .5, .6)), (1, (1, .88, .5, 0))],
        spark=[(0, (1, .8, .3, 0)), (.25, (1, .9, .5, 1)), (.6, (1, 1, .9, 1))],
        flash=[(0, (1, 1, 1, 1)), (.35, (1, 1, .9, .9)), (.6, (1, .92, .62, .5)), (.85, (1, .84, .4, .2)),
               (1, (1, .84, .4, 0))],
        dot=[(0, (1, 1, .9, 1)), (.55, (1, .9, .5, .8)), (.85, (1, .9, .5, 0))])


STAMP_STOPS = [(0, (.16, .05, .01, 1)), (.22, (.62, .3, .04, 1)), (.5, (.95, .66, .14, 1)), (.82, (1, .92, .55, 1))]

# dur: seconds; s0: stamp start (s); shake feeds the manifest.
# glow_m: edge glow reach (world units); pillar: width (0 = none) / height; rings: final radii (frame half
# width is 8, so >9 leaves the frame); sparks/dots: particle counts.
TIERS = {
    "t1": dict(dur=1.2, s0=.3, shake=(0, 0), stamps={"stamp": "満貫"}, glow_m=.9, pillar=(0, 0), rays=0,
               rings=[5.5], sparks=8, flash=0, dots=0),
    "t2": dict(dur=1.6, s0=.5, shake=(.5, .3), stamps={"stamp": "跳満", "stamp_b": "倍満"}, glow_m=1.1, pillar=(1.7, 7.0),
               rays=0, rings=[6.0, 7.8], sparks=12, flash=0, dots=0),
    "t3": dict(dur=2.0, s0=.6, shake=(.6, .6), stamps={"stamp": "三倍満"}, glow_m=1.3, pillar=(2.6, 8.4), rays=22,
               rings=[6.0, 8.0, 10.5], sparks=18, flash=0, dots=0),
    "t4": dict(dur=2.4, s0=.7, shake=(.7, 1.0), stamps={"stamp": "役満"}, glow_m=1.5, pillar=(3.0, 8.8), rays=30,
               rings=[6.0, 8.5, 11.5], sparks=22, flash=1, dots=36),
}


# ---- helpers -------------------------------------------------------------------------------
def key(o, prop, f, v, idx=-1):
    """Set and keyframe an object property (idx<0: all components) or a node socket ('default_value')."""
    if isinstance(o, bpy.types.NodeSocket):
        o.default_value = v
        o.keyframe_insert("default_value", frame=f)
        return
    cur = getattr(o, prop)
    if idx >= 0:
        cur[idx] = v
    elif hasattr(cur, "__len__"):
        setattr(o, prop, [v] * len(cur))
    else:
        setattr(o, prop, v)
    o.keyframe_insert(prop, index=idx, frame=f)


def alpha_keys(alpha, pts):
    for f, v in pts:
        key(alpha, "", f, v)


def mn(nt, op, a, b=0.0):
    n = nt.nodes.new("ShaderNodeMath")
    n.operation = op
    for i, v in enumerate((a, b)):
        if isinstance(v, bpy.types.NodeSocket):
            nt.links.new(v, n.inputs[i])
        else:
            n.inputs[i].default_value = v
    return n.outputs[0]


def edge_profile(w, h, hw, hh, reach):
    """Signed distance outside a hw x hh rectangle, normalised by reach (inside = clamped to 0 -> transparent)."""
    def f(nt, x, y):
        def axis(c, size, half):
            return mn(nt, "SUBTRACT", mn(nt, "ABSOLUTE", mn(nt, "MULTIPLY", mn(nt, "SUBTRACT", c, .5), size)), half)
        qx, qy = axis(x, w, hw), axis(y, h, hh)
        ax, ay = mn(nt, "MAXIMUM", qx, 0.0), mn(nt, "MAXIMUM", qy, 0.0)
        out = mn(nt, "SQRT", mn(nt, "ADD", mn(nt, "MULTIPLY", ax, ax), mn(nt, "MULTIPLY", ay, ay)))
        ins = mn(nt, "MINIMUM", mn(nt, "MAXIMUM", qx, qy), 0.0)
        s = mn(nt, "ADD", out, ins)
        return mn(nt, "DIVIDE", mn(nt, "ADD", s, .05), reach + .05)
    return f


def fx_mat(name, terms, stops):
    """Emission glow, cel-banded by a constant colour ramp over a procedural profile.

    terms (multiplied): sx/sy = sin(pi*u|v), x/y = u|v, 1-x/1-y, r = distance from centre*2, or a callable
    (node_tree, x, y) -> socket. Returns (material, alpha value socket) - animate the socket to fade it.
    """
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    try:
        m.surface_render_method = "BLENDED"
    except (AttributeError, TypeError):
        pass
    nt = m.node_tree
    nt.nodes.clear()
    uv = nt.nodes.new("ShaderNodeTexCoord")
    sep = nt.nodes.new("ShaderNodeSeparateXYZ")
    nt.links.new(uv.outputs["UV"], sep.inputs[0])
    x, y = sep.outputs[0], sep.outputs[1]
    prof = None
    for t in terms:
        if callable(t):
            v = t(nt, x, y)
        elif t == "r":
            d = nt.nodes.new("ShaderNodeVectorMath")
            d.operation = "DISTANCE"
            nt.links.new(uv.outputs["UV"], d.inputs[0])
            d.inputs[1].default_value = (.5, .5, 0)
            v = mn(nt, "MULTIPLY", d.outputs["Value"], 2.0)
        elif t[0] == "s":
            v = mn(nt, "SINE", mn(nt, "MULTIPLY", x if t == "sx" else y, math.pi))
        elif t[0] == "1":
            v = mn(nt, "SUBTRACT", 1.0, x if t == "1-x" else y)
        else:
            v = x if t == "x" else y
        prof = v if prof is None else mn(nt, "MULTIPLY", prof, v)
    ramp = nt.nodes.new("ShaderNodeValToRGB")
    cr = ramp.color_ramp
    cr.interpolation = "CONSTANT"
    nt.links.new(prof, ramp.inputs[0])
    cr.elements[0].position, cr.elements[0].color = stops[0]
    cr.elements[1].position, cr.elements[1].color = stops[1]
    for p, c in stops[2:]:
        cr.elements.new(p).color = c
    alpha = nt.nodes.new("ShaderNodeValue")
    alpha.outputs[0].default_value = 1.0
    emit = nt.nodes.new("ShaderNodeEmission")
    nt.links.new(ramp.outputs["Color"], emit.inputs["Color"])
    clear = nt.nodes.new("ShaderNodeBsdfTransparent")
    mix = nt.nodes.new("ShaderNodeMixShader")
    nt.links.new(mn(nt, "MULTIPLY", ramp.outputs["Alpha"], alpha.outputs[0]), mix.inputs[0])
    nt.links.new(clear.outputs[0], mix.inputs[1])
    nt.links.new(emit.outputs[0], mix.inputs[2])
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    nt.links.new(mix.outputs[0], out.inputs[0])
    return m, alpha.outputs[0]


def stamp_mat():
    """Cel gold: diffuse lighting -> Shader to RGB -> constant ramp -> emission (flat, outlined)."""
    m = bpy.data.materials.new("stamp")
    m.use_nodes = True
    nt = m.node_tree
    nt.nodes.clear()
    diff = nt.nodes.new("ShaderNodeBsdfDiffuse")
    s2r = nt.nodes.new("ShaderNodeShaderToRGB")
    ramp = nt.nodes.new("ShaderNodeValToRGB")
    cr = ramp.color_ramp
    cr.interpolation = "CONSTANT"
    cr.elements[0].position, cr.elements[0].color = STAMP_STOPS[0]
    cr.elements[1].position, cr.elements[1].color = STAMP_STOPS[1]
    for p, c in STAMP_STOPS[2:]:
        cr.elements.new(p).color = c
    emit = nt.nodes.new("ShaderNodeEmission")
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    nt.links.new(diff.outputs[0], s2r.inputs[0])
    nt.links.new(s2r.outputs[0], ramp.inputs[0])
    nt.links.new(ramp.outputs[0], emit.inputs[0])
    nt.links.new(emit.outputs[0], out.inputs[0])
    return m


def link(name, data, col):
    o = bpy.data.objects.new(name, data)
    col.objects.link(o)
    return o


def rect(name, col, mat, x0, y0, x1, y1, parent=None):
    """Quad with UV 0..1 spanning (x0,y0)-(x1,y1) in local XY."""
    me = bpy.data.meshes.new(name)
    me.from_pydata([(x0, y0, 0), (x1, y0, 0), (x1, y1, 0), (x0, y1, 0)], [], [(0, 1, 2, 3)])
    uv = me.uv_layers.new(name="UV")
    for i, p in enumerate(((0, 0), (1, 0), (1, 1), (0, 1))):
        uv.data[i].uv = p
    me.materials.append(mat)
    o = link(name, me, col)
    o.parent = parent
    return o


def quad(name, col, mat, w, h, parent=None, bottom=False):
    y0 = 0 if bottom else -h / 2
    return rect(name, col, mat, -w / 2, y0, w / 2, y0 + h, parent)


# ---- scene ---------------------------------------------------------------------------------
def reset():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    sc = bpy.context.scene
    for eng in ("BLENDER_EEVEE", "BLENDER_EEVEE_NEXT"):
        try:
            sc.render.engine = eng
            break
        except TypeError:
            pass
    r = sc.render
    r.resolution_x, r.resolution_y, r.resolution_percentage = RES, RES, 100
    r.fps, r.film_transparent = FPS, True
    r.image_settings.file_format, r.image_settings.color_mode, r.image_settings.color_depth = "PNG", "RGBA", "8"
    sc.view_settings.view_transform = "Standard"
    sc.eevee.taa_render_samples = 16
    # camera: 85 mm, FRAME_UNITS wide at the tile plane, 30 deg above the table, tile centre on the anchor
    cd = bpy.data.cameras.new("cam")
    cd.type, cd.lens, cd.sensor_width, cd.sensor_fit = "PERSP", LENS, 36.0, "AUTO"
    dist = FRAME_UNITS * LENS / 36.0
    e = math.radians(ELEV)
    cam = link("cam", cd, sc.collection)
    cam.location = (0, -dist * math.cos(e), TC + dist * math.sin(e))
    cam.rotation_euler = (math.radians(90 - ELEV), 0, 0)
    cd.shift_y = ANCHOR[1] - .5  # object appears lower by 0.2 of the frame
    sc.camera = cam
    bpy.context.view_layer.update()
    p = world_to_camera_view(sc, cam, Vector((0, 0, TC)))
    q = world_to_camera_view(sc, cam, Vector((TILE_W / 2, 0, TC)))
    print("anchor check: x=%.3f y(from top)=%.3f tile width=%.3f of frame" % (p.x, 1 - p.y, 2 * (q.x - p.x)))
    sun = link("sun", bpy.data.lights.new("sun", "SUN"), sc.collection)
    sun.data.energy = 3.0
    sun.rotation_euler = (math.radians(35), math.radians(-30), 0)
    # camera-facing plane through the tile centre: local X = screen right, local Y = screen up
    croot = bpy.data.objects.new("croot", None)
    sc.collection.objects.link(croot)
    croot.location = (0, 0, TC)
    croot.rotation_euler = (math.radians(90 - ELEV), 0, 0)
    cols = {}
    for n in ("back", "front", "stamp"):
        cols[n] = bpy.data.collections.new(n)
        sc.collection.children.link(cols[n])
    # Freestyle outline: stamp collection only
    r.use_freestyle = True
    r.line_thickness_mode, r.line_thickness = "ABSOLUTE", 2.5 * RES / 768
    vl = bpy.context.view_layer
    vl.use_freestyle = True
    ls = vl.freestyle_settings.linesets[0] if vl.freestyle_settings.linesets else vl.freestyle_settings.linesets.new("o")
    ls.select_by_collection, ls.collection = True, cols["stamp"]
    ls.select_by_visibility = True
    ls.select_silhouette = ls.select_border = ls.select_crease = True
    ls.linestyle = bpy.data.linestyles.new("outline")
    ls.linestyle.color = (.2, .07, .01)
    ls.linestyle.thickness = 2.5 * RES / 768
    return sc, cols, croot


def find_font():
    for f in FONTS:
        if f and os.path.exists(f):
            return f
    raise SystemExit("No CJK font found. Set WINFX_FONT=<path to a Japanese .ttf/.ttc> (tried: %s)"
                     % ", ".join(f for f in FONTS if f))


def add_stamp(col, croot, text, font, y):
    c = bpy.data.curves.new("stamp", "FONT")
    c.body, c.font = text, bpy.data.fonts.load(font)
    c.align_x = c.align_y = "CENTER"
    c.size = 3.9 if len(text) <= 2 else 3.2
    c.extrude, c.bevel_depth, c.bevel_resolution = .22, .06, 2
    c.materials.append(stamp_mat())
    o = link("stamp_" + text, c, col)
    vl = bpy.context.view_layer
    vl.update()
    for s in bpy.context.selected_objects:
        s.select_set(False)
    o.select_set(True)
    vl.objects.active = o
    bpy.ops.object.convert(target="MESH")
    o.parent = croot
    o.location = (0, y, 0)
    o.rotation_euler = (math.radians(10), math.radians(-6), math.radians(-7))
    # slam: big -> squash on impact -> overshoot -> settle (local frame 5 = impact)
    for f, v in ((1, 0.0), (2, 1.9), (5, .88), (8, 1.07), (12, 1.0), (STAMP_FRAMES, 1.0)):
        key(o, "scale", f, v)
    for f, v in ((2, -.35), (5, -.14), (12, -.12)):
        key(o, "rotation_euler", f, v, 2)
    return o


def build(tier, cols, croot, font):
    cfg, rng = TIERS[tier], random.Random(tier)
    n = round(cfg["dur"] * FPS)
    P = pal(tier == "t4")
    back, front = cols["back"], cols["front"]
    end = n - 7

    # tile edge glow: rounded rectangle just outside the tile, pops in from slightly larger
    m = cfg["glow_m"]
    mat, a = fx_mat("glow", [edge_profile(TILE_W + 2 * m, TILE_H + 2 * m, TILE_W / 2, TILE_H / 2, m)], P["glow"])
    o = quad("glow", front, mat, TILE_W + 2 * m, TILE_H + 2 * m, croot)
    pulse = [(1, 0.0), (3, 1.0)] + [(f, .78 if i % 2 else 1.0) for i, f in enumerate(range(9, end, 6))] + [(end, .9), (n, 0.0)]
    alpha_keys(a, pulse)
    key(o, "scale", 1, 1.35)
    key(o, "scale", 5, 1.0)
    key(o, "scale", n, 1.06)

    # shockwave rings on the table plane (flat on z = 0, seen as ellipses)
    for i, rad in enumerate(cfg["rings"]):
        mat, a = fx_mat("ring%d" % i, ["r"], P["ring"])
        o = quad("ring%d" % i, back, mat, 8, 8)
        o.location = (0, 0, .02)
        s, life = 2 + i * 4, 16 + i * 2
        f = rad / 4.0
        key(o, "scale", 1, .001)
        key(o, "scale", s, .12)
        key(o, "scale", s + life // 3, f * .72)
        key(o, "scale", s + life, f)
        alpha_keys(a, [(1, 0.0), (s, 0.0), (s + 1, 1.0), (s + life * .6, .8), (s + life, 0.0)])

    # light pillar rising from the tile
    pw, ph = cfg["pillar"]
    if pw:
        mat, a = fx_mat("pillar", ["sx", "1-y"], P["pillar"])
        o = quad("pillar", back, mat, pw, ph, croot, bottom=True)
        o.scale = (1, .05, 1)
        key(o, "scale", 3, 1, 0)
        key(o, "scale", 3, .05, 1)
        key(o, "scale", 10, 1.0, 1)
        key(o, "scale", 10, 1.0, 0)
        key(o, "scale", n, .9, 0)  # slow narrowing
        alpha_keys(a, [(1, 0.0), (4, 1.0), (end, 1.0), (n, 0.0)])

    # radial lines from the tile
    if cfg["rays"]:
        mat, a = fx_mat("ray", ["sx", "1-y"], P["ray"])
        alpha_keys(a, [(1, 0.0), (2, 0.0), (4, 1.0), (end, 1.0), (n, 0.0)])
        for i in range(cfg["rays"]):
            ln = rng.uniform(2.5, 6.0)
            o = rect("ray%d" % i, back, mat, -rng.uniform(.07, .14), 2.3, rng.uniform(.07, .14), 2.3 + ln, croot)
            z0 = i * math.tau / cfg["rays"] + rng.uniform(-.05, .05)
            o.rotation_euler = (0, 0, z0)
            key(o, "scale", 2, .1, 1)
            key(o, "scale", 9, 1.0, 1)
            key(o, "rotation_euler", 2, z0, 2)
            key(o, "rotation_euler", n, z0 + .3, 2)

    # sparks: diamonds popping out around the tile
    mat, _ = fx_mat("spark", ["sx", "sy"], P["spark"])
    for i in range(cfg["sparks"]):
        o = quad("spark%d" % i, front, mat, 1, 1, croot)
        o.rotation_euler = (0, 0, math.radians(45))
        s, life, size = rng.randint(2, max(3, n - 16)), rng.randint(10, 16), rng.uniform(.35, .8)
        ang, r0 = rng.uniform(0, math.tau), rng.uniform(1.9, 3.6)
        x0, y0 = math.cos(ang) * r0, math.sin(ang) * r0 * 1.1
        dr = rng.uniform(1.0, 2.2)
        key(o, "scale", 1, 0.0)
        key(o, "scale", s, 0.0)
        key(o, "scale", s + life // 2, size)
        key(o, "scale", s + life, 0.0)
        for idx, v0, v1 in ((0, x0, x0 + math.cos(ang) * dr), (1, y0, y0 + math.sin(ang) * dr + rng.uniform(.5, 1.8))):
            key(o, "location", s, v0, idx)
            key(o, "location", s + life, v1, idx)

    # T4: white burst from the tile + light particles falling from the pillar top
    if cfg["flash"]:
        mat, a = fx_mat("flash", ["r"], P["flash"])
        o = quad("flash", front, mat, 14, 14, croot)
        key(o, "scale", 1, .2)
        key(o, "scale", 3, .35)
        key(o, "scale", 13, 1.25)
        alpha_keys(a, [(1, 0.0), (2, 0.0), (3, 1.0), (6, .85), (14, 0.0)])
    if cfg["dots"]:
        mat, _ = fx_mat("dot", ["r"], P["dot"])
        top = cfg["pillar"][1] - 1.0
        for i in range(cfg["dots"]):
            o = quad("dot%d" % i, front, mat, 1, 1, croot)
            s, life, size = rng.randint(6, n - 20), rng.randint(14, 22), rng.uniform(.3, .6)
            x0 = rng.uniform(-cfg["pillar"][0] * .6, cfg["pillar"][0] * .6)
            y0 = top + rng.uniform(-.6, .6)
            key(o, "scale", 1, 0.0)
            key(o, "scale", s, 0.0)
            key(o, "scale", s + 3, size)
            key(o, "scale", s + life * .7, size * .8)
            key(o, "scale", s + life, 0.0)
            drift, fall = rng.uniform(-1.6, 1.6), rng.uniform(4.5, 6.5)
            key(o, "location", s, x0, 0)
            key(o, "location", s + life, x0 + drift, 0)
            key(o, "location", s, y0, 1)
            key(o, "location", s + life, y0 - fall, 1)

    stamps = {}
    for lid, text in cfg["stamps"].items():
        stamps[lid] = add_stamp(cols["stamp"], croot, text, font, 8.3)
    return n, stamps


def render(sc, cols, stamps, out, tier, n, only_preview):
    cfg = TIERS[tier]
    layers = [("back", "add", 0.0, n), ("front", "add", 0.0, n)] + \
             [(lid, "normal", cfg["s0"], STAMP_FRAMES) for lid in stamps]
    for lid, blend, start, cnt in layers:
        for c in cols.values():
            c.hide_render = True
        cols["back" if lid == "back" else "front" if lid == "front" else "stamp"].hide_render = False
        for k, o in stamps.items():
            o.hide_render = k != lid
        d = os.path.join(out, tier, lid)
        os.makedirs(d, exist_ok=True)
        frames = sorted({max(1, cnt // 4), cnt // 2, cnt}) if only_preview else range(1, cnt + 1)
        for f in frames:
            sc.frame_set(f)
            sc.render.filepath = os.path.join(d, "%04d" % f)
            bpy.ops.render.render(write_still=True)
    meta = dict(duration=cfg["dur"], cutin=None, shake=dict(start=cfg["shake"][0], power=cfg["shake"][1]),
                layers=[dict(id=lid, blend=b, start=s, anchor=list(ANCHOR), scale=FRAME_UNITS / TILE_W)
                        for lid, b, s, _ in layers])
    for m in meta["layers"]:
        if m["id"] == "stamp" and len(stamps) > 1:
            m["variant"] = "haneman"
        elif m["id"] == "stamp_b":
            m["variant"] = "baiman"
    with open(os.path.join(out, tier, "meta.json"), "w", encoding="utf-8") as fh:
        json.dump(meta, fh, ensure_ascii=False, indent=1)


def main():
    argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    if not argv or argv[0].startswith("--"):
        raise SystemExit("usage: blender -b -P render_win_fx.py -- <out_dir> --tier t1|t2|t3|t4|all [--preview]")
    out = os.path.abspath(argv[0])
    tier = argv[argv.index("--tier") + 1] if "--tier" in argv else "all"
    tiers = list(TIERS) if tier == "all" else [tier]
    font = find_font()
    for t in tiers:
        sc, cols, croot = reset()
        n, stamps = build(t, cols, croot, font)
        render(sc, cols, stamps, out, t, n, "--preview" in argv)
        print("rendered", t, "frames", n)


main()
