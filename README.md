# ASHVEIL

A **PS2-inspired 3D low-poly Persona × Pokémon turn-based clash RPG** built in pure **Rust (`macroquad`)** with seamless single-mesh 3D models sculpted in **Blender 5.3**, a custom **GLSL `SR 5.0`** supersampling/CAS/HDR bloom pipeline, a **3D Modular Vessel Forge**, and **Local LAN PvP** on an Open Colosseum arena.

![ASHVEIL Main Menu](docs/screenshots/main_menu.png)

## Download & Play (Windows — Zero Dependencies)

Grab the latest standalone build from **[GitHub Releases](https://github.com/pumcikah/rustGame/releases/latest)**:
- **[`Ashveil_Portable.zip`](https://github.com/pumcikah/rustGame/releases/download/v1.1.0/Ashveil_Portable.zip)** (`~1.9 MB`) — Unzip and double-click `Ashveil.exe` (or `Play Ashveil.bat`).
- **[`Ashveil.exe`](https://github.com/pumcikah/rustGame/releases/download/v1.1.0/Ashveil.exe)** (`~4.5 MB`) — Single self-contained executable with all 3D models, PS2 textures, and GLSL shaders embedded inside (statically linked CRT — no Rust, Blender, or Visual C++ Redistributable needed).

## Features

### Turn-Based Clash Combat (Shrine Gauntlet & Boss Rush)
- **7 Elements**: `PHYS`, `FIRE`, `ICE`, `ELEC`, `WIND`, `SHDW`, and `ERTH` (erupting 3D basalt monoliths).
- **Press-Turn / Persona Flow**: Exploit enemy weaknesses to knock them `DOWN!`, earn **`1 MORE!`**, chain **`Baton Pass (+25% DMG)`**, and trigger **`Hold Up / All-Out Attack`**.
- **Real-Time Event (RTE) Clashes**: Time `[SPACE]` or Left-Click on the kinetic timing ring for **Strike Clashes** (`Perfect = 1.35× DMG + 4 SP`), and hit the randomized prompted key (`E`, `V`, `A`, or `Q`) for **Parry Clashes** (`Perfect = 0 DMG + instant Counter-Strike!`, followed by a **1-turn Parry Cooldown**).
- **Tactical Switch Inspector**: Hover any Vessel on the Switch screen to preview all 4 skills, live estimated damage/effects vs the current target, weaknesses, and SP costs before committing a switch or Baton Pass.
- **Two Singleplayer Modes**: 4-encounter **Shrine Gauntlet** and 3-boss **High Sanctuary Boss Rush**.

![Boss Battle](docs/screenshots/boss_battle.png)

### 4-Vessel Pact, 9 Premade Vessels & 3D Vessel Forge (Slot 4 Editor)
- Assemble a **4-Vessel Pact**: 3 roster Vessels from **9 premade Vessels** (`Pyrokit`, `Voltgeist`, `Aqualynx`, `Solblade`, `Mossfang`, `Umbrax`, `Craghorn`, `Zephyra`, `Cryovex`) or your **Awakened Nature-Combo Fusions**, plus **Slot 4**, exclusively bound to your **Forged Custom Vessel**.
- **Real Trade-Off Customization**: Choose from **4 Base Chassis** (`Imp`, `Golem`, `Acolyte`, `Knight`), **Back**, **Tail**, **Crown**, **Weapon**, and **Finish Palette**. Every part modifies `HP / SP / ATK / DEF / SPD`, elemental affinities (`Weak / Resist / Null`), and unlocks matching combat skills.
- Auto-saves your blueprint and custom designation to `custom_vessel.cfg` right beside `Ashveil.exe`.

![Vessel Forge](docs/screenshots/vessel_forge.png)

### Pact Fusion Altar (Permanent Sacrifice Nature Combos)
- Permanently sacrifice any **2 premade Vessels** with different elemental natures at the live 3D **Pact Fusion Altar** to awaken **8 boss-tier Nature-Combo Vessels** (playable in both Singleplayer and Local LAN PvP):
  - **Earth + Fire = LAVA** (`Magmarok`) • **Ice + Wind = BLIZZARD** (`Glacialis`) • **Electric + Fire = PLASMA** (`Plasmavex`) • **Earth + Wind = SANDSTORM** (`Dunewraith`) • **Shadow + Fire = HELLFIRE** (`Ashreaper`) • **Electric + Ice = SUPERCONDUCTOR** (`Cryostat`) • **Shadow + Nature = OBSIDIAN** (`Umbralith`) • **Thermal Mix = STEAM** (`Vaporion`).
- Sacrifices persist to `roster_fusion.cfg` beside `Ashveil.exe`, with a 2-click **`RESET ROSTER`** button in the altar to restore all 9 original premade Vessels anytime.

![Pact Fusion Altar](docs/screenshots/fusion_altar.png)

### Local LAN PvP (Open Colosseum)
- **Zero-Config LAN Discovery**: Click **`LOCAL PVP // COLOSSEUM DUEL`** → **`HOST LAN SERVER (PORT 7878)`**. Your LAN IP is shown on screen and broadcast automatically on UDP `7879` so friends on the same Wi-Fi/LAN can **1-click Join** (or connect directly by IP).
- **Same-PC Testing**: Open two instances of `Ashveil.exe`, host on one, and click **Join** (`127.0.0.1:7878`) on the other.
- **Full Custom Vessel Sync**: Both players' 4-Vessel Pacts — including each player's custom-forged Slot 4 Vessel — sync automatically for deterministic 4v4 active-relay duels with interactive Strike & Parry clashes.

![Open Colosseum PvP](docs/screenshots/pvp_colosseum.png)

### Graphics Pipeline (`SR 5.0`)
- Seamless single-mesh Blender 5.3 PS2 low-poly models (`Skin` + `Subsurf` + smooth vertex normals) with nearest-neighbor Bayer-dithered textures.
- **1.5× Supersampled RenderTarget (SSAA)** downsampled through **5-Tap Contrast-Adaptive Sharpening (CAS)**, **Dual-Radius 12-Tap Selective HDR Bloom**, **Narkowicz ACES Filmic Tone Mapping**, and **view-dependent Blinn-Phong metallic specular + Fresnel silhouette rim lighting**.

## Controls
| Input | Action |
|---|---|
| `Mouse Click` / `1` `2` `3` `G` | Select Skills, Switch (hover to inspect skills/DMG/SP), Items, or Guard |
| `SPACE` / `Left-Click` | Time Strike Clash & Finisher Clash rings |
| `E` / `V` / `A` / `Q` | Time Parry Clash using the prompted key (1-turn cooldown after parry) |
| `A` / `D` or `Left` / `Right` | Cycle enemy target |
| `Q` / `E` | Orbit 3D camera (or spin Vessel in Vessel Forge) |
| `Tab` | Scan enemy affinities |
| `F` | Trigger All-Out Attack (Battle) / Open Vessel Forge (Coordination) |
| `Esc` | Back / Menu |

## Building from Source

Requires Rust (edition 2024):
```bash
cargo test
cargo run --release
```

To build a portable statically-linked Windows binary (PowerShell):
```powershell
$env:RUSTFLAGS = "-C target-feature=+crt-static"
cargo build --release
```
