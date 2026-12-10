import bpy
import bmesh
import math
import os
from mathutils import Vector, Euler

PROJECT_ROOT = r"C:\Users\pumog\.gemini\antigravity\scratch\persona_pokemon_rpg"
PARTS_DIR = os.path.join(PROJECT_ROOT, "assets", "models", "parts")
SHOTS_DIR = os.path.join(PROJECT_ROOT, "shots", "blender")
os.makedirs(PARTS_DIR, exist_ok=True)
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

# Materials keyed by role so Finish Tints in Rust can cleanly re-theme Primary / Secondary / Accent!
M_PRIMARY   = make_mat("VesselPrimary",   (0.760, 0.145, 0.195, 1.0), roughness=0.52)
M_SECONDARY = make_mat("VesselSecondary", (0.140, 0.148, 0.172, 1.0), roughness=0.72)
M_ACCENT    = make_mat("VesselAccent",    (0.880, 0.720, 0.240, 1.0), roughness=0.38, metallic=0.50)
M_BONE      = make_mat("BoneWhite",       (0.880, 0.845, 0.780, 1.0), roughness=0.58)
M_STEEL     = make_mat("Steel",           (0.600, 0.630, 0.680, 1.0), roughness=0.36, metallic=0.65)
M_STONE     = make_mat("EarthStone",      (0.540, 0.430, 0.290, 1.0), roughness=0.82)
M_EMBER     = make_mat("EmberOrange",     (0.950, 0.380, 0.090, 1.0), roughness=0.28, emission=0.90)
M_GLACIER   = make_mat("GlacierBlue",     (0.260, 0.680, 0.920, 1.0), roughness=0.30)
M_JADE      = make_mat("VerdigrisJade",   (0.200, 0.660, 0.460, 1.0), roughness=0.48)
M_CRIMSON_D = make_mat("CrimsonDark",     (0.460, 0.060, 0.090, 1.0), roughness=0.62)
M_EYE       = make_mat("EyeGold",         (0.990, 0.860, 0.260, 1.0), roughness=0.15, emission=1.75)

def g2b(p):
    return Vector((p[0], -p[2], p[1]))

class PS2PartBuilder:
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

    def loft(self, sections, mat, segs=8, cap_start=True, cap_end=True, smooth=True):
        bm = bmesh.new()
        rings = []
        n_sec = len(sections)
        pts = [g2b(s[0]) for s in sections]
        for i, sec in enumerate(sections):
            c = pts[i]
            rx, rz = sec[1], sec[2]
            if i == 0:
                tang = (pts[1] - pts[0]).normalized()
            elif i == n_sec - 1:
                tang = (pts[-1] - pts[-2]).normalized()
            else:
                tang = (pts[i + 1] - pts[i - 1]).normalized()
            if tang.length < 1e-5:
                tang = Vector((0, 0, 1))
            ref = Vector((1, 0, 0)) if abs(tang.x) < 0.85 else Vector((0, 1, 0))
            side = tang.cross(ref).normalized()
            up_v = side.cross(tang).normalized()
            if abs(tang.z) > 0.7:
                side = Vector((1, 0, 0))
                up_v = tang.cross(side).normalized()
                side = up_v.cross(tang).normalized()
            ring = []
            for k in range(segs):
                a = (2.0 * math.pi * k) / segs
                ring.append(bm.verts.new(c + side * (math.cos(a) * rx) + up_v * (math.sin(a) * rz)))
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

    def limb(self, pts_r, mat, segs=6, smooth=True):
        return self.loft([(p, r, r) for (p, r) in pts_r], mat, segs=segs, smooth=smooth)

    def blade_fin(self, pts_w, thickness, mat, smooth=False):
        bm = bmesh.new()
        rings = []
        n = len(pts_w)
        for i, (pt, hw, up_dir) in enumerate(pts_w):
            c = g2b(pt)
            p_prev = g2b(pts_w[max(0, i - 1)][0])
            p_next = g2b(pts_w[min(n - 1, i + 1)][0])
            tang = (p_next - p_prev).normalized()
            if tang.length < 1e-5:
                tang = Vector((0, 0, 1))
            nrm = g2b(up_dir).normalized()
            side = tang.cross(nrm).normalized()
            if side.length < 1e-5:
                side = Vector((1, 0, 0))
            nrm = side.cross(tang).normalized()
            th = thickness * (1.0 - 0.60 * (i / max(1, n - 1)))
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

    def sculpted_head(self, center, rx, ry, rz, mat, jaw_taper=0.58, snout=0.0, segs=8, smooth=True):
        cx, cy, cz = center
        return self.loft([
            ((cx, cy - ry * 0.95, cz + snout * 0.2), rx * 0.35 * jaw_taper, rz * 0.45),
            ((cx, cy - ry * 0.45, cz + snout * 0.45), rx * 0.80 * jaw_taper, rz * 0.85 + snout * 0.35),
            ((cx, cy + ry * 0.05, cz + snout * 0.25), rx * 1.00, rz * 1.00 + snout * 0.20),
            ((cx, cy + ry * 0.55, cz - snout * 0.05), rx * 0.90, rz * 0.92),
            ((cx, cy + ry * 0.95, cz - snout * 0.12), rx * 0.42, rz * 0.48),
        ], mat, segs=segs, smooth=smooth)

    def eye_slit(self, loc, width, height, mat, yaw=0.0, roll=0.0):
        bm = bmesh.new()
        hw, hh, hd = width * 0.5, height * 0.5, 0.03
        pts = [
            Vector((-hw, -hd, 0)),
            Vector((0, -hd * 1.5, hh)),
            Vector((hw, -hd, 0)),
            Vector((0, -hd * 1.5, -hh)),
            Vector((0, hd, 0)),
        ]
        rot = Euler((0.0, -roll, yaw), 'XYZ').to_matrix()
        verts = [bm.verts.new(g2b(loc) + rot @ p) for p in pts]
        bm.faces.new((verts[0], verts[1], verts[2], verts[3]))
        bm.faces.new((verts[0], verts[4], verts[1]))
        bm.faces.new((verts[1], verts[4], verts[2]))
        bm.faces.new((verts[2], verts[4], verts[3]))
        bm.faces.new((verts[3], verts[4], verts[0]))
        return self._add_mesh(bm, mat, smooth=False)

    def seamless_skin_body(self, nodes, edges, root_idx, mat, subsurf_levels=1, smooth_iters=2):
        """
        Builds ONE single continuous manifold PS2 low-poly organic body (torso, neck,
        head, shoulders, arms, pelvis, legs) via Blender's Skin Modifier — ZERO split limbs!
        """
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

    def export_and_hide(self):
        bpy.ops.object.select_all(action='DESELECT')
        for o in self.objs:
            o.select_set(True)
        path = os.path.join(PARTS_DIR, f"{self.name}.obj")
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
# 4 MODULAR BASE VESSEL FRAMES (Cleanly sculpted without conflicting default wings/tails/weapons)
# ==============================================================================

def frame_imp():
    s = PS2PartBuilder("frame_imp")
    # Single continuous seamless organic fiend body (torso + neck + head + arms + digitigrade legs!)
    nodes = [
        ((0.0, 0.60, -0.06), 0.15, 0.14),  # 0 pelvis
        ((0.0, 0.86,  0.03), 0.15, 0.14),  # 1 waist
        ((0.0, 1.08,  0.12), 0.22, 0.18),  # 2 chest
        ((0.0, 1.22,  0.16), 0.10, 0.10),  # 3 neck
        ((0.0, 1.38,  0.20), 0.19, 0.20),  # 4 head
        ((0.0, 1.50,  0.18), 0.11, 0.12),  # 5 crown
        # Arms (right hand at weapon socket (0.38, 0.74, 0.40))
        ((0.24, 1.06, 0.12), 0.085, 0.085),
        ((0.40, 0.86, 0.18), 0.062, 0.062),
        ((0.38, 0.74, 0.40), 0.062, 0.062),
        ((-0.24, 1.06, 0.12), 0.085, 0.085),
        ((-0.40, 0.86, 0.16), 0.062, 0.062),
        ((-0.34, 0.74, 0.34), 0.062, 0.062),
        # Digitigrade legs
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
        (0,1),(1,2),(2,3),(3,4),(4,5),
        (2,6),(6,7),(7,8),
        (2,9),(9,10),(10,11),
        (0,12),(12,13),(13,14),(14,15),
        (0,16),(16,17),(17,18),(18,19),
    ]
    s.seamless_skin_body(nodes, edges, 0, M_PRIMARY, subsurf_levels=1, smooth_iters=2)
    # Crisp chest crest, pointed ears & glowing eyes sculpted cleanly onto the seamless body
    s.blade_fin([
        ((0.0, 0.86, 0.24), 0.02, (0, 0, 1)),
        ((0.0, 1.04, 0.29), 0.11, (0, 0, 1)),
        ((0.0, 1.16, 0.24), 0.02, (0, 0, 1)),
    ], 0.04, M_ACCENT, smooth=True)
    for sx in (-1, 1):
        s.blade_fin([
            ((sx * 0.14, 1.38, 0.18), 0.055, (0, 0, 1)),
            ((sx * 0.42, 1.48, 0.06), 0.015, (0, 0, 1)),
        ], 0.025, M_SECONDARY, smooth=True)
        s.eye_slit((sx * 0.095, 1.39, 0.39), 0.10, 0.052, M_EYE, yaw=sx * -0.28, roll=sx * -0.24)
    return s

def frame_golem():
    s = PS2PartBuilder("frame_golem")
    # Single continuous seamless colossus body — ZERO split armpits or hips!
    nodes = [
        ((0.0, 0.86, 0.00), 0.34, 0.28),  # 0 pelvis
        ((0.0, 1.24, 0.04), 0.42, 0.34),  # 1 mid torso
        ((0.0, 1.66, 0.06), 0.48, 0.38),  # 2 upper chest
        ((0.0, 1.94, 0.06), 0.20, 0.18),  # 3 thick neck
        ((0.0, 2.14, 0.08), 0.24, 0.24),  # 4 head
        ((0.0, 2.28, 0.08), 0.14, 0.14),  # 5 crown
        # Heavy arms (right fist at weapon socket (0.88, 0.82, 0.30))
        ((0.68, 1.66, 0.02), 0.24, 0.24),
        ((0.88, 1.20, 0.12), 0.18, 0.18),
        ((0.88, 0.82, 0.30), 0.21, 0.21),
        ((-0.68, 1.66, 0.02), 0.24, 0.24),
        ((-0.88, 1.20, 0.10), 0.18, 0.18),
        ((-0.84, 0.82, 0.22), 0.21, 0.21),
        # Heavy stomping legs
        ((0.32, 0.80, 0.00), 0.21, 0.20),
        ((0.35, 0.44, 0.05), 0.18, 0.18),
        ((0.35, 0.08, 0.12), 0.21, 0.16),
        ((-0.32, 0.80, 0.00), 0.21, 0.20),
        ((-0.35, 0.44, 0.05), 0.18, 0.18),
        ((-0.35, 0.08, 0.12), 0.21, 0.16),
    ]
    edges = [
        (0,1),(1,2),(2,3),(3,4),(4,5),
        (2,6),(6,7),(7,8),
        (2,9),(9,10),(10,11),
        (0,12),(12,13),(13,14),
        (0,15),(15,16),(16,17),
    ]
    s.seamless_skin_body(nodes, edges, 0, M_SECONDARY, subsurf_levels=1, smooth_iters=2)
    # Sculpted crimson chest plate, glowing gold reactor core, pauldrons & cyclops visor
    s.loft([
        ((0.0, 1.24, 0.36), 0.24, 0.10),
        ((0.0, 1.54, 0.44), 0.36, 0.12),
        ((0.0, 1.78, 0.38), 0.24, 0.10),
    ], M_PRIMARY, segs=8)
    s.sculpted_head((0.0, 1.54, 0.49), 0.16, 0.17, 0.11, M_ACCENT, segs=8, smooth=True)
    s.eye_slit((0.0, 2.15, 0.32), 0.30, 0.065, M_EYE)
    for sx in (-1, 1):
        s.sculpted_head((sx * 0.68, 1.72, 0.02), 0.28, 0.25, 0.28, M_PRIMARY, jaw_taper=0.9, segs=8)
    return s

def frame_acolyte():
    s = PS2PartBuilder("frame_acolyte")
    # Single continuous seamless cloaked phantom body + wide flowing sleeves + hood!
    nodes = [
        ((0.0, 0.26, -0.04), 0.42, 0.36),  # 0 hem
        ((0.0, 0.74,  0.00), 0.30, 0.26),  # 1 lower robe
        ((0.0, 1.22,  0.02), 0.21, 0.19),  # 2 waist
        ((0.0, 1.56,  0.04), 0.30, 0.24),  # 3 shoulders
        ((0.0, 1.84,  0.06), 0.25, 0.25),  # 4 hood mid
        ((0.0, 2.08, -0.06), 0.17, 0.19),  # 5 hood top
        ((0.0, 2.22, -0.28), 0.04, 0.04),  # 6 hood tip
        # Flowing sleeves (right hand at weapon socket (0.48, 1.18, 0.36))
        ((0.36, 1.48, 0.06), 0.13, 0.13),
        ((0.48, 1.24, 0.18), 0.12, 0.12),
        ((0.48, 1.18, 0.36), 0.095, 0.095),
        ((-0.36, 1.48, 0.06), 0.13, 0.13),
        ((-0.46, 1.24, 0.16), 0.12, 0.12),
        ((-0.40, 1.18, 0.32), 0.095, 0.095),
    ]
    edges = [
        (0,1),(1,2),(2,3),(3,4),(4,5),(5,6),
        (3,7),(7,8),(8,9),
        (3,10),(10,11),(11,12),
    ]
    s.seamless_skin_body(nodes, edges, 0, M_SECONDARY, subsurf_levels=1, smooth_iters=2)
    s.draped_sheet([
        [(-0.10, 1.54, 0.24), (0.10, 1.54, 0.24)],
        [(-0.12, 1.00, 0.28), (0.12, 1.00, 0.28)],
        [(-0.16, 0.40, 0.38), (0.16, 0.40, 0.38)],
    ], M_PRIMARY, thickness=0.03, smooth=True)
    s.sculpted_head((0.0, 1.86, 0.25), 0.15, 0.19, 0.10, M_BONE, jaw_taper=0.48, segs=8)
    s.eye_slit((-0.06, 1.88, 0.35), 0.075, 0.04, M_EYE, yaw=0.15)
    s.eye_slit(( 0.06, 1.88, 0.35), 0.075, 0.04, M_EYE, yaw=-0.15)
    return s

def frame_knight():
    s = PS2PartBuilder("frame_knight")
    # Single continuous seamless organic Paladin body (neck, shoulders, arms, torso, hips, legs!)
    nodes = [
        ((0.0, 0.96, 0.00), 0.24, 0.19),  # 0 pelvis
        ((0.0, 1.24, 0.02), 0.21, 0.17),  # 1 waist
        ((0.0, 1.56, 0.05), 0.32, 0.22),  # 2 chest
        ((0.0, 1.76, 0.04), 0.28, 0.20),  # 3 upper chest
        ((0.0, 1.92, 0.04), 0.12, 0.12),  # 4 neck
        ((0.0, 2.12, 0.06), 0.21, 0.23),  # 5 helm
        ((0.0, 2.28, 0.04), 0.12, 0.13),  # 6 helm crown
        # Right arm (hand at weapon socket (0.58, 1.12, 0.38))
        ((0.40, 1.70, 0.02), 0.14, 0.13),
        ((0.58, 1.32, 0.12), 0.10, 0.10),
        ((0.58, 1.12, 0.38), 0.095, 0.095),
        # Left arm
        ((-0.40, 1.70, 0.02), 0.14, 0.13),
        ((-0.58, 1.32, 0.10), 0.10, 0.10),
        ((-0.48, 1.14, 0.28), 0.095, 0.095),
        # Right leg
        ((0.20, 0.88, -0.02), 0.15, 0.14),
        ((0.25, 0.50, -0.04), 0.115, 0.115),
        ((0.26, 0.12, -0.04), 0.095, 0.095),
        ((0.26, 0.04,  0.12), 0.10, 0.068),
        # Left leg
        ((-0.20, 0.88, 0.02), 0.15, 0.14),
        ((-0.25, 0.50, 0.08), 0.115, 0.115),
        ((-0.26, 0.12, 0.04), 0.095, 0.095),
        ((-0.26, 0.04, 0.20), 0.10, 0.068),
    ]
    edges = [
        (0,1),(1,2),(2,3),(3,4),(4,5),(5,6),
        (3,7),(7,8),(8,9),
        (3,10),(10,11),(11,12),
        (0,13),(13,14),(14,15),(15,16),
        (0,17),(17,18),(18,19),(19,20),
    ]
    s.seamless_skin_body(nodes, edges, 0, M_SECONDARY, subsurf_levels=1, smooth_iters=2)

    # Form-fitting crimson breastplate cuirass + gold belt + swept pauldrons draped smoothly OVER seamless body!
    s.loft([
        ((0.0, 1.06, 0.01), 0.25, 0.20),
        ((0.0, 1.32, 0.03), 0.26, 0.21),
        ((0.0, 1.62, 0.05), 0.37, 0.26),
        ((0.0, 1.82, 0.04), 0.24, 0.19),
    ], M_PRIMARY, segs=10)
    s.loft([
        ((0.0, 1.26, 0.21), 0.15, 0.07),
        ((0.0, 1.60, 0.29), 0.23, 0.09),
        ((0.0, 1.78, 0.22), 0.15, 0.07),
    ], M_SECONDARY, segs=8)
    s.loft([
        ((0.0, 0.94, 0.00), 0.27, 0.22),
        ((0.0, 1.06, 0.01), 0.26, 0.21),
    ], M_ACCENT, segs=10)
    s.eye_slit((-0.085, 2.12, 0.28), 0.105, 0.045, M_EYE, yaw=0.22, roll=0.14)
    s.eye_slit(( 0.085, 2.12, 0.28), 0.105, 0.045, M_EYE, yaw=-0.22, roll=-0.14)
    for sx in (-1, 1):
        s.blade_fin([
            ((sx * 0.28, 1.76, 0.02), 0.20, (0, 1, 0)),
            ((sx * 0.68, 1.84, -0.04), 0.19, (0, 1, 0)),
            ((sx * 0.90, 1.94, -0.08), 0.03, (0, 1, 0)),
        ], 0.095, M_SECONDARY, smooth=True)
    return s

# ==============================================================================
# 4 BACK ATTACHMENTS (Smooth-shaded with snug root collar at (0,0,0)!)
# ==============================================================================

def part_back_gale_wings():
    s = PS2PartBuilder("part_back_gale_wings")
    # Snug organic back root collar so wings emerge seamlessly from torso
    s.sculpted_head((0.0, 0.0, -0.02), 0.18, 0.20, 0.14, M_ACCENT, jaw_taper=0.85, segs=8)
    for sx in (-1, 1):
        s.blade_fin([
            ((sx * 0.10, 0.06,  0.00), 0.14, (0, 0, 1)),
            ((sx * 0.72, 0.48, -0.22), 0.24, (0, 0, 1)),
            ((sx * 1.34, 0.68, -0.40), 0.16, (0, 0, 1)),
            ((sx * 1.78, 0.48, -0.52), 0.02, (0, 0, 1)),
        ], 0.038, M_JADE, smooth=True)
        s.blade_fin([
            ((sx * 0.12, -0.08, -0.04), 0.12, (0, 0, 1)),
            ((sx * 0.74,  0.08, -0.26), 0.18, (0, 0, 1)),
            ((sx * 1.30, -0.04, -0.44), 0.10, (0, 0, 1)),
            ((sx * 1.56, -0.24, -0.52), 0.015, (0, 0, 1)),
        ], 0.030, M_BONE, smooth=True)
    return s

def part_back_volcanic_spines():
    s = PS2PartBuilder("part_back_volcanic_spines")
    s.sculpted_head((0.0, 0.0, -0.04), 0.22, 0.26, 0.18, M_SECONDARY, jaw_taper=0.85, segs=8)
    for sx in (-1, 1):
        s.blade_fin([
            ((sx * 0.16, 0.10, -0.02), 0.14, (0, 1, 0)),
            ((sx * 0.56, 0.58, -0.34), 0.16, (0, 1, 0)),
            ((sx * 0.76, 0.96, -0.56), 0.02, (0, 1, 0)),
        ], 0.09, M_EMBER, smooth=True)
        s.blade_fin([
            ((sx * 0.16, -0.16, -0.06), 0.12, (0, 1, 0)),
            ((sx * 0.52, -0.02, -0.42), 0.12, (0, 1, 0)),
            ((sx * 0.66,  0.14, -0.64), 0.02, (0, 1, 0)),
        ], 0.07, M_SECONDARY, smooth=True)
    s.blade_fin([
        ((0.0, 0.14, -0.06), 0.14, (1, 0, 0)),
        ((0.0, 0.72, -0.42), 0.16, (1, 0, 0)),
        ((0.0, 1.12, -0.62), 0.02, (1, 0, 0)),
    ], 0.08, M_EMBER, smooth=True)
    return s

def part_back_glacier_fins():
    s = PS2PartBuilder("part_back_glacier_fins")
    s.sculpted_head((0.0, 0.0, -0.04), 0.18, 0.22, 0.14, M_SECONDARY, jaw_taper=0.85, segs=8)
    for k, ang in enumerate([-52, -20, 20, 52]):
        r = math.radians(ang)
        s.blade_fin([
            ((math.sin(r) * 0.14, 0.04, -0.04), 0.12, (0, 0, 1)),
            ((math.sin(r) * 0.84, 0.52 + (k % 2) * 0.16, -0.36), 0.16, (0, 0, 1)),
            ((math.sin(r) * 1.18, 0.92 + (k % 2) * 0.20, -0.54), 0.015, (0, 0, 1)),
        ], 0.06, M_GLACIER, smooth=True)
    return s

def part_back_eclipse_cloak():
    s = PS2PartBuilder("part_back_eclipse_cloak")
    # Smooth wrap collar + sweeping draped crimson cape
    s.draped_sheet([
        [(-0.46,  0.20,  0.04), (0.0,  0.24, -0.06), (0.46,  0.20,  0.04)],
        [(-0.66, -0.42, -0.26), (0.0, -0.46, -0.36), (0.66, -0.42, -0.26)],
        [(-0.84, -1.08, -0.54), (0.0, -1.14, -0.68), (0.84, -1.08, -0.54)],
    ], M_PRIMARY, thickness=0.042, smooth=True)
    return s

# ==============================================================================
# 4 TAIL ATTACHMENTS (Smooth-shaded organic sweep rooted deeply at (0,0,0)!)
# ==============================================================================

def part_tail_tectonic():
    s = PS2PartBuilder("part_tail_tectonic")
    s.loft([
        ((0.0,  0.02,  0.10), 0.14, 0.14),
        ((0.0, -0.06, -0.40), 0.16, 0.15),
        ((0.12, 0.08, -0.82), 0.19, 0.17),
        ((0.28, 0.34, -1.16), 0.34, 0.30),
        ((0.36, 0.50, -1.40), 0.15, 0.14),
    ], M_STONE, segs=8, smooth=True)
    for sx in (-1, 1):
        s.blade_fin([
            ((0.28 + sx * 0.22, 0.34, -1.16), 0.08, (0, 1, 0)),
            ((0.28 + sx * 0.48, 0.44, -1.22), 0.02, (0, 1, 0)),
        ], 0.07, M_ACCENT, smooth=True)
    return s

def part_tail_seismic_spikes():
    # Jagged basalt-and-amber ridge tail for AoE Fault Line!
    s = PS2PartBuilder("part_tail_seismic_spikes")
    s.loft([
        ((0.0,  0.00,  0.00), 0.10, 0.10),
        ((0.0,  0.10, -0.48), 0.13, 0.13),
        ((0.0,  0.38, -0.92), 0.12, 0.12),
        ((0.0,  0.72, -1.26), 0.03, 0.03),
    ], M_STONE, segs=6, smooth=False)
    for i, (ty, tz, h) in enumerate([(0.08, -0.34, 0.36), (0.26, -0.68, 0.46), (0.50, -1.00, 0.40)]):
        s.blade_fin([
            ((0.0, ty, tz), 0.10, (1, 0, 0)),
            ((0.0, ty + h, tz - 0.14), 0.015, (1, 0, 0)),
        ], 0.06, M_ACCENT if i == 1 else M_STONE)
    return s

def part_tail_volt_whip():
    # Jagged zigzag lightning brass tail!
    s = PS2PartBuilder("part_tail_volt_whip")
    s.loft([
        ((0.0,   0.00,  0.00), 0.07, 0.07),
        ((0.16,  0.14, -0.36), 0.06, 0.06),
        ((-0.14, 0.36, -0.68), 0.06, 0.06),
        ((0.18,  0.66, -0.96), 0.09, 0.05),
        ((0.02,  0.96, -1.24), 0.015, 0.015),
    ], M_ACCENT, segs=5, smooth=False)
    return s

def part_tail_leech_vine():
    # Sinuous barbed jade-crimson drain tendril!
    s = PS2PartBuilder("part_tail_leech_vine")
    s.loft([
        ((0.0,   0.00,  0.00), 0.08, 0.08),
        ((0.06, -0.06, -0.44), 0.07, 0.07),
        ((0.14,  0.22, -0.84), 0.08, 0.08),
        ((0.04,  0.64, -0.94), 0.14, 0.10),
        ((0.00,  0.92, -0.80), 0.02, 0.02),
    ], M_JADE, segs=6)
    s.blade_fin([
        ((0.04, 0.62, -0.92), 0.16, (0, 0, 1)),
        ((0.02, 0.96, -0.78), 0.02, (0, 0, 1)),
    ], 0.04, M_PRIMARY)
    return s

# ==============================================================================
# 4 CROWN / HORN ATTACHMENTS (Socket origin = top of head (0,0,0))
# ==============================================================================

def part_crown_titan_horns():
    s = PS2PartBuilder("part_crown_titan_horns")
    for sx in (-1, 1):
        s.loft([
            ((sx * 0.16, 0.02, 0.00), 0.09, 0.09),
            ((sx * 0.46, 0.24, 0.06), 0.065, 0.065),
            ((sx * 0.62, 0.60, 0.18), 0.015, 0.015),
        ], M_EMBER, segs=6)
    return s

def part_crown_storm_crest():
    s = PS2PartBuilder("part_crown_storm_crest")
    s.blade_fin([
        ((0.0, 0.02, 0.12), 0.06, (1, 0, 0)),
        ((0.0, 0.44, 0.00), 0.12, (1, 0, 0)),
        ((0.0, 0.72, -0.26), 0.015, (1, 0, 0)),
    ], 0.035, M_ACCENT)
    for sx in (-1, 1):
        s.blade_fin([
            ((sx * 0.16, 0.06, 0.02), 0.06, (0, 0, 1)),
            ((sx * 0.44, 0.34, -0.18), 0.02, (0, 0, 1)),
        ], 0.025, M_ACCENT)
    return s

def part_crown_glacier_diadem():
    s = PS2PartBuilder("part_crown_glacier_diadem")
    for sx in (-1, 1):
        s.blade_fin([
            ((sx * 0.14, 0.02, 0.04), 0.09, (0, 0, 1)),
            ((sx * 0.28, 0.44, -0.06), 0.06, (0, 0, 1)),
            ((sx * 0.36, 0.72, -0.18), 0.012, (0, 0, 1)),
        ], 0.04, M_GLACIER)
    s.blade_fin([
        ((0.0, 0.06, 0.10), 0.08, (0, 0, 1)),
        ((0.0, 0.56, 0.04), 0.015, (0, 0, 1)),
    ], 0.04, M_BONE)
    return s

def part_crown_bone_halo():
    s = PS2PartBuilder("part_crown_bone_halo")
    pts = []
    for k in range(13):
        a = math.radians(-40 + k * 21.5)
        pts.append(((math.cos(a) * 0.58, 0.18 + math.sin(a) * 0.58, -0.28), 0.04, 0.04))
    s.loft(pts, M_BONE, segs=5)
    return s

# ==============================================================================
# 4 WEAPON ATTACHMENTS (Socket origin = right hand grip (0,0,0))
# ==============================================================================

def part_wpn_greatsword():
    s = PS2PartBuilder("part_wpn_greatsword")
    s.blade_fin([
        ((0.0, 0.00, 0.00), 0.13, (0, 0, 1)),
        ((0.20, 0.96, 0.14), 0.15, (0, 0, 1)),
        ((0.38, 1.72, 0.24), 0.09, (0, 0, 1)),
        ((0.44, 1.98, 0.28), 0.01, (0, 0, 1)),
    ], 0.045, M_STEEL)
    s.blade_fin([
        ((-0.28, 0.04, 0.00), 0.04, (0, 1, 0)),
        (( 0.00, 0.00, 0.00), 0.09, (0, 1, 0)),
        (( 0.28, -0.04, 0.00), 0.04, (0, 1, 0)),
    ], 0.06, M_ACCENT)
    s.limb([((0.0, 0.0, 0.0), 0.045), ((-0.08, -0.42, -0.06), 0.05)], M_SECONDARY, segs=6)
    return s

def part_wpn_scythe():
    s = PS2PartBuilder("part_wpn_scythe")
    s.limb([
        ((-0.34, -0.78, -0.08), 0.035),
        (( 0.00,  0.00,  0.00), 0.042),
        (( 0.44,  1.28,  0.14), 0.045),
    ], M_STEEL, segs=6)
    s.blade_fin([
        (( 0.44, 1.28, 0.14), 0.14, (0, 0, 1)),
        ((-0.24, 1.52, 0.06), 0.19, (0, 0, 1)),
        ((-1.02, 1.32, -0.06), 0.15, (0, 0, 1)),
        ((-1.48, 0.84, -0.14), 0.015, (0, 0, 1)),
    ], 0.035, M_PRIMARY)
    return s

def part_wpn_earth_maul():
    # Colossal carved basalt warhammer for Crag Smash!
    s = PS2PartBuilder("part_wpn_earth_maul")
    s.limb([
        ((-0.14, -0.52, -0.04), 0.045),
        (( 0.00,  0.00,  0.00), 0.050),
        (( 0.24,  1.12,  0.12), 0.055),
    ], M_SECONDARY, segs=6)
    # Huge faceted stone hammer head
    s.loft([
        ((0.24, 1.06, -0.34), 0.22, 0.22),
        ((0.24, 1.12,  0.00), 0.30, 0.30),
        ((0.24, 1.16,  0.34), 0.30, 0.30),
        ((0.24, 1.18,  0.56), 0.20, 0.20),
    ], M_STONE, segs=6, smooth=False)
    s.blade_fin([
        ((0.24, 1.38, 0.12), 0.14, (1, 0, 0)),
        ((0.24, 1.66, 0.12), 0.02, (1, 0, 0)),
    ], 0.08, M_ACCENT)
    return s

def part_wpn_sanctuary_staff():
    s = PS2PartBuilder("part_wpn_sanctuary_staff")
    s.limb([
        ((0.0, -0.78, -0.04), 0.036),
        ((0.0,  0.00,  0.00), 0.042),
        ((0.0,  1.06,  0.06), 0.044),
    ], M_SECONDARY, segs=6)
    s.loft([
        ((-0.26, 1.36, 0.06), 0.02, 0.02),
        ((-0.22, 1.14, 0.06), 0.045, 0.045),
        (( 0.00, 1.04, 0.06), 0.055, 0.055),
        (( 0.22, 1.14, 0.06), 0.045, 0.045),
        (( 0.26, 1.36, 0.06), 0.02, 0.02),
    ], M_ACCENT, segs=6)
    s.sculpted_head((0.0, 1.32, 0.06), 0.10, 0.16, 0.10, M_BONE, segs=6, smooth=False)
    return s

# Build and export every single modular piece at origin (0,0,0), then stage a 4-combo preview!
all_parts = [
    frame_imp(),
    frame_golem(),
    frame_acolyte(),
    frame_knight(),
    part_back_gale_wings(),
    part_back_volcanic_spines(),
    part_back_glacier_fins(),
    part_back_eclipse_cloak(),
    part_tail_tectonic(),
    part_tail_seismic_spikes(),
    part_tail_volt_whip(),
    part_tail_leech_vine(),
    part_crown_titan_horns(),
    part_crown_storm_crest(),
    part_crown_glacier_diadem(),
    part_crown_bone_halo(),
    part_wpn_greatsword(),
    part_wpn_scythe(),
    part_wpn_earth_maul(),
    part_wpn_sanctuary_staff(),
]

exported = []
for b in all_parts:
    exported.append(os.path.basename(b.export_and_hide()))

# Arrange 4 assembled example custom Vessels side-by-side to verify socket alignment visually!
# Sockets per frame: (back, tail, crown, weapon)
def move_objs(objs, dx, dy, dz):
    # Game offset (dx, dy, dz) -> Blender (dx, -dz, dy)
    for o in objs:
        o.location.x += dx
        o.location.y += -dz
        o.location.z += dy

# Combo 1: Imp + Gale Wings + Volt Whip + Storm Crest + Scythe (at x = -4.5)
move_objs(all_parts[0].objs, -4.5, 0.0, 0.0)
move_objs(all_parts[4].objs, -4.5, 1.02, -0.06)
move_objs(all_parts[10].objs, -4.5, 0.58, -0.14)
move_objs(all_parts[13].objs, -4.5, 1.54, 0.18)
move_objs(all_parts[17].objs, -4.5 + 0.38, 0.74, 0.40)

# Combo 2: Golem + Volcanic Spines + Tectonic Tail + Titan Horns + Earth Maul (at x = -1.5)
move_objs(all_parts[1].objs, -1.5, 0.0, 0.0)
move_objs(all_parts[5].objs, -1.5, 1.56, -0.34)
move_objs(all_parts[8].objs, -1.5, 0.84, -0.26)
move_objs(all_parts[12].objs, -1.5, 2.34, 0.08)
move_objs(all_parts[18].objs, -1.5 + 0.88, 0.82, 0.30)

# Combo 3: Acolyte + Glacier Fins + Leech Vine + Bone Halo + Sanctuary Staff (at x = +1.8)
move_objs(all_parts[2].objs, 1.8, 0.0, 0.0)
move_objs(all_parts[6].objs, 1.8, 1.48, -0.16)
move_objs(all_parts[11].objs, 1.8, 0.55, -0.24)
move_objs(all_parts[15].objs, 1.8, 2.02, 0.00)
move_objs(all_parts[19].objs, 1.8 + 0.48, 1.18, 0.36)

# Combo 4: Knight + Eclipse Cloak + Seismic Spikes + Glacier Diadem + Greatsword (at x = +4.8)
move_objs(all_parts[3].objs, 4.8, 0.0, 0.0)
move_objs(all_parts[7].objs, 4.8, 1.68, -0.14)
move_objs(all_parts[9].objs, 4.8, 0.96, -0.18)
move_objs(all_parts[14].objs, 4.8, 2.32, 0.04)
move_objs(all_parts[16].objs, 4.8 + 0.58, 1.12, 0.38)

# Render assembled 4-Vessel showcase!
mesh = bpy.data.meshes.new("stage")
bm = bmesh.new()
bmesh.ops.create_cube(bm, size=1.0)
bmesh.ops.scale(bm, vec=(18.0, 9.0, 0.3), verts=bm.verts)
bm.to_mesh(mesh)
bm.free()
stage = bpy.data.objects.new("stage", mesh)
bpy.context.collection.objects.link(stage)
stage.location = (0.0, 0.0, -0.15)
stage.data.materials.append(M_SECONDARY)

scene = bpy.context.scene
scene.render.engine = 'BLENDER_EEVEE'
scene.render.resolution_x = 1600
scene.render.resolution_y = 800
scene.render.filepath = os.path.join(SHOTS_DIR, "modular_vessels_check.png")

world = bpy.data.worlds.new("StudioWorld")
scene.world = world
world.use_nodes = True
bg = world.node_tree.nodes.get("Background")
if bg:
    bg.inputs["Color"].default_value = (0.06, 0.068, 0.088, 1.0)
    bg.inputs["Strength"].default_value = 0.9

def add_light(name, loc, rot, energy, color):
    ldata = bpy.data.lights.new(name=name, type='SUN')
    ldata.energy = energy
    ldata.color = color
    lobj = bpy.data.objects.new(name=name, object_data=ldata)
    bpy.context.collection.objects.link(lobj)
    lobj.location = loc
    lobj.rotation_euler = rot

add_light("Key", (5, -8, 10), (math.radians(46), math.radians(16), math.radians(24)), 3.2, (1.0, 0.94, 0.86))
add_light("Rim", (-6, 8, 9), (math.radians(58), math.radians(-20), math.radians(-150)), 2.0, (0.64, 0.78, 1.0))

cam_data = bpy.data.cameras.new("Cam")
cam_data.lens = 40.0
cam_obj = bpy.data.objects.new("Cam", cam_data)
bpy.context.collection.objects.link(cam_obj)
cam_obj.location = Vector((0.2, -13.4, 4.0))
cam_obj.rotation_euler = (Vector((0.2, 0.0, 1.45)) - cam_obj.location).to_track_quat('-Z', 'Y').to_euler()
scene.camera = cam_obj

bpy.ops.render.render(write_still=True)

with open(os.path.join(SHOTS_DIR, "parts_done.txt"), "w") as f:
    f.write(f"OK count={len(exported)} parts=" + ",".join(exported) + "\n")
