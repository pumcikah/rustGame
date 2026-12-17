"""
ASHVEIL - Expanded Roster (3 Premade) & 8 Nature-Combo Fusion Vessels (Blender 5.3.0)
Builds 11 brand-new seamless PS2 low-poly 3D characters using Blender's Skin Modifier
+ Subsurf + Smooth for continuous organic limb-to-torso connections, dressed with
elemental horns, wings, magma spikes, floating prism rings, scythes, and glowing cores.
"""

import bpy
import bmesh
import math
import os
from mathutils import Vector, Euler

PROJECT_ROOT = r"C:\Users\pumog\.gemini\antigravity\scratch\persona_pokemon_rpg"
MODELS_DIR = os.path.join(PROJECT_ROOT, "assets", "models")
os.makedirs(MODELS_DIR, exist_ok=True)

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


M_OBSIDIAN   = make_mat("Obsidian",      (0.115, 0.122, 0.145, 1.0), roughness=0.72)
M_CHARCOAL   = make_mat("Charcoal",      (0.200, 0.210, 0.240, 1.0), roughness=0.66)
M_MAGMA_ROCK = make_mat("MagmaObsidian", (0.160, 0.115, 0.110, 1.0), roughness=0.64)
M_SANDSTONE  = make_mat("EarthStone",    (0.760, 0.600, 0.360, 1.0), roughness=0.72)
M_AMBER      = make_mat("AmberEarth",    (0.840, 0.560, 0.200, 1.0), roughness=0.40, metallic=0.35)
M_STEEL      = make_mat("Steel",         (0.620, 0.660, 0.720, 1.0), roughness=0.34, metallic=0.68)
M_GUNMETAL   = make_mat("Gunmetal",      (0.300, 0.330, 0.380, 1.0), roughness=0.44, metallic=0.52)
M_BONE       = make_mat("BoneWhite",     (0.890, 0.855, 0.790, 1.0), roughness=0.54)
M_CRIMSON    = make_mat("Crimson",       (0.800, 0.135, 0.185, 1.0), roughness=0.46)
M_CRIMSON_D  = make_mat("CrimsonDark",   (0.420, 0.055, 0.085, 1.0), roughness=0.62)
M_BRASS      = make_mat("BrassGold",     (0.920, 0.750, 0.240, 1.0), roughness=0.34, metallic=0.65)
M_EMBER      = make_mat("EmberOrange",   (0.990, 0.400, 0.080, 1.0), roughness=0.22, emission=1.40)
M_GLACIER    = make_mat("GlacierBlue",   (0.240, 0.700, 0.940, 1.0), roughness=0.28)
M_FROST      = make_mat("FrostWhite",    (0.840, 0.950, 1.000, 1.0), roughness=0.32)
M_JADE       = make_mat("VerdigrisJade", (0.200, 0.720, 0.500, 1.0), roughness=0.44)
M_EYE_GOLD   = make_mat("EyeGold",       (1.000, 0.880, 0.260, 1.0), roughness=0.14, emission=1.90)
M_EYE_RED    = make_mat("EyeCrimson",    (0.990, 0.150, 0.190, 1.0), roughness=0.14, emission=1.90)
M_EYE_CYAN   = make_mat("EyeCyan",       (0.320, 0.940, 1.000, 1.0), roughness=0.14, emission=1.90)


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
            ring = [
                bm.verts.new(
                    c + side * (math.cos(2 * math.pi * k / segs) * rx)
                    + up_v * (math.sin(2 * math.pi * k / segs) * rz)
                )
                for k in range(segs)
            ]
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

    def crystal_spire(self, base, tip, radius, mat, segs=5):
        b = Vector(base)
        t = Vector(tip)
        mid1 = b.lerp(t, 0.22)
        mid2 = b.lerp(t, 0.72)
        return self.loft([
            (tuple(b), radius * 0.75, radius * 0.75),
            (tuple(mid1), radius * 1.10, radius * 1.05),
            (tuple(mid2), radius * 0.62, radius * 0.62),
            (tuple(t), radius * 0.05, radius * 0.05),
        ], mat, segs=segs, smooth=False)

    def halo_ring(self, center, major_r, minor_r, mat, major_segs=14, minor_segs=6, tilt_x=0.0, tilt_z=0.0):
        bm = bmesh.new()
        rot = Euler((tilt_x, 0.0, tilt_z), 'XYZ').to_matrix()
        c = g2b(center)
        rings = []
        for i in range(major_segs):
            a = 2 * math.pi * i / major_segs
            ca, sa = math.cos(a), math.sin(a)
            radial = Vector((ca, sa, 0.0))
            up = Vector((0.0, 0.0, 1.0))
            ring = []
            for j in range(minor_segs):
                b = 2 * math.pi * j / minor_segs
                pt = radial * (major_r + math.cos(b) * minor_r) + up * (math.sin(b) * minor_r)
                ring.append(bm.verts.new(c + rot @ pt))
            rings.append(ring)
        for i in range(major_segs):
            r0 = rings[i]
            r1 = rings[(i + 1) % major_segs]
            for j in range(minor_segs):
                jn = (j + 1) % minor_segs
                bm.faces.new((r0[j], r0[jn], r1[jn], r1[j]))
        return self._add_mesh(bm, mat, smooth=True)

    def eye_slit(self, loc, width, height, mat, yaw=0.0, roll=0.0):
        bm = bmesh.new()
        hw, hh, hd = width * 0.5, height * 0.5, 0.035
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
# 3 NEW PREMADE VESSELS (CRAGHORN, ZEPHYRA, CRYOVEX)
# ==============================================================================

def build_craghorn():
    """Earth Juggernaut: obsidian-basalt minotaur/rhino warden with curved amber horns & heavy tail."""
    s = SeamlessBuilder("craghorn")
    nodes = [
        ((0.0, 0.62, -0.04), 0.28, 0.24),  # 0 pelvis
        ((0.0, 0.96,  0.02), 0.30, 0.26),  # 1 waist
        ((0.0, 1.34,  0.08), 0.42, 0.32),  # 2 broad chest
        ((0.0, 1.56,  0.16), 0.22, 0.22),  # 3 bull neck
        ((0.0, 1.72,  0.26), 0.25, 0.27),  # 4 horned head
        # Massive arms
        ((0.46, 1.32,  0.08), 0.19, 0.18),
        ((0.60, 0.98,  0.18), 0.15, 0.15),
        ((0.56, 0.68,  0.34), 0.17, 0.17),
        ((-0.46, 1.32, 0.08), 0.19, 0.18),
        ((-0.60, 0.98, 0.18), 0.15, 0.15),
        ((-0.56, 0.68, 0.34), 0.17, 0.17),
        # Pillar legs
        ((0.24, 0.56, -0.02), 0.17, 0.16),
        ((0.26, 0.30,  0.04), 0.14, 0.14),
        ((0.26, 0.06,  0.08), 0.16, 0.12),
        ((-0.24, 0.56, -0.02), 0.17, 0.16),
        ((-0.26, 0.30,  0.04), 0.14, 0.14),
        ((-0.26, 0.06,  0.08), 0.16, 0.12),
        # Thick tectonic tail
        ((0.0, 0.54, -0.26), 0.15, 0.14),
        ((0.0, 0.40, -0.58), 0.11, 0.11),
        ((0.0, 0.48, -0.88), 0.16, 0.13),
    ]
    edges = [
        (0,1),(1,2),(2,3),(3,4),
        (2,5),(5,6),(6,7), (2,8),(8,9),(9,10),
        (0,11),(11,12),(12,13), (0,14),(14,15),(15,16),
        (0,17),(17,18),(18,19),
    ]
    s.skin_body(nodes, edges, 0, M_CHARCOAL)
    # Amber earth shoulder plates & glowing chest core
    for sx in (-1, 1):
        s.crystal_spire((sx * 0.42, 1.38, 0.06), (sx * 0.68, 1.72, -0.06), 0.15, M_AMBER, segs=6)
        s.loft([
            ((sx * 0.16, 1.80, 0.24), 0.08, 0.08),
            ((sx * 0.40, 1.98, 0.34), 0.065, 0.065),
            ((sx * 0.46, 2.22, 0.52), 0.02, 0.02),
        ], M_SANDSTONE, segs=7)
        s.eye_slit((sx * 0.11, 1.72, 0.50), 0.10, 0.05, M_EYE_GOLD, yaw=sx * -0.25)
    # Nose horn + glowing chest core + basalt back ridges
    s.crystal_spire((0.0, 1.66, 0.42), (0.0, 1.86, 0.64), 0.075, M_SANDSTONE, segs=5)
    s.crystal_spire((0.0, 1.24, 0.34), (0.0, 1.38, 0.45), 0.13, M_EYE_GOLD, segs=6)
    for z_off, y_off, h_off in [(-0.22, 1.38, 0.28), (-0.28, 1.08, 0.24), (-0.78, 0.52, 0.24)]:
        s.crystal_spire((0.0, y_off, z_off), (0.0, y_off + h_off, z_off - 0.12), 0.09, M_AMBER, segs=5)
    return s


def build_zephyra():
    """Wind Valkyrie: sleek bone-and-jade winged lancer with quad wind-feather wings & sky lance."""
    s = SeamlessBuilder("zephyra")
    nodes = [
        ((0.0, 0.72, -0.02), 0.14, 0.13),  # 0 pelvis
        ((0.0, 1.04,  0.02), 0.13, 0.12),  # 1 slender waist
        ((0.0, 1.36,  0.06), 0.20, 0.16),  # 2 chest
        ((0.0, 1.56,  0.08), 0.09, 0.09),  # 3 neck
        ((0.0, 1.74,  0.10), 0.17, 0.18),  # 4 head
        # Graceful lancer arms
        ((0.24, 1.34, 0.06), 0.075, 0.075),
        ((0.38, 1.12, 0.14), 0.06, 0.06),
        ((0.46, 0.96, 0.32), 0.055, 0.055),
        ((-0.24, 1.34, 0.06), 0.075, 0.075),
        ((-0.38, 1.12, 0.10), 0.06, 0.06),
        ((-0.44, 0.94, 0.24), 0.055, 0.055),
        # Long swift legs
        ((0.12, 0.66, -0.02), 0.095, 0.095),
        ((0.14, 0.38,  0.04), 0.07, 0.07),
        ((0.14, 0.06,  0.06), 0.065, 0.055),
        ((-0.12, 0.66, -0.02), 0.095, 0.095),
        ((-0.14, 0.38,  0.04), 0.07, 0.07),
        ((-0.14, 0.06,  0.06), 0.065, 0.055),
    ]
    edges = [
        (0,1),(1,2),(2,3),(3,4),
        (2,5),(5,6),(6,7), (2,8),(8,9),(9,10),
        (0,11),(11,12),(12,13), (0,14),(14,15),(15,16),
    ]
    s.skin_body(nodes, edges, 0, M_BONE)
    # Quad swept jade wind wings + Valkyrie helm wings
    for sx in (-1, 1):
        # Upper main wing
        s.blade_fin([
            ((sx * 0.14, 1.38, -0.08), 0.11, (0, 0, 1)),
            ((sx * 0.62, 1.66, -0.24), 0.16, (0, 0, 1)),
            ((sx * 1.16, 1.98, -0.46), 0.03, (0, 0, 1)),
        ], 0.032, M_JADE)
        # Lower pinions
        s.blade_fin([
            ((sx * 0.14, 1.24, -0.10), 0.09, (0, 0, 1)),
            ((sx * 0.56, 1.20, -0.30), 0.11, (0, 0, 1)),
            ((sx * 0.96, 1.02, -0.52), 0.025, (0, 0, 1)),
        ], 0.028, M_FROST)
        # Helm side wings
        s.blade_fin([
            ((sx * 0.15, 1.78, 0.08), 0.04, (0, 0, 1)),
            ((sx * 0.36, 1.96, -0.08), 0.015, (0, 0, 1)),
        ], 0.02, M_BRASS)
        s.eye_slit((sx * 0.075, 1.74, 0.27), 0.08, 0.038, M_EYE_CYAN, yaw=sx * -0.22)
    # Jade war-sash & gleaming sky lance in right hand
    s.draped_sheet([
        [(-0.14, 0.78, -0.12), (0.14, 0.78, -0.12)],
        [(-0.20, 0.44, -0.28), (0.20, 0.44, -0.28)],
        [(-0.24, 0.14, -0.46), (0.24, 0.14, -0.46)],
    ], M_JADE, thickness=0.026)
    s.loft([((0.46, 0.18, 0.22), 0.028, 0.028), ((0.48, 2.02, 0.42), 0.028, 0.028)], M_BRASS, segs=6)
    s.crystal_spire((0.48, 2.00, 0.42), (0.50, 2.52, 0.48), 0.085, M_JADE, segs=4)
    return s


def build_cryovex():
    """Frost Ronin: ice-steel samurai demon with kabuto frost horns & dual glacier katanas."""
    s = SeamlessBuilder("cryovex")
    nodes = [
        ((0.0, 0.66, -0.02), 0.18, 0.16),
        ((0.0, 1.00,  0.02), 0.18, 0.16),
        ((0.0, 1.36,  0.06), 0.26, 0.20),
        ((0.0, 1.56,  0.08), 0.11, 0.11),
        ((0.0, 1.74,  0.10), 0.20, 0.21),
        # Dual-katana arms
        ((0.30, 1.32, 0.06), 0.10, 0.10),
        ((0.46, 1.08, 0.18), 0.08, 0.08),
        ((0.44, 0.90, 0.36), 0.075, 0.075),
        ((-0.30, 1.32, 0.06), 0.10, 0.10),
        ((-0.46, 1.08, 0.18), 0.08, 0.08),
        ((-0.44, 0.90, 0.36), 0.075, 0.075),
        # Armored ronin stance legs
        ((0.18, 0.60, -0.02), 0.12, 0.11),
        ((0.22, 0.32,  0.06), 0.095, 0.095),
        ((0.22, 0.05,  0.08), 0.10, 0.075),
        ((-0.18, 0.60, -0.02), 0.12, 0.11),
        ((-0.22, 0.32,  0.06), 0.095, 0.095),
        ((-0.22, 0.05,  0.08), 0.10, 0.075),
    ]
    edges = [
        (0,1),(1,2),(2,3),(3,4),
        (2,5),(5,6),(6,7), (2,8),(8,9),(9,10),
        (0,11),(11,12),(12,13), (0,14),(14,15),(15,16),
    ]
    s.skin_body(nodes, edges, 0, M_GUNMETAL)
    # Kabuto helmet crescent + frost shoulder sode + twin glacier katanas
    for sx in (-1, 1):
        s.blade_fin([
            ((sx * 0.06, 1.88, 0.22), 0.045, (0, 0, 1)),
            ((sx * 0.34, 2.16, 0.24), 0.018, (0, 0, 1)),
        ], 0.025, M_GLACIER)
        s.draped_sheet([
            [(sx * 0.24, 1.46, -0.08), (sx * 0.24, 1.46, 0.20)],
            [(sx * 0.48, 1.24, -0.10), (sx * 0.48, 1.24, 0.22)],
        ], M_STEEL, thickness=0.04)
        # Dual frosted katanas swept outward-forward
        s.blade_fin([
            ((sx * 0.44, 0.88, 0.38), 0.042, (sx, 0.2, 0)),
            ((sx * 0.62, 1.22, 0.88), 0.036, (sx, 0.2, 0)),
            ((sx * 0.72, 1.56, 1.26), 0.008, (sx, 0.2, 0)),
        ], 0.018, M_FROST)
        s.eye_slit((sx * 0.085, 1.74, 0.30), 0.09, 0.042, M_EYE_CYAN, yaw=sx * -0.24)
    # Hakama frost-cloth sash
    s.draped_sheet([
        [(-0.22, 0.72, 0.16), (0.22, 0.72, 0.16)],
        [(-0.26, 0.36, 0.22), (0.26, 0.36, 0.22)],
    ], M_GLACIER, thickness=0.03)
    return s


# ==============================================================================
# 8 BESPOKE NATURE-COMBO FUSION VESSELS (BOSS-TIER SILHOUETTES!)
# ==============================================================================

def build_magmarok():
    """LAVA (Earth + Fire): Towering molten caldera dragon-golem with glowing lava vents & magma tail."""
    s = SeamlessBuilder("magmarok")
    nodes = [
        ((0.0, 0.66, -0.06), 0.30, 0.26),  # 0 pelvis
        ((0.0, 1.04,  0.02), 0.32, 0.28),  # 1 waist
        ((0.0, 1.46,  0.10), 0.48, 0.36),  # 2 huge volcanic chest
        ((0.0, 1.72,  0.18), 0.22, 0.22),  # 3 neck
        ((0.0, 1.92,  0.28), 0.27, 0.28),  # 4 draconic skull
        # Molten crusher arms
        ((0.54, 1.44, 0.10), 0.21, 0.20),
        ((0.72, 1.04, 0.22), 0.17, 0.17),
        ((0.66, 0.70, 0.42), 0.22, 0.20),  # blazing magma fist
        ((-0.54, 1.44, 0.10), 0.21, 0.20),
        ((-0.72, 1.04, 0.22), 0.17, 0.17),
        ((-0.66, 0.70, 0.42), 0.22, 0.20),
        # Volcanic pillar legs
        ((0.26, 0.60, -0.02), 0.18, 0.17),
        ((0.30, 0.32,  0.06), 0.15, 0.15),
        ((0.30, 0.06,  0.10), 0.18, 0.13),
        ((-0.26, 0.60, -0.02), 0.18, 0.17),
        ((-0.30, 0.32,  0.06), 0.15, 0.15),
        ((-0.30, 0.06,  0.10), 0.18, 0.13),
        # Sweeping volcanic lava tail
        ((0.0, 0.56, -0.32), 0.17, 0.15),
        ((0.0, 0.44, -0.70), 0.12, 0.11),
        ((0.0, 0.62, -1.04), 0.14, 0.12),
    ]
    edges = [
        (0,1),(1,2),(2,3),(3,4),
        (2,5),(5,6),(6,7), (2,8),(8,9),(9,10),
        (0,11),(11,12),(12,13), (0,14),(14,15),(15,16),
        (0,17),(17,18),(18,19),
    ]
    s.skin_body(nodes, edges, 0, M_MAGMA_ROCK)
    # Erupting molten lava caldera spires on shoulders + glowing lava core + magma gauntlets!
    for sx in (-1, 1):
        # Shoulder caldera chimneys glowing ember-orange
        s.crystal_spire((sx * 0.46, 1.56, 0.06), (sx * 0.76, 2.08, -0.10), 0.16, M_EMBER, segs=6)
        s.crystal_spire((sx * 0.36, 1.62, -0.04), (sx * 0.52, 2.18, -0.22), 0.11, M_EYE_GOLD, segs=5)
        # Swept lava crown horns
        s.loft([
            ((sx * 0.16, 2.02, 0.24), 0.08, 0.08),
            ((sx * 0.42, 2.26, 0.16), 0.055, 0.055),
            ((sx * 0.54, 2.52, 0.34), 0.015, 0.015),
        ], M_EMBER, segs=6)
        # Glowing molten knuckles on fists
        s.crystal_spire((sx * 0.66, 0.68, 0.46), (sx * 0.76, 0.54, 0.72), 0.11, M_EMBER, segs=5)
        s.eye_slit((sx * 0.11, 1.92, 0.54), 0.11, 0.055, M_EYE_GOLD, yaw=sx * -0.26, roll=sx * -0.18)
    # Molten magma furnace core on chest + lava dorsal spikes down spine & tail
    s.crystal_spire((0.0, 1.34, 0.40), (0.0, 1.54, 0.54), 0.17, M_EMBER, segs=6)
    s.crystal_spire((0.0, 1.38, 0.45), (0.0, 1.50, 0.58), 0.09, M_EYE_GOLD, segs=5)
    for y_o, z_o, ty, tz in [
        (1.62, -0.16, 1.98, -0.36),
        (1.24, -0.22, 1.52, -0.48),
        (0.86, -0.24, 1.06, -0.52),
        (0.56, -0.66, 0.86, -0.84),
        (0.64, -1.00, 0.92, -1.24),
    ]:
        s.crystal_spire((0.0, y_o, z_o), (0.0, ty, tz), 0.095, M_EMBER, segs=5)
    return s


def build_glacialis():
    """BLIZZARD (Ice + Wind): Majestic frost-seraph phoenix with huge crystalline wings & ice halo."""
    s = SeamlessBuilder("glacialis")
    nodes = [
        ((0.0, 0.78, -0.02), 0.16, 0.15),
        ((0.0, 1.12,  0.02), 0.16, 0.14),
        ((0.0, 1.48,  0.06), 0.24, 0.19),
        ((0.0, 1.70,  0.08), 0.10, 0.10),
        ((0.0, 1.90,  0.10), 0.19, 0.20),
        # Seraph arms
        ((0.28, 1.44, 0.06), 0.085, 0.085),
        ((0.46, 1.22, 0.14), 0.068, 0.068),
        ((0.54, 1.04, 0.30), 0.06, 0.06),
        ((-0.28, 1.44, 0.06), 0.085, 0.085),
        ((-0.46, 1.22, 0.14), 0.068, 0.068),
        ((-0.54, 1.04, 0.30), 0.06, 0.06),
        # Tapered floating legs
        ((0.12, 0.66, -0.02), 0.10, 0.09),
        ((0.14, 0.32, -0.04), 0.065, 0.065),
        ((0.12, 0.08, -0.02), 0.04, 0.04),
        ((-0.12, 0.66, -0.02), 0.10, 0.09),
        ((-0.14, 0.32, -0.04), 0.065, 0.065),
        ((-0.12, 0.08, -0.02), 0.04, 0.04),
    ]
    edges = [
        (0,1),(1,2),(2,3),(3,4),
        (2,5),(5,6),(6,7), (2,8),(8,9),(9,10),
        (0,11),(11,12),(12,13), (0,14),(14,15),(15,16),
    ]
    s.skin_body(nodes, edges, 0, M_FROST)
    # Huge 3-tier crystalline diamond wings + floating ice halo + frost plumes
    for sx in (-1, 1):
        s.blade_fin([
            ((sx * 0.18, 1.50, -0.10), 0.14, (0, 0, 1)),
            ((sx * 0.80, 1.92, -0.26), 0.22, (0, 0, 1)),
            ((sx * 1.44, 2.32, -0.46), 0.03, (0, 0, 1)),
        ], 0.04, M_GLACIER)
        s.blade_fin([
            ((sx * 0.18, 1.38, -0.12), 0.12, (0, 0, 1)),
            ((sx * 0.78, 1.54, -0.32), 0.16, (0, 0, 1)),
            ((sx * 1.34, 1.62, -0.52), 0.025, (0, 0, 1)),
        ], 0.032, M_FROST)
        s.blade_fin([
            ((sx * 0.16, 1.24, -0.14), 0.10, (0, 0, 1)),
            ((sx * 0.64, 1.06, -0.34), 0.12, (0, 0, 1)),
            ((sx * 1.06, 0.78, -0.56), 0.02, (0, 0, 1)),
        ], 0.028, M_GLACIER)
        # Crown frost spikes
        s.crystal_spire((sx * 0.12, 2.02, 0.08), (sx * 0.34, 2.42, -0.06), 0.055, M_EYE_CYAN, segs=4)
        s.eye_slit((sx * 0.08, 1.90, 0.29), 0.095, 0.045, M_EYE_CYAN, yaw=sx * -0.24)
    # Floating tilted crystalline halo behind head + tail crystal plumes
    s.halo_ring((0.0, 2.06, -0.20), 0.42, 0.032, M_EYE_CYAN, tilt_x=0.35)
    for tx in (-0.18, 0.0, 0.18):
        s.blade_fin([
            ((tx, 0.78, -0.14), 0.07, (0, 1, 0)),
            ((tx * 1.5, 0.48, -0.64), 0.09, (0, 1, 0)),
            ((tx * 2.1, 0.26, -1.04), 0.015, (0, 1, 0)),
        ], 0.025, M_GLACIER)
    return s


def build_plasmavex():
    """PLASMA (Electric + Fire): Hyper-charged obsidian & gold solar-lightning archon with arc-wings."""
    s = SeamlessBuilder("plasmavex")
    nodes = [
        ((0.0, 0.72, -0.02), 0.18, 0.16),
        ((0.0, 1.08,  0.02), 0.17, 0.15),
        ((0.0, 1.46,  0.08), 0.28, 0.22),
        ((0.0, 1.68,  0.10), 0.11, 0.11),
        ((0.0, 1.88,  0.12), 0.20, 0.22),
        # Charged arms
        ((0.34, 1.42, 0.08), 0.11, 0.11),
        ((0.52, 1.16, 0.18), 0.085, 0.085),
        ((0.54, 0.96, 0.36), 0.08, 0.08),
        ((-0.34, 1.42, 0.08), 0.11, 0.11),
        ((-0.52, 1.16, 0.18), 0.085, 0.085),
        ((-0.50, 0.96, 0.34), 0.08, 0.08),
        # Agile archon legs
        ((0.16, 0.64, -0.02), 0.11, 0.11),
        ((0.20, 0.34,  0.06), 0.085, 0.085),
        ((0.20, 0.05,  0.08), 0.09, 0.07),
        ((-0.16, 0.64, -0.02), 0.11, 0.11),
        ((-0.20, 0.34,  0.06), 0.085, 0.085),
        ((-0.20, 0.05,  0.08), 0.09, 0.07),
    ]
    edges = [
        (0,1),(1,2),(2,3),(3,4),
        (2,5),(5,6),(6,7), (2,8),(8,9),(9,10),
        (0,11),(11,12),(12,13), (0,14),(14,15),(15,16),
    ]
    s.skin_body(nodes, edges, 0, M_OBSIDIAN)
    # Zigzag crackling gold/ember plasma wings + solar-fork crown + plasma halberd!
    for sx in (-1, 1):
        s.blade_fin([
            ((sx * 0.20, 1.50, -0.10), 0.09, (0, 0, 1)),
            ((sx * 0.64, 1.84, -0.22), 0.12, (0, 0, 1)),
            ((sx * 0.56, 1.58, -0.26), 0.10, (0, 0, 1)),
            ((sx * 1.18, 2.08, -0.38), 0.09, (0, 0, 1)),
            ((sx * 1.46, 2.34, -0.44), 0.015, (0, 0, 1)),
        ], 0.032, M_EYE_GOLD)
        s.blade_fin([
            ((sx * 0.20, 1.32, -0.12), 0.07, (0, 0, 1)),
            ((sx * 0.74, 1.24, -0.30), 0.09, (0, 0, 1)),
            ((sx * 1.16, 0.96, -0.48), 0.015, (0, 0, 1)),
        ], 0.026, M_EMBER)
        # Solar-bolt crown prongs
        s.crystal_spire((sx * 0.10, 2.00, 0.14), (sx * 0.34, 2.46, 0.18), 0.055, M_BRASS, segs=4)
        s.eye_slit((sx * 0.085, 1.88, 0.33), 0.10, 0.048, M_EYE_GOLD, yaw=sx * -0.24)
    # Glowing plasma core on chest + forked plasma halberd in right hand
    s.crystal_spire((0.0, 1.38, 0.28), (0.0, 1.56, 0.38), 0.12, M_EMBER, segs=6)
    s.loft([((0.54, 0.14, 0.34), 0.032, 0.032), ((0.56, 2.10, 0.42), 0.032, 0.032)], M_BRASS, segs=6)
    for fork in (-0.12, 0.12):
        s.crystal_spire((0.56 + fork * 0.5, 2.08, 0.42), (0.56 + fork * 1.5, 2.60, 0.46), 0.055, M_EYE_GOLD, segs=4)
    s.crystal_spire((0.56, 2.08, 0.42), (0.56, 2.42, 0.44), 0.07, M_EMBER, segs=4)
    return s


def build_dunewraith():
    """SANDSTORM (Earth + Wind): Regal sandstone & jade Anubis jackal pharaoh with twin storm scarves."""
    s = SeamlessBuilder("dunewraith")
    nodes = [
        ((0.0, 0.70, -0.02), 0.18, 0.16),
        ((0.0, 1.06,  0.02), 0.17, 0.15),
        ((0.0, 1.44,  0.06), 0.26, 0.21),
        ((0.0, 1.66,  0.08), 0.11, 0.11),
        ((0.0, 1.86,  0.14), 0.19, 0.24),  # jackal head
        ((0.0, 1.82,  0.34), 0.11, 0.12),  # sleek jackal snout
        # Arms
        ((0.30, 1.40, 0.06), 0.095, 0.095),
        ((0.46, 1.14, 0.18), 0.075, 0.075),
        ((0.46, 0.94, 0.36), 0.07, 0.07),
        ((-0.30, 1.40, 0.06), 0.095, 0.095),
        ((-0.46, 1.14, 0.16), 0.075, 0.075),
        ((-0.42, 0.94, 0.32), 0.07, 0.07),
        # Digitigrade desert jackal legs
        ((0.16, 0.62, -0.02), 0.12, 0.11),
        ((0.20, 0.38,  0.10), 0.085, 0.085),
        ((0.18, 0.16, -0.02), 0.068, 0.068),
        ((0.18, 0.04,  0.10), 0.08, 0.06),
        ((-0.16, 0.62, -0.02), 0.12, 0.11),
        ((-0.20, 0.38,  0.10), 0.085, 0.085),
        ((-0.18, 0.16, -0.02), 0.068, 0.068),
        ((-0.18, 0.04,  0.10), 0.08, 0.06),
    ]
    edges = [
        (0,1),(1,2),(2,3),(3,4),(4,5),
        (2,6),(6,7),(7,8), (2,9),(9,10),(10,11),
        (0,12),(12,13),(13,14),(14,15), (0,16),(16,17),(17,18),(18,19),
    ]
    s.skin_body(nodes, edges, 0, M_SANDSTONE)
    # Tall Anubis ears + gold pharaoh collar + twin billowing jade sand-scarves + crescent dune-glaive
    for sx in (-1, 1):
        s.blade_fin([
            ((sx * 0.11, 1.98, 0.10), 0.065, (0, 0, 1)),
            ((sx * 0.18, 2.38, 0.04), 0.045, (0, 0, 1)),
            ((sx * 0.22, 2.60, 0.00), 0.01, (0, 0, 1)),
        ], 0.028, M_BRASS)
        # Billowing wind-sandstorm ribbon scarves
        s.blade_fin([
            ((sx * 0.22, 1.48, -0.08), 0.10, (0, 1, 0)),
            ((sx * 0.56, 1.38, -0.44), 0.14, (0, 1, 0)),
            ((sx * 0.88, 1.60, -0.82), 0.12, (0, 1, 0)),
            ((sx * 1.12, 1.42, -1.14), 0.02, (0, 1, 0)),
        ], 0.024, M_JADE)
        s.eye_slit((sx * 0.09, 1.88, 0.34), 0.095, 0.045, M_EYE_GOLD, yaw=sx * -0.28)
    # Pharaoh gold shoulder collar + crescent dune glaive
    s.halo_ring((0.0, 1.54, 0.08), 0.30, 0.055, M_BRASS, major_segs=12, minor_segs=6, tilt_x=1.52)
    s.loft([((0.46, 0.16, 0.34), 0.032, 0.032), ((0.48, 2.02, 0.44), 0.032, 0.032)], M_AMBER, segs=6)
    s.blade_fin([
        ((0.48, 1.92, 0.44), 0.06, (1, 0, 0)),
        ((0.54, 2.26, 0.64), 0.14, (1, 0, 0)),
        ((0.46, 2.58, 0.36), 0.02, (1, 0, 0)),
    ], 0.024, M_BRASS)
    return s


def build_ashreaper():
    """HELLFIRE (Shadow + Fire): Towering eclipse demon lord with flaming stag antlers & twin eclipse scythes."""
    s = SeamlessBuilder("ashreaper")
    nodes = [
        ((0.0, 0.72, -0.04), 0.19, 0.17),
        ((0.0, 1.12,  0.00), 0.18, 0.16),
        ((0.0, 1.54,  0.06), 0.30, 0.23),
        ((0.0, 1.78,  0.08), 0.11, 0.11),
        ((0.0, 1.98,  0.12), 0.21, 0.22),
        # Long reaper arms
        ((0.36, 1.50, 0.06), 0.11, 0.11),
        ((0.54, 1.20, 0.18), 0.085, 0.085),
        ((0.56, 0.96, 0.38), 0.08, 0.08),
        ((-0.36, 1.50, 0.06), 0.11, 0.11),
        ((-0.54, 1.20, 0.18), 0.085, 0.085),
        ((-0.56, 0.96, 0.38), 0.08, 0.08),
        # Tall legs
        ((0.16, 0.64, -0.02), 0.12, 0.11),
        ((0.19, 0.34,  0.04), 0.09, 0.09),
        ((0.19, 0.05,  0.08), 0.095, 0.075),
        ((-0.16, 0.64, -0.02), 0.12, 0.11),
        ((-0.19, 0.34,  0.04), 0.09, 0.09),
        ((-0.19, 0.05,  0.08), 0.095, 0.075),
    ]
    edges = [
        (0,1),(1,2),(2,3),(3,4),
        (2,5),(5,6),(6,7), (2,8),(8,9),(9,10),
        (0,11),(11,12),(12,13), (0,14),(14,15),(15,16),
    ]
    s.skin_body(nodes, edges, 0, M_OBSIDIAN)
    # Flaming bone-and-ember stag antlers + twin blazing eclipse scythes + crimson tattered cloak
    for sx in (-1, 1):
        # Main antler + ember tines
        s.loft([
            ((sx * 0.12, 2.12, 0.10), 0.055, 0.055),
            ((sx * 0.36, 2.38, 0.04), 0.042, 0.042),
            ((sx * 0.54, 2.66, 0.14), 0.015, 0.015),
        ], M_BONE, segs=6)
        s.crystal_spire((sx * 0.32, 2.34, 0.06), (sx * 0.24, 2.66, 0.18), 0.04, M_EMBER, segs=4)
        s.crystal_spire((sx * 0.42, 2.46, 0.08), (sx * 0.68, 2.58, 0.02), 0.038, M_EMBER, segs=4)
        # Twin blazing eclipse scythes
        s.loft([((sx * 0.56, 0.22, 0.34), 0.03, 0.03), ((sx * 0.60, 2.08, 0.44), 0.03, 0.03)], M_CHARCOAL, segs=6)
        s.blade_fin([
            ((sx * 0.60, 2.06, 0.44), 0.07, (0, 1, 0)),
            ((sx * 0.88, 2.12, 0.78), 0.11, (0, 1, 0)),
            ((sx * 0.70, 1.88, 1.18), 0.02, (0, 1, 0)),
        ], 0.024, M_EMBER)
        s.eye_slit((sx * 0.085, 1.98, 0.33), 0.10, 0.045, M_EYE_RED, yaw=sx * -0.26, roll=sx * -0.22)
    # Tattered crimson-black eclipse mantle
    s.draped_sheet([
        [(-0.34, 1.58, -0.14), (0.0, 1.62, -0.18), (0.34, 1.58, -0.14)],
        [(-0.48, 0.96, -0.34), (0.0, 0.98, -0.38), (0.48, 0.96, -0.34)],
        [(-0.62, 0.26, -0.56), (0.0, 0.30, -0.60), (0.62, 0.26, -0.56)],
    ], M_CRIMSON_D, thickness=0.034)
    return s


def build_cryostat():
    """SUPERCONDUCTOR (Electric + Ice): Frost-gunmetal rail-valkyrie with floating magnetic prism rings."""
    s = SeamlessBuilder("cryostat")
    nodes = [
        ((0.0, 0.74, -0.02), 0.17, 0.15),
        ((0.0, 1.10,  0.02), 0.16, 0.14),
        ((0.0, 1.48,  0.06), 0.25, 0.20),
        ((0.0, 1.68,  0.08), 0.10, 0.10),
        ((0.0, 1.88,  0.10), 0.19, 0.20),
        # Arms
        ((0.30, 1.44, 0.06), 0.095, 0.095),
        ((0.46, 1.18, 0.18), 0.075, 0.075),
        ((0.50, 1.00, 0.36), 0.07, 0.07),
        ((-0.30, 1.44, 0.06), 0.095, 0.095),
        ((-0.46, 1.18, 0.18), 0.075, 0.075),
        ((-0.50, 1.00, 0.36), 0.07, 0.07),
        # Sleek armored legs
        ((0.15, 0.66, -0.02), 0.10, 0.10),
        ((0.17, 0.34,  0.04), 0.08, 0.08),
        ((0.17, 0.05,  0.06), 0.08, 0.065),
        ((-0.15, 0.66, -0.02), 0.10, 0.10),
        ((-0.17, 0.34,  0.04), 0.08, 0.08),
        ((-0.17, 0.05,  0.06), 0.08, 0.065),
    ]
    edges = [
        (0,1),(1,2),(2,3),(3,4),
        (2,5),(5,6),(6,7), (2,8),(8,9),(9,10),
        (0,11),(11,12),(12,13), (0,14),(14,15),(15,16),
    ]
    s.skin_body(nodes, edges, 0, M_STEEL)
    # Two intersecting magnetic superconductor rings behind back + twin frosted rail-lances!
    s.halo_ring((0.0, 1.46, -0.26), 0.72, 0.036, M_EYE_CYAN, major_segs=16, tilt_x=0.25, tilt_z=0.35)
    s.halo_ring((0.0, 1.46, -0.26), 0.56, 0.030, M_BRASS, major_segs=14, tilt_x=-0.32, tilt_z=-0.45)
    for sx in (-1, 1):
        # Floating superconductor pylon crystals on ring flanks
        s.crystal_spire((sx * 0.64, 1.56, -0.26), (sx * 0.96, 1.98, -0.32), 0.09, M_GLACIER, segs=4)
        s.crystal_spire((sx * 0.60, 1.24, -0.26), (sx * 0.92, 0.96, -0.34), 0.075, M_EYE_GOLD, segs=4)
        # Twin forearm rail-lances
        s.crystal_spire((sx * 0.50, 0.98, 0.34), (sx * 0.54, 1.18, 1.12), 0.065, M_FROST, segs=4)
        s.eye_slit((sx * 0.085, 1.88, 0.30), 0.11, 0.042, M_EYE_CYAN, yaw=sx * -0.20)
    # Thunder-frost crest on crown
    s.crystal_spire((0.0, 2.02, 0.12), (0.0, 2.48, 0.02), 0.075, M_EYE_GOLD, segs=4)
    return s


def build_umbralith():
    """OBSIDIAN (Shadow + Earth): Monolithic void-glass titan knight with crimson crystal spires & greatsword."""
    s = SeamlessBuilder("umbralith")
    nodes = [
        ((0.0, 0.68, -0.04), 0.26, 0.23),
        ((0.0, 1.06,  0.02), 0.27, 0.24),
        ((0.0, 1.48,  0.08), 0.42, 0.32),
        ((0.0, 1.72,  0.10), 0.18, 0.18),
        ((0.0, 1.94,  0.14), 0.24, 0.25),
        # Monolith knight arms
        ((0.46, 1.44, 0.08), 0.18, 0.17),
        ((0.62, 1.08, 0.20), 0.14, 0.14),
        ((0.58, 0.80, 0.38), 0.14, 0.14),
        ((-0.46, 1.44, 0.08), 0.18, 0.17),
        ((-0.62, 1.08, 0.18), 0.14, 0.14),
        ((-0.56, 0.82, 0.34), 0.14, 0.14),
        # Armored colossus legs
        ((0.23, 0.60, -0.02), 0.16, 0.15),
        ((0.25, 0.32,  0.04), 0.13, 0.13),
        ((0.25, 0.06,  0.08), 0.15, 0.11),
        ((-0.23, 0.60, -0.02), 0.16, 0.15),
        ((-0.25, 0.32,  0.04), 0.13, 0.13),
        ((-0.25, 0.06,  0.08), 0.15, 0.11),
    ]
    edges = [
        (0,1),(1,2),(2,3),(3,4),
        (2,5),(5,6),(6,7), (2,8),(8,9),(9,10),
        (0,11),(11,12),(12,13), (0,14),(14,15),(15,16),
    ]
    s.skin_body(nodes, edges, 0, M_OBSIDIAN)
    # Jagged crimson-veined obsidian monolith crystal spires erupting from shoulders & crown
    for sx in (-1, 1):
        s.crystal_spire((sx * 0.42, 1.54, 0.02), (sx * 0.80, 2.24, -0.14), 0.14, M_CRIMSON, segs=5)
        s.crystal_spire((sx * 0.32, 1.58, -0.08), (sx * 0.56, 2.38, -0.26), 0.10, M_OBSIDIAN, segs=5)
        s.crystal_spire((sx * 0.14, 2.08, 0.12), (sx * 0.32, 2.54, 0.04), 0.065, M_CRIMSON, segs=4)
        s.eye_slit((sx * 0.10, 1.94, 0.39), 0.11, 0.05, M_EYE_RED, yaw=sx * -0.24)
    # Glowing crimson chest fissure + colossal obsidian monolith greatsword
    s.crystal_spire((0.0, 1.32, 0.34), (0.0, 1.62, 0.44), 0.13, M_EYE_RED, segs=4)
    s.blade_fin([
        ((0.58, 0.80, 0.42), 0.09, (1, 0, 0)),
        ((0.66, 1.48, 0.96), 0.18, (1, 0, 0)),
        ((0.72, 2.16, 1.38), 0.15, (1, 0, 0)),
        ((0.74, 2.48, 1.54), 0.02, (1, 0, 0)),
    ], 0.042, M_CRIMSON)
    return s


def build_vaporion():
    """STEAM (Fire + Ice): Alchemical brass-and-bone thermal wraith with twin steam vents & dual Fire/Ice gauntlets."""
    s = SeamlessBuilder("vaporion")
    nodes = [
        ((0.0, 0.70, -0.02), 0.20, 0.18),
        ((0.0, 1.06,  0.02), 0.21, 0.19),
        ((0.0, 1.44,  0.06), 0.32, 0.26),
        ((0.0, 1.68,  0.08), 0.13, 0.13),
        ((0.0, 1.88,  0.12), 0.22, 0.23),
        # Dual thermal-gauntlet arms
        ((0.36, 1.40, 0.06), 0.12, 0.12),
        ((0.54, 1.12, 0.18), 0.10, 0.10),
        ((0.54, 0.86, 0.38), 0.14, 0.14),  # Right = Fire gauntlet
        ((-0.36, 1.40, 0.06), 0.12, 0.12),
        ((-0.54, 1.12, 0.18), 0.10, 0.10),
        ((-0.54, 0.86, 0.38), 0.14, 0.14),  # Left = Ice gauntlet
        # Legs
        ((0.18, 0.62, -0.02), 0.13, 0.12),
        ((0.20, 0.32,  0.04), 0.10, 0.10),
        ((0.20, 0.05,  0.08), 0.11, 0.08),
        ((-0.18, 0.62, -0.02), 0.13, 0.12),
        ((-0.20, 0.32,  0.04), 0.10, 0.10),
        ((-0.20, 0.05,  0.08), 0.11, 0.08),
    ]
    edges = [
        (0,1),(1,2),(2,3),(3,4),
        (2,5),(5,6),(6,7), (2,8),(8,9),(9,10),
        (0,11),(11,12),(12,13), (0,14),(14,15),(15,16),
    ]
    s.skin_body(nodes, edges, 0, M_BONE)
    # Twin brass boiler stacks on back venting contrasting Ember (right) and Frost-Cyan (left) steam plumes!
    for sx, plume_mat, fist_mat, eye_mat in [
        (1, M_EMBER, M_EMBER, M_EYE_GOLD),
        (-1, M_GLACIER, M_GLACIER, M_EYE_CYAN),
    ]:
        # Brass boiler vent pipe
        s.loft([
            ((sx * 0.24, 1.38, -0.18), 0.08, 0.08),
            ((sx * 0.36, 1.84, -0.28), 0.07, 0.07),
            ((sx * 0.42, 2.02, -0.32), 0.095, 0.095),
        ], M_BRASS, segs=8)
        # Billowing thermal steam plume
        s.blade_fin([
            ((sx * 0.42, 2.02, -0.32), 0.09, (0, 0, 1)),
            ((sx * 0.78, 2.34, -0.58), 0.17, (0, 0, 1)),
            ((sx * 1.12, 2.52, -0.92), 0.04, (0, 0, 1)),
        ], 0.055, plume_mat)
        # Asymmetric Fire / Ice thermal gauntlet spikes
        s.crystal_spire((sx * 0.54, 0.86, 0.42), (sx * 0.66, 0.78, 0.76), 0.10, fist_mat, segs=5)
        s.eye_slit((sx * 0.09, 1.88, 0.34), 0.10, 0.048, eye_mat, yaw=sx * -0.22)
    # Alchemical brass pressure-halo crown
    s.halo_ring((0.0, 2.04, 0.06), 0.28, 0.032, M_BRASS, major_segs=12, tilt_x=1.42)
    return s


BUILDERS = [
    build_craghorn,
    build_zephyra,
    build_cryovex,
    build_magmarok,
    build_glacialis,
    build_plasmavex,
    build_dunewraith,
    build_ashreaper,
    build_cryostat,
    build_umbralith,
    build_vaporion,
]

for fn in BUILDERS:
    bpy.ops.object.select_all(action='SELECT')
    bpy.ops.object.delete()
    b = fn()
    out = b.export()
    print(f"Exported seamless PS2 vessel: {os.path.basename(out)}")

print(f"OK fusion_vessels count={len(BUILDERS)}")
