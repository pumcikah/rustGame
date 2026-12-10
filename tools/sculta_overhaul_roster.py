"""
Shrine Nocturne - Sculta Graphical Overhaul (Roster Vessels & Shrine Bosses)
Sculpts Solblade, Umbrax, Pyrokit, Voltgeist, Aqualynx, Mossfang, Dread Knight,
Cinder Titan, and Iron Golem with crisp Sculta bevels, booleans, lofts, and sweeps!
"""

import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from sculta_overhaul_parts import PROJECT, build_asset

MODELS_DIR = os.path.join(PROJECT, "assets", "models")

ROSTER = {}

ROSTER["solblade"] = """
# Radiant Paladin - Alabaster & Gold Beveled Armor, Twin Solar Sabers, Winged Crest
_boot = box(0.22, 0.34, 0.18, z0=0) | bevel(top_rim, 0.05, segs=1) | move(0, -0.04, 0)
_shin = cone(0.11, 0.135, 0.50, segs=8, z0=0.14)
_knee = box(0.20, 0.22, 0.18) | bevel(all, 0.04, segs=1) | move(0, -0.03, 0.66)
_thigh = cone(0.13, 0.155, 0.42, segs=8, z0=0.68)
_leg_r = _boot | add(_shin) | add(_knee) | add(_thigh) | move(0.21, 0, 0)
m_BoneIvory_legs = _leg_r | add(_leg_r | mirror(x)) | mat("BoneIvory", color=(0.86, 0.82, 0.74))

_cuirass = loft([
  (1.06, [(-0.22,-0.15),(0.22,-0.15),(0.26,0),(0.20,0.15),(-0.20,0.15),(-0.26,0)]),
  (1.44, [(-0.31,-0.21),(0.31,-0.21),(0.36,0),(0.28,0.19),(-0.28,0.19),(-0.36,0)]),
  (1.78, [(-0.35,-0.19),(0.35,-0.19),(0.40,0),(0.30,0.17),(-0.30,0.17),(-0.40,0)]),
  (1.88, [(-0.20,-0.13),(0.20,-0.13),(0.22,0),(0.18,0.13),(-0.18,0.13),(-0.22,0)])
], segs=12)
_pauldron_r = box(0.36, 0.40, 0.20) | bevel(all, 0.05, segs=1) | rot(0, 16, 0) | move(0.45, 0, 1.76)
_helm = loft([
  (1.92, [(-0.14,-0.16),(0.14,-0.16),(0.17,0),(0.14,0.17),(-0.14,0.17),(-0.17,0)]),
  (2.14, [(-0.17,-0.20),(0.17,-0.20),(0.20,0),(0.17,0.19),(-0.17,0.19),(-0.20,0)]),
  (2.34, [(-0.12,-0.14),(0.12,-0.14),(0.14,0),(0.12,0.14),(-0.12,0.14),(-0.14,0)])
], segs=10) | cut(box(0.26, 0.16, 0.06, at=(0, -0.19, 2.12)))
m_BoneIvory_armor = _cuirass | add(_pauldron_r) | add(_pauldron_r | mirror(x)) | add(_helm) | mat("BoneIvory", color=(0.86, 0.82, 0.74))

# Dark Under-Arms & Crimson Tabard Cloak
_ar = tube([(0.42, 0, 1.70), (0.54, -0.12, 1.36), (0.52, -0.34, 1.12)], r=0.095)
_al = _ar | mirror(x)
m_GunmetalDark_arms = _ar | add(_al) | mat("GunmetalDark", color=(0.24, 0.26, 0.30))

_cloak = loft([
  (1.70, [(-0.32, 0.18),(0.32, 0.18),(0.32, 0.26),(-0.32, 0.26)]),
  (0.95, [(-0.46, 0.30),(0.46, 0.30),(0.46, 0.38),(-0.46, 0.38)]),
  (0.32, [(-0.56, 0.44),(0.56, 0.44),(0.56, 0.52),(-0.56, 0.52)])
], segs=10) | cut(box(0.26, 0.60, 0.44) | rot(0, 45, 0) | move(0, 0.46, 0.34))
m_CrimsonLacquer_cloak = _cloak | mat("CrimsonLacquer", color=(0.82, 0.14, 0.20))

# Radiant Gold Sun-Crest, Winged Helm Plumes & Twin Solar Sabers!
_sun = sphere(0.15, segs=6, rings=4, at=(0, -0.22, 1.48))
_wing_r = loft([(0,[(-0.04,-0.02),(0.04,-0.02),(0.04,0.02),(-0.04,0.02)]),(0.55,[(-0.01,-0.01),(0.01,-0.01),(0.01,0.01),(-0.01,0.01)])], segs=6) | rot(-18, 30, 0) | move(0.16, 0.02, 2.26)
_saber_r = loft([(0,[(-0.06,0),(0,-0.025),(0.06,0),(0,0.025)]),(1.15,[(-0.075,0),(0,-0.022),(0.075,0),(0,0.022)]),(1.42,[(-0.008,0),(0,-0.005),(0.008,0),(0,0.005)])], segs=6) | rot(-58, 12, 0) | move(0.54, -0.34, 1.12)
m_BrassGold_gold = _sun | add(_wing_r) | add(_wing_r | mirror(x)) | add(_saber_r) | add(_saber_r | mirror(x)) | mat("BrassGold", color=(0.92, 0.74, 0.26))
m_EyeGold_visor = box(0.22, 0.05, 0.045, at=(0, -0.17, 2.12)) | mat("EyeGold", color=(1.0, 0.88, 0.30))
"""

ROSTER["umbrax"] = """
# Eclipse Reaper - Floating Wraith with Carved Rib-Armor, Hooded Skull-Helm & Colossal Crimson Scythe
_robe = loft([
  (0.18, [(-0.40,-0.34),(0.40,-0.34),(0.44,0),(0.40,0.38),(-0.40,0.38),(-0.44,0)]),
  (0.86, [(-0.26,-0.22),(0.26,-0.22),(0.30,0),(0.26,0.24),(-0.26,0.24),(-0.30,0)]),
  (1.52, [(-0.32,-0.22),(0.32,-0.22),(0.36,0),(0.28,0.22),(-0.28,0.22),(-0.36,0)])
], segs=12)
_hood = loft([
  (1.56, [(-0.22,-0.22),(0.22,-0.22),(0.24,0),(0.22,0.24),(-0.22,0.24),(-0.24,0)]),
  (1.88, [(-0.24,-0.26),(0.24,-0.26),(0.26,0),(0.22,0.26),(-0.22,0.26),(-0.26,0)]),
  (2.14, [(-0.08,-0.04),(0.08,-0.04),(0.10,0.12),(0.08,0.24),(-0.08,0.24),(-0.10,0.12)])
], segs=10) | cut(box(0.28, 0.28, 0.28, at=(0, -0.22, 1.80)))
_ar = tube([(0.30, 0, 1.46), (0.48, -0.16, 1.24), (0.52, -0.36, 1.06)], r=0.095)
_al = tube([(-0.30, 0, 1.46), (-0.44, -0.12, 1.26), (-0.36, -0.28, 1.12)], r=0.095)
m_GunmetalDark_body = _robe | add(_hood) | add(_ar) | add(_al) | mat("GunmetalDark", color=(0.24, 0.26, 0.30))

# Exposed Bone Ribcage Struts across Chest
_rib1 = box(0.38, 0.08, 0.055) | bevel(all, 0.015, segs=1) | move(0, -0.24, 1.38)
_rib2 = box(0.32, 0.08, 0.055) | bevel(all, 0.015, segs=1) | move(0, -0.24, 1.24)
_rib3 = box(0.26, 0.08, 0.055) | bevel(all, 0.015, segs=1) | move(0, -0.23, 1.10)
m_BoneIvory_ribs = _rib1 | add(_rib2) | add(_rib3) | mat("BoneIvory", color=(0.86, 0.82, 0.74))

# Colossal Swept Crimson Eclipse Scythe held in right hand!
_shaft = cyl(0.036, 2.05, segs=8) | move(0.52, -0.36, 1.32)
m_SteelBlade_shaft = _shaft | mat("SteelBlade", color=(0.76, 0.79, 0.84))
_spath = bezier([(0.54, -0.36, 2.28), (0.04, -0.40, 2.42), (-0.54, -0.44, 2.20), (-0.90, -0.46, 1.66)], segs=14)
_sprof = [(-0.03,-0.16),(0.03,-0.11),(0.01,0.16),(-0.01,0.16)]
_sh_wing = box(0.42, 0.14, 0.12) | bevel(all, 0.025, segs=1) | rot(0, -24, 0) | move(0.48, 0.04, 1.64)
m_CrimsonLacquer_scythe = sweep(_sprof, _spath, scale_end=0.14) | add(_sh_wing) | add(_sh_wing | mirror(x)) | mat("CrimsonLacquer", color=(0.82, 0.14, 0.20))

_er = box(0.065, 0.04, 0.035) | rot(0, 0, -18) | move(0.07, -0.14, 1.82)
m_EyeCrimson_eyes = _er | add(_er | mirror(x)) | mat("EyeCrimson", color=(0.98, 0.22, 0.24))
"""

ROSTER["pyrokit"] = """
# Fire Striker - Armored Crimson Kitsune-Samurai with Swept Ears & Twin Blazing Fox Tails!
_leg_r = tube([(0.18, 0, 0.06), (0.20, 0.10, 0.34), (0.17, -0.02, 0.68)], r=0.075) | add(box(0.14, 0.24, 0.10, z0=0) | bevel(all, 0.025, segs=1) | move(0.18, -0.04, 0))
m_GunmetalDark_legs = _leg_r | add(_leg_r | mirror(x)) | mat("GunmetalDark", color=(0.24, 0.26, 0.30))

_torso = loft([
  (0.58, [(-0.17,-0.14),(0.17,-0.14),(0.19,0),(0.16,0.15),(-0.16,0.15),(-0.19,0)]),
  (0.96, [(-0.26,-0.20),(0.26,-0.20),(0.30,0),(0.24,0.18),(-0.24,0.18),(-0.30,0)]),
  (1.26, [(-0.22,-0.16),(0.22,-0.16),(0.25,0),(0.20,0.15),(-0.20,0.15),(-0.25,0)])
], segs=10)
_head = loft([
  (1.26, [(-0.14,-0.22),(0.14,-0.22),(0.18,0),(0.14,0.18),(-0.14,0.18),(-0.18,0)]),
  (1.48, [(-0.20,-0.28),(0.20,-0.28),(0.24,0),(0.18,0.22),(-0.18,0.22),(-0.24,0)]),
  (1.66, [(-0.14,-0.14),(0.14,-0.14),(0.16,0),(0.14,0.16),(-0.14,0.16),(-0.16,0)])
], segs=10)
_ear_r = cone(0.085, 0.015, 0.56, segs=5) | rot(-18, 22, 0) | move(0.18, 0.04, 1.84)
_ar = tube([(0.24, 0, 1.16), (0.38, -0.14, 0.96), (0.34, -0.34, 0.80)], r=0.072)
m_CrimsonLacquer_body = _torso | add(_head) | add(_ear_r) | add(_ear_r | mirror(x)) | add(_ar) | add(_ar | mirror(x)) | mat("CrimsonLacquer", color=(0.82, 0.14, 0.20))

# Bone Kitsune Chest Bib & Cheek Ruff
_bib = box(0.22, 0.10, 0.42) | bevel(all, 0.035, segs=1) | move(0, -0.20, 0.96)
m_BoneIvory_bib = _bib | mat("BoneIvory", color=(0.86, 0.82, 0.74))

# Twin Sweeping Blazing Fox Tails!
_tp = bezier([(0.08, 0.14, 0.68), (0.36, 0.52, 0.86), (0.58, 0.78, 1.38), (0.42, 0.64, 1.84)], segs=14)
_tprof = [(-0.10,-0.08),(0.10,-0.08),(0.13,0),(0.09,0.11),(-0.09,0.11),(-0.13,0)]
_tail_r = sweep(_tprof, _tp, scale_end=0.20)
m_EmberCore_tails = _tail_r | add(_tail_r | mirror(x)) | mat("EmberCore", color=(1.0, 0.46, 0.12))

_er = box(0.08, 0.04, 0.04) | rot(0, 0, -18) | move(0.09, -0.28, 1.48)
m_EyeGold_eyes = _er | add(_er | mirror(x)) | mat("EyeGold", color=(1.0, 0.88, 0.30))
"""

ROSTER["voltgeist"] = """
# Storm Phantom - Floating Geometric Thunder Specter with Orbiting Brass Coils & Lightning Prongs
_body = loft([
  (0.22, [(-0.06,-0.06),(0.06,-0.06),(0.06,0.06),(-0.06,0.06)]),
  (0.88, [(-0.28,-0.24),(0.28,-0.24),(0.32,0),(0.26,0.24),(-0.26,0.24),(-0.32,0)]),
  (1.52, [(-0.34,-0.26),(0.34,-0.26),(0.38,0),(0.32,0.26),(-0.32,0.26),(-0.38,0)]),
  (1.94, [(-0.18,-0.16),(0.18,-0.16),(0.20,0),(0.16,0.16),(-0.16,0.16),(-0.20,0)])
], segs=8) | cut(box(0.32, 0.22, 0.14, at=(0, -0.26, 1.56)))
m_GunmetalDark_cloak = _body | mat("GunmetalDark", color=(0.24, 0.26, 0.30))

# Orbiting Tilted Thunder Halo Ring + Twin Swept Lightning Shoulder Horns
_ring = torus(0.68, 0.045, segs=18, rings=6) | rot(26, 18, 0) | move(0, 0.0, 1.24)
_prong_r = loft([(0,[(-0.06,-0.04),(0.06,-0.04),(0.06,0.04),(-0.06,0.04)]),(0.78,[(-0.012,-0.01),(0.012,-0.01),(0.012,0.01),(-0.012,0.01)])], segs=6) | rot(-14, 34, 0) | move(0.36, 0.04, 1.66)
m_BrassGold_coils = _ring | add(_prong_r) | add(_prong_r | mirror(x)) | mat("BrassGold", color=(0.92, 0.74, 0.26))

m_EyeGold_visor = box(0.24, 0.06, 0.07, at=(0, -0.22, 1.56)) | mat("EyeGold", color=(1.0, 0.88, 0.30))
"""

ROSTER["aqualynx"] = """
# Glacier Guardian - Faceted Ice-Armored Lynx Sentinel with Crystal Mane & Swept Frost Blade Tail
_leg_r = tube([(0.20, 0, 0.06), (0.22, 0.08, 0.36), (0.18, -0.02, 0.70)], r=0.08) | add(box(0.16, 0.26, 0.10, z0=0) | bevel(all, 0.025, segs=1) | move(0.20, -0.04, 0))
m_GunmetalDark_legs = _leg_r | add(_leg_r | mirror(x)) | mat("GunmetalDark", color=(0.24, 0.26, 0.30))

_torso = loft([
  (0.60, [(-0.18,-0.15),(0.18,-0.15),(0.21,0),(0.17,0.16),(-0.17,0.16),(-0.21,0)]),
  (1.02, [(-0.28,-0.22),(0.28,-0.22),(0.32,0),(0.26,0.20),(-0.26,0.20),(-0.32,0)]),
  (1.34, [(-0.24,-0.18),(0.24,-0.18),(0.28,0),(0.22,0.16),(-0.22,0.16),(-0.28,0)])
], segs=10)
_head = loft([
  (1.34, [(-0.15,-0.20),(0.15,-0.20),(0.18,0),(0.15,0.18),(-0.15,0.18),(-0.18,0)]),
  (1.56, [(-0.20,-0.24),(0.20,-0.24),(0.23,0),(0.18,0.20),(-0.18,0.20),(-0.23,0)]),
  (1.74, [(-0.14,-0.14),(0.14,-0.14),(0.16,0),(0.14,0.14),(-0.14,0.14),(-0.16,0)])
], segs=10)
_ar = tube([(0.26, 0, 1.24), (0.42, -0.12, 1.00), (0.38, -0.34, 0.84)], r=0.075)
m_BoneIvory_body = _torso | add(_head) | add(_ar) | add(_ar | mirror(x)) | mat("BoneIvory", color=(0.86, 0.82, 0.74))

# Faceted Glacier Crystal Mane, Lynx Ears & Swept Ice Tail
_ear_r = cone(0.075, 0.012, 0.44, segs=5) | rot(-14, 24, 0) | move(0.18, 0.02, 1.84)
_mane_r = cone(0.09, 0.015, 0.56, segs=5) | rot(-18, 52, 0) | move(0.36, 0.06, 1.38)
_tail = sweep([(-0.07,-0.05),(0.07,-0.05),(0.0,0.11)], bezier([(0, 0.16, 0.70), (0.14, 0.58, 0.86), (-0.06, 0.86, 1.34)], segs=12), scale_end=0.18)
m_GlacierCrystal_ice = _ear_r | add(_ear_r | mirror(x)) | add(_mane_r) | add(_mane_r | mirror(x)) | add(_tail) | mat("GlacierCrystal", color=(0.36, 0.76, 0.96))

_er = box(0.075, 0.04, 0.04) | rot(0, 0, -14) | move(0.085, -0.24, 1.56)
m_EyeCyan_eyes = _er | add(_er | mirror(x)) | mat("EyeCyan", color=(0.40, 0.88, 1.00))
"""

ROSTER["mossfang"] = """
# Verdant Stalker - Horned Jade & Basalt Feral Hunter with Antler Blades & Razor Claw Gauntlets
_leg_r = tube([(0.20, 0, 0.06), (0.22, 0.12, 0.36), (0.18, -0.02, 0.72)], r=0.08) | add(box(0.16, 0.26, 0.10, z0=0) | bevel(all, 0.025, segs=1) | move(0.20, -0.04, 0))
m_EarthStone_legs = _leg_r | add(_leg_r | mirror(x)) | mat("EarthStone", color=(0.56, 0.44, 0.28))

_torso = loft([
  (0.62, [(-0.18,-0.15),(0.18,-0.15),(0.21,0),(0.17,0.16),(-0.17,0.16),(-0.21,0)]),
  (1.06, [(-0.30,-0.22),(0.30,-0.22),(0.34,0),(0.28,0.20),(-0.28,0.20),(-0.34,0)]),
  (1.40, [(-0.26,-0.18),(0.26,-0.18),(0.30,0),(0.24,0.16),(-0.24,0.16),(-0.30,0)])
], segs=10)
_sh_r = box(0.32, 0.34, 0.18) | bevel(all, 0.045, segs=1) | rot(0, 22, 0) | move(0.38, 0, 1.38)
_ar = tube([(0.28, 0, 1.32), (0.44, -0.14, 1.06), (0.40, -0.38, 0.84)], r=0.078)
m_JadeFeather_body = _torso | add(_sh_r) | add(_sh_r | mirror(x)) | add(_ar) | add(_ar | mirror(x)) | mat("JadeFeather", color=(0.22, 0.72, 0.48))

# Carved Skull-Mask Head & Swept Bone Antler-Horns + Claw Blades
_head = box(0.32, 0.36, 0.30) | bevel(all, 0.07, segs=1) | move(0, -0.06, 1.58)
_antler_r = sweep([(-0.045,-0.04),(0.045,-0.04),(0.0,0.06)], bezier([(0.12, 0, 1.68), (0.34, 0.04, 1.88), (0.48, -0.06, 2.22)], segs=10), scale_end=0.16)
_claw_r = cone(0.055, 0.008, 0.42, segs=4) | rot(62, 0, 0) | move(0.40, -0.52, 0.76)
m_BoneIvory_bone = _head | add(_antler_r) | add(_antler_r | mirror(x)) | add(_claw_r) | add(_claw_r | mirror(x)) | mat("BoneIvory", color=(0.86, 0.82, 0.74))

_er = box(0.075, 0.04, 0.04) | rot(0, 0, -18) | move(0.08, -0.24, 1.60)
m_EyeGold_eyes = _er | add(_er | mirror(x)) | mat("EyeGold", color=(1.0, 0.88, 0.30))
"""

ROSTER["dread_knight"] = """
# FINAL BOSS: Dread Knight Overlord - Towering Horned Abyssal Sovereign with Executioner Claymore
_boot = box(0.28, 0.42, 0.22, z0=0) | bevel(top_rim, 0.06, segs=1) | move(0, -0.04, 0)
_shin = cone(0.14, 0.17, 0.58, segs=8, z0=0.18)
_knee = box(0.24, 0.26, 0.22) | bevel(all, 0.05, segs=1) | move(0, -0.04, 0.78)
_thigh = cone(0.165, 0.20, 0.50, segs=8, z0=0.80)
_leg_r = _boot | add(_shin) | add(_knee) | add(_thigh) | move(0.27, 0, 0)
m_GunmetalDark_legs = _leg_r | add(_leg_r | mirror(x)) | mat("GunmetalDark", color=(0.24, 0.26, 0.30))

_cuirass = loft([
  (1.26, [(-0.28,-0.20),(0.28,-0.20),(0.34,0),(0.26,0.20),(-0.26,0.20),(-0.34,0)]),
  (1.70, [(-0.42,-0.28),(0.42,-0.28),(0.48,0),(0.38,0.24),(-0.38,0.24),(-0.48,0)]),
  (2.12, [(-0.46,-0.26),(0.46,-0.26),(0.52,0),(0.40,0.22),(-0.40,0.22),(-0.52,0)]),
  (2.24, [(-0.26,-0.16),(0.26,-0.16),(0.28,0),(0.22,0.16),(-0.22,0.16),(-0.28,0)])
], segs=12)
_helm = loft([
  (2.26, [(-0.18,-0.20),(0.18,-0.20),(0.22,0),(0.18,0.20),(-0.18,0.20),(-0.22,0)]),
  (2.50, [(-0.22,-0.26),(0.22,-0.26),(0.25,0),(0.22,0.24),(-0.22,0.24),(-0.25,0)]),
  (2.74, [(-0.15,-0.16),(0.15,-0.16),(0.18,0),(0.15,0.16),(-0.15,0.16),(-0.18,0)])
], segs=10) | cut(box(0.32, 0.20, 0.08, at=(0, -0.24, 2.48)))
_ar = tube([(0.54, 0, 2.02), (0.68, -0.14, 1.62), (0.68, -0.44, 1.32)], r=0.13)
_al = tube([(-0.54, 0, 2.02), (-0.68, 0.04, 1.60), (-0.56, -0.26, 1.34)], r=0.13)
m_GunmetalDark_body = _cuirass | add(_helm) | add(_ar) | add(_al) | mat("GunmetalDark", color=(0.24, 0.26, 0.30))

# Towering Crimson Spiked Pauldrons & Royal Cloak
_pauldron_r = box(0.46, 0.50, 0.26) | bevel(all, 0.065, segs=1) | rot(0, 20, 0) | move(0.58, 0, 2.12)
_cloak = loft([
  (2.08, [(-0.42, 0.24),(0.42, 0.24),(0.42, 0.34),(-0.42, 0.34)]),
  (1.20, [(-0.62, 0.42),(0.62, 0.42),(0.62, 0.52),(-0.62, 0.52)]),
  (0.28, [(-0.78, 0.62),(0.78, 0.62),(0.78, 0.72),(-0.78, 0.72)])
], segs=10) | cut(box(0.38, 0.80, 0.56) | rot(0, 45, 0) | move(0, 0.66, 0.30))
m_CrimsonLacquer_crimson = _pauldron_r | add(_pauldron_r | mirror(x)) | add(_cloak) | mat("CrimsonLacquer", color=(0.82, 0.14, 0.20))

# Swept Sovereign Crown Horns & Ornate Crossguard
_horn_r = sweep([(-0.07,-0.06),(0.07,-0.06),(0.08,0),(0.06,0.07),(-0.06,0.07),(-0.08,0)], bezier([(0.16, 0, 2.66), (0.44, 0.04, 2.86), (0.64, -0.06, 3.36)], segs=12), scale_end=0.14)
_guard = box(0.58, 0.12, 0.12) | bevel(all, 0.03, segs=1) | move(0.68, -0.44, 1.44)
m_BrassGold_gold = _horn_r | add(_horn_r | mirror(x)) | add(_guard) | mat("BrassGold", color=(0.92, 0.74, 0.26))

# Colossal Executioner Claymore with Carved Fuller!
_blade = loft([
  (1.48, [(-0.16,0),(0,-0.055),(0.16,0),(0,0.055)]),
  (2.85, [(-0.18,0),(0,-0.05),(0.18,0),(0,0.05)]),
  (3.38, [(-0.01,0),(0,-0.008),(0.01,0),(0,0.008)])
], segs=8) | cut(box(0.055, 0.16, 1.05, at=(0, 0, 2.15))) | move(0.68, -0.44, 0)
m_SteelBlade_sword = _blade | mat("SteelBlade", color=(0.76, 0.79, 0.84))

m_EyeCrimson_visor = box(0.26, 0.06, 0.055, at=(0, -0.22, 2.48)) | mat("EyeCrimson", color=(0.98, 0.22, 0.24))
"""

ROSTER["cinder_titan"] = """
# MINI-BOSS: Cinder Titan Furnace Colossus - Blazing Recessed Molten Core + Volcanic Chimneys
_leg_r = (box(0.46, 0.56, 0.26, z0=0) | bevel(top_rim, 0.08, segs=1)) | add(box(0.40, 0.42, 0.82, z0=0.22) | bevel(vertical, 0.09, segs=1)) | move(0.42, 0, 0)
_torso = (box(1.44, 0.90, 1.10, z0=1.08) | bevel(all, 0.18, segs=1)) | cut(cyl(0.32, 0.34, segs=6, axis=y, at=(0, -0.42, 1.62)))
_arm_r = (box(0.40, 0.44, 0.64, at=(0.96, -0.06, 1.62)) | bevel(all, 0.09, segs=1)) | add(box(0.48, 0.52, 0.64, at=(1.02, -0.24, 1.02)) | bevel(all, 0.10, segs=1))
_head = (box(0.56, 0.50, 0.48, z0=2.14) | bevel(all, 0.12, segs=1)) | cut(box(0.48, 0.22, 0.10, at=(0, -0.24, 2.38)))
m_GunmetalDark_hull = _leg_r | add(_leg_r | mirror(x)) | add(_torso) | add(_arm_r) | add(_arm_r | mirror(x)) | add(_head) | mat("GunmetalDark", color=(0.24, 0.26, 0.30))

# Glowing Molten Reactor Furnace, Volcanic Back Chimneys & Fiery Visor
_core = sphere(0.28, segs=8, rings=6, at=(0, -0.38, 1.62))
_ch_r = cone(0.14, 0.04, 1.10, segs=6) | rot(-16, 24, 0) | move(0.46, 0.28, 2.52)
_ch_c = cone(0.16, 0.05, 1.24, segs=6) | rot(-12, 0, 0) | move(0, 0.32, 2.66)
_visor = box(0.36, 0.07, 0.07, at=(0, -0.22, 2.38))
m_EmberCore_lava = _core | add(_ch_r) | add(_ch_r | mirror(x)) | add(_ch_c) | add(_visor) | mat("EmberCore", color=(1.0, 0.46, 0.12))

_sh_r = box(0.58, 0.64, 0.52) | bevel(all, 0.12, segs=1) | move(0.92, 0, 2.04)
m_CrimsonLacquer_shoulders = _sh_r | add(_sh_r | mirror(x)) | mat("CrimsonLacquer", color=(0.82, 0.14, 0.20))
"""

ROSTER["iron_golem"] = """
# Heavy Sentinel - Fortified Chamfered Steel Bastion with Brass Shield-Plates & Cyclops Slit
_leg_r = (box(0.42, 0.50, 0.24, z0=0) | bevel(top_rim, 0.07, segs=1)) | add(box(0.36, 0.38, 0.74, z0=0.20) | bevel(vertical, 0.08, segs=1)) | move(0.36, 0, 0)
_torso = (box(1.24, 0.76, 0.96, z0=1.02) | bevel(all, 0.16, segs=1)) | cut(cyl(0.24, 0.28, segs=6, axis=y, at=(0, -0.36, 1.50)))
_arm_r = (box(0.34, 0.36, 0.54, at=(0.82, -0.04, 1.48)) | bevel(all, 0.07, segs=1)) | add(box(0.42, 0.44, 0.56, at=(0.86, -0.18, 0.96)) | bevel(all, 0.08, segs=1))
_head = (box(0.48, 0.44, 0.42, z0=1.96) | bevel(all, 0.10, segs=1)) | cut(box(0.42, 0.18, 0.08, at=(0, -0.22, 2.18)))
m_SteelBlade_body = _leg_r | add(_leg_r | mirror(x)) | add(_torso) | add(_arm_r) | add(_arm_r | mirror(x)) | add(_head) | mat("SteelBlade", color=(0.76, 0.79, 0.84))

_sh_r = box(0.48, 0.54, 0.44) | bevel(all, 0.10, segs=1) | move(0.76, 0, 1.88)
_plate = pipe(0.28, 0.18, 0.14, segs=6) | rot(90, 0, 0) | move(0, -0.34, 1.50)
m_BrassGold_plates = _sh_r | add(_sh_r | mirror(x)) | add(_plate) | mat("BrassGold", color=(0.92, 0.74, 0.26))
m_EyeCrimson_eye = box(0.30, 0.06, 0.06, at=(0, -0.20, 2.18)) | add(sphere(0.16, segs=6, rings=4, at=(0, -0.32, 1.50))) | mat("EyeCrimson", color=(0.98, 0.22, 0.24))
"""

PREVIEW_ROSTER = {"solblade", "umbrax", "pyrokit", "dread_knight"}

if __name__ == "__main__":
    print(f"Building {len(ROSTER)} overhauled Roster Vessels & Bosses with Sculta...")
    for name, src in ROSTER.items():
        build_asset(name, src, MODELS_DIR, render_preview=(name in PREVIEW_ROSTER))
    print(f"DONE: {len(ROSTER)} overhauled Vessels exported to {MODELS_DIR}")
