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

# Taste-Skill Palette (Zero violet/lavender!)
M_OBSIDIAN  = make_mat("Obsidian",      (0.085, 0.090, 0.108, 1.0), roughness=0.78)
M_CHARCOAL  = make_mat("Charcoal",      (0.165, 0.175, 0.198, 1.0), roughness=0.72)
M_GUNMETAL  = make_mat("Gunmetal",      (0.320, 0.345, 0.390, 1.0), roughness=0.50, metallic=0.45)
M_STEEL     = make_mat("Steel",         (0.620, 0.650, 0.700, 1.0), roughness=0.35, metallic=0.68)
M_BONE      = make_mat("BoneWhite",     (0.890, 0.855, 0.790, 1.0), roughness=0.55)
M_CRIMSON   = make_mat("Crimson",       (0.780, 0.090, 0.120, 1.0), roughness=0.48)
M_CRIMSON_D = make_mat("CrimsonDark",   (0.450, 0.055, 0.080, 1.0), roughness=0.62)
M_EMBER     = make_mat("EmberOrange",   (0.950, 0.400, 0.090, 1.0), roughness=0.28, emission=0.85)
M_AMBER     = make_mat("AmberBrass",    (0.880, 0.690, 0.180, 1.0), roughness=0.34, metallic=0.55)
M_GLACIER   = make_mat("GlacierBlue",   (0.240, 0.620, 0.880, 1.0), roughness=0.34)
M_JADE      = make_mat("VerdigrisJade", (0.180, 0.600, 0.410, 1.0), roughness=0.52)
M_MOSS_DARK = make_mat("DeepMoss",      (0.100, 0.320, 0.240, 1.0), roughness=0.66)
M_SAGE      = make_mat("SageFeather",   (0.620, 0.820, 0.600, 1.0), roughness=0.48)
M_EYE_GOLD  = make_mat("EyeGold",       (0.990, 0.840, 0.220, 1.0), roughness=0.15, emission=1.7)
M_EYE_RED   = make_mat("EyeRed",        (0.960, 0.110, 0.140, 1.0), roughness=0.15, emission=1.8)
M_EYE_CYAN  = make_mat("EyeCyan",       (0.320, 0.900, 0.980, 1.0), roughness=0.15, emission=1.7)

def g2b(p):
    return Vector((p[0], -p[2], p[1]))

class PS2Sculptor:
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
            th = thickness * (1.0 - 0.65 * (i / max(1, n - 1)))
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

    def sculpted_head(self, center, rx, ry, rz, mat, jaw_taper=0.60, snout=0.0, segs=8, smooth=True):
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

    def export_and_place(self, lx):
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
        for o in self.objs:
            o.location.x += lx
        return path


# ==============================================================================
# 1. SOLBLADE — Playable Radiant Bone-and-Gold Paladin Construct (Persona Heroic!)
# ==============================================================================
def build_solblade():
    s = PS2Sculptor("solblade")
    # Heroic alabaster-bone armored torso with narrow brass waist
    s.loft([
        ((0.0, 0.92, 0.00), 0.22, 0.18),
        ((0.0, 1.18, 0.02), 0.19, 0.16),
        ((0.0, 1.56, 0.06), 0.38, 0.26),
        ((0.0, 1.78, 0.02), 0.18, 0.17),
    ], M_BONE, segs=8)
    # Brass chest sunburst cuirass
    s.blade_fin([
        ((0.0, 1.24, 0.24), 0.03, (0, 0, 1)),
        ((0.0, 1.52, 0.30), 0.22, (0, 0, 1)),
        ((0.0, 1.72, 0.25), 0.03, (0, 0, 1)),
    ], 0.05, M_AMBER)

    # Flowing ivory-and-gold half-cape on left shoulder
    s.draped_sheet([
        [(-0.42, 1.66, -0.06), (-0.08, 1.68, -0.18), (0.28, 1.64, -0.14)],
        [(-0.56, 1.06, -0.28), (-0.12, 1.02, -0.40), (0.28, 1.08, -0.34)],
        [(-0.66, 0.42, -0.50), (-0.18, 0.38, -0.60), (0.24, 0.48, -0.52)],
    ], M_CRIMSON, thickness=0.035)

    # Sleek knightly white visor helm + golden sun-crest wings!
    s.sculpted_head((0.0, 2.00, 0.06), 0.19, 0.24, 0.23, M_BONE, jaw_taper=0.52, segs=8)
    s.eye_slit((0.0, 2.00, 0.28), 0.28, 0.055, M_EYE_CYAN)
    for sx in (-1, 1):
        s.blade_fin([
            ((sx * 0.18, 2.06, 0.04), 0.06, (0, 0, 1)),
            ((sx * 0.44, 2.34, -0.14), 0.09, (0, 0, 1)),
            ((sx * 0.62, 2.52, -0.34), 0.015, (0, 0, 1)),
        ], 0.03, M_AMBER)
        # Sleek armored greaves
        z_s = 0.10 if sx < 0 else -0.10
        s.limb([
            ((sx * 0.20, 0.94, z_s * 0.4), 0.14),
            ((sx * 0.24, 0.52, z_s + 0.06), 0.11),
            ((sx * 0.25, 0.12, z_s - 0.02), 0.095),
            ((sx * 0.25, 0.04, z_s + 0.14), 0.10),
        ], M_OBSIDIAN, segs=7)
        s.loft([
            ((sx * 0.24, 0.56, z_s + 0.12), 0.11, 0.07),
            ((sx * 0.25, 0.22, z_s + 0.07), 0.09, 0.06),
        ], M_BONE, segs=6)
        # Pauldrons + dual radiant saber arms!
        s.blade_fin([
            ((sx * 0.34, 1.66, 0.04), 0.18, (0, 1, 0)),
            ((sx * 0.68, 1.72, -0.02), 0.14, (0, 1, 0)),
        ], 0.09, M_BONE)
        s.limb([
            ((sx * 0.40, 1.56, 0.04), 0.10),
            ((sx * 0.58, 1.24, 0.14), 0.08),
            ((sx * 0.54, 1.06, 0.40), 0.08),
        ], M_CHARCOAL, segs=6)
        # Twin Curved Radiant Sabers held forward!
        s.blade_fin([
            ((sx * 0.54, 1.06, 0.44), 0.07, (1, 0, 0)),
            ((sx * 0.60, 1.26, 1.05), 0.09, (1, 0, 0)),
            ((sx * 0.64, 1.58, 1.56), 0.01, (1, 0, 0)),
        ], 0.025, M_AMBER if sx > 0 else M_STEEL)
    return s


# ==============================================================================
# 2. MOSSFANG — Playable Agile Verdant Wolf/Wyvern Beast (Pokémon × SMT!)
# ==============================================================================
def build_mossfang():
    s = PS2Sculptor("mossfang")
    # Muscular crouched quadruped predator body
    s.loft([
        ((0.0, 0.72, -0.58), 0.20, 0.22),
        ((0.0, 0.76, -0.18), 0.18, 0.20),
        ((0.0, 0.90,  0.24), 0.29, 0.30),
        ((0.0, 1.08,  0.50), 0.22, 0.22),
    ], M_JADE, segs=8)
    # Dark moss collar & thorny leaf-blade mane!
    for a_deg in [-55, -20, 20, 55]:
        a = math.radians(a_deg)
        s.blade_fin([
            ((math.sin(a) * 0.22, 1.04, 0.42), 0.10, (0, 0, 1)),
            ((math.sin(a) * 0.52, 1.38, 0.18), 0.13, (0, 0, 1)),
            ((math.sin(a) * 0.70, 1.56, -0.10), 0.02, (0, 0, 1)),
        ], 0.035, M_SAGE)

    # Fierce lupine/draconic head + curved bone horns + lower fang jaw!
    s.sculpted_head((0.0, 1.22, 0.66), 0.23, 0.20, 0.24, M_JADE, jaw_taper=0.60, snout=0.18, segs=8)
    s.loft([
        ((0.0, 1.16, 0.80), 0.14, 0.11),
        ((0.0, 1.14, 1.02), 0.08, 0.07),
    ], M_MOSS_DARK, segs=6)
    for sx in (-1, 1):
        s.loft([
            ((sx * 0.16, 1.36, 0.60), 0.07, 0.07),
            ((sx * 0.30, 1.56, 0.34), 0.05, 0.05),
            ((sx * 0.38, 1.66, 0.02), 0.015, 0.015),
        ], M_BONE, segs=6)
        s.eye_slit((sx * 0.14, 1.24, 0.84), 0.11, 0.055, M_EYE_GOLD, yaw=sx * -0.35, roll=sx * -0.22)
        # Front & rear crouched predator legs
        s.limb([
            ((sx * 0.24, 0.82, 0.32), 0.12),
            ((sx * 0.28, 0.46, 0.40), 0.09),
            ((sx * 0.26, 0.14, 0.34), 0.075),
            ((sx * 0.26, 0.04, 0.48), 0.085),
        ], M_MOSS_DARK, segs=6)
        s.limb([
            ((sx * 0.24, 0.72, -0.48), 0.14),
            ((sx * 0.28, 0.46, -0.36), 0.10),
            ((sx * 0.25, 0.22, -0.58), 0.075),
            ((sx * 0.25, 0.04, -0.46), 0.085),
        ], M_MOSS_DARK, segs=6)

    # Sweeping bladed leaf-tail!
    s.blade_fin([
        ((0.0, 0.78, -0.60), 0.08, (0, 1, 0)),
        ((0.0, 0.96, -1.04), 0.20, (0, 1, 0)),
        ((0.0, 1.28, -1.42), 0.14, (0, 1, 0)),
        ((0.0, 1.46, -1.62), 0.015, (0, 1, 0)),
    ], 0.04, M_SAGE)
    return s


# ==============================================================================
# 3. UMBRAX — Playable Eclipse Scythe Reaper-Spirit (Persona 3 Thanatos vibe!)
# ==============================================================================
def build_umbrax():
    s = PS2Sculptor("umbrax")
    # Hovering tapered dark obsidian shroud with jagged bone ribs
    s.loft([
        ((0.0, 0.22, -0.08), 0.03, 0.03),
        ((0.0, 0.68, -0.02), 0.24, 0.20),
        ((0.0, 1.16,  0.02), 0.17, 0.15),
        ((0.0, 1.62,  0.06), 0.36, 0.24),
        ((0.0, 1.82,  0.02), 0.18, 0.16),
    ], M_OBSIDIAN, segs=8)
    # 3 Curved Bone Rib Plates across chest
    for ry, rw in [(1.58, 0.30), (1.42, 0.25), (1.26, 0.19)]:
        s.loft([
            ((-rw, ry, 0.18), 0.03, 0.03),
            (( 0.0, ry + 0.04, 0.27), 0.045, 0.045),
            (( rw, ry, 0.18), 0.03, 0.03),
        ], M_BONE, segs=5)

    # Split Eclipse Mask Head (half obsidian, half bone) + glowing crimson eyes!
    s.sculpted_head((0.0, 2.02, 0.08), 0.20, 0.25, 0.22, M_OBSIDIAN, jaw_taper=0.48, segs=8)
    s.sculpted_head((0.0, 2.02, 0.16), 0.16, 0.21, 0.12, M_BONE, jaw_taper=0.45, segs=6)
    s.eye_slit((-0.08, 2.04, 0.29), 0.09, 0.045, M_EYE_RED, yaw=0.22, roll=0.20)
    s.eye_slit(( 0.08, 2.04, 0.29), 0.09, 0.045, M_EYE_RED, yaw=-0.22, roll=-0.20)

    # Tattered flowing crimson-dark shroud tails
    s.draped_sheet([
        [(-0.38, 1.62, -0.14), (0.0, 1.66, -0.22), (0.38, 1.62, -0.14)],
        [(-0.56, 1.00, -0.34), (0.0, 0.96, -0.44), (0.56, 1.00, -0.34)],
        [(-0.74, 0.34, -0.58), (0.0, 0.28, -0.70), (0.74, 0.34, -0.58)],
    ], M_CRIMSON_D, thickness=0.035)

    # Slender floating gauntlets wielding a GIANT Crescent Eclipse Scythe!
    s.limb([
        ((-0.36, 1.60, 0.04), 0.09),
        ((-0.56, 1.32, 0.16), 0.07),
        ((-0.44, 1.18, 0.38), 0.075),
    ], M_CHARCOAL, segs=6)
    s.limb([
        ((0.36, 1.60, 0.04), 0.09),
        ((0.58, 1.38, 0.18), 0.07),
        ((0.56, 1.24, 0.42), 0.075),
    ], M_CHARCOAL, segs=6)
    # Long diagonal scythe pole
    s.limb([
        ((-0.26, 0.26, 0.30), 0.035),
        (( 0.56, 1.24, 0.42), 0.042),
        (( 1.04, 2.52, 0.54), 0.045),
    ], M_STEEL, segs=6)
    # Sweeping curved Crimson-Edged Scythe Blade arching overhead!
    s.blade_fin([
        ((1.04, 2.52, 0.54), 0.14, (0, 0, 1)),
        ((0.36, 2.74, 0.46), 0.20, (0, 0, 1)),
        ((-0.46, 2.56, 0.34), 0.16, (0, 0, 1)),
        ((-1.02, 2.08, 0.24), 0.015, (0, 0, 1)),
    ], 0.035, M_CRIMSON)
    return s


# ==============================================================================
# 4. CINDER TITAN — New Colossal Horned Magma Boss (Encounter II/Boss Rush!)
# ==============================================================================
def build_cinder_titan():
    s = PS2Sculptor("cinder_titan")
    # Towering volcanic furnace torso
    s.loft([
        ((0.0, 0.88, 0.00), 0.38, 0.32),
        ((0.0, 1.26, 0.04), 0.46, 0.38),
        ((0.0, 1.78, 0.10), 0.78, 0.56),
        ((0.0, 2.16, 0.04), 0.62, 0.46),
    ], M_OBSIDIAN, segs=8)
    # Blazing furnace core glowing inside cracked chest!
    s.sculpted_head((0.0, 1.66, 0.58), 0.28, 0.30, 0.16, M_EMBER, segs=8)
    # Giant curved volcanic bull-horns + horned furnace crown
    s.sculpted_head((0.0, 2.38, 0.10), 0.28, 0.26, 0.28, M_CHARCOAL, jaw_taper=0.72, segs=8)
    s.eye_slit((-0.11, 2.40, 0.38), 0.14, 0.06, M_EYE_GOLD, yaw=0.22, roll=0.22)
    s.eye_slit(( 0.11, 2.40, 0.38), 0.14, 0.06, M_EYE_GOLD, yaw=-0.22, roll=-0.22)
    for sx in (-1, 1):
        s.loft([
            ((sx * 0.24, 2.54, 0.06), 0.11, 0.11),
            ((sx * 0.62, 2.74, 0.10), 0.085, 0.085),
            ((sx * 0.84, 3.06, 0.26), 0.02, 0.02),
        ], M_EMBER, segs=6)
        # Pillar legs + gigantic magma-fist arms!
        s.limb([
            ((sx * 0.36, 0.92, 0.00), 0.24),
            ((sx * 0.42, 0.46, 0.06), 0.20),
            ((sx * 0.42, 0.08, 0.14), 0.24),
        ], M_OBSIDIAN, segs=7)
        # Spiked volcano shoulders
        s.blade_fin([
            ((sx * 0.68, 1.94, 0.04), 0.26, (0, 1, 0)),
            ((sx * 1.14, 2.26, -0.06), 0.22, (0, 1, 0)),
            ((sx * 1.38, 2.54, -0.14), 0.03, (0, 1, 0)),
        ], 0.16, M_CRIMSON)
        s.limb([
            ((sx * 0.86, 1.76, 0.06), 0.22),
            ((sx * 1.08, 1.24, 0.16), 0.20),
            ((sx * 0.96, 0.72, 0.38), 0.28),
        ], M_CHARCOAL, segs=7)
        s.sculpted_head((sx * 0.94, 0.62, 0.44), 0.22, 0.22, 0.22, M_EMBER, segs=6, smooth=False)
    return s


builders = [build_solblade(), build_mossfang(), build_umbrax(), build_cinder_titan()]
exported = []
for idx, b in enumerate(builders):
    lx = (idx - 1.5) * 3.4
    exported.append(os.path.basename(b.export_and_place(lx)))

# Studio stage & render check
mesh = bpy.data.meshes.new("stage")
bm = bmesh.new()
bmesh.ops.create_cube(bm, size=1.0)
bmesh.ops.scale(bm, vec=(18.0, 9.0, 0.3), verts=bm.verts)
bm.to_mesh(mesh)
bm.free()
stage = bpy.data.objects.new("stage", mesh)
bpy.context.collection.objects.link(stage)
stage.location = (0.0, 0.0, -0.15)
stage.data.materials.append(M_OBSIDIAN)

scene = bpy.context.scene
scene.render.engine = 'BLENDER_EEVEE'
scene.render.resolution_x = 1440
scene.render.resolution_y = 720
scene.render.filepath = os.path.join(SHOTS_DIR, "new_fighters_lineup.png")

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
cam_obj.location = Vector((0.0, -11.8, 3.6))
cam_obj.rotation_euler = (Vector((0.0, 0.0, 1.45)) - cam_obj.location).to_track_quat('-Z', 'Y').to_euler()
scene.camera = cam_obj

bpy.ops.render.render(write_still=True)

with open(os.path.join(SHOTS_DIR, "new_fighters_done.txt"), "w") as f:
    f.write("OK exported=" + ",".join(exported) + "\n")
