import math
import os
import struct
import zlib

PROJECT_ROOT = r"C:\Users\pumog\.gemini\antigravity\scratch\persona_pokemon_rpg"
TEX_DIR = os.path.join(PROJECT_ROOT, "assets", "textures")
SHOTS_DIR = os.path.join(PROJECT_ROOT, "shots")
os.makedirs(TEX_DIR, exist_ok=True)
os.makedirs(SHOTS_DIR, exist_ok=True)

# 4x4 Bayer matrix for authentic PS2 ordered dithering!
BAYER4 = [
    [ 0,  8,  2, 10],
    [12,  4, 14,  6],
    [ 3, 11,  1,  9],
    [15,  7, 13,  5],
]

def bayer(x, y):
    return (BAYER4[y & 3][x & 3] / 16.0) - 0.5

def hash2(x, y, seed=0):
    n = (x * 374761393 + y * 668265263 + seed * 1442695041) & 0xFFFFFFFF
    n = ((n ^ (n >> 13)) * 1274126177) & 0xFFFFFFFF
    return ((n ^ (n >> 16)) & 0xFFFF) / 65535.0

def tile_noise(u, v, freq, seed=0):
    """Seamless periodic value noise on [0, 1) x [0, 1)."""
    fx = (u * freq) % freq
    fy = (v * freq) % freq
    x0 = int(math.floor(fx)) % freq
    y0 = int(math.floor(fy)) % freq
    x1 = (x0 + 1) % freq
    y1 = (y0 + 1) % freq
    tx = fx - math.floor(fx)
    ty = fy - math.floor(fy)
    tx = tx * tx * (3.0 - 2.0 * tx)
    ty = ty * ty * (3.0 - 2.0 * ty)
    a = hash2(x0, y0, seed)
    b = hash2(x1, y0, seed)
    c = hash2(x0, y1, seed)
    d = hash2(x1, y1, seed)
    return (a * (1 - tx) + b * tx) * (1 - ty) + (c * (1 - tx) + d * tx) * ty

def fbm(u, v, base_freq, seed=0):
    return (
        tile_noise(u, v, base_freq, seed) * 0.55
        + tile_noise(u, v, base_freq * 2, seed + 17) * 0.30
        + tile_noise(u, v, base_freq * 4, seed + 43) * 0.15
    )

def clamp255(v):
    return max(0, min(255, int(round(v * 255.0))))

def ps2_quant(r, g, b, x, y, levels=22.0):
    """Subtle PS2 16-bit ordered dithering for authentic retro grit."""
    d = bayer(x, y) / levels
    return (
        clamp255(r + d),
        clamp255(g + d),
        clamp255(b + d),
    )

def write_png(path, width, height, pixels_rgb):
    raw = bytearray()
    for y in range(height):
        raw.append(0)
        row_start = y * width * 3
        raw.extend(pixels_rgb[row_start : row_start + width * 3])
    compressed = zlib.compress(bytes(raw), 9)

    def chunk(tag, data):
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)

    ihdr = struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0)
    png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", compressed) + chunk(b"IEND", b"")
    with open(path, "wb") as f:
        f.write(png)

def make_tiled_256(gen_128_fn):
    """Generates a crisp 128x128 seamless PS2 tile and repeats it 2x2 into 256x256."""
    tile = bytearray(128 * 128 * 3)
    for y in range(128):
        v = y / 128.0
        for x in range(128):
            u = x / 128.0
            r, g, b = gen_128_fn(u, v, x, y)
            idx = (y * 128 + x) * 3
            tile[idx] = r
            tile[idx + 1] = g
            tile[idx + 2] = b

    out = bytearray(256 * 256 * 3)
    for y in range(256):
        sy = y & 127
        for x in range(256):
            sx = x & 127
            si = (sy * 128 + sx) * 3
            di = (y * 256 + x) * 3
            out[di] = tile[si]
            out[di + 1] = tile[si + 1]
            out[di + 2] = tile[si + 2]
    return out, tile

# ==============================================================================
# 10 AUTHENTIC PS2 TEXTURE GENERATORS (Neutral brightness around 0.85..1.0 so
# vertex lighting & material Kd multiply cleanly without double-darkening!)
# ==============================================================================

def tex_stone_obsidian(u, v, x, y):
    # Chiseled brutalist basalt masonry blocks with recessed mortar + cracks
    n = fbm(u, v, 8, 11)
    # Staggered brick courses (2 rows per 128px tile)
    row = int(v * 2.0)
    bu = (u * 2.0 + (0.5 if row % 2 == 1 else 0.0)) % 1.0
    bv = (v * 2.0) % 1.0
    edge = min(bu, 1.0 - bu, bv, 1.0 - bv)
    mortar = 0.52 if edge < 0.045 else (1.10 if edge < 0.085 and (bu < 0.1 or bv < 0.1) else 1.0)
    # Fine vertical chisel striations
    chisel = 0.94 + 0.12 * tile_noise(u, v, 32, 71)
    # Hairline diagonal crack
    crack_val = abs((u * 1.4 + v + n * 0.25) % 1.0 - 0.5)
    crack = 0.65 if crack_val < 0.012 else 1.0
    val = (0.76 + n * 0.34) * mortar * chisel * crack
    return ps2_quant(val * 0.97, val * 0.98, val * 1.03, x, y, 20.0)

def tex_stone_slate(u, v, x, y):
    # Carved temple floor flagstones with beveled square border + mineral grain
    n = fbm(u, v, 10, 23)
    edge = min(u, 1.0 - u, v, 1.0 - v)
    grout = 0.45 if edge < 0.04 else (1.14 if edge < 0.08 and (u < 0.12 or v < 0.12) else (0.86 if edge < 0.08 else 1.0))
    # Subtle inner inscribed shrine frame line
    inner = min(abs(u - 0.16), abs(u - 0.84), abs(v - 0.16), abs(v - 0.84))
    inlay = 0.78 if (inner < 0.014 and 0.16 <= u <= 0.84 and 0.16 <= v <= 0.84) else 1.0
    speck = 0.92 + 0.18 * hash2(x >> 1, y >> 1, 99)
    val = (0.78 + n * 0.28) * grout * inlay * speck
    return ps2_quant(val, val * 1.01, val * 1.04, x, y, 22.0)

def tex_stone_bone(u, v, x, y):
    # Warm carved alabaster / bone stone trim with horizontal fluting
    n = fbm(u, v, 8, 37)
    flute = 0.92 + 0.10 * math.sin(v * math.pi * 8.0)
    weather = 0.88 + 0.22 * tile_noise(u, v, 16, 41)
    val = (0.82 + n * 0.22) * flute * weather
    return ps2_quant(val * 1.02, val * 0.99, val * 0.94, x, y, 24.0)

def tex_lacquer_crimson(u, v, x, y):
    # Brushed temple vermilion lacquer with subtle carved geometric diamond motif
    n = fbm(u, v, 8, 53)
    brush = 0.92 + 0.12 * tile_noise(u * 0.5, v * 4.0, 16, 59)
    # Diamond shrine pattern
    du = abs((u * 4.0) % 1.0 - 0.5)
    dv = abs((v * 4.0) % 1.0 - 0.5)
    pat = 0.80 if abs(du + dv - 0.42) < 0.045 else 1.0
    val = (0.84 + n * 0.20) * brush * pat
    return ps2_quant(val * 1.04, val * 0.92, val * 0.92, x, y, 20.0)

def tex_metal_brushed(u, v, x, y):
    # Brushed PS2 armor steel/brass with diagonal scratches & panel rivets
    n = fbm(u, v, 8, 67)
    # Fine horizontal brushed streaks
    streak = 0.86 + 0.22 * tile_noise(u, v * 4.0, 16, 73)
    # Armor plate seam & rivets
    seam = 0.58 if (abs(u - 0.5) < 0.015 or abs(v - 0.5) < 0.015) else 1.0
    # Subtle specular band
    spec = 0.90 + 0.18 * math.sin((u + v) * math.pi * 2.0)
    val = (0.80 + n * 0.24) * streak * seam * spec
    return ps2_quant(val * 0.98, val * 1.0, val * 1.04, x, y, 22.0)

def tex_cloth_weave(u, v, x, y):
    # Diagonal PS2 twill cloth weave + soft vertical drapery folds
    n = fbm(u, v, 6, 83)
    weave = 0.90 + 0.14 * (1.0 if ((x + y) & 3) < 2 else 0.0)
    folds = 0.84 + 0.22 * math.sin(u * math.pi * 6.0 + n * 1.5)
    val = (0.80 + n * 0.20) * weave * folds
    return ps2_quant(val, val * 0.99, val * 0.99, x, y, 20.0)

def tex_fur_painted(u, v, x, y):
    # Hand-painted directional PS2 creature fur tufts
    n = fbm(u, v, 8, 97)
    tuft = tile_noise(u * 2.0, v * 0.5, 16, 101)
    stroke = 0.82 + 0.28 * math.sin(u * math.pi * 16.0 + tuft * 3.0)
    val = (0.78 + n * 0.24) * (0.75 + 0.25 * stroke)
    return ps2_quant(val * 1.02, val * 0.98, val * 0.95, x, y, 18.0)

def tex_ice_crystal(u, v, x, y):
    # Faceted glacier crystal fractures + cold shimmer
    n = fbm(u, v, 8, 113)
    f1 = abs(((u * 3.0 + v * 2.0) % 1.0) - 0.5)
    f2 = abs(((u * 2.0 - v * 3.0) % 1.0) - 0.5)
    glint = 1.18 if (f1 < 0.04 or f2 < 0.04) else 0.92
    val = (0.80 + n * 0.24) * glint
    return ps2_quant(val * 0.92, val * 1.02, val * 1.08, x, y, 22.0)

def tex_magma_crust(u, v, x, y):
    # Cracked obsidian basalt with warm ember veins peeking through
    n = fbm(u, v, 6, 127)
    vein = abs(n - 0.50)
    if vein < 0.045:
        glow = 1.0 - (vein / 0.045)
        return ps2_quant(0.85 + 0.15 * glow, 0.35 + 0.35 * glow, 0.10, x, y, 18.0)
    val = 0.72 + n * 0.36
    return ps2_quant(val, val * 0.96, val * 0.98, x, y, 18.0)

def tex_feather_jade(u, v, x, y):
    # Scalloped overlapping PS2 feather plumes
    row = int(v * 6.0)
    fu = (u * 4.0 + (0.5 if row % 2 else 0.0)) % 1.0
    fv = (v * 6.0) % 1.0
    dist = math.hypot((fu - 0.5) * 1.1, fv - 0.25)
    rim = 1.12 if 0.42 < dist < 0.52 else (0.72 if dist >= 0.52 else 0.94)
    quill = 1.08 if abs(fu - 0.5) < 0.04 else 1.0
    n = fbm(u, v, 8, 139)
    val = (0.78 + n * 0.24) * rim * quill
    return ps2_quant(val * 0.95, val * 1.03, val * 0.98, x, y, 20.0)

TEXTURES = [
    ("stone_obsidian", tex_stone_obsidian),
    ("stone_slate",    tex_stone_slate),
    ("stone_bone",     tex_stone_bone),
    ("lacquer_crimson",tex_lacquer_crimson),
    ("metal_brushed",  tex_metal_brushed),
    ("cloth_weave",    tex_cloth_weave),
    ("fur_painted",    tex_fur_painted),
    ("ice_crystal",    tex_ice_crystal),
    ("magma_crust",    tex_magma_crust),
    ("feather_jade",   tex_feather_jade),
]

# Generate all 10 seamless 256x256 PS2 textures + a 5x2 contact sheet for inspection!
sheet_w, sheet_h = 128 * 5, 128 * 2
sheet = bytearray(sheet_w * sheet_h * 3)

for i, (name, fn) in enumerate(TEXTURES):
    pixels_256, tile_128 = make_tiled_256(fn)
    out_path = os.path.join(TEX_DIR, f"{name}.png")
    write_png(out_path, 256, 256, pixels_256)

    col = i % 5
    row = i // 5
    for y in range(128):
        for x in range(128):
            si = (y * 128 + x) * 3
            di = ((row * 128 + y) * sheet_w + (col * 128 + x)) * 3
            sheet[di] = tile_128[si]
            sheet[di + 1] = tile_128[si + 1]
            sheet[di + 2] = tile_128[si + 2]

write_png(os.path.join(SHOTS_DIR, "ps2_textures_sheet.png"), sheet_w, sheet_h, sheet)
print(f"Generated {len(TEXTURES)} PS2 textures in {TEX_DIR}")
