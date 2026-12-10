import bpy
import bmesh
import math
import os
from mathutils import Vector

PROJECT_ROOT = r"C:\Users\pumog\.gemini\antigravity\scratch\persona_pokemon_rpg"
MODELS_DIR = os.path.join(PROJECT_ROOT, "assets", "models")
SHOTS_DIR = os.path.join(PROJECT_ROOT, "shots", "blender")
os.makedirs(MODELS_DIR, exist_ok=True)
os.makedirs(SHOTS_DIR, exist_ok=True)

bpy.ops.wm.read_factory_settings(use_empty=True)

def make_mat(name, rgba, roughness=0.80, metallic=0.0, emission=0.0):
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

# Architectural Brutalist Shrine palette (deep obsidian, warm slate, alabaster bone, rich vermilion crimson — zero pink, zero violet)
MAT_OBSIDIAN_DEEP = make_mat("ObsidianDeep",  (0.055, 0.058, 0.068, 1.0), roughness=0.90)
MAT_OBSIDIAN_MID  = make_mat("ObsidianMid",   (0.115, 0.120, 0.138, 1.0), roughness=0.84)
MAT_SLATE_STONE   = make_mat("SlateStone",    (0.185, 0.190, 0.210, 1.0), roughness=0.78)
MAT_SLATE_TILE    = make_mat("SlateTile",     (0.245, 0.248, 0.268, 1.0), roughness=0.74)
MAT_BONE_TRIM     = make_mat("BoneTrim",      (0.820, 0.785, 0.720, 1.0), roughness=0.65)
MAT_CRIMSON       = make_mat("CrimsonAccent", (0.740, 0.035, 0.055, 1.0), roughness=0.45, emission=0.35)
MAT_EMBER_GLOW    = make_mat("EmberGlow",     (0.950, 0.420, 0.080, 1.0), roughness=0.25, emission=1.8)
MAT_BRASS         = make_mat("BrassDark",     (0.680, 0.500, 0.190, 1.0), roughness=0.42, metallic=0.65)

arena_objs = []

def add_box(name, loc, scale, mat, rot=(0.0, 0.0, 0.0), bevel=0.0):
    bx, by, bz = loc[0], -loc[2], loc[1]
    sx, sy, sz = scale[0], scale[2], scale[1]
    rx, ry, rz = rot[0], -rot[2], rot[1]

    mesh = bpy.data.meshes.new(name)
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.collection.objects.link(obj)

    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0)
    bmesh.ops.scale(bm, vec=(sx, sy, sz), verts=bm.verts)
    if bevel > 0.0:
        bmesh.ops.bevel(
            bm,
            geom=list(bm.edges),
            offset=bevel,
            segments=1,
            affect='EDGES',
            clamp_overlap=True,
        )
    bm.to_mesh(mesh)
    bm.free()

    obj.location = (bx, by, bz)
    obj.rotation_euler = (rx, ry, rz)
    obj.data.materials.append(mat)
    for poly in obj.data.polygons:
        poly.use_smooth = False
    arena_objs.append(obj)
    return obj

def add_tapered_pillar(name, loc, bot_w, top_w, height, mat, rot_y=0.0):
    bx, by, bz = loc[0], -loc[2], loc[1]
    mesh = bpy.data.meshes.new(name)
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.collection.objects.link(obj)

    bm = bmesh.new()
    hw_b = bot_w * 0.5
    hw_t = top_w * 0.5
    v0 = bm.verts.new((-hw_b, -hw_b, 0.0))
    v1 = bm.verts.new(( hw_b, -hw_b, 0.0))
    v2 = bm.verts.new(( hw_b,  hw_b, 0.0))
    v3 = bm.verts.new((-hw_b,  hw_b, 0.0))
    v4 = bm.verts.new((-hw_t, -hw_t, height))
    v5 = bm.verts.new(( hw_t, -hw_t, height))
    v6 = bm.verts.new(( hw_t,  hw_t, height))
    v7 = bm.verts.new((-hw_t,  hw_t, height))
    bm.faces.new((v3, v2, v1, v0))
    bm.faces.new((v4, v5, v6, v7))
    bm.faces.new((v0, v1, v5, v4))
    bm.faces.new((v1, v2, v6, v5))
    bm.faces.new((v2, v3, v7, v6))
    bm.faces.new((v3, v0, v4, v7))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(mesh)
    bm.free()

    obj.location = (bx, by, bz)
    obj.rotation_euler = (0.0, 0.0, rot_y)
    obj.data.materials.append(mat)
    for poly in obj.data.polygons:
        poly.use_smooth = False
    arena_objs.append(obj)
    return obj

def add_shrine_brazier(prefix, x, y, z):
    # Grounded stone pedestal + dark iron basin + warm ember core (PS2 shrine detail!)
    add_tapered_pillar(f"{prefix}_Ped", (x, y, z), 0.72, 0.48, 0.85, MAT_OBSIDIAN_MID)
    add_box(f"{prefix}_Trim", (x, y + 0.86, z), (0.64, 0.09, 0.64), MAT_BONE_TRIM)
    add_tapered_pillar(f"{prefix}_Bowl", (x, y + 0.90, z), 0.42, 0.66, 0.28, MAT_OBSIDIAN_DEEP)
    add_box(f"{prefix}_Core", (x, y + 1.18, z), (0.34, 0.24, 0.34), MAT_EMBER_GLOW, rot=(0.0, math.radians(45), 0.0))

# ==============================================================================
# LAYER 0: DEEP ABYSS FOUNDATION & STRUCTURAL BUTTRESSES
# ==============================================================================
add_box("AbyssFloor", (1.2, -3.6, -4.0), (68.0, 0.4, 68.0), MAT_OBSIDIAN_DEEP)
for x in [-6.0, -1.0, 4.0, 9.0]:
    add_box(f"Buttress_{x}", (x, -2.0, -2.0), (1.3, 3.4, 15.0), MAT_OBSIDIAN_DEEP, bevel=0.05)

# ==============================================================================
# LAYER 1: FRAMING PARAPETS & MONOLITHS (Positioned cleanly outside camera rail!)
# ==============================================================================
add_box("FG_ParapetRight", ( 8.4, 0.35, 5.6), (3.8, 0.9, 0.75), MAT_OBSIDIAN_MID, bevel=0.05)
add_box("FG_ParapetCapR",  ( 8.4, 0.84, 5.6), (3.95, 0.12, 0.85), MAT_BONE_TRIM)

# Left framing monolith pushed deep left/back so it frames the vista WITHOUT ever clipping camera!
add_tapered_pillar("FG_ObeliskL", (-11.2, -0.5, -0.8), 1.65, 1.15, 6.4, MAT_OBSIDIAN_DEEP)
add_box("FG_ObeliskBandL", (-11.2, 3.6, -0.8), (1.42, 0.14, 1.42), MAT_CRIMSON)
add_tapered_pillar("FG_ObeliskR", ( 9.8, -0.5, 4.4), 1.55, 1.10, 5.4, MAT_OBSIDIAN_DEEP)
add_box("FG_ObeliskBandR", ( 9.8, 3.2, 4.4), (1.32, 0.14, 1.32), MAT_BONE_TRIM)

# ==============================================================================
# LAYER 2: LOWER PLAYER TERRACE (Y = 0.0, Z = -0.3 to +5.2)
# ==============================================================================
add_box("PlayerDeckBase",  (1.2, -0.45, 2.5), (15.6, 0.86, 6.2), MAT_OBSIDIAN_MID, bevel=0.06)

# Carved brutalist stone floor slabs with recessed mortar seams!
for ix in range(-3, 5):
    for iz in range(0, 3):
        tx = ix * 1.9 + 0.25
        tz = 0.65 + iz * 1.65
        mat = MAT_SLATE_TILE if (ix + iz) % 2 == 0 else MAT_SLATE_STONE
        add_box(f"Tile_{ix}_{iz}", (tx, -0.02, tz), (1.76, 0.07, 1.52), mat, bevel=0.02)

add_box("PlayerBorderF",   (1.2, 0.025, 5.15), (14.8, 0.05, 0.18), MAT_BONE_TRIM)
add_box("PlayerBorderL",   (-6.25, 0.025, 2.5), (0.18, 0.05, 5.4), MAT_BONE_TRIM)
add_box("PlayerBorderR",   ( 8.65, 0.025, 2.5), (0.18, 0.05, 5.4), MAT_BONE_TRIM)
add_box("DividerCrimson",  (1.2, 0.025, -0.25), (14.6, 0.05, 0.16), MAT_CRIMSON)

# Player combat plinth at (-2.4, 0.0, 2.6)
add_box("PlayerPad", (-2.4, 0.01, 2.6), (2.7, 0.04, 2.7), MAT_OBSIDIAN_DEEP, bevel=0.02)
add_box("PlayerPadEdgeF", (-2.4, 0.035, 3.92), (2.75, 0.03, 0.08), MAT_BRASS)
add_box("PlayerPadEdgeB", (-2.4, 0.035, 1.28), (2.75, 0.03, 0.08), MAT_BRASS)

# ==============================================================================
# LAYER 3: STEPPED ENEMY TERRACE (Y = +0.55) & UPPER BOSS ALTAR (Y = +1.15)
# ==============================================================================
add_box("Step1", (1.2, 0.09, -0.75), (14.0, 0.18, 0.56), MAT_SLATE_STONE, bevel=0.025)
add_box("Step2", (1.2, 0.27, -1.25), (14.0, 0.18, 0.56), MAT_SLATE_STONE, bevel=0.025)
add_box("Step3", (1.2, 0.46, -1.75), (14.0, 0.18, 0.56), MAT_SLATE_TILE, bevel=0.025)

# Mid-Tier Enemy Terrace (top surface Y = +0.55)
add_box("MidTerraceBase", (1.2, -0.15, -2.95), (15.6, 1.38, 2.8), MAT_OBSIDIAN_MID, bevel=0.06)
for ix in range(-3, 5):
    tx = ix * 1.85 + 0.25
    add_box(f"MidTile_{ix}", (tx, 0.525, -2.85), (1.72, 0.07, 2.15), MAT_SLATE_TILE if ix % 2 == 0 else MAT_SLATE_STONE, bevel=0.02)
add_box("MidTerraceEdge", (1.2, 0.565, -1.70), (14.4, 0.045, 0.14), MAT_BONE_TRIM)

# Flanking Braziers along the Mid Terrace!
add_shrine_brazier("BrazierMidL", -5.2, 0.55, -2.2)
add_shrine_brazier("BrazierMidR",  7.6, 0.55, -2.2)

# Grounded Side Wing Walls with recessed crimson slit
for side_x in [-6.8, 9.2]:
    add_box(f"WingWall_{side_x}", (side_x, 0.9, -2.8), (1.4, 4.4, 5.2), MAT_OBSIDIAN_DEEP, bevel=0.06)
    add_box(f"WingCap_{side_x}",  (side_x, 3.15, -2.8), (1.6, 0.18, 5.4), MAT_BONE_TRIM)
    add_box(f"WingSlit_{side_x}", (side_x, 1.7, -2.8), (1.44, 0.14, 3.8), MAT_CRIMSON)

# Steps up to Upper Boss Altar (Y = +0.55 -> +1.15)
add_box("BossStep1", (2.2, 0.68, -3.78), (8.6, 0.20, 0.50), MAT_SLATE_STONE, bevel=0.025)
add_box("BossStep2", (2.2, 0.88, -4.22), (8.6, 0.20, 0.50), MAT_SLATE_TILE, bevel=0.025)

# Upper Boss Altar Dais (wide enough to fully anchor both twin columns — zero floating!)
add_box("BossAltarBase", (2.2, -0.35, -5.65), (12.8, 2.98, 3.2), MAT_OBSIDIAN_DEEP, bevel=0.07)
add_box("BossAltarTop",  (2.2, 1.12, -5.60), (9.2, 0.08, 2.5), MAT_SLATE_TILE, bevel=0.02)
add_box("BossAltarRim",  (2.2, 1.165, -4.32), (9.4, 0.045, 0.14), MAT_CRIMSON)
add_box("BossAltarBack", (2.2, 1.165, -6.82), (9.4, 0.045, 0.14), MAT_BONE_TRIM)

# Twin Grounded Shrine Columns firmly planted on BossAltarBase
for col_x in [-3.1, 7.5]:
    add_box(f"AltarColPlinth_{col_x}", (col_x, 1.32, -5.5), (1.85, 0.42, 1.85), MAT_SLATE_STONE, bevel=0.04)
    add_tapered_pillar(f"AltarCol_{col_x}", (col_x, 1.50, -5.5), 1.32, 0.92, 6.2, MAT_OBSIDIAN_MID)
    add_box(f"AltarColRing1_{col_x}", (col_x, 3.9, -5.5), (1.32, 0.16, 1.32), MAT_BONE_TRIM)
    add_box(f"AltarColRing2_{col_x}", (col_x, 6.6, -5.5), (1.16, 0.18, 1.16), MAT_CRIMSON)

# Upper Altar Braziers framing the Boss throne
add_shrine_brazier("BrazierBossL", -1.4, 1.15, -4.7)
add_shrine_brazier("BrazierBossR",  5.8, 1.15, -4.7)

# ==============================================================================
# LAYER 4: GRAND BRUTALIST TORII SHRINE GATE (Framed right inside camera view!)
# ==============================================================================
# Main Shrine Gate at Z = -9.6, lintel at Y = 6.9 so the entire monumental arch reads in-frame!
add_tapered_pillar("GatePillarL", (-4.4, -2.5, -9.6), 1.9, 1.35, 9.8, MAT_OBSIDIAN_DEEP)
add_tapered_pillar("GatePillarR", ( 8.8, -2.5, -9.6), 1.9, 1.35, 9.8, MAT_OBSIDIAN_DEEP)
add_box("GateLintelMain", (2.2, 6.95, -9.6), (17.6, 0.95, 1.7), MAT_OBSIDIAN_MID, bevel=0.08)
add_box("GateLintelCap",  (2.2, 7.52, -9.6), (18.2, 0.22, 1.85), MAT_BONE_TRIM)
add_box("GateLintelSub",  (2.2, 5.25, -9.6), (14.4, 0.56, 1.15), MAT_SLATE_STONE, bevel=0.05)
# Central Crimson Shrine Plaque suspended between the two lintels
add_box("GatePlaqueFrame", (2.2, 6.08, -9.45), (1.55, 1.45, 0.45), MAT_OBSIDIAN_DEEP, bevel=0.04)
add_box("GatePlaqueCore",  (2.2, 6.08, -9.28), (1.05, 1.05, 0.22), MAT_CRIMSON)
add_box("GatePlaqueBrass", (2.2, 6.08, -9.16), (0.42, 0.42, 0.12), MAT_BRASS, rot=(0.0, math.radians(45), 0.0))

# Distant second horizon sanctuary gate & canyon monoliths (Z = -17 to -24)
add_tapered_pillar("FarGateL", (-9.5, -3.5, -17.5), 2.8, 1.9, 15.5, MAT_OBSIDIAN_DEEP)
add_tapered_pillar("FarGateR", (13.9, -3.5, -17.5), 2.8, 1.9, 15.5, MAT_OBSIDIAN_DEEP)
add_box("FarLintel", (2.2, 11.2, -17.5), (28.0, 1.4, 2.0), MAT_OBSIDIAN_DEEP)

for name, x, z, w, h in [
    ("SpireL1", -14.5, -8.5, 3.0, 12.0),
    ("SpireL2", -18.0, -15.5, 3.8, 18.0),
    ("SpireR1",  17.5, -7.5, 3.2, 13.5),
    ("SpireR2",  21.5, -15.0, 4.0, 19.0),
    ("SpireBack", 2.2, -25.0, 5.2, 22.0),
]:
    add_tapered_pillar(name, (x, -3.6, z), w, w * 0.62, h, MAT_OBSIDIAN_DEEP)

# ==============================================================================
# EXPORT OBJ + MTL
# ==============================================================================
bpy.ops.object.select_all(action='DESELECT')
for o in arena_objs:
    o.select_set(True)

obj_path = os.path.join(MODELS_DIR, "arena.obj")
bpy.ops.wm.obj_export(
    filepath=obj_path,
    export_selected_objects=True,
    export_triangulated_mesh=True,
    export_normals=True,
    export_materials=True,
    forward_axis='NEGATIVE_Z',
    up_axis='Y',
)

# ==============================================================================
# STUDIO PREVIEW RENDER (Self-Check Gate!)
# ==============================================================================
scene = bpy.context.scene
scene.render.engine = 'BLENDER_EEVEE'
scene.render.resolution_x = 1280
scene.render.resolution_y = 720
scene.render.filepath = os.path.join(SHOTS_DIR, "arena_preview.png")

world = bpy.data.worlds.new("ShrineWorld")
scene.world = world
world.use_nodes = True
bg = world.node_tree.nodes.get("Background")
if bg:
    bg.inputs["Color"].default_value = (0.032, 0.035, 0.046, 1.0)
    bg.inputs["Strength"].default_value = 0.7

def add_light(name, ltype, loc, rot, energy, color):
    ldata = bpy.data.lights.new(name=name, type=ltype)
    ldata.energy = energy
    ldata.color = color
    lobj = bpy.data.objects.new(name=name, object_data=ldata)
    bpy.context.collection.objects.link(lobj)
    lobj.location = (loc[0], -loc[2], loc[1])
    lobj.rotation_euler = rot
    return lobj

add_light("KeySun", 'SUN', (6.0, 14.0, 8.0), (math.radians(46), math.radians(16), math.radians(34)), 3.0, (1.0, 0.90, 0.76))
add_light("RimSun", 'SUN', (-8.0, 10.0, -10.0), (math.radians(58), math.radians(-22), math.radians(-142)), 1.4, (0.58, 0.70, 0.92))
add_light("BrazierLightL", 'POINT', (-5.2, 2.2, -2.2), (0, 0, 0), 90.0, (1.0, 0.50, 0.16))
add_light("BrazierLightR", 'POINT', ( 7.6, 2.2, -2.2), (0, 0, 0), 90.0, (1.0, 0.50, 0.16))

cam_data = bpy.data.cameras.new("PreviewCam")
cam_data.lens = 28.0
cam_obj = bpy.data.objects.new("PreviewCam", cam_data)
bpy.context.collection.objects.link(cam_obj)
# Game (-5.6, 4.1, 8.2) -> Blender (-5.6, -8.2, 4.1)
cam_obj.location = Vector((-5.6, -8.2, 4.1))
target_b = Vector((1.6, 3.8, 2.4))  # Game (1.6, 2.4, -3.8)
direction = target_b - cam_obj.location
cam_obj.rotation_euler = direction.to_track_quat('-Z', 'Y').to_euler()
scene.camera = cam_obj

bpy.ops.render.render(write_still=True)

with open(os.path.join(SHOTS_DIR, "arena_done.txt"), "w") as f:
    f.write(f"OK objs={len(arena_objs)} path={obj_path}\n")
