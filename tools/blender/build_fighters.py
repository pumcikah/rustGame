import bpy
import bmesh
import math
import os
from mathutils import Vector, Matrix, Euler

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

# Harmonious SMT/Persona Brutalist Palette (Zero violet/lavender)
M_OBSIDIAN  = make_mat("Obsidian",      (0.085, 0.090, 0.108, 1.0), roughness=0.78)
M_CHARCOAL  = make_mat("Charcoal",      (0.165, 0.175, 0.198, 1.0), roughness=0.72)
M_GUNMETAL  = make_mat("Gunmetal",      (0.320, 0.345, 0.390, 1.0), roughness=0.50, metallic=0.45)
M_STEEL     = make_mat("Steel",         (0.580, 0.610, 0.655, 1.0), roughness=0.38, metallic=0.65)
M_BONE      = make_mat("BoneWhite",     (0.870, 0.835, 0.770, 1.0), roughness=0.58)
M_CRIMSON   = make_mat("Crimson",       (0.760, 0.085, 0.115, 1.0), roughness=0.48)
M_CRIMSON_D = make_mat("CrimsonDark",   (0.460, 0.055, 0.080, 1.0), roughness=0.62)
M_EMBER     = make_mat("EmberOrange",   (0.940, 0.380, 0.085, 1.0), roughness=0.30, emission=0.75)
M_AMBER     = make_mat("AmberBrass",    (0.860, 0.660, 0.160, 1.0), roughness=0.38, metallic=0.50)
M_GLACIER   = make_mat("GlacierBlue",   (0.220, 0.600, 0.850, 1.0), roughness=0.34)
M_FROST_LT  = make_mat("FrostLight",    (0.740, 0.900, 0.980, 1.0), roughness=0.24, emission=0.25)
M_DEEP_TEAL = make_mat("DeepTeal",      (0.110, 0.280, 0.380, 1.0), roughness=0.62)
M_JADE      = make_mat("VerdigrisJade", (0.190, 0.580, 0.420, 1.0), roughness=0.52)
M_SAGE      = make_mat("SageFeather",   (0.620, 0.800, 0.620, 1.0), roughness=0.50)
M_EYE_GOLD  = make_mat("EyeGold",       (0.980, 0.820, 0.200, 1.0), roughness=0.15, emission=1.6)
M_EYE_RED   = make_mat("EyeRed",        (0.960, 0.100, 0.130, 1.0), roughness=0.15, emission=1.8)
M_EYE_CYAN  = make_mat("EyeCyan",       (0.300, 0.880, 0.980, 1.0), roughness=0.15, emission=1.6)

# Game coordinates (X right, Y up, Z forward) -> Blender (X, -Z, Y)
def g2b(p):
    return Vector((p[0], -p[2], p[1]))

class PS2Sculptor:
    """
    True PS2 low-poly anatomical mesh builder:
    Builds continuous lofted edge-loop tubes, curved spines, sculpted heads,
    tapered limbs, curved horns, draped capes & swept blade-feathers.
    Uses smooth shading across curved anatomy with sharp creases on armor rims.
    """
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

    def loft(self, sections, mat, segs=8, cap_start=True, cap_end=True, smooth=True, phase=0.0):
        """
        Loft a continuous sculpted PS2 mesh through a list of cross-sections:
        each section = (center_xyz_game, rx, rz, tilt_x_rad, tilt_z_rad)
        or (center_xyz_game, rx, rz) — elliptical/organic rings oriented cleanly along the spine!
        """
        bm = bmesh.new()
        rings = []
        n_sec = len(sections)
        pts = [g2b(s[0]) for s in sections]

        for i, sec in enumerate(sections):
            c = pts[i]
            rx = sec[1]
            rz = sec[2]
            # Compute tangent along spine
            if i == 0:
                tang = (pts[1] - pts[0]).normalized()
            elif i == n_sec - 1:
                tang = (pts[-1] - pts[-2]).normalized()
            else:
                tang = (pts[i + 1] - pts[i - 1]).normalized()
            if tang.length < 1e-5:
                tang = Vector((0, 0, 1))

            # Build stable orthonormal frame (right_v, fwd_v) perpendicular to tangent
            ref = Vector((1, 0, 0)) if abs(tang.x) < 0.85 else Vector((0, 1, 0))
            side = tang.cross(ref).normalized()
            up_v = side.cross(tang).normalized()
            # Ensure X-alignment stays intuitive when spine is vertical
            if abs(tang.z) > 0.7:
                side = Vector((1, 0, 0))
                up_v = tang.cross(side).normalized()
                side = up_v.cross(tang).normalized()

            ring = []
            for k in range(segs):
                a = (2.0 * math.pi * k) / segs + phase
                # Allow pinch/organic shaping if extra profile fn provided
                offset = side * (math.cos(a) * rx) + up_v * (math.sin(a) * rz)
                ring.append(bm.verts.new(c + offset))
            rings.append(ring)

        for i in range(n_sec - 1):
            r0, r1 = rings[i], rings[i + 1]
            for k in range(segs):
                kn = (k + 1) % segs
                bm.faces.new((r0[k], r0[kn], r1[kn], r1[k]))

        if cap_start:
            c0 = bm.verts.new(pts[0])
            for k in range(segs):
                kn = (k + 1) % segs
                bm.faces.new((rings[0][kn], rings[0][k], c0))
        if cap_end:
            c1 = bm.verts.new(pts[-1])
            for k in range(segs):
                kn = (k + 1) % segs
                bm.faces.new((rings[-1][k], rings[-1][kn], c1))

        return self._add_mesh(bm, mat, smooth=smooth)

    def limb(self, points_radii, mat, segs=6, smooth=True):
        """Build a bent anatomical PS2 limb (shoulder -> elbow -> wrist -> hand/paw) as one continuous mesh!"""
        secs = [(p, r, r) for (p, r) in points_radii]
        return self.loft(secs, mat, segs=segs, cap_start=True, cap_end=True, smooth=smooth)

    def blade_fin(self, pts_widths, thickness, mat, smooth=False):
        """
        Sculpted curved blade / wing feather / ear / cape ribbon with diamond cross-section:
        pts_widths = list of (game_xyz, half_width, normal_dir_game)
        """
        bm = bmesh.new()
        rings = []
        n = len(pts_widths)
        for i, (pt, hw, up_dir) in enumerate(pts_widths):
            c = g2b(pt)
            p_prev = g2b(pts_widths[max(0, i - 1)][0])
            p_next = g2b(pts_widths[min(n - 1, i + 1)][0])
            tang = (p_next - p_prev).normalized()
            if tang.length < 1e-5:
                tang = Vector((0, 0, 1))
            nrm = g2b(up_dir).normalized()
            side = tang.cross(nrm).normalized()
            if side.length < 1e-5:
                side = Vector((1, 0, 0))
            nrm = side.cross(tang).normalized()
            th = thickness * (1.0 - 0.65 * (i / max(1, n - 1)))
            v0 = bm.verts.new(c - side * hw)
            v1 = bm.verts.new(c + nrm * th)
            v2 = bm.verts.new(c + side * hw)
            v3 = bm.verts.new(c - nrm * th)
            rings.append((v0, v1, v2, v3))

        for i in range(n - 1):
            a, b = rings[i], rings[i + 1]
            for k in range(4):
                kn = (k + 1) % 4
                bm.faces.new((a[k], a[kn], b[kn], b[k]))
        # Cap start & tip
        c0 = bm.verts.new(g2b(pts_widths[0][0]))
        c1 = bm.verts.new(g2b(pts_widths[-1][0]))
        for k in range(4):
            kn = (k + 1) % 4
            bm.faces.new((rings[0][kn], rings[0][k], c0))
            bm.faces.new((rings[-1][k], rings[-1][kn], c1))
        return self._add_mesh(bm, mat, smooth=smooth)

    def draped_sheet(self, rows, mat, thickness=0.035, smooth=True):
        """Build a flowing curved cape / robe panel from a 2D grid of game-space points."""
        bm = bmesh.new()
        r_cnt = len(rows)
        c_cnt = len(rows[0])
        grid = [[bm.verts.new(g2b(p)) for p in row] for row in rows]
        for r in range(r_cnt - 1):
            for c in range(c_cnt - 1):
                bm.faces.new((grid[r][c], grid[r][c + 1], grid[r + 1][c + 1], grid[r + 1][c]))
        # Solidify slightly so cape is visible from both front and back!
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
        ret = bmesh.ops.solidify(bm, geom=bm.faces[:], thickness=thickness)
        return self._add_mesh(bm, mat, smooth=smooth)

    def sculpted_head(self, center, rx, ry, rz, mat, jaw_taper=0.62, snout=0.0, segs=8, smooth=True):
        """Anime/PS2 creature or helmet head with cheekbones, tapered chin, and optional snout."""
        cx, cy, cz = center
        secs = [
            ((cx, cy - ry * 0.95, cz + snout * 0.2), rx * 0.35 * jaw_taper, rz * 0.45),
            ((cx, cy - ry * 0.45, cz + snout * 0.45), rx * 0.80 * jaw_taper, rz * 0.85 + snout * 0.35),
            ((cx, cy + ry * 0.05, cz + snout * 0.25), rx * 1.00, rz * 1.00 + snout * 0.20),
            ((cx, cy + ry * 0.55, cz - snout * 0.05), rx * 0.90, rz * 0.92),
            ((cx, cy + ry * 0.95, cz - snout * 0.12), rx * 0.42, rz * 0.48),
        ]
        return self.loft(secs, mat, segs=segs, smooth=smooth)

    def eye_slit(self, loc, width, height, mat, yaw=0.0, roll=0.0):
        """Sharp slanted PS2 glowing eye diamond/wedge."""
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

    def export_and_place(self, lineup_x, lineup_y, lineup_z):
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
            o.location.x += lineup_x
            o.location.y += lineup_y
            o.location.z += lineup_z
        return path


# ==============================================================================
# 1. PYROKIT — PS2 Low-Poly Agile Fire Jackal / Fox Beast (Pokémon Colosseum x SMT)
# ==============================================================================
def build_pyrokit():
    s = PS2Sculptor("pyrokit")
    # Dynamic forward-leaning arched beast torso (continuous lofted chest/waist/pelvis)
    s.loft([
        ((0.0, 0.56, -0.18), 0.16, 0.18),
        ((0.0, 0.72, -0.06), 0.22, 0.24),
        ((0.0, 0.94,  0.04), 0.18, 0.20),  # athletic pinched waist
        ((0.0, 1.18,  0.14), 0.30, 0.27),  # proud chest
        ((0.0, 1.32,  0.18), 0.22, 0.20),  # neck base
    ], M_CRIMSON, segs=8)

    # Cream/bone fur chest ruff & belly crest
    s.loft([
        ((0.0, 0.88, 0.18), 0.12, 0.08),
        ((0.0, 1.14, 0.30), 0.25, 0.14),
        ((0.0, 1.32, 0.26), 0.20, 0.14),
    ], M_BONE, segs=7)

    # Sculpted triangular fox-jackal head + pointed snout
    s.sculpted_head((0.0, 1.48, 0.24), 0.24, 0.22, 0.24, M_CRIMSON, jaw_taper=0.58, snout=0.14, segs=8)
    s.loft([
        ((0.0, 1.44, 0.36), 0.13, 0.11),
        ((0.0, 1.41, 0.54), 0.08, 0.07),
        ((0.0, 1.40, 0.64), 0.03, 0.03),  # sharp nose tip
    ], M_BONE, segs=6)
    s.sculpted_head((0.0, 1.42, 0.64), 0.035, 0.025, 0.03, M_OBSIDIAN, segs=6)  # nose

    # Tall swept-back jackal ears + glowing amber eyes + ember cheek tufts
    for sx in (-1, 1):
        s.blade_fin([
            ((sx * 0.16, 1.62, 0.18), 0.10, (0, 0, 1)),
            ((sx * 0.24, 1.88, 0.06), 0.08, (0, 0, 1)),
            ((sx * 0.30, 2.12, -0.08), 0.015, (0, 0, 1)),
        ], 0.045, M_CRIMSON)
        s.blade_fin([
            ((sx * 0.16, 1.64, 0.20), 0.055, (0, 0, 1)),
            ((sx * 0.23, 1.86, 0.09), 0.040, (0, 0, 1)),
            ((sx * 0.27, 2.02, -0.02), 0.010, (0, 0, 1)),
        ], 0.02, M_EMBER)
        s.blade_fin([
            ((sx * 0.22, 1.44, 0.22), 0.06, (0, 1, 0)),
            ((sx * 0.38, 1.40, 0.10), 0.02, (0, 1, 0)),
        ], 0.03, M_BONE)
        s.eye_slit((sx * 0.13, 1.50, 0.44), 0.11, 0.055, M_EYE_GOLD, yaw=sx * -0.35, roll=sx * -0.22)

    # Dynamic bent digitigrade legs (thigh -> knee -> hock -> paw planted on ground!)
    for sx, z_off in [(-1, 0.10), (1, -0.10)]:
        s.limb([
            ((sx * 0.18, 0.66, -0.08 + z_off), 0.14),
            ((sx * 0.24, 0.46,  0.10 + z_off), 0.11),
            ((sx * 0.22, 0.24, -0.06 + z_off), 0.085),
            ((sx * 0.22, 0.08,  0.04 + z_off), 0.09),
            ((sx * 0.22, 0.03,  0.16 + z_off), 0.075),
        ], M_OBSIDIAN, segs=7)
        # Crimson shin guard flare
        s.loft([
            ((sx * 0.23, 0.58, -0.02 + z_off), 0.15, 0.15),
            ((sx * 0.24, 0.44,  0.08 + z_off), 0.12, 0.12),
        ], M_CRIMSON, segs=7)

    # Action-posed clawed fore-arms (left raised ready, right swept back)
    s.limb([
        ((-0.26, 1.18, 0.14), 0.11),
        ((-0.44, 0.96, 0.20), 0.085),
        ((-0.36, 0.84, 0.42), 0.075),
        ((-0.32, 0.82, 0.54), 0.06),
    ], M_OBSIDIAN, segs=6)
    s.limb([
        ((0.26, 1.18, 0.10), 0.11),
        ((0.46, 0.94, 0.02), 0.085),
        ((0.50, 0.76, 0.20), 0.075),
        ((0.52, 0.72, 0.30), 0.06),
    ], M_OBSIDIAN, segs=6)

    # Sinuous S-curved flame tail sweeping high behind!
    s.loft([
        ((0.0, 0.64, -0.22), 0.09, 0.09),
        ((0.0, 0.60, -0.50), 0.12, 0.12),
        ((0.04, 0.82, -0.78), 0.18, 0.16),
        ((0.06, 1.18, -0.84), 0.22, 0.20),
        ((0.02, 1.56, -0.68), 0.12, 0.12),
        ((0.0, 1.84, -0.54), 0.02, 0.02),
    ], M_EMBER, segs=7)
    return s


# ==============================================================================
# 2. VOLTGEIST — PS2 Persona/SMT Winged Storm Phantom (Orpheus / Thanatos silhouette)
# ==============================================================================
def build_voltgeist():
    s = PS2Sculptor("voltgeist")
    # Graceful tapered floating phantom body (hourglass Persona silhouette)
    s.loft([
        ((0.0, 0.26, -0.06), 0.02, 0.02),
        ((0.0, 0.58, -0.02), 0.14, 0.13),
        ((0.0, 0.96,  0.00), 0.22, 0.18),
        ((0.0, 1.24,  0.02), 0.15, 0.14),  # sleek narrow waist
        ((0.0, 1.58,  0.06), 0.32, 0.22),  # broad heroic shoulders
        ((0.0, 1.76,  0.04), 0.18, 0.16),
    ], M_OBSIDIAN, segs=8)

    # High flared Persona-style metallic collar & brass chest sigil
    s.loft([
        ((0.0, 1.56, 0.04), 0.28, 0.22),
        ((0.0, 1.86, -0.02), 0.36, 0.26),
    ], M_CHARCOAL, segs=8, cap_end=False)
    s.blade_fin([
        ((0.0, 1.28, 0.24), 0.02, (0, 0, 1)),
        ((0.0, 1.52, 0.27), 0.14, (0, 0, 1)),
        ((0.0, 1.70, 0.24), 0.02, (0, 0, 1)),
    ], 0.05, M_AMBER)

    # Sleek angular masked helm + swept thunder-crest
    s.sculpted_head((0.0, 1.94, 0.08), 0.19, 0.24, 0.22, M_CHARCOAL, jaw_taper=0.52, segs=8)
    s.blade_fin([
        ((0.0, 2.02, 0.18), 0.05, (1, 0, 0)),
        ((0.0, 2.34, 0.06), 0.09, (1, 0, 0)),
        ((0.0, 2.58, -0.18), 0.015, (1, 0, 0)),
    ], 0.03, M_AMBER)
    s.eye_slit((-0.09, 1.94, 0.28), 0.10, 0.045, M_EYE_GOLD, yaw=0.25, roll=0.18)
    s.eye_slit(( 0.09, 1.94, 0.28), 0.10, 0.045, M_EYE_GOLD, yaw=-0.25, roll=-0.18)

    # Sculpted slender poised arms with brass vambraces
    for sx in (-1, 1):
        s.limb([
            ((sx * 0.32, 1.58, 0.04), 0.10),
            ((sx * 0.52, 1.32, 0.08), 0.075),
            ((sx * 0.46, 1.12, 0.30), 0.07),
            ((sx * 0.42, 1.08, 0.42), 0.045),
        ], M_STEEL, segs=6)

        # Swept curved crescent blade-wings (true sweeping Persona curves, NOT flat sticks!)
        s.blade_fin([
            ((sx * 0.24, 1.56, -0.14), 0.08, (0, 0, 1)),
            ((sx * 0.68, 1.84, -0.26), 0.14, (0, 0, 1)),
            ((sx * 1.16, 2.04, -0.40), 0.11, (0, 0, 1)),
            ((sx * 1.54, 1.92, -0.52), 0.02, (0, 0, 1)),
        ], 0.035, M_AMBER)
        s.blade_fin([
            ((sx * 0.26, 1.40, -0.16), 0.07, (0, 0, 1)),
            ((sx * 0.72, 1.48, -0.30), 0.12, (0, 0, 1)),
            ((sx * 1.18, 1.38, -0.44), 0.08, (0, 0, 1)),
            ((sx * 1.42, 1.16, -0.52), 0.015, (0, 0, 1)),
        ], 0.03, M_JADE)

    # Flowing split coattails behind
    for sx in (-1, 1):
        s.draped_sheet([
            [(sx * 0.04, 1.05, -0.14), (sx * 0.24, 1.05, -0.10)],
            [(sx * 0.08, 0.68, -0.26), (sx * 0.34, 0.66, -0.20)],
            [(sx * 0.14, 0.28, -0.44), (sx * 0.44, 0.32, -0.36)],
        ], M_OBSIDIAN, thickness=0.03)
    return s


# ==============================================================================
# 3. AQUALYNX — PS2 Low-Poly Quadruped Ice Lynx (Suicune / Glaceon / Colosseum vibe!)
# ==============================================================================
def build_aqualynx():
    s = PS2Sculptor("aqualynx")
    # Graceful quadruped feline body (horizontal arched spine!)
    s.loft([
        ((0.0, 0.76, -0.52), 0.18, 0.20),  # hindquarters
        ((0.0, 0.78, -0.18), 0.16, 0.18),  # lean waist
        ((0.0, 0.86,  0.22), 0.24, 0.26),  # deep chest
        ((0.0, 1.02,  0.46), 0.17, 0.18),  # graceful neck base
        ((0.0, 1.24,  0.54), 0.13, 0.14),  # upper neck
    ], M_GLACIER, segs=8)

    # Alabaster bone mane ruff around shoulders
    s.loft([
        ((0.0, 0.90, 0.34), 0.28, 0.24),
        ((0.0, 1.08, 0.46), 0.26, 0.22),
        ((0.0, 1.22, 0.50), 0.16, 0.16),
    ], M_BONE, segs=8)

    # Sleek feline head + muzzle + swept crystalline crown crest!
    s.sculpted_head((0.0, 1.32, 0.60), 0.19, 0.17, 0.21, M_GLACIER, jaw_taper=0.55, snout=0.10, segs=8)
    s.loft([
        ((0.0, 1.28, 0.72), 0.10, 0.08),
        ((0.0, 1.26, 0.86), 0.05, 0.05),
    ], M_BONE, segs=6)

    for sx in (-1, 1):
        # Swept feline ears + ice crest blades
        s.blade_fin([
            ((sx * 0.12, 1.44, 0.54), 0.08, (0, 0, 1)),
            ((sx * 0.22, 1.66, 0.40), 0.06, (0, 0, 1)),
            ((sx * 0.28, 1.80, 0.24), 0.015, (0, 0, 1)),
        ], 0.035, M_FROST_LT)
        s.eye_slit((sx * 0.11, 1.34, 0.76), 0.095, 0.048, M_EYE_CYAN, yaw=sx * -0.35, roll=sx * -0.20)

    # Swept ice crown fin down center of head/neck
    s.blade_fin([
        ((0.0, 1.48, 0.64), 0.05, (1, 0, 0)),
        ((0.0, 1.68, 0.42), 0.10, (1, 0, 0)),
        ((0.0, 1.54, 0.12), 0.08, (1, 0, 0)),
        ((0.0, 1.24, -0.14), 0.02, (1, 0, 0)),
    ], 0.035, M_FROST_LT)

    # 4 slender agile quadruped feline legs planted firmly at Y=0!
    for sx in (-1, 1):
        # Front legs
        s.limb([
            ((sx * 0.18, 0.80, 0.30), 0.10),
            ((sx * 0.20, 0.46, 0.36), 0.075),
            ((sx * 0.20, 0.14, 0.32), 0.065),
            ((sx * 0.20, 0.04, 0.42), 0.07),
        ], M_DEEP_TEAL, segs=6)
        # Rear haunches + digitigrade hind legs
        s.limb([
            ((sx * 0.20, 0.76, -0.44), 0.13),
            ((sx * 0.22, 0.48, -0.34), 0.09),
            ((sx * 0.21, 0.26, -0.54), 0.07),
            ((sx * 0.21, 0.04, -0.44), 0.075),
        ], M_DEEP_TEAL, segs=6)

    # Long sinuous sweeping ice-ribbon tail!
    s.loft([
        ((0.0, 0.80, -0.54), 0.07, 0.07),
        ((0.0, 0.92, -0.84), 0.08, 0.07),
        ((0.06, 1.18, -1.04), 0.10, 0.08),
        ((0.08, 1.42, -0.92), 0.07, 0.06),
        ((0.04, 1.58, -0.76), 0.015, 0.015),
    ], M_FROST_LT, segs=6)
    return s


# ==============================================================================
# 4. ASH SLIME — Sculpted Organic Volcanic SMT Blob (Melted obsidian & glowing magma)
# ==============================================================================
def build_ash_slime():
    s = PS2Sculptor("ash_slime")
    # Organic undulating asymmetric blob with melted flared skirt (NOT a cylinder+box!)
    bm = bmesh.new()
    bmesh.ops.create_uvsphere(bm, u_segments=12, v_segments=8, radius=0.62)
    for v in bm.verts:
        # Squash bottom flat at Y=0, flare base skirt organically, add volcanic lumps
        bx, by, bz = v.co.x, v.co.y, v.co.z
        ang = math.atan2(by, bx)
        # Shift so bottom touches Z=0 in Blender (which is Y=0 in game)
        nz = bz + 0.56
        if nz < 0.05:
            nz = 0.0
        # Flare melted puddle skirt near bottom
        skirt = 1.0 + max(0.0, (0.35 - nz) * 1.4) * (1.0 + 0.22 * math.sin(ang * 3.0 + 0.4))
        lump = 1.0 + 0.12 * math.sin(ang * 4.0) * math.sin(nz * 4.0)
        # Slight lean forward toward player (-Y in Blender)
        lean_y = -0.14 * nz
        v.co = Vector((bx * skirt * lump, by * skirt * lump + lean_y, nz * 1.08))
    s._add_mesh(bm, M_OBSIDIAN, smooth=True)

    # Sculpted curved volcanic horn-crests rising from the molten back
    s.blade_fin([
        ((0.0, 0.92, -0.05), 0.16, (0, 0, 1)),
        ((0.02, 1.24, -0.18), 0.10, (0, 0, 1)),
        ((0.04, 1.48, -0.32), 0.02, (0, 0, 1)),
    ], 0.09, M_CHARCOAL)
    for sx in (-1, 1):
        s.blade_fin([
            ((sx * 0.36, 0.72, -0.08), 0.11, (0, 0, 1)),
            ((sx * 0.54, 0.98, -0.22), 0.02, (0, 0, 1)),
        ], 0.06, M_CHARCOAL)

    # Glowing molten crimson fissure mouth + fierce amber eyes cleanly proud of the dome!
    s.loft([
        ((-0.26, 0.42, 0.58), 0.03, 0.03),
        (( 0.00, 0.36, 0.69), 0.10, 0.08),
        (( 0.26, 0.42, 0.58), 0.03, 0.03),
    ], M_CRIMSON, segs=6)
    s.eye_slit((-0.22, 0.68, 0.66), 0.17, 0.085, M_EYE_GOLD, yaw=0.35, roll=0.22)
    s.eye_slit(( 0.22, 0.68, 0.66), 0.17, 0.085, M_EYE_GOLD, yaw=-0.35, roll=-0.22)
    # Sculpted dark brow ridges above the eyes
    for sx in (-1, 1):
        s.blade_fin([
            ((sx * 0.06, 0.76, 0.67), 0.04, (0, 1, 0)),
            ((sx * 0.32, 0.82, 0.60), 0.05, (0, 1, 0)),
        ], 0.045, M_CHARCOAL)
    return s


# ==============================================================================
# 5. EMBER IMP — Classic SMT Nocturne Crouched Horned Demon
# ==============================================================================
def build_ember_imp():
    s = PS2Sculptor("ember_imp")
    # Wiry crouched demon torso
    s.loft([
        ((0.0, 0.58, -0.10), 0.16, 0.15),
        ((0.0, 0.80,  0.00), 0.14, 0.14),
        ((0.0, 1.04,  0.14), 0.24, 0.20),
        ((0.0, 1.18,  0.20), 0.13, 0.12),
    ], M_CRIMSON, segs=8)

    # Sculpted angular imp head + pointed bat ears + sweeping curved ram horns!
    s.sculpted_head((0.0, 1.34, 0.24), 0.21, 0.22, 0.22, M_CRIMSON, jaw_taper=0.50, segs=8)
    for sx in (-1, 1):
        # Sweeping multi-segment curved bone horns!
        s.loft([
            ((sx * 0.14, 1.48, 0.20), 0.075, 0.075),
            ((sx * 0.30, 1.66, 0.12), 0.06, 0.06),
            ((sx * 0.42, 1.76, -0.06), 0.045, 0.045),
            ((sx * 0.36, 1.66, -0.22), 0.015, 0.015),
        ], M_BONE, segs=6)
        # Pointed bat ears
        s.blade_fin([
            ((sx * 0.18, 1.36, 0.20), 0.07, (0, 0, 1)),
            ((sx * 0.44, 1.44, 0.10), 0.015, (0, 0, 1)),
        ], 0.025, M_CRIMSON_D)
        s.eye_slit((sx * 0.10, 1.35, 0.44), 0.11, 0.055, M_EYE_GOLD, yaw=sx * -0.28, roll=sx * -0.26)

        # Wiry crouched demon legs & clawed arms
        s.limb([
            ((sx * 0.14, 0.60, -0.08), 0.095),
            ((sx * 0.22, 0.38,  0.12), 0.07),
            ((sx * 0.18, 0.16, -0.04), 0.055),
            ((sx * 0.18, 0.04,  0.10), 0.065),
        ], M_OBSIDIAN, segs=6)
        s.limb([
            ((sx * 0.22, 1.04, 0.14), 0.075),
            ((sx * 0.42, 0.84, 0.18), 0.058),
            ((sx * 0.34, 0.68, 0.42), 0.055),
            ((sx * 0.30, 0.62, 0.54), 0.035),
        ], M_CHARCOAL, segs=6)

        # Small tattered imp bat-wings on back
        s.blade_fin([
            ((sx * 0.12, 1.02, -0.02), 0.08, (0, 0, 1)),
            ((sx * 0.50, 1.24, -0.20), 0.18, (0, 0, 1)),
            ((sx * 0.78, 1.06, -0.30), 0.02, (0, 0, 1)),
        ], 0.02, M_OBSIDIAN)

    # Thin whipping barbed devil tail
    s.loft([
        ((0.0, 0.60, -0.18), 0.04, 0.04),
        ((0.08, 0.52, -0.46), 0.035, 0.035),
        ((0.18, 0.78, -0.68), 0.03, 0.03),
        ((0.12, 1.02, -0.62), 0.09, 0.04),
        ((0.08, 1.16, -0.54), 0.01, 0.01),
    ], M_EMBER, segs=5)
    return s


# ==============================================================================
# 6. FROST WISP — Ornate Floating PS2 Shrine Spirit & Sculpted Glacier Spire
# ==============================================================================
def build_frost_wisp():
    s = PS2Sculptor("frost_wisp")
    # Faceted double-pointed glacier core hovering inside curved shrine ribs
    s.loft([
        ((0.0, 0.52, 0.0), 0.02, 0.02),
        ((0.0, 1.10, 0.0), 0.38, 0.38),
        ((0.0, 1.72, 0.0), 0.02, 0.02),
    ], M_GLACIER, segs=6, smooth=False)

    # 4 curved sculpted dark-iron shrine ribs arching gracefully around the ice crystal
    for k in range(4):
        a = math.radians(k * 90 + 45)
        ca, sa = math.cos(a), math.sin(a)
        s.loft([
            ((ca * 0.12, 0.42, sa * 0.12), 0.04, 0.04),
            ((ca * 0.54, 0.85, sa * 0.54), 0.055, 0.055),
            ((ca * 0.58, 1.25, sa * 0.58), 0.055, 0.055),
            ((ca * 0.20, 1.82, sa * 0.20), 0.04, 0.04),
        ], M_CHARCOAL, segs=5, smooth=True)

    # Top finial spire + sculpted bone talisman ribbons drifting below
    s.loft([
        ((0.0, 1.76, 0.0), 0.24, 0.24),
        ((0.0, 1.92, 0.0), 0.12, 0.12),
        ((0.0, 2.24, 0.0), 0.02, 0.02),
    ], M_BONE, segs=6)

    for sx in (-1, 1):
        s.draped_sheet([
            [(sx * 0.26, 0.72, -0.04), (sx * 0.40, 0.72, 0.04)],
            [(sx * 0.32, 0.44, -0.14), (sx * 0.46, 0.44, -0.06)],
            [(sx * 0.28, 0.16, -0.26), (sx * 0.42, 0.16, -0.18)],
        ], M_BONE, thickness=0.02)
        s.eye_slit((sx * 0.14, 1.18, 0.36), 0.12, 0.06, M_EYE_CYAN, yaw=sx * -0.30)
    return s


# ==============================================================================
# 7. IRON GOLEM — Sculpted Shadow-of-the-Colossus / SMT Heavy Sentinel
# ==============================================================================
def build_iron_golem():
    s = PS2Sculptor("iron_golem")
    # Tapered colossal torso (narrow armored waist -> massive curved domed chest!)
    s.loft([
        ((0.0, 0.82,  0.00), 0.34, 0.28),
        ((0.0, 1.12,  0.02), 0.42, 0.34),
        ((0.0, 1.56,  0.06), 0.68, 0.48),
        ((0.0, 1.88,  0.02), 0.56, 0.42),
        ((0.0, 2.02, -0.02), 0.28, 0.24),
    ], M_GUNMETAL, segs=8)

    # Carved bone-and-amber chest breastplate core
    s.loft([
        ((0.0, 1.24, 0.44), 0.22, 0.08),
        ((0.0, 1.52, 0.52), 0.36, 0.10),
        ((0.0, 1.74, 0.46), 0.24, 0.08),
    ], M_BONE, segs=6)
    s.sculpted_head((0.0, 1.50, 0.55), 0.15, 0.16, 0.10, M_AMBER, segs=6, smooth=False)

    # Recessed ancient stone mask head
    s.sculpted_head((0.0, 2.16, 0.08), 0.24, 0.24, 0.25, M_OBSIDIAN, jaw_taper=0.72, segs=8)
    s.eye_slit((0.0, 2.18, 0.32), 0.32, 0.065, M_EYE_GOLD)

    # Heavy grounded legs + massive curved gorilla-like colossus arms!
    for sx in (-1, 1):
        s.limb([
            ((sx * 0.32, 0.88, 0.00), 0.22),
            ((sx * 0.36, 0.46, 0.06), 0.18),
            ((sx * 0.36, 0.12, 0.04), 0.20),
            ((sx * 0.36, 0.04, 0.16), 0.22),
        ], M_OBSIDIAN, segs=7)
        # Curved domed shoulder pauldron
        s.sculpted_head((sx * 0.78, 1.72, 0.02), 0.30, 0.28, 0.32, M_CHARCOAL, jaw_taper=0.9, segs=8)
        # Massive tapered forearm & clenched fist
        s.limb([
            ((sx * 0.82, 1.62, 0.04), 0.20),
            ((sx * 0.94, 1.18, 0.10), 0.18),
            ((sx * 0.90, 0.74, 0.26), 0.24),
            ((sx * 0.86, 0.58, 0.32), 0.20),
        ], M_STEEL, segs=7)
    return s


# ==============================================================================
# 8. GALE HARPY — Swept Aerodynamic SMT Harpy (Curved Feathered Wings & Beaked Mask)
# ==============================================================================
def build_gale_harpy():
    s = PS2Sculptor("gale_harpy")
    # Graceful curved avian body hovering in flight pose
    s.loft([
        ((0.0, 0.58, -0.18), 0.14, 0.14),
        ((0.0, 0.88, -0.04), 0.20, 0.18),
        ((0.0, 1.24,  0.10), 0.25, 0.22),
        ((0.0, 1.44,  0.14), 0.13, 0.13),
    ], M_JADE, segs=8)
    s.loft([
        ((0.0, 0.84, 0.12), 0.14, 0.08),
        ((0.0, 1.18, 0.24), 0.20, 0.11),
    ], M_BONE, segs=6)

    # Sculpted avian mask head + sharp hooked raptor beak + swept plumage crest
    s.sculpted_head((0.0, 1.58, 0.18), 0.17, 0.18, 0.19, M_JADE, jaw_taper=0.55, segs=8)
    s.loft([
        ((0.0, 1.56, 0.32), 0.08, 0.07),
        ((0.0, 1.52, 0.48), 0.04, 0.04),
        ((0.0, 1.44, 0.54), 0.015, 0.015),  # hooked raptor tip
    ], M_AMBER, segs=5)
    s.blade_fin([
        ((0.0, 1.70, 0.16), 0.06, (1, 0, 0)),
        ((0.0, 1.94, -0.06), 0.10, (1, 0, 0)),
        ((0.0, 1.88, -0.34), 0.02, (1, 0, 0)),
    ], 0.03, M_SAGE)

    for sx in (-1, 1):
        s.eye_slit((sx * 0.10, 1.60, 0.34), 0.09, 0.045, M_EYE_GOLD, yaw=sx * -0.35)
        # Curving raptorial talons tucked in flight
        s.limb([
            ((sx * 0.14, 0.62, -0.10), 0.075),
            ((sx * 0.18, 0.36,  0.04), 0.05),
            ((sx * 0.16, 0.18,  0.14), 0.06),
        ], M_AMBER, segs=6)

        # Sweeping organic multi-feather wings arching up and out!
        s.blade_fin([
            ((sx * 0.22, 1.24, -0.02), 0.14, (0, 0, 1)),
            ((sx * 0.72, 1.60, -0.14), 0.22, (0, 0, 1)),
            ((sx * 1.30, 1.72, -0.28), 0.16, (0, 0, 1)),
            ((sx * 1.72, 1.56, -0.40), 0.02, (0, 0, 1)),
        ], 0.035, M_JADE)
        s.blade_fin([
            ((sx * 0.26, 1.12, -0.06), 0.12, (0, 0, 1)),
            ((sx * 0.78, 1.32, -0.18), 0.18, (0, 0, 1)),
            ((sx * 1.34, 1.24, -0.32), 0.10, (0, 0, 1)),
            ((sx * 1.54, 1.06, -0.40), 0.015, (0, 0, 1)),
        ], 0.025, M_SAGE)

    # Fanned tail feathers
    s.draped_sheet([
        [(-0.10, 0.60, -0.22), (0.0, 0.62, -0.24), (0.10, 0.60, -0.22)],
        [(-0.26, 0.32, -0.58), (0.0, 0.30, -0.64), (0.26, 0.32, -0.58)],
    ], M_SAGE, thickness=0.025)
    return s


# ==============================================================================
# 9. DREAD KNIGHT — Iconic Tall PS2 Boss (Heroic SMT Dark Knight + Draped Cape + Greatsword!)
# ==============================================================================
def build_dread_knight():
    s = PS2Sculptor("dread_knight")
    # Heroic tall gothic armored torso (slender waist -> broad sculpted breastplate!)
    s.loft([
        ((0.0, 1.06,  0.00), 0.26, 0.20),
        ((0.0, 1.32,  0.02), 0.22, 0.18),  # armored waist
        ((0.0, 1.74,  0.06), 0.44, 0.30),  # broad gothic cuirass
        ((0.0, 1.98,  0.02), 0.22, 0.20),  # gorget neck
    ], M_CRIMSON, segs=8)

    # Sculpted obsidian ribcage sternum & bone filigree
    s.loft([
        ((0.0, 1.32, 0.22), 0.16, 0.07),
        ((0.0, 1.72, 0.32), 0.26, 0.09),
        ((0.0, 1.92, 0.24), 0.16, 0.07),
    ], M_OBSIDIAN, segs=6)
    s.blade_fin([
        ((0.0, 1.44, 0.36), 0.02, (0, 0, 1)),
        ((0.0, 1.72, 0.40), 0.16, (0, 0, 1)),
        ((0.0, 1.88, 0.34), 0.02, (0, 0, 1)),
    ], 0.03, M_BONE)

    # Armored gothic tassets (waist skirt plates)
    for sx in (-1, 1):
        s.draped_sheet([
            [(sx * 0.06, 1.16, 0.18), (sx * 0.28, 1.16, 0.08), (sx * 0.24, 1.16, -0.16)],
            [(sx * 0.10, 0.72, 0.26), (sx * 0.40, 0.72, 0.12), (sx * 0.34, 0.72, -0.24)],
        ], M_OBSIDIAN, thickness=0.04)

    # Long heroic armored greaves in powerful wide combat stance!
    for sx, z_s in [(-1, 0.12), (1, -0.12)]:
        s.limb([
            ((sx * 0.22, 1.08, z_s * 0.3), 0.16),
            ((sx * 0.28, 0.62, z_s + 0.06), 0.13),
            ((sx * 0.30, 0.14, z_s - 0.04), 0.11),
            ((sx * 0.30, 0.05, z_s + 0.16), 0.12),
        ], M_OBSIDIAN, segs=7)
        s.loft([
            ((sx * 0.28, 0.64, z_s + 0.14), 0.12, 0.08),
            ((sx * 0.29, 0.30, z_s + 0.08), 0.10, 0.07),
        ], M_STEEL, segs=6)

    # Curved Gothic Greathelm + Sweeping Curved Bone Horns + Central Brass Plume!
    s.sculpted_head((0.0, 2.22, 0.04), 0.22, 0.28, 0.26, M_OBSIDIAN, jaw_taper=0.58, segs=8)
    s.eye_slit((-0.09, 2.20, 0.28), 0.11, 0.045, M_EYE_RED, yaw=0.22, roll=0.14)
    s.eye_slit(( 0.09, 2.20, 0.28), 0.11, 0.045, M_EYE_RED, yaw=-0.22, roll=-0.14)
    for sx in (-1, 1):
        s.loft([
            ((sx * 0.18, 2.38, 0.02), 0.075, 0.075),
            ((sx * 0.38, 2.66, -0.06), 0.055, 0.055),
            ((sx * 0.46, 2.96, -0.20), 0.015, 0.015),
        ], M_BONE, segs=6)
        # Sculpted sweeping gothic pauldrons
        s.blade_fin([
            ((sx * 0.38, 1.88, 0.02), 0.22, (0, 1, 0)),
            ((sx * 0.78, 1.98, -0.04), 0.24, (0, 1, 0)),
            ((sx * 1.04, 2.12, -0.10), 0.03, (0, 1, 0)),
        ], 0.12, M_OBSIDIAN)
    s.blade_fin([
        ((0.0, 2.46, 0.12), 0.06, (1, 0, 0)),
        ((0.0, 2.74, -0.06), 0.10, (1, 0, 0)),
        ((0.0, 2.52, -0.44), 0.02, (1, 0, 0)),
    ], 0.03, M_AMBER)

    # Billowing multi-row draped cloak sweeping behind the knight!
    s.draped_sheet([
        [(-0.46, 1.88, -0.16), (0.0, 1.92, -0.22), (0.46, 1.88, -0.16)],
        [(-0.62, 1.24, -0.40), (0.0, 1.22, -0.48), (0.62, 1.24, -0.40)],
        [(-0.78, 0.56, -0.66), (0.0, 0.50, -0.78), (0.78, 0.56, -0.66)],
        [(-0.92, 0.14, -0.84), (0.0, 0.12, -0.96), (0.92, 0.14, -0.84)],
    ], M_CRIMSON_D, thickness=0.04)

    # Combat-posed arms + Diagonal Fullered Greatsword held ready across right flank!
    s.limb([
        ((-0.48, 1.78, 0.02), 0.13),
        ((-0.66, 1.38, 0.10), 0.10),
        ((-0.56, 1.14, 0.36), 0.095),
    ], M_CHARCOAL, segs=7)
    s.limb([
        ((0.48, 1.78, 0.02), 0.13),
        ((0.68, 1.42, 0.14), 0.10),
        ((0.66, 1.16, 0.42), 0.10),
    ], M_CHARCOAL, segs=7)

    # Sculpted tapered Greatsword blade (angled dramatically upward!)
    s.blade_fin([
        ((0.66, 1.16, 0.44), 0.13, (0, 0, 1)),
        ((0.92, 2.10, 0.58), 0.15, (0, 0, 1)),
        ((1.12, 2.86, 0.68), 0.09, (0, 0, 1)),
        ((1.18, 3.12, 0.72), 0.01, (0, 0, 1)),
    ], 0.045, M_STEEL)
    # Crossguard & hilt
    s.blade_fin([
        ((0.36, 1.22, 0.42), 0.04, (0, 1, 0)),
        ((0.66, 1.16, 0.44), 0.09, (0, 1, 0)),
        ((0.96, 1.10, 0.46), 0.04, (0, 1, 0)),
    ], 0.06, M_AMBER)
    s.limb([
        ((0.66, 1.16, 0.44), 0.045),
        ((0.56, 0.76, 0.38), 0.045),
        ((0.54, 0.68, 0.36), 0.08),
    ], M_OBSIDIAN, segs=6)
    return s


# ==============================================================================
# 10. ABYSS ACOLYTE — Tall Draped PS2 Persona Shadow Cultist (Noh Mask & Brass Halo)
# ==============================================================================
def build_abyss_acolyte():
    s = PS2Sculptor("abyss_acolyte")
    # Tall flowing multi-contour hooded ceremonial robe hovering slightly
    s.loft([
        ((0.0, 0.14, -0.06), 0.52, 0.44),
        ((0.0, 0.64, -0.02), 0.38, 0.34),
        ((0.0, 1.18,  0.00), 0.24, 0.22),
        ((0.0, 1.54,  0.02), 0.36, 0.26),  # draped shoulders
        ((0.0, 1.72,  0.00), 0.24, 0.22),
    ], M_OBSIDIAN, segs=10)

    # Crimson ritual sash hanging down front
    s.draped_sheet([
        [(-0.10, 1.54, 0.24), (0.10, 1.54, 0.24)],
        [(-0.12, 1.00, 0.30), (0.12, 1.00, 0.30)],
        [(-0.16, 0.38, 0.42), (0.16, 0.38, 0.42)],
    ], M_CRIMSON, thickness=0.025)

    # Swept deep ritual hood curving back to a point + carved bone Noh mask!
    s.loft([
        ((0.0, 1.66,  0.14), 0.24, 0.24),
        ((0.0, 1.88,  0.08), 0.26, 0.28),
        ((0.0, 2.12, -0.08), 0.18, 0.20),
        ((0.0, 2.26, -0.34), 0.03, 0.03),
    ], M_CHARCOAL, segs=8)
    s.sculpted_head((0.0, 1.84, 0.26), 0.15, 0.20, 0.09, M_BONE, jaw_taper=0.48, segs=8)
    s.eye_slit((-0.06, 1.86, 0.34), 0.07, 0.035, M_EYE_RED, yaw=0.15)
    s.eye_slit(( 0.06, 1.86, 0.34), 0.07, 0.035, M_EYE_RED, yaw=-0.15)

    # Draped wide sleeves + raised casting arm holding curved ritual staff!
    s.limb([
        ((-0.34, 1.50, 0.02), 0.12),
        ((-0.52, 1.24, 0.14), 0.14),
        ((-0.56, 1.28, 0.34), 0.10),
    ], M_OBSIDIAN, segs=7)
    s.limb([
        ((0.34, 1.50, 0.02), 0.12),
        ((0.46, 1.18, 0.18), 0.14),
        ((0.28, 1.14, 0.34), 0.09),
    ], M_OBSIDIAN, segs=7)

    # Curved brass crescent ritual staff
    s.limb([
        ((-0.56, 0.16, 0.30), 0.035),
        ((-0.56, 1.28, 0.34), 0.040),
        ((-0.56, 2.12, 0.38), 0.042),
    ], M_CHARCOAL, segs=6)
    # Crescent staff head + suspended crimson crystal
    s.loft([
        ((-0.78, 2.38, 0.38), 0.02, 0.02),
        ((-0.74, 2.18, 0.38), 0.045, 0.045),
        ((-0.56, 2.10, 0.38), 0.055, 0.055),
        ((-0.38, 2.18, 0.38), 0.045, 0.045),
        ((-0.34, 2.38, 0.38), 0.02, 0.02),
    ], M_AMBER, segs=6)
    s.sculpted_head((-0.56, 2.34, 0.38), 0.09, 0.14, 0.09, M_CRIMSON, segs=6, smooth=False)

    # Fractured floating brass halo ring arching behind the cowl
    halo_pts = []
    for k in range(11):
        a = math.radians(-30 + k * 24)
        halo_pts.append(((math.cos(a) * 0.56, 1.94 + math.sin(a) * 0.56, -0.22), 0.035, 0.035))
    s.loft(halo_pts, M_AMBER, segs=5, cap_start=True, cap_end=True)
    return s


builders = [
    build_pyrokit(),
    build_voltgeist(),
    build_aqualynx(),
    build_ash_slime(),
    build_ember_imp(),
    build_frost_wisp(),
    build_iron_golem(),
    build_gale_harpy(),
    build_dread_knight(),
    build_abyss_acolyte(),
]

exported = []
for idx, b in enumerate(builders):
    row = idx // 5
    col = idx % 5
    lx = (col - 2.0) * 3.1
    ly = row * 3.8
    lz = 0.65 if row == 1 else 0.0
    path = b.export_and_place(lx, ly, lz)
    exported.append(os.path.basename(path))

# Studio stage
def add_stage(loc, scale, mat):
    mesh = bpy.data.meshes.new("stage")
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0)
    bmesh.ops.scale(bm, vec=scale, verts=bm.verts)
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new("stage", mesh)
    bpy.context.collection.objects.link(obj)
    obj.location = loc
    obj.data.materials.append(mat)

add_stage((0.0, 1.8, -0.15), (19.0, 11.0, 0.30), M_OBSIDIAN)
add_stage((0.0, 4.0,  0.325), (19.0, 3.6, 0.65), M_CHARCOAL)

scene = bpy.context.scene
scene.render.engine = 'BLENDER_EEVEE'
scene.render.resolution_x = 1600
scene.render.resolution_y = 900
scene.render.filepath = os.path.join(SHOTS_DIR, "fighters_lineup.png")

world = bpy.data.worlds.new("StudioWorld")
scene.world = world
world.use_nodes = True
bg = world.node_tree.nodes.get("Background")
if bg:
    bg.inputs["Color"].default_value = (0.065, 0.072, 0.092, 1.0)
    bg.inputs["Strength"].default_value = 0.9

def add_light(name, ltype, loc, rot, energy, color):
    ldata = bpy.data.lights.new(name=name, type=ltype)
    ldata.energy = energy
    ldata.color = color
    lobj = bpy.data.objects.new(name=name, object_data=ldata)
    bpy.context.collection.objects.link(lobj)
    lobj.location = loc
    lobj.rotation_euler = rot

add_light("Key", 'SUN', (5, -8, 10), (math.radians(46), math.radians(16), math.radians(24)), 3.2, (1.0, 0.94, 0.86))
add_light("Rim", 'SUN', (-6, 8, 9), (math.radians(58), math.radians(-20), math.radians(-150)), 2.0, (0.64, 0.78, 1.0))

cam_data = bpy.data.cameras.new("LineupCam")
cam_data.lens = 42.0
cam_obj = bpy.data.objects.new("LineupCam", cam_data)
bpy.context.collection.objects.link(cam_obj)
cam_obj.location = Vector((0.0, -14.8, 4.8))
direction = Vector((0.0, 1.8, 1.5)) - cam_obj.location
cam_obj.rotation_euler = direction.to_track_quat('-Z', 'Y').to_euler()
scene.camera = cam_obj

bpy.ops.render.render(write_still=True)

with open(os.path.join(SHOTS_DIR, "fighters_done.txt"), "w") as f:
    f.write("OK exported=" + ",".join(exported) + "\n")
