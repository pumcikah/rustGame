"""
Shrine Nocturne - Seamless PS2 Low-Poly Roster & Boss Vessels (Blender 5.3.0)
Rebuilds all limbed roster Vessels and shrine enemies/bosses using Blender's Skin
Modifier for 100% continuous organic body-to-limb topology (zero split cylinders!),
dressed with crisp PS2 low-poly armor, tails, wings, weapons, and glowing eyes.
"""

import bpy
import bmesh
import math
import os
from mathutils import Vector, Euler

PROJECT_ROOT = r"C:\Users\pumog\.gemini\antigravity\scratch\persona_pokemon_rpg"
MODELS_DIR = os.path.join(PROJECT_ROOT, "assets", "models")
SHOTS_DIR = os.path.join(PROJECT_ROOT, "shots", "blender")
os.makedirs(MODELS_DIR, exist_ok=True)
os.makedirs(SHOTS_DIR, exist_ok=True)

bpy.ops.wm.read_factory_settings(use_empty=True)


def make_mat(name, rgba, roughness=0.68, metallic=0.0, emission=0.0):
    mat = bpy.data.materials.new(name=name)
    mat.use_nodes = True
    bsdf = mat.node_tree.nodes.get("Principled BSDF")
    if bsdf:
        bsdf.inputs["Base Color"].default_value = rgba
        bsdf.inputs["Roughness"].default_value = roughness
        bsdf.inputs["Metallic"].default_value = metallic
        if emission > 0.0 and "Emission Color" in bsdf.inputs:
            bsdf.inputs["Emission Color"].default_value = rgba
            bsdf.inputs["Emission Strength"].default_value = emission
    mat.diffuse_color = rgba
    return mat


M_OBSIDIAN  = make_mat("Obsidian",      (0.120, 0.128, 0.150, 1.0), roughness=0.72)
M_CHARCOAL  = make_mat("Charcoal",      (0.200, 0.210, 0.240, 1.0), roughness=0.68)
M_STEEL     = make_mat("Steel",         (0.600, 0.630, 0.680, 1.0), roughness=0.35, metallic=0.65)
M_GUNMETAL  = make_mat("Gunmetal",      (0.320, 0.340, 0.380, 1.0), roughness=0.45, metallic=0.50)
M_BONE      = make_mat("BoneWhite",     (0.880, 0.845, 0.780, 1.0), roughness=0.55)
M_CRIMSON   = make_mat("Crimson",       (0.780, 0.135, 0.185, 1.0), roughness=0.48)
M_CRIMSON_D = make_mat("CrimsonDark",   (0.450, 0.060, 0.090, 1.0), roughness=0.62)
M_BRASS     = make_mat("BrassGold",     (0.900, 0.730, 0.240, 1.0), roughness=0.36, metallic=0.60)
M_EMBER     = make_mat("EmberOrange",   (0.960, 0.380, 0.090, 1.0), roughness=0.28, emission=1.10)
M_GLACIER   = make_mat("GlacierBlue",   (0.260, 0.680, 0.920, 1.0), roughness=0.30)
M_FROST     = make_mat("FrostWhite",    (0.820, 0.940, 0.990, 1.0), roughness=0.36)
M_JADE      = make_mat("VerdigrisJade", (0.200, 0.660, 0.460, 1.0), roughness=0.48)
M_SAGE      = make_mat("SageMoss",      (0.280, 0.560, 0.380, 1.0), roughness=0.62)
M_EYE_GOLD  = make_mat("EyeGold",       (0.990, 0.860, 0.260, 1.0), roughness=0.15, emission=1.80)
M_EYE_RED   = make_mat("EyeCrimson",    (0.980, 0.160, 0.200, 1.0), roughness=0.15, emission=1.80)
M_EYE_CYAN  = make_mat("EyeCyan",       (0.350, 0.900, 1.000, 1.0), roughness=0.15, emission=1.80)


def g2b(p):
    return Vector((p[0], -p[2], p[1]))


class SeamlessBuilder:
    def __init__(self, name):
        self.name = name
        self.objs = []

    def _add_mesh(self, bm, mat, smooth=True):
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
        mesh = bpy.data.meshes.new(f"{self.name}_{len(self.objs)}")
        bm.to_mesh(mesh)
        bm.free()
        obj = bpy.data.objects.new(mesh.name, mesh)
        bpy.context.collection.objects.link(obj)
        obj.data.materials.append(mat)
        for poly in obj.data.polygons:
            poly.use_smooth = smooth
        self.objs.append(obj)
        return obj

    def skin_body(self, nodes, edges, root_idx, mat, subsurf_levels=1, smooth_iters=2):
        mesh = bpy.data.meshes.new(f"{self.name}_skin_{len(self.objs)}")
        verts_b = [g2b(p) for (p, _, _) in nodes]
        mesh.from_pydata(verts_b, edges, [])
        mesh.update()
        obj = bpy.data.objects.new(mesh.name, mesh)
        bpy.context.collection.objects.link(obj)
        obj.data.materials.append(mat)

        skin = obj.modifiers.new("Skin", "SKIN")
        skin.use_smooth_shade = True
        skin.branch_smoothing = 0.65
        sv = obj.data.skin_vertices[0].data
        for i, (_, rx, rz) in enumerate(nodes):
            sv[i].radius = (rx, rz)
            sv[i].use_root = (i == root_idx)

        if subsurf_levels > 0:
            sub = obj.modifiers.new("Subsurf", "SUBSURF")
            sub.levels = subsurf_levels
            sub.render_levels = subsurf_levels
        if smooth_iters > 0:
            sm = obj.modifiers.new("Smooth", "SMOOTH")
            sm.factor = 0.45
            sm.iterations = smooth_iters

        bpy.ops.object.select_all(action='DESELECT')
        obj.select_set(True)
        bpy.context.view_layer.objects.active = obj
        bpy.ops.object.convert(target='MESH')
        for poly in obj.data.polygons:
            poly.use_smooth = True
        self.objs.append(obj)
        return obj

    def loft(self, sections, mat, segs=8, cap_start=True, cap_end=True, smooth=True):
        bm = bmesh.new()
        rings = []
        n_sec = len(sections)
        pts = [g2b(s[0]) for s in sections]
        for i, sec in enumerate(sections):
            c = pts[i]
            rx, rz = sec[1], sec[2]
            tang = (pts[min(n_sec - 1, i + 1)] - pts[max(0, i - 1)]).normalized()
            if tang.length < 1e-5:
                tang = Vector((0, 0, 1))
            ref = Vector((1, 0, 0)) if abs(tang.x) < 0.85 else Vector((0, 1, 0))
            side = tang.cross(ref).normalized()
            up_v = side.cross(tang).normalized()
            if abs(tang.z) > 0.7:
                side = Vector((1, 0, 0))
                up_v = tang.cross(side).normalized()
                side = up_v.cross(tang).normalized()
            ring = [bm.verts.new(c + side * (math.cos(2 * math.pi * k / segs) * rx) + up_v * (math.sin(2 * math.pi * k / segs) * rz)) for k in range(segs)]
            rings.append(ring)
        for i in range(n_sec - 1):
            r0, r1 = rings[i], rings[i + 1]
            for k in range(segs):
                kn = (k + 1) % segs
                bm.faces.new((r0[k], r0[kn], r1[kn], r1[k]))
        if cap_start:
            c0 = bm.verts.new(pts[0])
            for k in range(segs):
                bm.faces.new((rings[0][(k + 1) % segs], rings[0][k], c0))
        if cap_end:
            c1 = bm.verts.new(pts[-1])
            for k in range(segs):
                bm.faces.new((rings[-1][k], rings[-1][(k + 1) % segs], c1))
        return self._add_mesh(bm, mat, smooth=smooth)

    def blade_fin(self, pts_w, thickness, mat, smooth=True):
        bm = bmesh.new()
        rings = []
        n = len(pts_w)
        for i, (pt, hw, up_dir) in enumerate(pts_w):
            c = g2b(pt)
            tang = (g2b(pts_w[min(n - 1, i + 1)][0]) - g2b(pts_w[max(0, i - 1)][0])).normalized()
            if tang.length < 1e-5:
                tang = Vector((0, 0, 1))
            nrm = g2b(up_dir).normalized()
            side = tang.cross(nrm).normalized()
            if side.length < 1e-5:
                side = Vector((1, 0, 0))
            nrm = side.cross(tang).normalized()
            th = thickness * (1.0 - 0.55 * (i / max(1, n - 1)))
            rings.append((
                bm.verts.new(c - side * hw),
                bm.verts.new(c + nrm * th),
                bm.verts.new(c + side * hw),
                bm.verts.new(c - nrm * th),
            ))
        for i in range(n - 1):
            a, b = rings[i], rings[i + 1]
            for k in range(4):
                kn = (k + 1) % 4
                bm.faces.new((a[k], a[kn], b[kn], b[k]))
        c0 = bm.verts.new(g2b(pts_w[0][0]))
        c1 = bm.verts.new(g2b(pts_w[-1][0]))
        for k in range(4):
            kn = (k + 1) % 4
            bm.faces.new((rings[0][kn], rings[0][k], c0))
            bm.faces.new((rings[-1][k], rings[-1][kn], c1))
        return self._add_mesh(bm, mat, smooth=smooth)

    def draped_sheet(self, rows, mat, thickness=0.035, smooth=True):
        bm = bmesh.new()
        grid = [[bm.verts.new(g2b(p)) for p in row] for row in rows]
        for r in range(len(rows) - 1):
            for c in range(len(rows[0]) - 1):
                bm.faces.new((grid[r][c], grid[r][c + 1], grid[r + 1][c + 1], grid[r + 1][c]))
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
        bmesh.ops.solidify(bm, geom=bm.faces[:], thickness=thickness)
        return self._add_mesh(bm, mat, smooth=smooth)

    def sculpted_head(self, center, rx, ry, rz, mat, jaw_taper=0.58, segs=8, smooth=True):
        cx, cy, cz = center
        return self.loft([
            ((cx, cy - ry * 0.95, cz), rx * 0.35 * jaw_taper, rz * 0.45),
            ((cx, cy - ry * 0.45, cz), rx * 0.80 * jaw_taper, rz * 0.85),
            ((cx, cy + ry * 0.05, cz), rx * 1.00, rz * 1.00),
            ((cx, cy + ry * 0.55, cz), rx * 0.90, rz * 0.92),
            ((cx, cy + ry * 0.95, cz), rx * 0.42, rz * 0.48),
        ], mat, segs=segs, smooth=smooth)

    def eye_slit(self, loc, width, height, mat, yaw=0.0, roll=0.0):
        bm = bmesh.new()
        hw, hh, hd = width * 0.5, height * 0.5, 0.03
        pts = [Vector((-hw,-hd,0)), Vector((0,-hd*1.5,hh)), Vector((hw,-hd,0)), Vector((0,-hd*1.5,-hh)), Vector((0,hd,0))]
        rot = Euler((0.0, -roll, yaw), 'XYZ').to_matrix()
        verts = [bm.verts.new(g2b(loc) + rot @ p) for p in pts]
        bm.faces.new((verts[0], verts[1], verts[2], verts[3]))
        for k in range(4):
            bm.faces.new((verts[k], verts[4], verts[(k + 1) % 4]))
        return self._add_mesh(bm, mat, smooth=False)

    def export(self):
        bpy.ops.object.select_all(action='DESELECT')
        for o in self.objs:
            o.select_set(True)
        path = os.path.join(MODELS_DIR, f"{self.name}.obj")
        bpy.ops.wm.obj_export(
            filepath=path,
            export_selected_objects=True,
            export_triangulated_mesh=True,
            export_normals=True,
            export_materials=True,
            forward_axis='NEGATIVE_Z',
            up_axis='Y',
        )
        return path


# ==============================================================================
# SEAMLESS ROSTER VESSELS & SHRINE BOSSES
# ==============================================================================

def build_pyrokit():
    s = SeamlessBuilder("pyrokit")
    nodes = [
        ((0.0, 0.58, -0.02), 0.17, 0.16),  # 0 pelvis
        ((0.0, 0.88,  0.04), 0.19, 0.17),  # 1 waist
        ((0.0, 1.16,  0.08), 0.25, 0.21),  # 2 chest
        ((0.0, 1.32,  0.10), 0.12, 0.12),  # 3 neck
        ((0.0, 1.50,  0.14), 0.22, 0.24),  # 4 head
        ((0.0, 1.62,  0.12), 0.13, 0.14),  # 5 crown
        # Arms
        ((0.28, 1.12, 0.08), 0.095, 0.095),
        ((0.40, 0.90, 0.16), 0.072, 0.072),
        ((0.36, 0.76, 0.34), 0.070, 0.070),
        ((-0.28, 1.12, 0.08), 0.095, 0.095),
        ((-0.40, 0.90, 0.16), 0.072, 0.072),
        ((-0.36, 0.76, 0.34), 0.070, 0.070),
        # Digitigrade fox legs
        ((0.16, 0.54, -0.02), 0.11, 0.11),
        ((0.20, 0.34,  0.10), 0.08, 0.08),
        ((0.18, 0.14, -0.02), 0.065, 0.065),
        ((0.18, 0.04,  0.10), 0.075, 0.055),
        ((-0.16, 0.54, -0.02), 0.11, 0.11),
        ((-0.20, 0.34,  0.10), 0.08, 0.08),
        ((-0.18, 0.14, -0.02), 0.065, 0.065),
        ((-0.18, 0.04,  0.10), 0.075, 0.055),
    ]
    edges = [
        (0,1),(1,2),(2,3),(3,4),(4,5),
        (2,6),(6,7),(7,8), (2,9),(9,10),(10,11),
        (0,12),(12,13),(13,14),(14,15), (0,16),(16,17),(17,18),(18,19),
    ]
    s.skin_body(nodes, edges, 0, M_CRIMSON)
    # Bone kitsune chest ruff, dark wrist/ankle wraps, tall swept fox ears & blazing sweeping tail!
    s.loft([
        ((0.0, 0.74, 0.18), 0.13, 0.07),
        ((0.0, 1.04, 0.26), 0.18, 0.08),
        ((0.0, 1.24, 0.20), 0.13, 0.07),
    ], M_BONE, segs=8)
    # Blazing golden-ember fox tail emerging smoothly from lower spine!
    s.loft([
        ((0.0, 0.62, -0.10), 0.12, 0.12),
        ((0.0, 0.72, -0.44), 0.24, 0.22),
        ((0.0, 1.12, -0.66), 0.30, 0.26),
        ((0.0, 1.62, -0.58), 0.18, 0.16),
        ((0.0, 1.92, -0.36), 0.03, 0.03),
    ], M_EMBER, segs=8)
    for sx in (-1, 1):
        s.blade_fin([
            ((sx * 0.12, 1.56, 0.12), 0.085, (0, 0, 1)),
            ((sx * 0.24, 1.88, 0.04), 0.075, (0, 0, 1)),
            ((sx * 0.30, 2.16, -0.02), 0.015, (0, 0, 1)),
        ], 0.04, M_CRIMSON)
        s.blade_fin([
            ((sx * 0.14, 1.44, 0.16), 0.06, (0, 1, 0)),
            ((sx * 0.38, 1.42, 0.08), 0.015, (0, 1, 0)),
        ], 0.025, M_BONE)
        s.eye_slit((sx * 0.10, 1.52, 0.36), 0.11, 0.055, M_EYE_GOLD, yaw=sx * -0.25, roll=sx * -0.22)
    return s


def build_aqualynx():
    s = SeamlessBuilder("aqualynx")
    nodes = [
        ((0.0, 0.62, -0.02), 0.18, 0.17),
        ((0.0, 0.92,  0.04), 0.20, 0.18),
        ((0.0, 1.22,  0.08), 0.26, 0.22),
        ((0.0, 1.38,  0.10), 0.12, 0.12),
        ((0.0, 1.56,  0.14), 0.22, 0.23),
        ((0.0, 1.68,  0.12), 0.12, 0.13),
        ((0.30, 1.18, 0.08), 0.10, 0.10),
        ((0.44, 0.94, 0.16), 0.075, 0.075),
        ((0.40, 0.80, 0.36), 0.075, 0.075),
        ((-0.30, 1.18, 0.08), 0.10, 0.10),
        ((-0.44, 0.94, 0.16), 0.075, 0.075),
        ((-0.40, 0.80, 0.36), 0.075, 0.075),
        ((0.18, 0.58, -0.02), 0.115, 0.115),
        ((0.22, 0.36,  0.08), 0.085, 0.085),
        ((0.20, 0.14, -0.02), 0.068, 0.068),
        ((0.20, 0.04,  0.10), 0.080, 0.055),
        ((-0.18, 0.58, -0.02), 0.115, 0.115),
        ((-0.22, 0.36,  0.08), 0.085, 0.085),
        ((-0.20, 0.14, -0.02), 0.068, 0.068),
        ((-0.20, 0.04,  0.10), 0.080, 0.055),
    ]
    edges = [
        (0,1),(1,2),(2,3),(3,4),(4,5),
        (2,6),(6,7),(7,8), (2,9),(9,10),(10,11),
        (0,12),(12,13),(13,14),(14,15), (0,16),(16,17),(17,18),(18,19),
    ]
    s.skin_body(nodes, edges, 0, M_FROST)
    # Faceted Glacier Crystal Mane, Lynx Ears & Sweeping Ice Tail
    s.loft([
        ((0.0, 0.64, -0.10), 0.10, 0.10),
        ((0.12, 0.78, -0.48), 0.14, 0.12),
        ((0.02, 1.18, -0.78), 0.12, 0.10),
        ((-0.06, 1.54, -0.70), 0.02, 0.02),
    ], M_GLACIER, segs=7)
    for sx in (-1, 1):
        s.blade_fin([
            ((sx * 0.14, 1.62, 0.12), 0.075, (0, 0, 1)),
            ((sx * 0.28, 2.02, 0.02), 0.015, (0, 0, 1)),
        ], 0.04, M_GLACIER)
        s.blade_fin([
            ((sx * 0.20, 1.32, 0.06), 0.12, (0, 0, 1)),
            ((sx * 0.56, 1.56, -0.16), 0.02, (0, 0, 1)),
        ], 0.05, M_GLACIER)
        s.eye_slit((sx * 0.10, 1.58, 0.36), 0.10, 0.05, M_EYE_CYAN, yaw=sx * -0.22, roll=sx * -0.16)
    return s


def build_solblade():
    s = SeamlessBuilder("solblade")
    nodes = [
        ((0.0, 0.96, 0.00), 0.23, 0.18),
        ((0.0, 1.24, 0.02), 0.20, 0.16),
        ((0.0, 1.56, 0.05), 0.31, 0.21),
        ((0.0, 1.76, 0.04), 0.27, 0.19),
        ((0.0, 1.92, 0.04), 0.12, 0.12),
        ((0.0, 2.12, 0.06), 0.20, 0.22),
        ((0.0, 2.26, 0.04), 0.11, 0.12),
        ((0.38, 1.70, 0.02), 0.135, 0.13),
        ((0.54, 1.34, 0.12), 0.095, 0.095),
        ((0.50, 1.12, 0.36), 0.090, 0.090),
        ((-0.38, 1.70, 0.02), 0.135, 0.13),
        ((-0.54, 1.34, 0.12), 0.095, 0.095),
        ((-0.50, 1.12, 0.36), 0.090, 0.090),
        ((0.20, 0.88, -0.02), 0.145, 0.135),
        ((0.24, 0.50, -0.02), 0.11, 0.11),
        ((0.24, 0.12, -0.02), 0.09, 0.09),
        ((0.24, 0.04,  0.12), 0.095, 0.065),
        ((-0.20, 0.88, 0.02), 0.145, 0.135),
        ((-0.24, 0.50, 0.04), 0.11, 0.11),
        ((-0.24, 0.12, 0.02), 0.09, 0.09),
        ((-0.24, 0.04, 0.16), 0.095, 0.065),
    ]
    edges = [
        (0,1),(1,2),(2,3),(3,4),(4,5),(5,6),
        (3,7),(7,8),(8,9), (3,10),(10,11),(11,12),
        (0,13),(13,14),(14,15),(15,16), (0,17),(17,18),(18,19),(19,20),
    ]
    s.skin_body(nodes, edges, 0, M_BONE)
    # Golden Sun-Diamond Chest Core, Radiant Winged Helm Plumes, Crimson Cape & Twin Solar Sabers!
    s.sculpted_head((0.0, 1.54, 0.27), 0.18, 0.22, 0.10, M_BRASS, jaw_taper=0.75, segs=6, smooth=False)
    s.draped_sheet([
        [(-0.36, 1.76, -0.14), (0.0, 1.80, -0.20), (0.36, 1.76, -0.14)],
        [(-0.52, 1.06, -0.34), (0.0, 1.02, -0.44), (0.52, 1.06, -0.34)],
        [(-0.66, 0.36, -0.58), (0.0, 0.30, -0.70), (0.66, 0.36, -0.58)],
    ], M_CRIMSON, thickness=0.038)
    s.eye_slit((0.0, 2.13, 0.28), 0.22, 0.048, M_EYE_GOLD)
    for sx in (-1, 1):
        s.blade_fin([
            ((sx * 0.14, 2.20, 0.04), 0.08, (0, 0, 1)),
            ((sx * 0.44, 2.66, -0.14), 0.02, (0, 0, 1)),
        ], 0.035, M_BRASS)
        s.blade_fin([
            ((sx * 0.28, 1.78, 0.02), 0.18, (0, 1, 0)),
            ((sx * 0.68, 1.88, -0.04), 0.03, (0, 1, 0)),
        ], 0.08, M_BONE)
        # Twin radiant gold forearm sabers
        s.blade_fin([
            ((sx * 0.50, 1.12, 0.36), 0.06, (1, 0, 0)),
            ((sx * 0.62, 1.24, 0.96), 0.08, (1, 0, 0)),
            ((sx * 0.68, 1.32, 1.48), 0.015, (1, 0, 0)),
        ], 0.03, M_BRASS, smooth=False)
    return s


def build_mossfang():
    s = SeamlessBuilder("mossfang")
    nodes = [
        ((0.0, 0.64, -0.04), 0.19, 0.17),
        ((0.0, 0.96,  0.04), 0.21, 0.18),
        ((0.0, 1.28,  0.10), 0.28, 0.23),
        ((0.0, 1.44,  0.14), 0.13, 0.12),
        ((0.0, 1.62,  0.18), 0.22, 0.24),
        ((0.32, 1.24, 0.10), 0.11, 0.10),
        ((0.46, 0.98, 0.18), 0.082, 0.082),
        ((0.42, 0.80, 0.40), 0.082, 0.082),
        ((-0.32, 1.24, 0.10), 0.11, 0.10),
        ((-0.46, 0.98, 0.18), 0.082, 0.082),
        ((-0.42, 0.80, 0.40), 0.082, 0.082),
        ((0.20, 0.60, -0.04), 0.12, 0.12),
        ((0.24, 0.38,  0.10), 0.09, 0.09),
        ((0.20, 0.14, -0.04), 0.07, 0.07),
        ((0.20, 0.04,  0.10), 0.085, 0.055),
        ((-0.20, 0.60, -0.04), 0.12, 0.12),
        ((-0.24, 0.38,  0.10), 0.09, 0.09),
        ((-0.20, 0.14, -0.04), 0.07, 0.07),
        ((-0.20, 0.04,  0.10), 0.085, 0.055),
    ]
    edges = [
        (0,1),(1,2),(2,3),(3,4),
        (2,5),(5,6),(6,7), (2,8),(8,9),(9,10),
        (0,11),(11,12),(12,13),(13,14), (0,15),(15,16),(16,17),(17,18),
    ]
    s.skin_body(nodes, edges, 0, M_JADE)
    s.sculpted_head((0.0, 1.62, 0.24), 0.19, 0.21, 0.18, M_BONE, jaw_taper=0.52, segs=8)
    for sx in (-1, 1):
        s.blade_fin([
            ((sx * 0.14, 1.74, 0.16), 0.05, (0, 0, 1)),
            ((sx * 0.36, 1.98, 0.12), 0.04, (0, 0, 1)),
            ((sx * 0.50, 2.30, 0.22), 0.012, (0, 0, 1)),
        ], 0.035, M_BONE)
        s.blade_fin([
            ((sx * 0.42, 0.80, 0.40), 0.05, (1, 0, 0)),
            ((sx * 0.44, 0.72, 0.78), 0.012, (1, 0, 0)),
        ], 0.025, M_BONE, smooth=False)
        s.eye_slit((sx * 0.09, 1.64, 0.41), 0.10, 0.048, M_EYE_GOLD, yaw=sx * -0.24, roll=sx * -0.22)
    return s


def build_umbrax():
    s = SeamlessBuilder("umbrax")
    nodes = [
        ((0.0, 0.24, -0.04), 0.38, 0.32),
        ((0.0, 0.74,  0.00), 0.28, 0.24),
        ((0.0, 1.20,  0.02), 0.21, 0.19),
        ((0.0, 1.54,  0.04), 0.29, 0.23),
        ((0.0, 1.84,  0.06), 0.23, 0.24),
        ((0.0, 2.08, -0.06), 0.15, 0.17),
        ((0.0, 2.22, -0.26), 0.04, 0.04),
        ((0.36, 1.48, 0.06), 0.12, 0.12),
        ((0.50, 1.24, 0.18), 0.105, 0.105),
        ((0.52, 1.12, 0.38), 0.09, 0.09),
        ((-0.36, 1.48, 0.06), 0.12, 0.12),
        ((-0.46, 1.24, 0.16), 0.105, 0.105),
        ((-0.38, 1.16, 0.30), 0.09, 0.09),
    ]
    edges = [
        (0,1),(1,2),(2,3),(3,4),(4,5),(5,6),
        (3,7),(7,8),(8,9), (3,10),(10,11),(11,12),
    ]
    s.skin_body(nodes, edges, 0, M_OBSIDIAN)
    # Exposed Bone Ribs + Swept Crimson Eclipse Scythe!
    for y_r, w_r in [(1.42, 0.24), (1.28, 0.20), (1.14, 0.16)]:
        s.loft([((-w_r, y_r, 0.22), 0.032, 0.032), ((0.0, y_r, 0.27), 0.036, 0.036), ((w_r, y_r, 0.22), 0.032, 0.032)], M_BONE, segs=6)
    s.loft([((0.52, 0.28, 0.38), 0.035, 0.035), ((0.52, 2.38, 0.38), 0.035, 0.035)], M_STEEL, segs=6)
    s.blade_fin([
        ((0.52, 2.36, 0.38), 0.12, (0, 0, 1)),
        ((0.02, 2.52, 0.42), 0.18, (0, 0, 1)),
        ((-0.56, 2.32, 0.44), 0.13, (0, 0, 1)),
        ((-0.94, 1.76, 0.44), 0.02, (0, 0, 1)),
    ], 0.035, M_CRIMSON, smooth=True)
    s.eye_slit((-0.065, 1.86, 0.29), 0.075, 0.038, M_EYE_RED, yaw=0.16)
    s.eye_slit(( 0.065, 1.86, 0.29), 0.075, 0.038, M_EYE_RED, yaw=-0.16)
    return s


def build_dread_knight():
    s = SeamlessBuilder("dread_knight")
    nodes = [
        ((0.0, 1.06, 0.00), 0.28, 0.22),
        ((0.0, 1.38, 0.02), 0.24, 0.19),
        ((0.0, 1.76, 0.05), 0.38, 0.26),
        ((0.0, 1.98, 0.04), 0.32, 0.23),
        ((0.0, 2.16, 0.04), 0.14, 0.14),
        ((0.0, 2.40, 0.06), 0.24, 0.26),
        ((0.0, 2.58, 0.04), 0.13, 0.14),
        ((0.48, 1.92, 0.02), 0.17, 0.16),
        ((0.68, 1.50, 0.12), 0.12, 0.12),
        ((0.66, 1.26, 0.42), 0.11, 0.11),
        ((-0.48, 1.92, 0.02), 0.17, 0.16),
        ((-0.68, 1.50, 0.10), 0.12, 0.12),
        ((-0.54, 1.28, 0.28), 0.11, 0.11),
        ((0.24, 0.98, -0.02), 0.17, 0.16),
        ((0.28, 0.56, -0.04), 0.13, 0.13),
        ((0.29, 0.14, -0.04), 0.11, 0.11),
        ((0.29, 0.04,  0.14), 0.115, 0.075),
        ((-0.24, 0.98, 0.02), 0.17, 0.16),
        ((-0.28, 0.56, 0.08), 0.13, 0.13),
        ((-0.29, 0.14, 0.04), 0.11, 0.11),
        ((-0.29, 0.04, 0.20), 0.115, 0.075),
    ]
    edges = [
        (0,1),(1,2),(2,3),(3,4),(4,5),(5,6),
        (3,7),(7,8),(8,9), (3,10),(10,11),(11,12),
        (0,13),(13,14),(14,15),(15,16), (0,17),(17,18),(18,19),(19,20),
    ]
    s.skin_body(nodes, edges, 0, M_OBSIDIAN)
    # Crimson Cuirass, Swept Sovereign Bone Horns, Flowing Royal Cloak & Colossal Claymore
    s.loft([
        ((0.0, 1.20, 0.01), 0.29, 0.23),
        ((0.0, 1.50, 0.03), 0.31, 0.24),
        ((0.0, 1.84, 0.05), 0.43, 0.30),
        ((0.0, 2.04, 0.04), 0.28, 0.22),
    ], M_CRIMSON, segs=10)
    s.sculpted_head((0.0, 1.72, 0.33), 0.20, 0.26, 0.11, M_STEEL, jaw_taper=0.70, segs=6, smooth=False)
    s.draped_sheet([
        [(-0.46, 2.02, -0.18), (0.0, 2.08, -0.24), (0.46, 2.02, -0.18)],
        [(-0.68, 1.18, -0.44), (0.0, 1.14, -0.56), (0.68, 1.18, -0.44)],
        [(-0.86, 0.28, -0.74), (0.0, 0.22, -0.88), (0.86, 0.28, -0.74)],
    ], M_CRIMSON_D, thickness=0.042)
    s.eye_slit((-0.10, 2.40, 0.31), 0.11, 0.05, M_EYE_RED, yaw=0.22, roll=0.14)
    s.eye_slit(( 0.10, 2.40, 0.31), 0.11, 0.05, M_EYE_RED, yaw=-0.22, roll=-0.14)
    for sx in (-1, 1):
        s.blade_fin([
            ((sx * 0.16, 2.52, 0.04), 0.08, (0, 0, 1)),
            ((sx * 0.42, 2.86, 0.00), 0.06, (0, 0, 1)),
            ((sx * 0.56, 3.24, 0.14), 0.015, (0, 0, 1)),
        ], 0.045, M_BONE)
        s.blade_fin([
            ((sx * 0.34, 2.00, 0.02), 0.24, (0, 1, 0)),
            ((sx * 0.84, 2.10, -0.05), 0.22, (0, 1, 0)),
            ((sx * 1.10, 2.22, -0.10), 0.03, (0, 1, 0)),
        ], 0.11, M_OBSIDIAN)
    # Colossal Greatsword
    s.loft([((0.66, 0.90, 0.42), 0.045, 0.045), ((0.66, 1.40, 0.42), 0.045, 0.045)], M_OBSIDIAN, segs=6)
    s.loft([((0.36, 1.40, 0.42), 0.055, 0.055), ((0.96, 1.40, 0.42), 0.055, 0.055)], M_BRASS, segs=6)
    s.blade_fin([
        ((0.66, 1.42, 0.42), 0.16, (0, 0, 1)),
        ((0.66, 2.84, 0.42), 0.15, (0, 0, 1)),
        ((0.66, 3.42, 0.42), 0.015, (0, 0, 1)),
    ], 0.055, M_STEEL, smooth=False)
    return s


def build_cinder_titan():
    s = SeamlessBuilder("cinder_titan")
    nodes = [
        ((0.0, 0.96, 0.00), 0.38, 0.32),
        ((0.0, 1.40, 0.04), 0.48, 0.38),
        ((0.0, 1.88, 0.06), 0.56, 0.44),
        ((0.0, 2.20, 0.06), 0.24, 0.22),
        ((0.0, 2.42, 0.08), 0.28, 0.28),
        ((0.80, 1.88, 0.02), 0.28, 0.28),
        ((1.02, 1.36, 0.14), 0.22, 0.22),
        ((0.98, 0.90, 0.34), 0.26, 0.26),
        ((-0.80, 1.88, 0.02), 0.28, 0.28),
        ((-1.02, 1.36, 0.12), 0.22, 0.22),
        ((-0.96, 0.90, 0.26), 0.26, 0.26),
        ((0.36, 0.88, 0.00), 0.24, 0.22),
        ((0.40, 0.48, 0.04), 0.20, 0.20),
        ((0.40, 0.08, 0.12), 0.24, 0.18),
        ((-0.36, 0.88, 0.00), 0.24, 0.22),
        ((-0.40, 0.48, 0.04), 0.20, 0.20),
        ((-0.40, 0.08, 0.12), 0.24, 0.18),
    ]
    edges = [
        (0,1),(1,2),(2,3),(3,4),
        (2,5),(5,6),(6,7), (2,8),(8,9),(9,10),
        (0,11),(11,12),(12,13), (0,14),(14,15),(15,16),
    ]
    s.skin_body(nodes, edges, 0, M_OBSIDIAN)
    s.sculpted_head((0.0, 1.72, 0.48), 0.26, 0.28, 0.15, M_EMBER, jaw_taper=0.85, segs=8)
    s.eye_slit((0.0, 2.42, 0.36), 0.36, 0.08, M_EYE_GOLD)
    for sx in (-1, 1):
        s.sculpted_head((sx * 0.78, 1.98, 0.02), 0.34, 0.30, 0.34, M_CRIMSON, jaw_taper=0.9, segs=8)
        s.blade_fin([
            ((sx * 0.34, 2.18, -0.14), 0.14, (0, 0, 1)),
            ((sx * 0.68, 2.98, -0.44), 0.03, (0, 0, 1)),
        ], 0.10, M_EMBER)
    return s


def build_iron_golem():
    s = SeamlessBuilder("iron_golem")
    nodes = [
        ((0.0, 0.86, 0.00), 0.34, 0.28),
        ((0.0, 1.26, 0.04), 0.42, 0.34),
        ((0.0, 1.68, 0.06), 0.48, 0.38),
        ((0.0, 1.94, 0.06), 0.20, 0.18),
        ((0.0, 2.14, 0.08), 0.24, 0.24),
        ((0.68, 1.66, 0.02), 0.24, 0.24),
        ((0.88, 1.20, 0.12), 0.19, 0.19),
        ((0.84, 0.82, 0.26), 0.22, 0.22),
        ((-0.68, 1.66, 0.02), 0.24, 0.24),
        ((-0.88, 1.20, 0.10), 0.19, 0.19),
        ((-0.84, 0.82, 0.22), 0.22, 0.22),
        ((0.32, 0.80, 0.00), 0.21, 0.20),
        ((0.35, 0.44, 0.04), 0.18, 0.18),
        ((0.35, 0.08, 0.12), 0.21, 0.16),
        ((-0.32, 0.80, 0.00), 0.21, 0.20),
        ((-0.35, 0.44, 0.04), 0.18, 0.18),
        ((-0.35, 0.08, 0.12), 0.21, 0.16),
    ]
    edges = [
        (0,1),(1,2),(2,3),(3,4),
        (2,5),(5,6),(6,7), (2,8),(8,9),(9,10),
        (0,11),(11,12),(12,13), (0,14),(14,15),(15,16),
    ]
    s.skin_body(nodes, edges, 0, M_STEEL)
    s.sculpted_head((0.0, 1.54, 0.44), 0.18, 0.19, 0.12, M_EYE_RED, jaw_taper=0.85, segs=8)
    s.eye_slit((0.0, 2.15, 0.32), 0.30, 0.065, M_EYE_RED)
    for sx in (-1, 1):
        s.sculpted_head((sx * 0.68, 1.74, 0.02), 0.28, 0.25, 0.28, M_BRASS, jaw_taper=0.9, segs=8)
    return s


def build_ember_imp():
    s = SeamlessBuilder("ember_imp")
    nodes = [
        ((0.0, 0.60, -0.06), 0.15, 0.14),
        ((0.0, 0.86,  0.03), 0.15, 0.14),
        ((0.0, 1.08,  0.12), 0.22, 0.18),
        ((0.0, 1.22,  0.16), 0.10, 0.10),
        ((0.0, 1.38,  0.20), 0.19, 0.20),
        ((0.24, 1.06, 0.12), 0.085, 0.085),
        ((0.38, 0.86, 0.18), 0.062, 0.062),
        ((0.34, 0.74, 0.36), 0.062, 0.062),
        ((-0.24, 1.06, 0.12), 0.085, 0.085),
        ((-0.38, 0.86, 0.16), 0.062, 0.062),
        ((-0.34, 0.74, 0.34), 0.062, 0.062),
        ((0.15, 0.56, -0.06), 0.095, 0.095),
        ((0.22, 0.36,  0.10), 0.068, 0.068),
        ((0.18, 0.16, -0.04), 0.055, 0.055),
        ((0.18, 0.04,  0.10), 0.068, 0.050),
        ((-0.15, 0.56, -0.06), 0.095, 0.095),
        ((-0.22, 0.36,  0.10), 0.068, 0.068),
        ((-0.18, 0.16, -0.04), 0.055, 0.055),
        ((-0.18, 0.04,  0.10), 0.068, 0.050),
    ]
    edges = [
        (0,1),(1,2),(2,3),(3,4),
        (2,5),(5,6),(6,7), (2,8),(8,9),(9,10),
        (0,11),(11,12),(12,13),(13,14), (0,15),(15,16),(16,17),(17,18),
    ]
    s.skin_body(nodes, edges, 0, M_CRIMSON)
    for sx in (-1, 1):
        s.blade_fin([((sx * 0.12, 1.50, 0.20), 0.05, (0, 0, 1)), ((sx * 0.32, 1.84, 0.14), 0.015, (0, 0, 1))], 0.03, M_EMBER)
        s.blade_fin([((sx * 0.14, 1.06, 0.02), 0.10, (0, 0, 1)), ((sx * 0.68, 1.38, -0.34), 0.02, (0, 0, 1))], 0.03, M_OBSIDIAN)
        s.eye_slit((sx * 0.095, 1.39, 0.39), 0.10, 0.05, M_EYE_GOLD, yaw=sx * -0.26, roll=sx * -0.22)
    return s


def build_abyss_acolyte():
    s = SeamlessBuilder("abyss_acolyte")
    nodes = [
        ((0.0, 0.26, -0.04), 0.42, 0.36),
        ((0.0, 0.74,  0.00), 0.30, 0.26),
        ((0.0, 1.22,  0.02), 0.21, 0.19),
        ((0.0, 1.56,  0.04), 0.30, 0.24),
        ((0.0, 1.84,  0.06), 0.25, 0.25),
        ((0.0, 2.08, -0.06), 0.17, 0.19),
        ((0.0, 2.22, -0.28), 0.04, 0.04),
        ((0.36, 1.48, 0.06), 0.13, 0.13),
        ((0.48, 1.24, 0.18), 0.12, 0.12),
        ((0.48, 1.18, 0.36), 0.095, 0.095),
        ((-0.36, 1.48, 0.06), 0.13, 0.13),
        ((-0.46, 1.24, 0.16), 0.12, 0.12),
        ((-0.40, 1.18, 0.32), 0.095, 0.095),
    ]
    edges = [
        (0,1),(1,2),(2,3),(3,4),(4,5),(5,6),
        (3,7),(7,8),(8,9), (3,10),(10,11),(11,12),
    ]
    s.skin_body(nodes, edges, 0, M_OBSIDIAN)
    s.draped_sheet([
        [(-0.10, 1.54, 0.24), (0.10, 1.54, 0.24)],
        [(-0.12, 1.00, 0.28), (0.12, 1.00, 0.28)],
        [(-0.16, 0.40, 0.38), (0.16, 0.40, 0.38)],
    ], M_CRIMSON, thickness=0.03)
    s.sculpted_head((0.0, 1.86, 0.25), 0.15, 0.19, 0.10, M_BONE, jaw_taper=0.48, segs=8)
    s.eye_slit((-0.06, 1.88, 0.35), 0.075, 0.04, M_EYE_RED, yaw=0.15)
    s.eye_slit(( 0.06, 1.88, 0.35), 0.075, 0.04, M_EYE_RED, yaw=-0.15)
    s.loft([((0.48, 0.26, 0.36), 0.035, 0.035), ((0.48, 2.24, 0.36), 0.035, 0.035)], M_BRASS, segs=6)
    s.sculpted_head((0.48, 2.34, 0.36), 0.12, 0.14, 0.12, M_EYE_RED, jaw_taper=0.85, segs=6)
    return s


BUILDERS = [
    build_pyrokit,
    build_aqualynx,
    build_solblade,
    build_mossfang,
    build_umbrax,
    build_dread_knight,
    build_cinder_titan,
    build_iron_golem,
    build_ember_imp,
    build_abyss_acolyte,
]

for fn in BUILDERS:
    # Clear objects cleanly before building each model
    bpy.ops.object.select_all(action='SELECT')
    bpy.ops.object.delete()
    b = fn()
    out = b.export()
    print(f"Exported seamless PS2 model: {os.path.basename(out)}")

print(f"OK seamless_roster count={len(BUILDERS)}")
