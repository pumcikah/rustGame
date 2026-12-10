"""
Shrine Nocturne - Seamless PS2 Low-Poly Body Builder (Blender 5.3.0)
Uses Blender's Skin Modifier on a single connected skeleton graph so torso, neck,
head, shoulders, arms, pelvis, and legs are ONE continuous, manifold, smooth-shaded
PS2 low-poly mesh — ZERO split limbs, ZERO floating cylinder joints!
"""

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


M_PRIMARY   = make_mat("VesselPrimary",   (0.760, 0.145, 0.195, 1.0), roughness=0.52)
M_SECONDARY = make_mat("VesselSecondary", (0.140, 0.148, 0.172, 1.0), roughness=0.72)
M_ACCENT    = make_mat("VesselAccent",    (0.880, 0.720, 0.240, 1.0), roughness=0.38, metallic=0.50)
M_BONE      = make_mat("BoneWhite",       (0.880, 0.845, 0.780, 1.0), roughness=0.58)
M_EYE       = make_mat("EyeGold",         (0.990, 0.860, 0.260, 1.0), roughness=0.15, emission=1.75)


def g2b(p):
    """Game (X right, Y up, Z forward) -> Blender (X right, Y back, Z up)."""
    return Vector((p[0], -p[2], p[1]))


def build_seamless_skin_body(name, nodes, edges, root_idx, mats, face_mat_fn, subsurf_levels=1, smooth_iters=2):
    """
    Creates ONE single connected organic PS2 low-poly mesh from a skeleton graph:
      nodes: list of ((gx, gy, gz), rx, rz) in Game coordinates
      edges: list of (i, j)
      mats: list of Blender materials; face_mat_fn(game_center_vec3) -> mat_index
    """
    mesh = bpy.data.meshes.new(name + "_skin")
    verts_b = [g2b(p) for (p, _, _) in nodes]
    mesh.from_pydata(verts_b, edges, [])
    mesh.update()

    obj = bpy.data.objects.new(name, mesh)
    bpy.context.collection.objects.link(obj)
    for m in mats:
        obj.data.materials.append(m)

    # 1. Skin Modifier (creates seamless organic torso <-> shoulder <-> arm & pelvis <-> leg topology!)
    skin = obj.modifiers.new("Skin", "SKIN")
    skin.use_smooth_shade = True
    skin.branch_smoothing = 0.65

    # Set per-vertex radii & root on skin_vertices data layer
    sv_data = obj.data.skin_vertices[0].data
    for i, (_, rx, rz) in enumerate(nodes):
        sv_data[i].radius = (rx, rz)
        sv_data[i].use_root = (i == root_idx)

    # 2. Optional 1-level Subsurf for organic PS2 curvature (still crisp low-poly!)
    if subsurf_levels > 0:
        sub = obj.modifiers.new("Subsurf", "SUBSURF")
        sub.levels = subsurf_levels
        sub.render_levels = subsurf_levels

    # 3. Gentle Laplacian/Simple smooth to melt any sharp Skin-branch pinch at armpits/hips!
    if smooth_iters > 0:
        sm = obj.modifiers.new("Smooth", "SMOOTH")
        sm.factor = 0.48
        sm.iterations = smooth_iters

    # Bake modifiers into clean low-poly mesh
    bpy.ops.object.select_all(action="DESELECT")
    obj.select_set(True)
    bpy.context.view_layer.objects.active = obj
    bpy.ops.object.convert(target="MESH")

    # Assign per-face materials cleanly in Game coordinates + smooth shading!
    for poly in obj.data.polygons:
        poly.use_smooth = True
        c_b = poly.center
        # Convert Blender center back to Game (X, Z, -Y)
        c_g = Vector((c_b.x, c_b.z, -c_b.y))
        poly.material_index = face_mat_fn(c_g)

    return obj


# Quick visual test of 3 seamless bodies: Knight, Golem, Imp!
def test_knight(x_off):
    nodes = [
        # 0: pelvis, 1: waist, 2: chest, 3: upper_chest, 4: neck, 5: head_mid, 6: head_top
        ((0.0, 0.96, 0.00), 0.25, 0.20),
        ((0.0, 1.24, 0.02), 0.21, 0.17),
        ((0.0, 1.56, 0.05), 0.34, 0.23),
        ((0.0, 1.78, 0.04), 0.30, 0.21),
        ((0.0, 1.92, 0.04), 0.12, 0.12),
        ((0.0, 2.12, 0.06), 0.21, 0.23),
        ((0.0, 2.28, 0.04), 0.12, 0.13),
        # Right arm (7: shoulder, 8: elbow, 9: wrist/hand)
        ((0.40, 1.72, 0.02), 0.15, 0.14),
        ((0.58, 1.34, 0.12), 0.10, 0.10),
        ((0.56, 1.12, 0.38), 0.095, 0.095),
        # Left arm (10, 11, 12)
        ((-0.40, 1.72, 0.02), 0.15, 0.14),
        ((-0.58, 1.34, 0.10), 0.10, 0.10),
        ((-0.48, 1.14, 0.26), 0.095, 0.095),
        # Right leg (13: hip, 14: knee, 15: ankle, 16: foot)
        ((0.20, 0.90, -0.02), 0.16, 0.15),
        ((0.25, 0.50, -0.04), 0.12, 0.12),
        ((0.26, 0.12, -0.06), 0.095, 0.095),
        ((0.26, 0.04,  0.10), 0.10, 0.07),
        # Left leg (17, 18, 19, 20)
        ((-0.20, 0.90, 0.02), 0.16, 0.15),
        ((-0.25, 0.50, 0.08), 0.12, 0.12),
        ((-0.26, 0.12, 0.04), 0.095, 0.095),
        ((-0.26, 0.04, 0.20), 0.10, 0.07),
    ]
    edges = [
        (0,1),(1,2),(2,3),(3,4),(4,5),(5,6),
        (3,7),(7,8),(8,9),
        (3,10),(10,11),(11,12),
        (0,13),(13,14),(14,15),(15,16),
        (0,17),(17,18),(18,19),(19,20),
    ]
    def mat_fn(c):
        # 0=Primary (cuirass), 1=Secondary (limbs/helm), 2=Accent (waist belt)
        if 0.92 <= c.y <= 1.06 and abs(c.x) < 0.30:
            return 2
        if 1.06 < c.y < 1.86 and abs(c.x) < 0.34:
            return 0
        return 1

    o = build_seamless_skin_body("TestKnight", nodes, edges, 0, [M_PRIMARY, M_SECONDARY, M_ACCENT], mat_fn, subsurf_levels=1, smooth_iters=2)
    o.location.x = x_off
    return o


def test_golem(x_off):
    nodes = [
        ((0.0, 0.90, 0.00), 0.42, 0.34),
        ((0.0, 1.32, 0.04), 0.52, 0.42),
        ((0.0, 1.72, 0.06), 0.64, 0.46),
        ((0.0, 1.96, 0.06), 0.24, 0.22),
        ((0.0, 2.16, 0.08), 0.26, 0.26),
        # Arms
        ((0.76, 1.72, 0.02), 0.28, 0.28),
        ((0.92, 1.20, 0.12), 0.21, 0.21),
        ((0.88, 0.80, 0.30), 0.24, 0.24),
        ((-0.76, 1.72, 0.02), 0.28, 0.28),
        ((-0.92, 1.20, 0.10), 0.21, 0.21),
        ((-0.86, 0.80, 0.22), 0.24, 0.24),
        # Legs
        ((0.34, 0.82, 0.00), 0.24, 0.22),
        ((0.36, 0.44, 0.04), 0.20, 0.20),
        ((0.36, 0.08, 0.12), 0.23, 0.18),
        ((-0.34, 0.82, 0.00), 0.24, 0.22),
        ((-0.36, 0.44, 0.04), 0.20, 0.20),
        ((-0.36, 0.08, 0.12), 0.23, 0.18),
    ]
    edges = [
        (0,1),(1,2),(2,3),(3,4),
        (2,5),(5,6),(6,7),
        (2,8),(8,9),(9,10),
        (0,11),(11,12),(12,13),
        (0,14),(14,15),(15,16),
    ]
    def mat_fn(c):
        if abs(c.x) > 0.56 and c.y > 1.50:
            return 0  # crimson shoulder armor
        if c.z > 0.36 and 1.26 < c.y < 1.76 and abs(c.x) < 0.32:
            return 2  # glowing gold chest core!
        return 1
    o = build_seamless_skin_body("TestGolem", nodes, edges, 0, [M_PRIMARY, M_SECONDARY, M_ACCENT], mat_fn, subsurf_levels=1, smooth_iters=2)
    o.location.x = x_off
    return o


def test_imp(x_off):
    nodes = [
        ((0.0, 0.62, -0.06), 0.16, 0.15),
        ((0.0, 0.90,  0.04), 0.17, 0.15),
        ((0.0, 1.12,  0.12), 0.23, 0.19),
        ((0.0, 1.24,  0.16), 0.11, 0.11),
        ((0.0, 1.40,  0.20), 0.20, 0.21),
        # Arms
        ((0.26, 1.08, 0.12), 0.095, 0.095),
        ((0.40, 0.88, 0.18), 0.070, 0.070),
        ((0.38, 0.74, 0.40), 0.068, 0.068),
        ((-0.26, 1.08, 0.12), 0.095, 0.095),
        ((-0.40, 0.88, 0.16), 0.070, 0.070),
        ((-0.34, 0.74, 0.32), 0.068, 0.068),
        # Digitigrade legs
        ((0.16, 0.58, -0.06), 0.10, 0.10),
        ((0.22, 0.38,  0.10), 0.075, 0.075),
        ((0.18, 0.16, -0.04), 0.060, 0.060),
        ((0.18, 0.04,  0.10), 0.070, 0.055),
        ((-0.16, 0.58, -0.06), 0.10, 0.10),
        ((-0.22, 0.38,  0.10), 0.075, 0.075),
        ((-0.18, 0.16, -0.04), 0.060, 0.060),
        ((-0.18, 0.04,  0.10), 0.070, 0.055),
    ]
    edges = [
        (0,1),(1,2),(2,3),(3,4),
        (2,5),(5,6),(6,7),
        (2,8),(8,9),(9,10),
        (0,11),(11,12),(12,13),(13,14),
        (0,15),(15,16),(16,17),(17,18),
    ]
    def mat_fn(c):
        if c.y > 0.68 and abs(c.x) < 0.24:
            return 0
        return 1
    o = build_seamless_skin_body("TestImp", nodes, edges, 0, [M_PRIMARY, M_SECONDARY, M_ACCENT], mat_fn, subsurf_levels=1, smooth_iters=2)
    o.location.x = x_off
    return o


test_imp(-2.4)
test_knight(0.0)
test_golem(2.6)

# Render quick studio preview
scene = bpy.context.scene
scene.render.engine = "BLENDER_EEVEE"
scene.render.resolution_x = 1280
scene.render.resolution_y = 640
world = bpy.data.worlds.new("W")
scene.world = world
world.use_nodes = True
world.node_tree.nodes.get("Background").inputs["Color"].default_value = (0.14, 0.16, 0.20, 1.0)

cam_d = bpy.data.cameras.new("C")
cam_o = bpy.data.objects.new("C", cam_d)
bpy.context.collection.objects.link(cam_o)
cam_o.location = Vector((0.0, -7.2, 2.2))
cam_o.rotation_euler = (Vector((0.0, 0.0, 1.15)) - cam_o.location).to_track_quat("-Z", "Y").to_euler()
scene.camera = cam_o

sun_d = bpy.data.lights.new("Sun", type="SUN")
sun_d.energy = 3.2
sun_o = bpy.data.objects.new("Sun", sun_d)
bpy.context.collection.objects.link(sun_o)
sun_o.rotation_euler = (math.radians(48), 0.0, math.radians(-30))

scene.render.filepath = os.path.join(SHOTS_DIR, "seamless_skin_test.png")
bpy.ops.render.render(write_still=True)
print("OK seamless_skin_test")
