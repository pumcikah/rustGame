"""
Shrine Nocturne - Open Colosseum PvP Arena (Blender 5.3.0)
Builds an uncluttered, wide-open brutalist obsidian-and-bone PS2 low-poly Colosseum
for 1v1 active-relay Local PvP duels.

Design constraints (Taste Skill):
- Strictly ZERO violet/lavender. Obsidian stone, warm travertine bone, brushed brass,
  and restrained crimson accents.
- Open, readable circular fighting floor (Y = 0.0, radius 9.8) with zero foreground
  obstructions so camera sweeps and spell VFX never clip!
- Stepped circular amphitheater wall & minimalist monolith arches in the far ring
  (radius 11.5 .. 20.0) framing the looming Blood-Gold Eclipse.
"""

import math
import os
import bpy
import bmesh
from mathutils import Matrix, Vector

OUT_DIR = r"C:\Users\pumog\.gemini\antigravity\scratch\persona_pokemon_rpg\assets\models"
SHOT_DIR = r"C:\Users\pumog\.gemini\antigravity\scratch\persona_pokemon_rpg\shots\blender"
os.makedirs(OUT_DIR, exist_ok=True)
os.makedirs(SHOT_DIR, exist_ok=True)


def clear_scene():
    bpy.ops.wm.read_factory_settings(use_empty=True)


def make_mat(name, kd, ke=(0.0, 0.0, 0.0), rough=0.72, metal=0.12):
    m = bpy.data.materials.new(name=name)
    m.use_nodes = True
    bsdf = m.node_tree.nodes.get("Principled BSDF")
    bsdf.inputs["Base Color"].default_value = (kd[0], kd[1], kd[2], 1.0)
    bsdf.inputs["Roughness"].default_value = rough
    bsdf.inputs["Metallic"].default_value = metal
    if any(c > 0.001 for c in ke):
        bsdf.inputs["Emission Color"].default_value = (ke[0], ke[1], ke[2], 1.0)
        bsdf.inputs["Emission Strength"].default_value = 1.4
    return m


def add_cylinder_ring(bm, r_inner, r_outer, z_bot, z_top, segs, mat_idx):
    """Adds a clean low-poly hollow cylinder/tier ring (Blender Z-up)."""
    ring_bi = []
    ring_bo = []
    ring_ti = []
    ring_to = []
    for i in range(segs):
        a = (i / segs) * math.tau
        ca, sa = math.cos(a), math.sin(a)
        ring_bi.append(bm.verts.new((ca * r_inner, sa * r_inner, z_bot)))
        ring_bo.append(bm.verts.new((ca * r_outer, sa * r_outer, z_bot)))
        ring_ti.append(bm.verts.new((ca * r_inner, sa * r_inner, z_top)))
        ring_to.append(bm.verts.new((ca * r_outer, sa * r_outer, z_top)))

    for i in range(segs):
        j = (i + 1) % segs
        # Top face
        f = bm.faces.new((ring_ti[i], ring_to[i], ring_to[j], ring_ti[j]))
        f.material_index = mat_idx
        # Inner vertical face (facing center)
        f = bm.faces.new((ring_bi[i], ring_bi[j], ring_ti[j], ring_ti[i]))
        f.material_index = mat_idx
        # Outer vertical face
        f = bm.faces.new((ring_bo[i], ring_to[i], ring_to[j], ring_bo[j]))
        f.material_index = mat_idx


def add_solid_disc(bm, radius, z_bot, z_top, segs, mat_idx):
    c_top = bm.verts.new((0.0, 0.0, z_top))
    ring_b = []
    ring_t = []
    for i in range(segs):
        a = (i / segs) * math.tau
        ca, sa = math.cos(a), math.sin(a)
        ring_b.append(bm.verts.new((ca * radius, sa * radius, z_bot)))
        ring_t.append(bm.verts.new((ca * radius, sa * radius, z_top)))

    for i in range(segs):
        j = (i + 1) % segs
        f = bm.faces.new((c_top, ring_t[i], ring_t[j]))
        f.material_index = mat_idx
        f = bm.faces.new((ring_b[i], ring_b[j], ring_t[j], ring_t[i]))
        f.material_index = mat_idx


def add_box(bm, center, size, rot_z, mat_idx):
    m = (
        Matrix.Translation(Vector(center))
        @ Matrix.Rotation(rot_z, 4, "Z")
        @ Matrix.Diagonal((size[0], size[1], size[2], 1.0))
    )
    res = bmesh.ops.create_cube(bm, size=1.0, matrix=m)
    verts = set(res["verts"])
    for f in bm.faces:
        if all(v in verts for v in f.verts):
            f.material_index = mat_idx


def build_colosseum():
    clear_scene()

    # Materials (mapped by name in obj_loader.rs -> PS2 textures!)
    mat_obsidian = make_mat("ObsidianStone", (0.145, 0.155, 0.185), rough=0.82)
    mat_slate = make_mat("SlateTile", (0.285, 0.295, 0.335), rough=0.76)
    mat_bone = make_mat("BoneTrim", (0.780, 0.745, 0.670), rough=0.68)
    mat_crimson = make_mat("CrimsonLacquer", (0.760, 0.125, 0.180), rough=0.42, metal=0.18)
    mat_brass = make_mat("BrassTrim", (0.860, 0.690, 0.240), rough=0.36, metal=0.72)
    mat_ember = make_mat("EmberGlow", (1.0, 0.56, 0.16), ke=(1.0, 0.52, 0.12), rough=0.2)

    mats = [mat_obsidian, mat_slate, mat_bone, mat_crimson, mat_brass, mat_ember]

    mesh = bpy.data.meshes.new("OpenColosseumMesh")
    obj = bpy.data.objects.new("OpenColosseum", mesh)
    bpy.context.collection.objects.link(obj)
    for m in mats:
        obj.data.materials.append(m)

    bm = bmesh.new()

    # 1. Wide-Open Circular Dueling Floor (Blender Z = 0.0 -> Game Y = 0.0)
    # Center sand/slate octagon-smooth arena (radius 9.8m)
    add_solid_disc(bm, 9.8, -0.9, 0.0, 32, 1)  # SlateTile main arena floor

    # Subtle inlaid bone & crimson battle ring markers (flush 0.018m above floor)
    add_cylinder_ring(bm, 7.6, 8.05, 0.0, 0.022, 32, 2)   # Outer Bone border ring
    add_cylinder_ring(bm, 4.35, 4.55, 0.0, 0.024, 32, 3)  # Inner Crimson dueling ring
    add_cylinder_ring(bm, 1.35, 1.52, 0.0, 0.026, 24, 4)  # Center Brass Clash Ring

    # 2 clean cross-axis stone inlay strips dividing P1 & P2 halves
    for k in range(2):
        ang = k * math.pi * 0.5 + math.pi * 0.25
        add_box(bm, (0.0, 0.0, 0.011), (15.4, 0.24, 0.022), ang, 2)

    # Outer dark obsidian apron ring around the fighting pit
    add_cylinder_ring(bm, 9.8, 12.2, -0.9, 0.32, 32, 0)
    # Crisp crimson/bone parapet lip around the fighting ring
    add_cylinder_ring(bm, 9.75, 10.10, 0.32, 0.58, 32, 2)
    add_cylinder_ring(bm, 10.10, 10.30, 0.32, 0.46, 32, 3)

    # 2. Clean Stepped Brutalist Amphitheater Tiers (uncluttered rising backdrop)
    # Only build full high tiers on the far 260-degree semicircle (so camera side stays 100% open!)
    # Wait: a low continuous 3-step ring all around looks complete from EVERY orbit angle,
    # while tall monumental arches only rise on the far hemisphere (Blender +Y = Game -Z)!
    tier_specs = [
        (12.2, 14.0, 0.32, 0.95, 0),
        (14.0, 15.8, 0.95, 1.65, 1),
        (15.8, 17.6, 1.65, 2.35, 0),
    ]
    for ri, ro, zb, zt, mi in tier_specs:
        add_cylinder_ring(bm, ri, ro, zb, zt, 32, mi)
        # Thin bone trim ledge on each tier edge
        add_cylinder_ring(bm, ri, ri + 0.26, zt, zt + 0.14, 32, 2)

    # 3. Monumental Colosseum Arched Pillars around the back/sides (open to sky!)
    pillar_angles = [math.radians(a) for a in (-10, 15, 40, 65, 115, 140, 165, 190)]
    r_pil = 16.4
    for idx, ang in enumerate(pillar_angles):
        px = math.cos(ang) * r_pil
        py = math.sin(ang) * r_pil
        # Main obsidian monolith column rising cleanly from top tier into the night sky
        add_box(bm, (px, py, 4.6), (1.25, 1.45, 5.2), ang, 0)
        # Bone capital & crimson stripe
        add_box(bm, (px, py, 7.25), (1.58, 1.78, 0.38), ang, 2)
        add_box(bm, (px, py, 4.5), (1.38, 1.58, 0.26), ang, 3)
        # Connect adjacent pillars on left/right wings with open-sky lintels, leaving central sky open for Eclipse!
        if idx + 1 < len(pillar_angles):
            a_next = pillar_angles[idx + 1]
            mid_deg = math.degrees(0.5 * (ang + a_next))
            if 66.0 < mid_deg < 114.0:
                # Wide ceremonial brass horizon crest framing the Blood-Gold Eclipse!
                mx = math.cos(math.radians(mid_deg)) * r_pil
                my = math.sin(math.radians(mid_deg)) * r_pil
                add_box(bm, (mx, my, 2.65), (0.85, 13.0, 0.38), math.radians(mid_deg), 4)
            else:
                mx = math.cos(math.radians(mid_deg)) * r_pil
                my = math.sin(math.radians(mid_deg)) * r_pil
                chord = 2.0 * r_pil * math.sin(0.5 * (a_next - ang))
                add_box(bm, (mx, my, 6.85), (1.15, chord + 0.5, 0.85), math.radians(mid_deg), 0)
                add_box(bm, (mx, my, 7.36), (1.42, chord + 0.7, 0.24), math.radians(mid_deg), 2)

    # 4. Four Sculpted Colosseum Corner Braziers on the inner parapet ring (radius 9.9m)
    # Matching game positions:
    # Blender (x, y, z) -> Game (x, z, -y)
    # Let's place at angles 38°, 142°, -25°, 205° -> clear of camera and fighters!
    brazier_angles = [math.radians(a) for a in (38, 142, -22, 202)]
    brazier_game_coords = []
    for ang in brazier_angles:
        bx = math.cos(ang) * 9.95
        by = math.sin(ang) * 9.95
        # Pedestal column
        add_box(bm, (bx, by, 1.05), (0.92, 0.92, 1.35), ang, 0)
        add_box(bm, (bx, by, 1.72), (1.14, 1.14, 0.22), ang, 2)
        # Flared brass fire bowl
        add_box(bm, (bx, by, 1.98), (0.90, 0.90, 0.34), ang + math.pi * 0.25, 4)
        # Glowing ember bed
        add_box(bm, (bx, by, 2.18), (0.62, 0.62, 0.16), ang, 5)
        # Game coordinates: (x, z_height, -y)
        brazier_game_coords.append((round(bx, 2), 2.35, round(-by, 2)))

    # 5. Deep abyssal surround skirt outside the colosseum
    add_cylinder_ring(bm, 19.2, 36.0, -3.5, -1.8, 24, 0)

    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(mesh)
    bm.free()

    # Export .obj + .mtl (Y-up, -Z forward matches arena.obj!)
    obj_path = os.path.join(OUT_DIR, "colosseum.obj")
    bpy.ops.wm.obj_export(
        filepath=obj_path,
        export_selected_objects=False,
        export_materials=True,
        export_normals=True,
        export_uv=False,
        forward_axis="NEGATIVE_Z",
        up_axis="Y",
    )

    # Render quick Blender studio preview shot for visual verification!
    scene = bpy.context.scene
    scene.render.engine = "BLENDER_EEVEE"
    scene.render.resolution_x = 1280
    scene.render.resolution_y = 720

    world = bpy.data.worlds.new("ColosseumPreviewWorld")
    scene.world = world
    world.use_nodes = True
    bg = world.node_tree.nodes.get("Background")
    bg.inputs["Color"].default_value = (0.045, 0.052, 0.075, 1.0)
    bg.inputs["Strength"].default_value = 0.9

    # Camera matching in-game open sky vantage
    cam_data = bpy.data.cameras.new("Cam")
    cam_obj = bpy.data.objects.new("Cam", cam_data)
    bpy.context.collection.objects.link(cam_obj)
    cam_obj.location = Vector((-6.2, -8.5, 3.6))
    direction = Vector((0.6, 5.5, 2.4)) - cam_obj.location
    cam_obj.rotation_euler = direction.to_track_quat("-Z", "Y").to_euler()
    scene.camera = cam_obj

    # Key light + cool rim
    sun_d = bpy.data.lights.new("Key", type="SUN")
    sun_d.energy = 3.2
    sun_d.color = (1.0, 0.88, 0.72)
    sun_o = bpy.data.objects.new("Key", sun_d)
    bpy.context.collection.objects.link(sun_o)
    sun_o.rotation_euler = (math.radians(48), 0.0, math.radians(-35))

    rim_d = bpy.data.lights.new("Rim", type="SUN")
    rim_d.energy = 1.6
    rim_d.color = (0.65, 0.82, 1.0)
    rim_o = bpy.data.objects.new("Rim", rim_d)
    bpy.context.collection.objects.link(rim_o)
    rim_o.rotation_euler = (math.radians(55), 0.0, math.radians(145))

    shot_path = os.path.join(SHOT_DIR, "colosseum_check.png")
    scene.render.filepath = shot_path
    bpy.ops.render.render(write_still=True)

    done_path = os.path.join(SHOT_DIR, "colosseum_done.txt")
    with open(done_path, "w", encoding="utf-8") as f:
        f.write(f"OK braziers={brazier_game_coords}\n")
    print(f"OK braziers={brazier_game_coords}")


if __name__ == "__main__":
    build_colosseum()
