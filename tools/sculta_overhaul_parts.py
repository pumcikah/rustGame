"""
Shrine Nocturne - Sculta Graphical Overhaul (Modular Vessel Forge Frames & Parts)
RULE: ALWAYS build primitive at origin -> bevel/cut -> rot(...) -> move(x,y,z) LAST!
"""

import os
import subprocess
import sys

PROJECT = r"C:\Users\pumog\.gemini\antigravity\scratch\persona_pokemon_rpg"
SCULTA_EXE = os.path.join(PROJECT, "tools", "sculta", "target", "release", "sculta.exe")
PARTS_DIR = os.path.join(PROJECT, "assets", "models", "parts")
WORK_DIR = os.path.join(PROJECT, "tools", "sculta_work")
SHOT_DIR = os.path.join(PROJECT, "shots", "sculta")

os.makedirs(PARTS_DIR, exist_ok=True)
os.makedirs(WORK_DIR, exist_ok=True)
os.makedirs(SHOT_DIR, exist_ok=True)

MATERIALS = {
    "VesselPrimary":   ((0.78, 0.14, 0.19), (0.0, 0.0, 0.0)),
    "VesselSecondary": ((0.15, 0.16, 0.19), (0.0, 0.0, 0.0)),
    "VesselAccent":    ((0.90, 0.74, 0.25), (0.0, 0.0, 0.0)),
    "EyeGold":         ((1.00, 0.88, 0.30), (1.40, 1.15, 0.35)),
    "EyeCrimson":      ((0.98, 0.22, 0.24), (1.35, 0.22, 0.25)),
    "EyeCyan":         ((0.40, 0.88, 1.00), (0.50, 1.15, 1.35)),
    "SteelBlade":      ((0.76, 0.79, 0.84), (0.0, 0.0, 0.0)),
    "GunmetalDark":    ((0.24, 0.26, 0.30), (0.0, 0.0, 0.0)),
    "EarthStone":      ((0.56, 0.44, 0.28), (0.0, 0.0, 0.0)),
    "GlacierCrystal":  ((0.36, 0.76, 0.96), (0.12, 0.32, 0.48)),
    "JadeFeather":     ((0.22, 0.72, 0.48), (0.0, 0.0, 0.0)),
    "BoneIvory":       ((0.86, 0.82, 0.74), (0.0, 0.0, 0.0)),
    "EmberCore":       ((1.00, 0.46, 0.12), (1.45, 0.58, 0.12)),
    "CrimsonLacquer":  ((0.82, 0.14, 0.20), (0.0, 0.0, 0.0)),
    "BrassGold":       ((0.92, 0.74, 0.26), (0.0, 0.0, 0.0)),
}


def write_mtl(mtl_path, used_mats):
    lines = ["# Shrine Nocturne - Sculta Overhaul MTL\n"]
    for name in sorted(used_mats):
        kd, ke = MATERIALS.get(name, ((0.65, 0.65, 0.68), (0.0, 0.0, 0.0)))
        lines.append(f"newmtl {name}\n")
        lines.append(f"Kd {kd[0]:.4f} {kd[1]:.4f} {kd[2]:.4f}\n")
        lines.append(f"Ke {ke[0]:.4f} {ke[1]:.4f} {ke[2]:.4f}\n")
        lines.append("illum 2\n\n")
    with open(mtl_path, "w", encoding="utf-8") as f:
        f.writelines(lines)


def convert_sculta_obj(raw_obj_path, out_obj_path, out_mtl_path, mtl_basename):
    used_mats = set()
    out_lines = [f"# Shrine Nocturne - Sculta Overhaul (Y-up)\nmtllib {mtl_basename}\n"]
    with open(raw_obj_path, "r", encoding="utf-8") as f:
        for line in f:
            s = line.strip()
            if not s or s.startswith("#"):
                continue
            if s.startswith("o "):
                obj_name = s[2:].strip()
                mat_name = "VesselSecondary"
                if obj_name.startswith("m_"):
                    parts = obj_name.split("_")
                    if len(parts) >= 2 and parts[1] in MATERIALS:
                        mat_name = parts[1]
                used_mats.add(mat_name)
                out_lines.append(f"o {obj_name}\n")
                out_lines.append(f"usemtl {mat_name}\n")
            elif s.startswith("v "):
                toks = s.split()
                x, y, z = float(toks[1]), float(toks[2]), float(toks[3])
                out_lines.append(f"v {x:.5f} {z:.5f} {-y:.5f}\n")
            elif s.startswith("f "):
                out_lines.append(s + "\n")
    with open(out_obj_path, "w", encoding="utf-8") as f:
        f.writelines(out_lines)
    write_mtl(out_mtl_path, used_mats)


def build_asset(name, script_src, out_dir=PARTS_DIR, render_preview=False):
    sc_path = os.path.join(WORK_DIR, f"{name}.sculta")
    raw_obj = os.path.join(WORK_DIR, f"{name}_raw.obj")
    with open(sc_path, "w", encoding="utf-8") as f:
        f.write(script_src.strip() + "\n")

    cmd = [SCULTA_EXE, "eval", "--scene", "--out", raw_obj]
    if render_preview:
        png_path = os.path.join(SHOT_DIR, f"{name}.png")
        cmd += ["--render", png_path, "--view", "quad"]
    cmd.append(sc_path)

    res = subprocess.run(cmd, capture_output=True, text=True)
    if res.returncode != 0:
        print(f"ERROR building {name}:\n{res.stdout}\n{res.stderr}", file=sys.stderr)
        sys.exit(1)

    out_obj = os.path.join(out_dir, f"{name}.obj")
    out_mtl = os.path.join(out_dir, f"{name}.mtl")
    convert_sculta_obj(raw_obj, out_obj, out_mtl, f"{name}.mtl")
    first_line = res.stdout.strip().splitlines()[0] if res.stdout.strip() else "OK"
    print(f"  [SCULTA] {name:28s} -> {first_line}")


ASSETS = {}

ASSETS["frame_knight"] = """
# Dread Paladin Armored Chassis - Chamfered gothic plate, flared pauldrons, visored helm
_boot = box(0.22, 0.36, 0.18, z0=0) | bevel(top_rim, 0.05, segs=1) | move(0, -0.04, 0)
_shin = cone(0.11, 0.135, 0.50, segs=8, z0=0.14)
_knee = box(0.20, 0.22, 0.18) | bevel(all, 0.04, segs=1) | move(0, -0.03, 0.67)
_thigh = cone(0.135, 0.16, 0.44, segs=8, z0=0.68)
_leg_r = _boot | add(_shin) | add(_knee) | add(_thigh) | move(0.22, 0, 0)
m_VesselSecondary_legs = _leg_r | add(_leg_r | mirror(x)) | mat("VesselSecondary", color=(0.15, 0.16, 0.19))

# Armored Waist + Flared Gothic Tassets (rot BEFORE move!)
_pelvis = box(0.56, 0.34, 0.24, z0=1.00) | bevel(all, 0.05, segs=1)
_tasset_r = box(0.16, 0.34, 0.36) | bevel(all, 0.035, segs=1) | rot(0, -14, 0) | move(0.32, 0, 0.94)
_tasset_f = box(0.26, 0.09, 0.34) | bevel(all, 0.025, segs=1) | rot(10, 0, 0) | move(0, -0.19, 0.92)
m_VesselSecondary_waist = _pelvis | add(_tasset_r) | add(_tasset_r | mirror(x)) | mat("VesselSecondary", color=(0.15, 0.16, 0.19))

# Sculpted V-Tapered Beveled Cuirass
_cuirass_core = loft([
  (1.16, [(-0.24,-0.16),(0.24,-0.16),(0.28,0.0),(0.22,0.16),(-0.22,0.16),(-0.28,0.0)]),
  (1.48, [(-0.32,-0.22),(0.32,-0.22),(0.38,0.0),(0.30,0.20),(-0.30,0.20),(-0.38,0.0)]),
  (1.80, [(-0.36,-0.20),(0.36,-0.20),(0.42,0.0),(0.32,0.18),(-0.32,0.18),(-0.42,0.0)]),
  (1.90, [(-0.22,-0.14),(0.22,-0.14),(0.24,0.0),(0.20,0.14),(-0.20,0.14),(-0.24,0.0)])
], segs=12)
_gorget = cyl(0.20, 0.12, segs=8, z0=1.84) | bevel(top_rim, 0.03, segs=1)
m_VesselPrimary_cuirass = _cuirass_core | add(_gorget) | add(_tasset_f) | mat("VesselPrimary", color=(0.78, 0.14, 0.19))

# Sternum Crest & Gold Belt Buckle
_sternum = box(0.18, 0.12, 0.42) | bevel(all, 0.04, segs=1) | move(0, -0.21, 1.54)
_buckle = box(0.20, 0.10, 0.14) | bevel(all, 0.03, segs=1) | move(0, -0.17, 1.13)
m_VesselAccent_trim = _sternum | add(_buckle) | mat("VesselAccent", color=(0.90, 0.74, 0.25))

# Multi-Tiered Swept Gothic Pauldrons (ROTATE AT ORIGIN, THEN MOVE TO SHOULDERS!)
_pauldron_r = box(0.38, 0.42, 0.22) | bevel(all, 0.055, segs=1) | rot(0, 18, 0) | move(0.47, 0, 1.78)
_p_wing_r = box(0.46, 0.14, 0.12) | bevel(all, 0.03, segs=1) | rot(0, -18, 0) | move(0.62, 0, 1.90)
m_VesselPrimary_pauldrons = _pauldron_r | add(_pauldron_r | mirror(x)) | mat("VesselPrimary", color=(0.78, 0.14, 0.19))
m_VesselAccent_pwing = _p_wing_r | add(_p_wing_r | mirror(x)) | mat("VesselAccent", color=(0.90, 0.74, 0.25))

# Articulated Arms & Gauntlets (right fist at weapon socket (0.58, -0.38, 1.12))
_arm_r_up = tube([(0.44, 0.0, 1.72), (0.54, -0.10, 1.38)], r=0.11)
_arm_r_lo = tube([(0.54, -0.10, 1.38), (0.58, -0.36, 1.12)], r=0.10)
_gaunt_r = box(0.18, 0.20, 0.20) | bevel(all, 0.04, segs=1) | move(0.58, -0.36, 1.12)
_arm_l_up = tube([(-0.44, 0.0, 1.72), (-0.54, 0.02, 1.38)], r=0.11)
_arm_l_lo = tube([(-0.54, 0.02, 1.38), (-0.46, -0.22, 1.14)], r=0.10)
_gaunt_l = box(0.18, 0.20, 0.20) | bevel(all, 0.04, segs=1) | move(-0.46, -0.22, 1.14)
m_VesselSecondary_arms = _arm_r_up | add(_arm_r_lo) | add(_gaunt_r) | add(_arm_l_up) | add(_arm_l_lo) | add(_gaunt_l) | mat("VesselSecondary", color=(0.15, 0.16, 0.19))

# Carved Gothic Knight Helm with Recessed Visor Slit & Crest
_helm_raw = loft([
  (1.94, [(-0.15,-0.17),(0.15,-0.17),(0.18,0.0),(0.15,0.18),(-0.15,0.18),(-0.18,0.0)]),
  (2.14, [(-0.18,-0.22),(0.18,-0.22),(0.21,0.0),(0.18,0.20),(-0.18,0.20),(-0.21,0.0)]),
  (2.34, [(-0.14,-0.16),(0.14,-0.16),(0.16,0.0),(0.14,0.16),(-0.14,0.16),(-0.16,0.0)]),
  (2.40, [(-0.06,-0.07),(0.06,-0.07),(0.07,0.0),(0.06,0.07),(-0.06,0.07),(-0.07,0.0)])
], segs=10) | move(0, -0.02, 0)
_visor_cut = box(0.28, 0.18, 0.07, at=(0, -0.20, 2.13))
_helm_crest = box(0.06, 0.34, 0.12) | bevel(all, 0.015, segs=1) | move(0, 0.0, 2.34)
m_VesselSecondary_helm = (_helm_raw | cut(_visor_cut)) | add(_helm_crest) | mat("VesselSecondary", color=(0.15, 0.16, 0.19))

_eye_r = box(0.08, 0.05, 0.045) | rot(0, 0, -10) | move(0.07, -0.18, 2.13)
m_EyeGold_eyes = _eye_r | add(_eye_r | mirror(x)) | mat("EyeGold", color=(1.0, 0.88, 0.30))
"""

ASSETS["frame_golem"] = """
# Brutalist Iron Fortress Colossus - Chamfered monolith chest, recessed ember core, heavy pistons
_foot = box(0.42, 0.50, 0.24, z0=0) | bevel(top_rim, 0.07, segs=1)
_greave = box(0.36, 0.38, 0.72, z0=0.20) | bevel(vertical, 0.08, segs=1)
_leg_r = _foot | add(_greave) | move(0.36, 0, 0)
m_VesselSecondary_legs = _leg_r | add(_leg_r | mirror(x)) | mat("VesselSecondary", color=(0.15, 0.16, 0.19))

_waist = box(0.84, 0.54, 0.28, z0=0.86) | bevel(all, 0.06, segs=1)
_torso_raw = box(1.26, 0.78, 0.96, z0=1.08) | bevel(all, 0.16, segs=1)
_core_recess = cyl(0.24, 0.28, segs=6, axis=y, at=(0, -0.36, 1.54))
m_VesselSecondary_torso = (_torso_raw | cut(_core_recess)) | add(_waist) | mat("VesselSecondary", color=(0.15, 0.16, 0.19))

_chest_frame = pipe(0.29, 0.19, 0.14, segs=6) | rot(90, 0, 0) | move(0, -0.34, 1.54)
_sh_r = box(0.48, 0.56, 0.46, z0=1.68) | bevel(all, 0.10, segs=1) | move(0.76, 0, 0)
m_VesselPrimary_armor = _chest_frame | add(_sh_r) | add(_sh_r | mirror(x)) | mat("VesselPrimary", color=(0.78, 0.14, 0.19))

m_VesselAccent_core = sphere(0.18, segs=8, rings=6, at=(0, -0.34, 1.54)) | mat("VesselAccent", color=(0.90, 0.74, 0.25))

_arm_r_u = box(0.32, 0.34, 0.52, at=(0.82, -0.06, 1.46)) | bevel(all, 0.07, segs=1)
_arm_r_l = box(0.38, 0.42, 0.54, at=(0.86, -0.24, 0.96)) | bevel(all, 0.08, segs=1)
_arm_l_u = box(0.32, 0.34, 0.52, at=(-0.82, -0.04, 1.46)) | bevel(all, 0.07, segs=1)
_arm_l_l = box(0.38, 0.42, 0.54, at=(-0.86, -0.16, 0.96)) | bevel(all, 0.08, segs=1)
m_VesselSecondary_arms = _arm_r_u | add(_arm_r_l) | add(_arm_l_u) | add(_arm_l_l) | mat("VesselSecondary", color=(0.15, 0.16, 0.19))

_head_raw = box(0.48, 0.44, 0.42, z0=1.98) | bevel(all, 0.10, segs=1) | move(0, -0.06, 0)
_vis_cut = box(0.42, 0.18, 0.08, at=(0, -0.26, 2.18))
m_VesselSecondary_head = _head_raw | cut(_vis_cut) | mat("VesselSecondary", color=(0.15, 0.16, 0.19))
m_EyeGold_visor = box(0.30, 0.06, 0.055, at=(0, -0.24, 2.18)) | mat("EyeGold", color=(1.0, 0.88, 0.30))
"""

ASSETS["frame_acolyte"] = """
# Floating Ritual Conduit - Sculpted bell-cloak, carved hooded cowl, twin glowing eyes, sacred stole
_robe = loft([
  (0.14, [(-0.46,-0.40),(0.46,-0.40),(0.50,0.0),(0.46,0.44),(-0.46,0.44),(-0.50,0.0)]),
  (0.76, [(-0.32,-0.28),(0.32,-0.28),(0.35,0.0),(0.32,0.30),(-0.32,0.30),(-0.35,0.0)]),
  (1.36, [(-0.24,-0.20),(0.24,-0.20),(0.28,0.0),(0.24,0.22),(-0.24,0.22),(-0.28,0.0)]),
  (1.66, [(-0.34,-0.24),(0.34,-0.24),(0.38,0.0),(0.32,0.26),(-0.32,0.26),(-0.38,0.0)])
], segs=12)
_sl_r = tube([(0.30, 0.0, 1.54), (0.44, -0.18, 1.32), (0.48, -0.34, 1.18)], r=0.12)
_sl_l = tube([(-0.30, 0.0, 1.54), (-0.42, -0.14, 1.30), (-0.36, -0.28, 1.16)], r=0.12)
m_VesselSecondary_robe = _robe | add(_sl_r) | add(_sl_l) | mat("VesselSecondary", color=(0.15, 0.16, 0.19))

# Sacred Crimson-Gold Ritual Stole & Mantle Collar (ROT BEFORE MOVE!)
_stole = box(0.24, 0.08, 1.24) | bevel(all, 0.02, segs=1) | rot(8, 0, 0) | move(0, -0.31, 0.88)
_mantle = cone(0.46, 0.24, 0.24, segs=10, z0=1.52)
m_VesselPrimary_vestment = _stole | add(_mantle) | mat("VesselPrimary", color=(0.78, 0.14, 0.19))

# Gold Ritual Medallion & Sleeve Cuff Rings (properly placed at wrist sockets!)
_med = cyl(0.11, 0.06, segs=6, axis=y, at=(0, -0.28, 1.44))
_cuff_r = pipe(0.145, 0.10, 0.08, segs=8) | rot(45, 0, 0) | move(0.48, -0.34, 1.18)
_cuff_l = pipe(0.145, 0.10, 0.08, segs=8) | rot(45, 0, 0) | move(-0.36, -0.28, 1.16)
m_VesselAccent_trim = _med | add(_cuff_r) | add(_cuff_l) | mat("VesselAccent", color=(0.90, 0.74, 0.25))

# Deep Pointed Ritual Hood with Boolean-Carved Shadow Void Face
_hood_outer = loft([
  (1.66, [(-0.24,-0.24),(0.24,-0.24),(0.26,0.0),(0.24,0.26),(-0.24,0.26),(-0.26,0.0)]),
  (1.94, [(-0.26,-0.26),(0.26,-0.26),(0.28,0.0),(0.24,0.28),(-0.24,0.28),(-0.28,0.0)]),
  (2.14, [(-0.14,-0.12),(0.14,-0.12),(0.16,0.04),(0.14,0.22),(-0.14,0.22),(-0.16,0.04)]),
  (2.26, [(-0.04,0.10),(0.04,0.10),(0.04,0.24),(-0.04,0.24)])
], segs=10)
_face_hollow = box(0.30, 0.28, 0.28, at=(0, -0.22, 1.88))
m_VesselSecondary_hood = _hood_outer | cut(_face_hollow) | mat("VesselSecondary", color=(0.15, 0.16, 0.19))

_e_r = box(0.065, 0.04, 0.04) | rot(0, 0, -12) | move(0.075, -0.14, 1.88)
m_EyeGold_eyes = _e_r | add(_e_r | mirror(x)) | mat("EyeGold", color=(1.0, 0.88, 0.30))
"""

ASSETS["frame_imp"] = """
# Agile Cinder Fiend Chassis - Digitigrade crouched legs, faceted ribcage, swept cheek-fins
_claw_r = box(0.14, 0.26, 0.09, z0=0) | bevel(all, 0.025, segs=1) | move(0.18, -0.04, 0)
_leg_r_lo = tube([(0.18, 0.0, 0.06), (0.20, 0.14, 0.36)], r=0.065)
_leg_r_hi = tube([(0.20, 0.14, 0.36), (0.16, -0.04, 0.68)], r=0.085)
_leg_r = _claw_r | add(_leg_r_lo) | add(_leg_r_hi)
m_VesselSecondary_legs = _leg_r | add(_leg_r | mirror(x)) | mat("VesselSecondary", color=(0.15, 0.16, 0.19))

_torso = loft([
  (0.56, [(-0.14,-0.12),(0.14,-0.12),(0.16,0.0),(0.13,0.14),(-0.13,0.14),(-0.16,0.0)]),
  (0.92, [(-0.22,-0.18),(0.22,-0.18),(0.25,0.0),(0.20,0.16),(-0.20,0.16),(-0.25,0.0)]),
  (1.20, [(-0.25,-0.18),(0.25,-0.18),(0.28,0.0),(0.22,0.14),(-0.22,0.14),(-0.28,0.0)]),
  (1.30, [(-0.12,-0.10),(0.12,-0.10),(0.13,0.0),(0.11,0.10),(-0.11,0.10),(-0.13,0.0)])
], segs=10)
m_VesselPrimary_torso = _torso | mat("VesselPrimary", color=(0.78, 0.14, 0.19))

_rib = box(0.10, 0.10, 0.36) | bevel(all, 0.03, segs=1) | move(0, -0.18, 0.98)
_sp_r = cone(0.10, 0.02, 0.26, segs=6) | rot(0, 58, 0) | move(0.28, 0, 1.18)
m_VesselAccent_crest = _rib | add(_sp_r) | add(_sp_r | mirror(x)) | mat("VesselAccent", color=(0.90, 0.74, 0.25))

_ar = tube([(0.24, 0.0, 1.14), (0.38, -0.10, 0.94), (0.38, -0.38, 0.74)], r=0.068)
_al = tube([(-0.24, 0.0, 1.14), (-0.38, -0.06, 0.94), (-0.34, -0.26, 0.76)], r=0.068)
m_VesselSecondary_arms = _ar | add(_al) | mat("VesselSecondary", color=(0.15, 0.16, 0.19))

_head = loft([
  (1.26, [(-0.12,-0.16),(0.12,-0.16),(0.14,0.0),(0.12,0.14),(-0.12,0.14),(-0.14,0.0)]),
  (1.44, [(-0.18,-0.24),(0.18,-0.24),(0.20,0.0),(0.16,0.18),(-0.16,0.18),(-0.20,0.0)]),
  (1.62, [(-0.12,-0.12),(0.12,-0.12),(0.14,0.0),(0.12,0.14),(-0.12,0.14),(-0.14,0.0)])
], segs=8) | move(0, -0.12, 0)
_ear_r = cone(0.065, 0.015, 0.34, segs=5) | rot(-18, 65, 18) | move(0.18, -0.04, 1.48)
m_VesselPrimary_head = _head | add(_ear_r) | add(_ear_r | mirror(x)) | mat("VesselPrimary", color=(0.78, 0.14, 0.19))
_eye_r = box(0.075, 0.04, 0.04) | rot(0, 0, -18) | move(0.08, -0.32, 1.44)
m_EyeGold_eyes = _eye_r | add(_eye_r | mirror(x)) | mat("EyeGold", color=(1.0, 0.88, 0.30))
"""

# ==============================================================================
# 4 OVERHAULED MODULAR WEAPONS
# ==============================================================================

ASSETS["part_wpn_greatsword"] = """
_grip = cyl(0.042, 0.42, segs=8, z0=-0.34)
_pommel = sphere(0.08, segs=6, rings=4, at=(0, 0, -0.36))
m_VesselSecondary_hilt = _grip | add(_pommel) | mat("VesselSecondary", color=(0.15, 0.16, 0.19))

_guard_c = box(0.46, 0.11, 0.09) | bevel(all, 0.025, segs=1) | move(0, 0, 0.08)
_guard_w = box(0.18, 0.08, 0.14) | bevel(all, 0.02, segs=1) | rot(0, -28, 0) | move(0.24, 0, 0.15)
m_VesselAccent_guard = _guard_c | add(_guard_w) | add(_guard_w | mirror(x)) | mat("VesselAccent", color=(0.90, 0.74, 0.25))

_blade_body = loft([
  (0.11, [(-0.13,0),(0,-0.045),(0.13,0),(0,0.045)]),
  (1.18, [(-0.15,0),(0,-0.042),(0.15,0),(0,0.042)]),
  (1.52, [(-0.08,0),(0,-0.024),(0.08,0),(0,0.024)]),
  (1.74, [(-0.008,0),(0,-0.005),(0.008,0),(0,0.005)])
], segs=8)
_fuller = box(0.045, 0.14, 0.78, at=(0, 0, 0.62))
m_SteelBlade_blade = _blade_body | cut(_fuller) | mat("SteelBlade", color=(0.76, 0.79, 0.84))
"""

ASSETS["part_wpn_scythe"] = """
_shaft = cyl(0.036, 1.92, segs=8, z0=-0.52)
_butt = cone(0.045, 0.01, 0.18, segs=6, z0=-0.68)
m_VesselSecondary_shaft = _shaft | add(_butt) | mat("VesselSecondary", color=(0.15, 0.16, 0.19))

_collar = cyl(0.075, 0.18, segs=8, z0=1.28) | bevel(all, 0.018, segs=1)
_cspike = cone(0.05, 0.01, 0.28, segs=5) | rot(0, 75, 0) | move(0.14, 0, 1.38)
m_VesselAccent_collar = _collar | add(_cspike) | mat("VesselAccent", color=(0.90, 0.74, 0.25))

_path = bezier([(0.02, 0, 1.38), (-0.42, -0.06, 1.48), (-0.86, -0.10, 1.30), (-1.14, -0.12, 0.88)], segs=14)
_bprof = [(-0.03, -0.14), (0.03, -0.10), (0.01, 0.14), (-0.01, 0.14)]
m_VesselPrimary_blade = sweep(_bprof, _path, scale_end=0.14) | mat("VesselPrimary", color=(0.78, 0.14, 0.19))
"""

ASSETS["part_wpn_earth_maul"] = """
_haft = cyl(0.044, 1.48, segs=8, z0=-0.38)
m_VesselSecondary_haft = _haft | mat("VesselSecondary", color=(0.15, 0.16, 0.19))

_head_raw = cyl(0.28, 0.62, segs=8, axis=x, at=(0, 0, 1.08)) | bevel(all, 0.055, segs=1)
_notch1 = box(0.10, 0.64, 0.10, at=(0, 0, 1.36))
m_EarthStone_head = _head_raw | cut(_notch1) | mat("EarthStone", color=(0.56, 0.44, 0.28))

_band_l = pipe(0.30, 0.22, 0.08, segs=8) | rot(0, 90, 0) | move(-0.16, 0, 1.08)
_band_r = _band_l | mirror(x)
_spike = cone(0.085, 0.015, 0.28, segs=6, z0=1.34)
m_VesselAccent_bands = _band_l | add(_band_r) | add(_spike) | mat("VesselAccent", color=(0.90, 0.74, 0.25))
"""

ASSETS["part_wpn_sanctuary_staff"] = """
_rod = cyl(0.036, 1.66, segs=8, z0=-0.46)
m_VesselSecondary_rod = _rod | mat("VesselSecondary", color=(0.15, 0.16, 0.19))

_ring = cyl(0.075, 0.12, segs=8, z0=1.14) | bevel(all, 0.018, segs=1)
_prong_r = tube([(0.05, 0, 1.20), (0.22, 0, 1.36), (0.24, 0, 1.64), (0.10, 0, 1.82)], r=0.032)
m_VesselAccent_prongs = _ring | add(_prong_r) | add(_prong_r | mirror(x)) | mat("VesselAccent", color=(0.90, 0.74, 0.25))

_crys_u = cone(0.11, 0.015, 0.22, segs=6, z0=1.52)
_crys_d = cone(0.015, 0.11, 0.22, segs=6, z0=1.30)
m_GlacierCrystal_orb = _crys_u | add(_crys_d) | mat("GlacierCrystal", color=(0.36, 0.76, 0.96))
"""

# ==============================================================================
# 4 OVERHAULED MODULAR CROWNS
# ==============================================================================

ASSETS["part_crown_titan_horns"] = """
_h_path = bezier([(0.12, -0.02, 0.0), (0.28, 0.02, 0.14), (0.42, 0.06, 0.42), (0.50, -0.04, 0.74)], segs=12)
_h_prof = [(-0.065,-0.055),(0.065,-0.055),(0.075,0.0),(0.055,0.065),(-0.055,0.065),(-0.075,0.0)]
_horn_r = sweep(_h_prof, _h_path, scale_end=0.15)
m_VesselAccent_horns = _horn_r | add(_horn_r | mirror(x)) | mat("VesselAccent", color=(0.90, 0.74, 0.25))

_brow = box(0.32, 0.14, 0.09) | bevel(all, 0.022, segs=1) | move(0, -0.06, 0.02)
m_VesselPrimary_brow = _brow | mat("VesselPrimary", color=(0.78, 0.14, 0.19))
"""

ASSETS["part_crown_storm_crest"] = """
_center = loft([(0, [(-0.05,-0.03),(0.05,-0.03),(0.05,0.03),(-0.05,0.03)]), (0.56, [(-0.012,-0.01),(0.012,-0.01),(0.012,0.01),(-0.012,0.01)])], segs=6)
_side_r = loft([(0, [(-0.04,-0.025),(0.04,-0.025),(0.04,0.025),(-0.04,0.025)]), (0.46, [(-0.01,-0.008),(0.01,-0.008),(0.01,0.008),(-0.01,0.008)])], segs=6) | rot(0, 32, 0) | move(0.14, 0, -0.02)
_band = pipe(0.21, 0.17, 0.07, segs=8, z0=-0.04)
m_VesselAccent_crest = _center | add(_side_r) | add(_side_r | mirror(x)) | add(_band) | mat("VesselAccent", color=(0.90, 0.74, 0.25))
"""

ASSETS["part_crown_glacier_diadem"] = """
_band = pipe(0.20, 0.16, 0.07, segs=8, z0=-0.03)
m_VesselSecondary_band = _band | mat("VesselSecondary", color=(0.15, 0.16, 0.19))

_c0 = cone(0.065, 0.01, 0.48, segs=5, z0=0.0)
_c1 = cone(0.055, 0.01, 0.58, segs=5) | rot(0, 22, 0) | move(0.14, 0, 0.26)
_c2 = cone(0.042, 0.01, 0.36, segs=5) | rot(0, 44, 0) | move(0.24, 0.04, 0.12)
m_GlacierCrystal_spires = _c0 | add(_c1) | add(_c1 | mirror(x)) | add(_c2) | add(_c2 | mirror(x)) | mat("GlacierCrystal", color=(0.36, 0.76, 0.96))
"""

ASSETS["part_crown_bone_halo"] = """
_ring = torus(0.46, 0.042, segs=18, rings=6) | rot(90, 0, 0) | move(0, 0.14, 0.18)
_sp0 = cone(0.038, 0.008, 0.22, segs=5) | move(0, 0.14, 0.72)
_sp1 = cone(0.032, 0.008, 0.18, segs=5) | rot(0, 45, 0) | move(0.38, 0.14, 0.56)
_sp2 = cone(0.030, 0.008, 0.16, segs=5) | rot(0, 82, 0) | move(0.52, 0.14, 0.24)
m_BoneIvory_halo = _ring | add(_sp0) | add(_sp1) | add(_sp1 | mirror(x)) | add(_sp2) | add(_sp2 | mirror(x)) | mat("BoneIvory", color=(0.86, 0.82, 0.74))
"""

# ==============================================================================
# 4 OVERHAULED MODULAR TAILS (ALL rot BEFORE move!)
# ==============================================================================

ASSETS["part_tail_tectonic"] = """
_tpath = bezier([(0, 0, 0), (0.08, 0.45, -0.14), (0.34, 0.88, 0.04), (0.58, 1.16, 0.36)], segs=14)
_tprof = [(-0.11,-0.09),(0.11,-0.09),(0.13,0.0),(0.09,0.11),(-0.09,0.11),(-0.13,0.0)]
_body = sweep(_tprof, _tpath, scale_end=0.65)
_club = box(0.32, 0.34, 0.30) | bevel(all, 0.07, segs=1) | rot(18, 0, -24) | move(0.58, 1.16, 0.36)
m_EarthStone_tail = _body | add(_club) | mat("EarthStone", color=(0.56, 0.44, 0.28))

_plate1 = cone(0.075, 0.015, 0.22, segs=5) | rot(-20, 0, 0) | move(0.14, 0.52, -0.02)
_plate2 = cone(0.080, 0.015, 0.24, segs=5) | rot(-25, 15, 0) | move(0.36, 0.88, 0.14)
_tipsp  = cone(0.085, 0.015, 0.30, segs=5) | rot(-40, 28, 0) | move(0.68, 1.26, 0.50)
m_VesselAccent_spikes = _plate1 | add(_plate2) | add(_tipsp) | mat("VesselAccent", color=(0.90, 0.74, 0.25))
"""

ASSETS["part_tail_seismic_spikes"] = """
_s1 = bezier([(0.06, 0, 0), (0.26, 0.42, -0.05), (0.52, 0.78, 0.24)], segs=10)
_p1 = [(-0.08,-0.06),(0.08,-0.06),(0.0,0.12)]
_b1 = sweep(_p1, _s1, scale_end=0.22)
m_EarthStone_blades = _b1 | add(_b1 | mirror(x)) | mat("EarthStone", color=(0.56, 0.44, 0.28))

_c1 = cone(0.07, 0.01, 0.34, segs=5) | rot(-30, 22, 0) | move(0.32, 0.52, 0.12)
m_VesselAccent_ribs = _c1 | add(_c1 | mirror(x)) | mat("VesselAccent", color=(0.90, 0.74, 0.25))
"""

ASSETS["part_tail_volt_whip"] = """
_wpath = bezier([(0, 0, 0), (-0.22, 0.42, 0.06), (0.34, 0.76, 0.32), (-0.16, 1.06, 0.66)], segs=16)
m_VesselSecondary_whip = tube(_wpath, r=0.045) | mat("VesselSecondary", color=(0.15, 0.16, 0.19))

_n1 = sphere(0.085, segs=6, rings=4, at=(-0.18, 0.40, 0.08))
_n2 = sphere(0.085, segs=6, rings=4, at=(0.30, 0.76, 0.32))
_bolt = cone(0.07, 0.01, 0.36, segs=4) | rot(-25, -18, 0) | move(-0.16, 1.12, 0.74)
m_EyeGold_nodes = _n1 | add(_n2) | add(_bolt) | mat("EyeGold", color=(1.0, 0.88, 0.30))
"""

ASSETS["part_tail_leech_vine"] = """
_vpath = bezier([(0, 0, 0), (0.24, 0.40, -0.06), (0.50, 0.74, 0.28), (0.28, 1.02, 0.58)], segs=14)
_vprof = [(-0.07,-0.06),(0.07,-0.06),(0.08,0.0),(0.06,0.07),(-0.06,0.07),(-0.08,0.0)]
_vine = sweep(_vprof, _vpath, scale_end=0.28)
_leaf = box(0.24, 0.05, 0.32) | bevel(all, 0.02, segs=1) | rot(-30, 15, 0) | move(0.28, 1.04, 0.64)
m_JadeFeather_vine = _vine | add(_leaf) | mat("JadeFeather", color=(0.22, 0.72, 0.48))

_th1 = cone(0.045, 0.008, 0.18, segs=4) | rot(-20, 35, 0) | move(0.26, 0.44, 0.04)
_th2 = cone(0.045, 0.008, 0.18, segs=4) | rot(-15, 45, 0) | move(0.48, 0.74, 0.32)
m_VesselPrimary_thorns = _th1 | add(_th2) | mat("VesselPrimary", color=(0.78, 0.14, 0.19))
"""

# ==============================================================================
# 4 OVERHAULED MODULAR BACK ATTACHMENTS
# ==============================================================================

ASSETS["part_back_gale_wings"] = """
_arm_r = bezier([(0.06, 0.02, 0.0), (0.58, 0.18, 0.36), (1.28, 0.34, 0.46), (1.76, 0.42, 0.18)], segs=12)
_prof = [(-0.05,-0.14),(0.05,-0.10),(0.03,0.18),(-0.03,0.18)]
_wing_top_r = sweep(_prof, _arm_r, scale_end=0.22)
_arm_m = bezier([(0.06, 0.04, -0.14), (0.52, 0.22, 0.04), (1.12, 0.38, 0.02), (1.46, 0.46, -0.22)], segs=10)
_wing_mid_r = sweep(_prof, _arm_m, scale_end=0.20)
m_JadeFeather_wings = _wing_top_r | add(_wing_top_r | mirror(x)) | add(_wing_mid_r) | add(_wing_mid_r | mirror(x)) | mat("JadeFeather", color=(0.22, 0.72, 0.48))

_arm_b = bezier([(0.06, 0.06, -0.28), (0.44, 0.24, -0.24), (0.94, 0.40, -0.44)], segs=8)
_bprof = [(-0.04,-0.11),(0.04,-0.08),(0.02,0.13),(-0.02,0.13)]
_wing_bot_r = sweep(_bprof, _arm_b, scale_end=0.18)
m_BoneIvory_under = _wing_bot_r | add(_wing_bot_r | mirror(x)) | mat("BoneIvory", color=(0.86, 0.82, 0.74))

_pack = box(0.32, 0.18, 0.38, at=(0, 0.08, -0.06)) | bevel(all, 0.045, segs=1)
m_VesselAccent_harness = _pack | mat("VesselAccent", color=(0.90, 0.74, 0.25))
"""

ASSETS["part_back_volcanic_spines"] = """
_rack = box(0.46, 0.24, 0.50, at=(0, 0.12, -0.06)) | bevel(all, 0.055, segs=1)
m_VesselSecondary_rack = _rack | mat("VesselSecondary", color=(0.15, 0.16, 0.19))

_sp1 = cone(0.10, 0.015, 0.92, segs=5) | rot(-18, 26, 0) | move(0.28, 0.20, 0.38)
_sp2 = cone(0.085, 0.015, 0.72, segs=5) | rot(-24, 52, 0) | move(0.42, 0.24, 0.16)
_sp0 = cone(0.11, 0.018, 1.02, segs=5) | rot(-14, 0, 0) | move(0, 0.24, 0.46)
m_EmberCore_spines = _sp0 | add(_sp1) | add(_sp1 | mirror(x)) | add(_sp2) | add(_sp2 | mirror(x)) | mat("EmberCore", color=(1.0, 0.46, 0.12))
"""

ASSETS["part_back_glacier_fins"] = """
_f1 = loft([(0, [(-0.07,-0.04),(0.07,-0.04),(0.09,0),(0.06,0.05),(-0.06,0.05),(-0.09,0)]), (0.96, [(-0.012,-0.008),(0.012,-0.008),(0.015,0),(0.01,0.01),(-0.01,0.01),(-0.015,0)])], segs=6) | rot(-16, 30, 0) | move(0.24, 0.16, 0.02)
_f2 = loft([(0, [(-0.06,-0.035),(0.06,-0.035),(0.08,0),(0.05,0.04),(-0.05,0.04),(-0.08,0)]), (0.76, [(-0.01,-0.008),(0.01,-0.008),(0.012,0),(0.01,0.008),(-0.01,0.008),(-0.012,0)])], segs=6) | rot(-20, 58, 0) | move(0.30, 0.18, -0.14)
m_GlacierCrystal_fins = _f1 | add(_f1 | mirror(x)) | add(_f2) | add(_f2 | mirror(x)) | mat("GlacierCrystal", color=(0.36, 0.76, 0.96))

_core = box(0.28, 0.16, 0.34, at=(0, 0.10, -0.06)) | bevel(all, 0.04, segs=1)
m_VesselSecondary_mount = _core | mat("VesselSecondary", color=(0.15, 0.16, 0.19))
"""

ASSETS["part_back_eclipse_cloak"] = """
_cloak = loft([
  (0.06,  [(-0.34, 0.02), (0.34, 0.02), (0.34, 0.12), (-0.34, 0.12)]),
  (-0.36, [(-0.46, 0.10), (0.46, 0.10), (0.46, 0.22), (-0.46, 0.22)]),
  (-0.88, [(-0.58, 0.22), (0.58, 0.22), (0.58, 0.32), (-0.58, 0.32)]),
  (-1.26, [(-0.66, 0.34), (0.66, 0.34), (0.66, 0.42), (-0.66, 0.42)])
], segs=12)
_hem_cut = box(0.32, 0.70, 0.48) | rot(0, 45, 0) | move(0, 0.36, -1.24)
_collar = loft([
  (0.02, [(-0.30, 0.00), (0.30, 0.00), (0.32, 0.14), (-0.32, 0.14)]),
  (0.26, [(-0.38, 0.08), (0.38, 0.08), (0.40, 0.20), (-0.40, 0.20)])
], segs=8)
m_VesselPrimary_cloak = (_cloak | cut(_hem_cut)) | add(_collar) | mat("VesselPrimary", color=(0.78, 0.14, 0.19))

_clasp_r = box(0.11, 0.10, 0.10, at=(0.30, 0.02, 0.04)) | bevel(all, 0.025, segs=1)
m_VesselAccent_clasps = _clasp_r | add(_clasp_r | mirror(x)) | mat("VesselAccent", color=(0.90, 0.74, 0.25))
"""

PREVIEW_TARGETS = {
    "frame_knight",
    "frame_acolyte",
    "part_tail_tectonic",
    "part_back_eclipse_cloak",
}

if __name__ == "__main__":
    print(f"Building {len(ASSETS)} modular Vessel Forge assets with Sculta...")
    for name, src in ASSETS.items():
        build_asset(name, src, PARTS_DIR, render_preview=(name in PREVIEW_TARGETS))
    print(f"DONE: {len(ASSETS)} Sculta modular assets exported to {PARTS_DIR}")
