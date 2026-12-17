use std::collections::HashMap;
use macroquad::prelude::*;

use crate::obj_loader::{LightingParams, ObjModel, Ps2Textures};
use crate::types::Combatant;

pub struct ModelLibrary {
    pub textures: Ps2Textures,
    pub arena: ObjModel,
    pub colosseum: ObjModel,
    pub fighters: HashMap<&'static str, ObjModel>,
}

impl ModelLibrary {
    pub fn load_embedded() -> Self {
        let textures = Ps2Textures::load_embedded();
        let arena = ObjModel::from_obj_mtl(
            include_str!("../assets/models/arena.obj"),
            include_str!("../assets/models/arena.mtl"),
            "arena",
        );
        let colosseum = ObjModel::from_obj_mtl(
            include_str!("../assets/models/colosseum.obj"),
            include_str!("../assets/models/colosseum.mtl"),
            "colosseum",
        );

        let mut fighters = HashMap::new();
        for (id, obj, mtl) in [
            (
                "pyrokit",
                include_str!("../assets/models/pyrokit.obj"),
                include_str!("../assets/models/pyrokit.mtl"),
            ),
            (
                "voltgeist",
                include_str!("../assets/models/voltgeist.obj"),
                include_str!("../assets/models/voltgeist.mtl"),
            ),
            (
                "aqualynx",
                include_str!("../assets/models/aqualynx.obj"),
                include_str!("../assets/models/aqualynx.mtl"),
            ),
            (
                "ash_slime",
                include_str!("../assets/models/ash_slime.obj"),
                include_str!("../assets/models/ash_slime.mtl"),
            ),
            (
                "ember_imp",
                include_str!("../assets/models/ember_imp.obj"),
                include_str!("../assets/models/ember_imp.mtl"),
            ),
            (
                "frost_wisp",
                include_str!("../assets/models/frost_wisp.obj"),
                include_str!("../assets/models/frost_wisp.mtl"),
            ),
            (
                "iron_golem",
                include_str!("../assets/models/iron_golem.obj"),
                include_str!("../assets/models/iron_golem.mtl"),
            ),
            (
                "gale_harpy",
                include_str!("../assets/models/gale_harpy.obj"),
                include_str!("../assets/models/gale_harpy.mtl"),
            ),
            (
                "dread_knight",
                include_str!("../assets/models/dread_knight.obj"),
                include_str!("../assets/models/dread_knight.mtl"),
            ),
            (
                "abyss_acolyte",
                include_str!("../assets/models/abyss_acolyte.obj"),
                include_str!("../assets/models/abyss_acolyte.mtl"),
            ),
            (
                "solblade",
                include_str!("../assets/models/solblade.obj"),
                include_str!("../assets/models/solblade.mtl"),
            ),
            (
                "mossfang",
                include_str!("../assets/models/mossfang.obj"),
                include_str!("../assets/models/mossfang.mtl"),
            ),
            (
                "umbrax",
                include_str!("../assets/models/umbrax.obj"),
                include_str!("../assets/models/umbrax.mtl"),
            ),
            (
                "cinder_titan",
                include_str!("../assets/models/cinder_titan.obj"),
                include_str!("../assets/models/cinder_titan.mtl"),
            ),
            // 3 Expanded Premade Vessels
            (
                "craghorn",
                include_str!("../assets/models/craghorn.obj"),
                include_str!("../assets/models/craghorn.mtl"),
            ),
            (
                "zephyra",
                include_str!("../assets/models/zephyra.obj"),
                include_str!("../assets/models/zephyra.mtl"),
            ),
            (
                "cryovex",
                include_str!("../assets/models/cryovex.obj"),
                include_str!("../assets/models/cryovex.mtl"),
            ),
            // 8 Bespoke Nature-Combo Fusion Vessels
            (
                "magmarok",
                include_str!("../assets/models/magmarok.obj"),
                include_str!("../assets/models/magmarok.mtl"),
            ),
            (
                "glacialis",
                include_str!("../assets/models/glacialis.obj"),
                include_str!("../assets/models/glacialis.mtl"),
            ),
            (
                "plasmavex",
                include_str!("../assets/models/plasmavex.obj"),
                include_str!("../assets/models/plasmavex.mtl"),
            ),
            (
                "dunewraith",
                include_str!("../assets/models/dunewraith.obj"),
                include_str!("../assets/models/dunewraith.mtl"),
            ),
            (
                "ashreaper",
                include_str!("../assets/models/ashreaper.obj"),
                include_str!("../assets/models/ashreaper.mtl"),
            ),
            (
                "cryostat",
                include_str!("../assets/models/cryostat.obj"),
                include_str!("../assets/models/cryostat.mtl"),
            ),
            (
                "umbralith",
                include_str!("../assets/models/umbralith.obj"),
                include_str!("../assets/models/umbralith.mtl"),
            ),
            (
                "vaporion",
                include_str!("../assets/models/vaporion.obj"),
                include_str!("../assets/models/vaporion.mtl"),
            ),
            // Modular Vessel Forge Base Frames (4 enemy archetypes)
            (
                "frame_imp",
                include_str!("../assets/models/parts/frame_imp.obj"),
                include_str!("../assets/models/parts/frame_imp.mtl"),
            ),
            (
                "frame_golem",
                include_str!("../assets/models/parts/frame_golem.obj"),
                include_str!("../assets/models/parts/frame_golem.mtl"),
            ),
            (
                "frame_acolyte",
                include_str!("../assets/models/parts/frame_acolyte.obj"),
                include_str!("../assets/models/parts/frame_acolyte.mtl"),
            ),
            (
                "frame_knight",
                include_str!("../assets/models/parts/frame_knight.obj"),
                include_str!("../assets/models/parts/frame_knight.mtl"),
            ),
            // Modular Back Attachments
            (
                "part_back_gale_wings",
                include_str!("../assets/models/parts/part_back_gale_wings.obj"),
                include_str!("../assets/models/parts/part_back_gale_wings.mtl"),
            ),
            (
                "part_back_volcanic_spines",
                include_str!("../assets/models/parts/part_back_volcanic_spines.obj"),
                include_str!("../assets/models/parts/part_back_volcanic_spines.mtl"),
            ),
            (
                "part_back_glacier_fins",
                include_str!("../assets/models/parts/part_back_glacier_fins.obj"),
                include_str!("../assets/models/parts/part_back_glacier_fins.mtl"),
            ),
            (
                "part_back_eclipse_cloak",
                include_str!("../assets/models/parts/part_back_eclipse_cloak.obj"),
                include_str!("../assets/models/parts/part_back_eclipse_cloak.mtl"),
            ),
            // Modular Tail Attachments
            (
                "part_tail_tectonic",
                include_str!("../assets/models/parts/part_tail_tectonic.obj"),
                include_str!("../assets/models/parts/part_tail_tectonic.mtl"),
            ),
            (
                "part_tail_seismic_spikes",
                include_str!("../assets/models/parts/part_tail_seismic_spikes.obj"),
                include_str!("../assets/models/parts/part_tail_seismic_spikes.mtl"),
            ),
            (
                "part_tail_volt_whip",
                include_str!("../assets/models/parts/part_tail_volt_whip.obj"),
                include_str!("../assets/models/parts/part_tail_volt_whip.mtl"),
            ),
            (
                "part_tail_leech_vine",
                include_str!("../assets/models/parts/part_tail_leech_vine.obj"),
                include_str!("../assets/models/parts/part_tail_leech_vine.mtl"),
            ),
            // Modular Crown Attachments
            (
                "part_crown_titan_horns",
                include_str!("../assets/models/parts/part_crown_titan_horns.obj"),
                include_str!("../assets/models/parts/part_crown_titan_horns.mtl"),
            ),
            (
                "part_crown_storm_crest",
                include_str!("../assets/models/parts/part_crown_storm_crest.obj"),
                include_str!("../assets/models/parts/part_crown_storm_crest.mtl"),
            ),
            (
                "part_crown_glacier_diadem",
                include_str!("../assets/models/parts/part_crown_glacier_diadem.obj"),
                include_str!("../assets/models/parts/part_crown_glacier_diadem.mtl"),
            ),
            (
                "part_crown_bone_halo",
                include_str!("../assets/models/parts/part_crown_bone_halo.obj"),
                include_str!("../assets/models/parts/part_crown_bone_halo.mtl"),
            ),
            // Modular Weapon Attachments
            (
                "part_wpn_greatsword",
                include_str!("../assets/models/parts/part_wpn_greatsword.obj"),
                include_str!("../assets/models/parts/part_wpn_greatsword.mtl"),
            ),
            (
                "part_wpn_scythe",
                include_str!("../assets/models/parts/part_wpn_scythe.obj"),
                include_str!("../assets/models/parts/part_wpn_scythe.mtl"),
            ),
            (
                "part_wpn_earth_maul",
                include_str!("../assets/models/parts/part_wpn_earth_maul.obj"),
                include_str!("../assets/models/parts/part_wpn_earth_maul.mtl"),
            ),
            (
                "part_wpn_sanctuary_staff",
                include_str!("../assets/models/parts/part_wpn_sanctuary_staff.obj"),
                include_str!("../assets/models/parts/part_wpn_sanctuary_staff.mtl"),
            ),
        ] {
            fighters.insert(id, ObjModel::from_obj_mtl(obj, mtl, id));
        }

        Self {
            textures,
            arena,
            colosseum,
            fighters,
        }
    }
}

#[derive(Debug, Clone)]
pub struct UnitMotionState {
    pub flash: f32,
    pub recoil: Vec3,
    pub dash_to: Option<Vec3>,
    pub dash_t: f32,
    pub cast_recoil: f32,
    pub drop_in: f32,
    pub down_blend: f32,
}

impl Default for UnitMotionState {
    fn default() -> Self {
        Self {
            flash: 0.0,
            recoil: Vec3::ZERO,
            dash_to: None,
            dash_t: 0.0,
            cast_recoil: 0.0,
            drop_in: 0.0,
            down_blend: 0.0,
        }
    }
}

impl UnitMotionState {
    pub fn update(&mut self, dt: f32, is_down: bool) {
        self.flash = (self.flash - dt * 3.8).max(0.0);
        self.recoil = self.recoil.lerp(Vec3::ZERO, (dt * 10.0).clamp(0.0, 1.0));
        self.cast_recoil = (self.cast_recoil - dt * 3.0).max(0.0);
        self.drop_in = (self.drop_in - dt * 3.4).max(0.0);

        if self.dash_to.is_some() {
            self.dash_t += dt * 2.1;
            if self.dash_t >= 1.0 {
                self.dash_to = None;
                self.dash_t = 0.0;
            }
        }

        let target_down = if is_down { 1.0 } else { 0.0 };
        self.down_blend += (target_down - self.down_blend) * (dt * 8.5).clamp(0.0, 1.0);
    }

    pub fn trigger_melee_dash(&mut self, target_pos: Vec3) {
        self.dash_to = Some(target_pos);
        self.dash_t = 0.0;
    }

    pub fn trigger_cast(&mut self) {
        self.cast_recoil = 1.0;
    }

    pub fn trigger_hit(&mut self, push_dir: Vec3) {
        self.flash = 1.0;
        self.recoil = push_dir.normalize_or_zero() * 0.72;
    }

    pub fn trigger_drop_in(&mut self) {
        self.drop_in = 1.0;
    }
}

#[derive(Debug, Clone)]
pub enum SpellKind3D {
    MeleeSlash { origin: Vec3, target: Vec3 },
    FireVortex { target: Vec3 },
    IceSpikes { target: Vec3 },
    LightningBolt { target: Vec3 },
    WindCyclone { target: Vec3 },
    ShadowEclipse { target: Vec3 },
    EarthQuake { target: Vec3 },
    SupportPillar { target: Vec3, color: Color },
    ParryCounter { player: Vec3, enemy: Vec3 },
    AllOutStorm { centers: Vec<Vec3> },
}

#[derive(Debug, Clone)]
pub struct SpellEffect3D {
    pub kind: SpellKind3D,
    pub timer: f32,
    pub duration: f32,
}

#[derive(Debug, Clone)]
pub struct Spark3D {
    pub pos: Vec3,
    pub vel: Vec3,
    pub color: Color,
    pub size: f32,
    pub life: f32,
    pub max_life: f32,
}

pub fn spawn_hit_sparks(sparks: &mut Vec<Spark3D>, pos: Vec3, color: Color, count: usize, seed: f32) {
    for i in 0..count {
        let fi = i as f32 + seed * 13.7;
        let a = fi * 2.39996;
        let elev = 1.8 + ((fi * 1.73).sin() * 0.5 + 0.5) * 4.4;
        let spd = 2.2 + ((fi * 3.11).cos() * 0.5 + 0.5) * 3.8;
        sparks.push(Spark3D {
            pos,
            vel: vec3(a.cos() * spd, elev, a.sin() * spd),
            color,
            size: 0.075 + (i % 3) as f32 * 0.03,
            life: 0.45 + (i % 4) as f32 * 0.08,
            max_life: 0.70,
        });
    }
}

pub struct CameraRig {
    pub current_pos: Vec3,
    pub current_target: Vec3,
    pub goal_pos: Vec3,
    pub goal_target: Vec3,
    pub entrance_timer: f32,
    pub action_focus_timer: f32,
    pub action_pos: Vec3,
    pub action_target: Vec3,
}

impl CameraRig {
    pub fn new() -> Self {
        Self {
            current_pos: vec3(-8.8, 4.8, 8.6),
            current_target: vec3(1.4, 1.9, -3.5),
            goal_pos: vec3(-6.4, 3.2, 6.8),
            goal_target: vec3(1.1, 1.35, -2.0),
            entrance_timer: 0.9,
            action_focus_timer: 0.0,
            action_pos: Vec3::ZERO,
            action_target: Vec3::ZERO,
        }
    }

    pub fn trigger_entrance(&mut self) {
        self.current_pos = vec3(-8.8, 4.8, 8.6);
        self.current_target = vec3(1.6, 2.0, -3.8);
        self.entrance_timer = 0.9;
    }

    pub fn trigger_action_cut(&mut self, pos: Vec3, target: Vec3, duration: f32) {
        self.action_pos = pos;
        self.action_target = target;
        self.action_focus_timer = duration;
    }

    pub fn update(&mut self, dt: f32, t: f32, shake: Vec3) -> Camera3D {
        if self.entrance_timer > 0.0 {
            self.entrance_timer = (self.entrance_timer - dt).max(0.0);
        }
        let (dest_pos, dest_tgt, speed) = if self.action_focus_timer > 0.0 {
            self.action_focus_timer = (self.action_focus_timer - dt).max(0.0);
            (self.action_pos, self.action_target, 9.0)
        } else if self.entrance_timer > 0.0 {
            (self.goal_pos, self.goal_target, 3.6)
        } else {
            (self.goal_pos, self.goal_target, 6.0)
        };

        let alpha = 1.0 - (-speed * dt).exp();
        self.current_pos = self.current_pos.lerp(dest_pos, alpha);
        self.current_target = self.current_target.lerp(dest_tgt, alpha);

        let sway = vec3((t * 0.72).sin() * 0.06, (t * 1.05).cos() * 0.035, 0.0);

        Camera3D {
            position: self.current_pos + sway + shake,
            up: vec3(0.0, 1.0, 0.0),
            target: self.current_target + shake * 0.25,
            fovy: 42.0_f32.to_radians(),
            projection: Projection::Perspective,
            ..Default::default()
        }
    }
}

pub fn project_to_screen(cam: &Camera3D, world: Vec3, w: f32, h: f32) -> Option<Vec2> {
    let vp = cam.matrix();
    let clip = vp * world.extend(1.0);
    if clip.w <= 0.001 {
        return None;
    }
    let ndc = clip.truncate() / clip.w;
    if ndc.z < -1.0 || ndc.z > 1.2 {
        return None;
    }
    let sx = (ndc.x * 0.5 + 0.5) * w;
    let sy = (1.0 - (ndc.y * 0.5 + 0.5)) * h;
    Some(vec2(sx, sy))
}

pub fn player_world_pos() -> Vec3 {
    vec3(-2.4, 0.0, 2.3)
}

pub fn pvp_my_pos() -> Vec3 {
    vec3(-2.6, 0.0, 2.2)
}

pub fn pvp_opp_pos() -> Vec3 {
    vec3(2.6, 0.0, -2.2)
}

pub fn enemy_world_positions(enemies: &[Combatant]) -> Vec<Vec3> {
    let mut positions = Vec::with_capacity(enemies.len());
    let has_boss = enemies.iter().any(|e| e.visual.is_boss_tier);

    match enemies.len() {
        1 => {
            let y = if enemies[0].visual.is_boss_tier { 1.15 } else { 0.55 };
            let z = if enemies[0].visual.is_boss_tier { -5.35 } else { -2.70 };
            positions.push(vec3(2.2, y, z));
        }
        2 => {
            if has_boss {
                let both_boss = enemies.iter().all(|e| e.visual.is_boss_tier);
                if both_boss {
                    positions.push(vec3(0.4, 1.15, -5.35));
                    positions.push(vec3(4.2, 1.15, -5.35));
                } else {
                    for (i, e) in enemies.iter().enumerate() {
                        if e.visual.is_boss_tier {
                            positions.push(vec3(2.4, 1.15, -5.35));
                        } else {
                            let x = if i == 0 { -0.2 } else { 4.4 };
                            positions.push(vec3(x, 0.55, -2.65));
                        }
                    }
                }
            } else {
                positions.push(vec3(0.1, 0.55, -2.55));
                positions.push(vec3(4.1, 1.15, -5.10));
            }
        }
        _ => {
            positions.push(vec3(-0.6, 0.55, -2.55));
            positions.push(vec3(2.4, 1.15, -5.35));
            positions.push(vec3(5.2, 0.55, -2.75));
        }
    }

    positions
}

pub fn draw_shrine_arena(lib: &ModelLibrary, light: &LightingParams, arena_dim: f32, t: f32) {
    // 1. Looming Blood-Gold Eclipse behind the Grand Brutalist Torii Gate (catches GLSL Bloom!)
    let eclipse_pos = vec3(4.2, 6.6, -24.5);
    let e_r = 4.6;
    // Outer crimson corona + blazing golden eclipse rim + pitch-black inner moon disc
    let corona_col = Color::new(0.95, 0.22, 0.16, 0.92);
    let gold_rim = Color::new(1.0, 0.84, 0.34, 0.98);
    let mut corona_pts = Vec::with_capacity(33);
    let mut corona_w = Vec::with_capacity(33);
    for i in 0..=32 {
        let a = (i as f32 / 32.0) * std::f32::consts::TAU;
        let pulse = 1.0 + (a * 6.0 + t * 1.4).sin() * 0.035;
        corona_pts.push(eclipse_pos + vec3(a.cos() * e_r * pulse, a.sin() * e_r * pulse, 0.0));
        corona_w.push(0.42 + (a * 3.0 - t * 0.9).sin().abs() * 0.28);
    }
    draw_ribbon_3d(&corona_pts, &corona_w, vec3(0.0, 0.0, 1.0), corona_col, gold_rim);
    // Dark eclipse core occluding the ring center
    draw_sphere(eclipse_pos + vec3(0.0, 0.0, 0.35), e_r * 0.88, None, Color::new(0.025, 0.028, 0.040, 1.0));
    // Thin rotating celestial brass halo tilted behind the shrine
    let mut halo_pts = Vec::with_capacity(25);
    let mut halo_w = Vec::with_capacity(25);
    for i in 0..=24 {
        let a = (i as f32 / 24.0) * std::f32::consts::TAU + t * 0.12;
        halo_pts.push(eclipse_pos + vec3(a.cos() * (e_r * 1.45), a.sin() * (e_r * 0.42), a.sin() * 2.0));
        halo_w.push(0.08);
    }
    draw_ribbon_3d(
        &halo_pts,
        &halo_w,
        vec3(0.0, 1.0, 0.0),
        Color::new(0.92, 0.72, 0.28, 0.55),
        Color::new(0.86, 0.18, 0.22, 0.45),
    );

    // 2. Textured PS2 Brutalist Shrine geometry
    lib.arena.draw_lit_textured(
        &lib.textures,
        Mat4::IDENTITY,
        light,
        0.0,
        arena_dim,
        None,
        true,
    );

    // 3. Ambient Drifting Shrine Ash & Glowing Embers floating across the 3D courtyard!
    for i in 0..34 {
        let fi = i as f32;
        let cycle = (t * (0.14 + (i % 5) as f32 * 0.03) + fi * 0.193) % 1.0;
        let x = -6.5 + ((fi * 3.71).sin() * 0.5 + 0.5) * 16.0 + (t * 0.7 + fi).sin() * 0.45;
        let z = -8.5 + ((fi * 2.17).cos() * 0.5 + 0.5) * 14.0;
        let y = 0.2 + cycle * 6.8;
        let alpha = (cycle * 4.0).min(1.0) * ((1.0 - cycle) * 3.0).min(1.0);
        let col = if i % 3 == 0 {
            Color::new(1.0, 0.74, 0.28, alpha * 0.85)
        } else if i % 3 == 1 {
            Color::new(0.95, 0.30, 0.16, alpha * 0.75)
        } else {
            Color::new(0.82, 0.80, 0.78, alpha * 0.45)
        };
        let sz = if i % 3 == 0 { 0.055 } else { 0.040 };
        draw_cube(vec3(x, y, z), Vec3::splat(sz), None, col);
    }

    // Animated warm shrine brazier flames & embers
    draw_brazier_flames(&light.braziers, t);
}

/// Renders the uncluttered Open Colosseum PvP Arena with Blood-Gold Eclipse & corner braziers!
pub fn draw_colosseum_arena(lib: &ModelLibrary, light: &LightingParams, arena_dim: f32, t: f32) {
    // 1. Looming Blood-Gold Eclipse centered cleanly in the Colosseum horizon opening!
    let eclipse_pos = vec3(1.5, 7.8, -28.0);
    let e_r = 5.0;
    let corona_col = Color::new(0.95, 0.22, 0.16, 0.92);
    let gold_rim = Color::new(1.0, 0.84, 0.34, 0.98);
    let mut corona_pts = Vec::with_capacity(33);
    let mut corona_w = Vec::with_capacity(33);
    for i in 0..=32 {
        let a = (i as f32 / 32.0) * std::f32::consts::TAU;
        let pulse = 1.0 + (a * 6.0 + t * 1.4).sin() * 0.032;
        corona_pts.push(eclipse_pos + vec3(a.cos() * e_r * pulse, a.sin() * e_r * pulse, 0.0));
        corona_w.push(0.45 + (a * 3.0 - t * 0.9).sin().abs() * 0.28);
    }
    draw_ribbon_3d(&corona_pts, &corona_w, vec3(0.0, 0.0, 1.0), corona_col, gold_rim);
    draw_sphere(
        eclipse_pos + vec3(0.0, 0.0, 0.35),
        e_r * 0.88,
        None,
        Color::new(0.025, 0.028, 0.040, 1.0),
    );

    // 2. Textured PS2 Open Colosseum geometry
    lib.colosseum.draw_lit_textured(
        &lib.textures,
        Mat4::IDENTITY,
        light,
        0.0,
        arena_dim,
        None,
        true,
    );

    // 3. Subtle drifting arena dust/embers across the circular sand pit
    for i in 0..24 {
        let fi = i as f32;
        let cycle = (t * (0.12 + (i % 5) as f32 * 0.025) + fi * 0.217) % 1.0;
        let ang = fi * 2.39996 + t * 0.08;
        let rad = 2.0 + ((fi * 1.73).sin() * 0.5 + 0.5) * 7.8;
        let y = 0.2 + cycle * 5.8;
        let alpha = (cycle * 4.0).min(1.0) * ((1.0 - cycle) * 3.0).min(1.0);
        let col = if i % 2 == 0 {
            Color::new(1.0, 0.76, 0.30, alpha * 0.75)
        } else {
            Color::new(0.92, 0.26, 0.16, alpha * 0.65)
        };
        draw_cube(vec3(ang.cos() * rad, y, ang.sin() * rad), Vec3::splat(0.045), None, col);
    }

    // 4. Corner Colosseum brazier flames
    draw_brazier_flames(&light.braziers, t);
}

fn draw_brazier_flames(braziers: &[Vec3; 4], t: f32) {
    for (i, &bp) in braziers.iter().enumerate() {
        let fi = i as f32;
        let pulse = 0.85 + (t * 7.8 + fi * 1.9).sin() * 0.20;
        draw_cone_prism_3d(
            bp - vec3(0.0, 0.08, 0.0),
            bp + vec3(0.0, 0.44 * pulse, 0.0),
            0.22,
            0.02,
            5,
            Color::new(0.96, 0.36, 0.08, 0.90),
            Color::new(1.0, 0.86, 0.36, 0.96),
        );
        for k in 0..2 {
            let phase = (t * 0.85 + fi * 0.37 + k as f32 * 0.5) % 1.0;
            let sy = phase * 1.35;
            let sx = (t * 2.8 + fi * 2.1 + k as f32 * 3.0).sin() * 0.16;
            draw_cube(
                bp + vec3(sx, 0.20 + sy, 0.0),
                vec3(0.055, 0.055, 0.055),
                None,
                Color::new(1.0, 0.78, 0.30, (1.0 - phase).clamp(0.0, 1.0)),
            );
        }
    }
}

fn draw_ally_summoning_seal(pos: Vec3, scale: f32, highlight_self: bool, t: f32) {
    let y = pos.y + 0.045;
    let r = 1.08 * scale * if highlight_self { 1.12 + (t * 8.0).sin() * 0.05 } else { 1.0 };
    let gold = if highlight_self {
        Color::new(0.32, 0.92, 0.62, 0.98)
    } else {
        Color::new(0.92, 0.74, 0.26, 0.90)
    };
    let ice_white = Color::new(0.88, 0.94, 0.98, 0.55);

    draw_cylinder_wires(vec3(pos.x, y, pos.z), r, r, 0.02, None, gold);
    draw_cylinder_wires(vec3(pos.x, y + 0.01, pos.z), r * 0.78, r * 0.78, 0.02, None, ice_white);

    let a0 = t * 0.85;
    for k in 0..4 {
        let a = a0 + k as f32 * std::f32::consts::FRAC_PI_2;
        let an = a + std::f32::consts::FRAC_PI_2;
        let p0 = vec3(pos.x + a.cos() * r * 0.96, y + 0.02, pos.z + a.sin() * r * 0.96);
        let p1 = vec3(pos.x + an.cos() * r * 0.96, y + 0.02, pos.z + an.sin() * r * 0.96);
        draw_line_3d(p0, p1, gold);

        let mote_h = ((t * 0.65 + k as f32 * 0.25) % 1.0) * 1.45;
        let mp = vec3(
            pos.x + (a * 1.5).cos() * r * 0.85,
            pos.y + 0.12 + mote_h,
            pos.z + (a * 1.5).sin() * r * 0.85,
        );
        draw_cube(mp, vec3(0.045, 0.045, 0.045), None, Color::new(gold.r, gold.g, gold.b, 1.0 - mote_h / 1.5));
    }
}

/// Renders either a standard `.obj` Vessel or a composite modular Forged Vessel with live sockets & finish palette!
fn draw_unit_geometry(
    lib: &ModelLibrary,
    unit: &Combatant,
    transform: Mat4,
    light: &LightingParams,
    flash: f32,
    dim: f32,
    ally_rim: Option<Vec3>,
    use_braziers: bool,
) {
    if let Some(ref bp) = unit.custom_blueprint {
        let pal = Some(bp.finish.palette());
        let sockets = bp.frame.sockets();

        if let Some(frame_model) = lib.fighters.get(bp.frame.model_id()) {
            frame_model.draw_lit_textured_with_finish(
                &lib.textures,
                transform,
                light,
                flash,
                dim,
                ally_rim,
                use_braziers,
                pal,
            );
        }

        let parts: [(Option<&'static str>, [f32; 3]); 4] = [
            (bp.back.model_id(), sockets.back),
            (bp.tail.model_id(), sockets.tail),
            (bp.crown.model_id(), sockets.crown),
            (bp.weapon.model_id(), sockets.weapon),
        ];

        for (part_id, offset) in parts {
            if let Some(id) = part_id {
                if let Some(part_model) = lib.fighters.get(id) {
                    let part_tf = transform * Mat4::from_translation(Vec3::from_array(offset));
                    part_model.draw_lit_textured_with_finish(
                        &lib.textures,
                        part_tf,
                        light,
                        flash,
                        dim,
                        ally_rim,
                        use_braziers,
                        pal,
                    );
                }
            }
        }
    } else if let Some(model) = lib.fighters.get(unit.visual.model_id) {
        model.draw_lit_textured(
            &lib.textures,
            transform,
            light,
            flash,
            dim,
            ally_rim,
            use_braziers,
        );
    }
}

/// Draws a Vessel on the live 3D Main Menu / Team Coordination / Vessel Forge showcase stage!
pub fn draw_showcase_fighter(
    lib: &ModelLibrary,
    unit: &Combatant,
    pos: Vec3,
    yaw: f32,
    is_hero: bool,
    light: &LightingParams,
    t: f32,
) {
    let s = unit.visual.scale * if is_hero { 1.12 } else { 0.94 };
    draw_cylinder(
        vec3(pos.x, pos.y + 0.02, pos.z),
        0.70 * s,
        0.74 * s,
        0.025,
        None,
        Color::new(0.02, 0.02, 0.03, 0.72),
    );
    if is_hero {
        draw_ally_summoning_seal(pos, s, false, t);
    } else {
        draw_cylinder_wires(
            vec3(pos.x, pos.y + 0.04, pos.z),
            0.82 * s,
            0.82 * s,
            0.02,
            None,
            Color::new(0.92, 0.74, 0.26, 0.42),
        );
    }
    let breath = (t * 2.6).sin();
    let hover = if unit.visual.hover_height > 0.0 {
        unit.visual.hover_height + breath * 0.14
    } else {
        unit.visual.hover_height
    };
    let transform = Mat4::from_translation(pos + vec3(0.0, hover, 0.0))
        * Mat4::from_rotation_y(yaw)
        * Mat4::from_scale(vec3(
            s * (1.0 - breath * 0.015),
            s * (1.0 + breath * 0.03),
            s * (1.0 - breath * 0.015),
        ));
    draw_unit_geometry(
        lib,
        unit,
        transform,
        light,
        0.0,
        1.0,
        Some(vec3(0.98, 0.88, 0.60)),
        true,
    );
}

pub fn draw_fighter_model(
    lib: &ModelLibrary,
    unit: &Combatant,
    base_pos: Vec3,
    is_player: bool,
    is_highlighted: bool,
    motion: &UnitMotionState,
    light: &LightingParams,
    t: f32,
) {
    if !unit.is_alive() {
        return;
    }

    let s = unit.visual.scale;
    let mut anim_pos = base_pos + motion.recoil;
    let mut anim_pitch = 0.0_f32;
    let mut anim_spin = 0.0_f32;

    if let Some(target_pos) = motion.dash_to {
        let u = motion.dash_t.clamp(0.0, 1.0);
        let strike_pt = target_pos.lerp(base_pos, 0.28);
        if u < 0.18 {
            let back = (u / 0.18) * 0.45;
            let dir = (base_pos - target_pos).normalize_or_zero();
            anim_pos += dir * back;
            anim_pitch = -0.18 * (u / 0.18);
        } else if u < 0.52 {
            let k = (u - 0.18) / 0.34;
            let ease = 1.0 - (1.0 - k) * (1.0 - k);
            anim_pos = base_pos.lerp(strike_pt, ease) + vec3(0.0, (k * std::f32::consts::PI).sin() * 1.05, 0.0);
            anim_pitch = 0.28 * (k * std::f32::consts::PI).sin();
        } else {
            let k = (u - 0.52) / 0.48;
            let ease = k * k * (3.0 - 2.0 * k);
            anim_pos = strike_pt.lerp(base_pos, ease) + vec3(0.0, (k * std::f32::consts::PI).sin() * 0.45, 0.0);
        }
    } else if motion.cast_recoil > 0.0 {
        let k = (motion.cast_recoil * std::f32::consts::PI).sin();
        anim_pos.y += k * 0.32;
        anim_pitch = -0.22 * k;
    }

    if motion.drop_in > 0.0 {
        anim_pos.y += motion.drop_in * motion.drop_in * 3.2;
        anim_spin = motion.drop_in * std::f32::consts::TAU;
    }

    draw_cylinder(
        vec3(anim_pos.x, base_pos.y + 0.02, anim_pos.z),
        0.68 * s,
        0.72 * s,
        0.025,
        None,
        Color::new(0.02, 0.02, 0.03, 0.72),
    );

    if is_player {
        draw_ally_summoning_seal(base_pos, s, is_highlighted, t);
    } else {
        let base_r = 0.84 * s;
        draw_cylinder_wires(
            vec3(base_pos.x, base_pos.y + 0.04, base_pos.z),
            base_r,
            base_r,
            0.025,
            None,
            if is_highlighted {
                Color::new(0.94, 0.16, 0.22, 0.96)
            } else {
                Color::new(0.76, 0.14, 0.18, 0.34)
            },
        );
        if is_highlighted {
            let pulse = 1.0 + (t * 6.5).sin() * 0.08;
            draw_cylinder_wires(
                vec3(base_pos.x, base_pos.y + 0.08, base_pos.z),
                1.08 * s * pulse,
                1.08 * s * pulse,
                0.03,
                None,
                Color::new(0.95, 0.93, 0.88, 0.85),
            );
        }
    }

    let breath = (t * 2.8).sin();
    let hover = if unit.visual.hover_height > 0.0 {
        unit.visual.hover_height * (1.0 - motion.down_blend) + breath * 0.14 * (1.0 - motion.down_blend)
    } else {
        unit.visual.hover_height
    };
    let squash_y = 1.0 + breath * 0.035 * (1.0 - motion.down_blend);
    let squash_xz = 1.0 - breath * 0.018 * (1.0 - motion.down_blend);

    let base_yaw = if is_player { 2.38_f32 } else { -0.58_f32 };
    let idle_sway = (t * 1.4).sin() * 0.06 * (1.0 - motion.down_blend);

    let down_tilt_x = motion.down_blend * 0.72;
    let down_tilt_z = motion.down_blend * 0.55;
    let down_drop_y = motion.down_blend * -0.14;

    let transform = Mat4::from_translation(anim_pos + vec3(0.0, hover + down_drop_y, 0.0))
        * Mat4::from_rotation_y(base_yaw + idle_sway + anim_spin)
        * Mat4::from_rotation_x(anim_pitch + down_tilt_x)
        * Mat4::from_rotation_z(down_tilt_z)
        * Mat4::from_scale(vec3(s * squash_xz, s * squash_y, s * squash_xz));

    let dim = 1.0 - motion.down_blend * 0.34;
    let ally_rim = if is_player {
        Some(vec3(0.98, 0.88, 0.58))
    } else {
        None
    };

    draw_unit_geometry(
        lib,
        unit,
        transform,
        light,
        motion.flash,
        dim,
        ally_rim,
        true,
    );

    let center = anim_pos + vec3(0.0, 1.15 * s + hover, 0.0);

    if unit.is_guarding {
        draw_sphere_wires(center, 1.10 * s, None, Color::new(0.32, 0.76, 0.98, 0.78));
    }

    if unit.atk_buff_turns > 0 {
        let ring_y = ((t * 1.6) % 1.0) * 1.9 * s;
        draw_cylinder_wires(
            anim_pos + vec3(0.0, ring_y, 0.0),
            0.90 * s,
            0.90 * s,
            0.04,
            None,
            Color::new(0.95, 0.68, 0.18, 0.88),
        );
    }

    if motion.down_blend > 0.35 {
        let a = t * 5.2;
        let halo = center + vec3(0.0, 0.75 * s, 0.0);
        draw_cylinder_wires(halo, 0.48 * s, 0.48 * s, 0.03, None, Color::new(0.90, 0.16, 0.22, 0.95));
        draw_cube(
            halo + vec3(a.cos() * 0.48 * s, 0.0, a.sin() * 0.48 * s),
            vec3(0.11, 0.11, 0.11),
            None,
            Color::new(0.96, 0.92, 0.84, 1.0),
        );
    }
}

// ==============================================================================
// VOLUMETRIC 3D PS2 SPELL GEOMETRY BUILDERS (NO FLAT MS-PAINT CIRCLES!)
// ==============================================================================

fn color_u8(c: Color) -> [u8; 4] {
    [
        (c.r.clamp(0.0, 1.0) * 255.0) as u8,
        (c.g.clamp(0.0, 1.0) * 255.0) as u8,
        (c.b.clamp(0.0, 1.0) * 255.0) as u8,
        (c.a.clamp(0.0, 1.0) * 255.0) as u8,
    ]
}

fn lerp_color(a: Color, b: Color, t: f32) -> Color {
    Color::new(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        a.a + (b.a - a.a) * t,
    )
}

/// Renders a true 3D triangulated tapered energy ribbon with smooth color gradient!
fn draw_ribbon_3d(pts: &[Vec3], half_widths: &[f32], side_hint: Vec3, col_start: Color, col_end: Color) {
    if pts.len() < 2 {
        return;
    }
    let n = pts.len();
    let mut vertices = Vec::with_capacity(n * 2);
    let mut indices = Vec::with_capacity((n - 1) * 12);

    for i in 0..n {
        let t = i as f32 / (n - 1) as f32;
        let tang = if i == 0 {
            (pts[1] - pts[0]).normalize_or_zero()
        } else if i == n - 1 {
            (pts[n - 1] - pts[n - 2]).normalize_or_zero()
        } else {
            (pts[i + 1] - pts[i - 1]).normalize_or_zero()
        };
        let mut side = tang.cross(side_hint).normalize_or_zero();
        if side.length_squared() < 0.01 {
            side = tang.cross(vec3(1.0, 0.0, 0.0)).normalize_or_zero();
        }
        let hw = half_widths[i];
        let c = color_u8(lerp_color(col_start, col_end, t));
        vertices.push(Vertex {
            position: pts[i] - side * hw,
            uv: Vec2::ZERO,
            color: c,
            normal: vec4(0.0, 1.0, 0.0, 0.0),
        });
        vertices.push(Vertex {
            position: pts[i] + side * hw,
            uv: Vec2::ZERO,
            color: c,
            normal: vec4(0.0, 1.0, 0.0, 0.0),
        });
    }

    for i in 0..(n - 1) {
        let a = (i * 2) as u16;
        let b = a + 1;
        let c = a + 2;
        let d = a + 3;
        // Double-sided ribbon so it's visible from every camera orbit angle
        indices.extend_from_slice(&[a, b, d, a, d, c, a, d, b, a, c, d]);
    }

    draw_mesh(&Mesh {
        vertices,
        indices,
        texture: None,
    });
}

/// Renders a true 3D tapered volumetric prism/beam/flame-cone between `p0` and `p1`!
fn draw_cone_prism_3d(
    p0: Vec3,
    p1: Vec3,
    r0: f32,
    r1: f32,
    sides: usize,
    col0: Color,
    col1: Color,
) {
    let axis = p1 - p0;
    let len = axis.length();
    if len < 0.001 || sides < 3 {
        return;
    }
    let dir = axis / len;
    let ref_v = if dir.y.abs() < 0.9 {
        vec3(0.0, 1.0, 0.0)
    } else {
        vec3(1.0, 0.0, 0.0)
    };
    let u_vec = dir.cross(ref_v).normalize();
    let v_vec = dir.cross(u_vec).normalize();

    let mut vertices = Vec::with_capacity(sides * 2);
    let mut indices = Vec::with_capacity(sides * 6);
    let c0 = color_u8(col0);
    let c1 = color_u8(col1);

    for k in 0..sides {
        let a = (k as f32 / sides as f32) * std::f32::consts::TAU;
        let radial = u_vec * a.cos() + v_vec * a.sin();
        vertices.push(Vertex {
            position: p0 + radial * r0,
            uv: Vec2::ZERO,
            color: c0,
            normal: radial.extend(0.0),
        });
        vertices.push(Vertex {
            position: p1 + radial * r1,
            uv: Vec2::ZERO,
            color: c1,
            normal: radial.extend(0.0),
        });
    }

    for k in 0..sides {
        let kn = (k + 1) % sides;
        let a0 = (k * 2) as u16;
        let a1 = a0 + 1;
        let b0 = (kn * 2) as u16;
        let b1 = b0 + 1;
        indices.extend_from_slice(&[a0, b0, b1, a0, b1, a1]);
    }

    draw_mesh(&Mesh {
        vertices,
        indices,
        texture: None,
    });
}

/// Draws an inscribed rotating Persona/SMT ritual hexagram on the floor under a spell!
fn draw_spell_sigil_3d(center: Vec3, radius: f32, rot: f32, col: Color) {
    let y = center.y + 0.06;
    draw_cylinder_wires(vec3(center.x, y, center.z), radius, radius, 0.02, None, col);
    draw_cylinder_wires(vec3(center.x, y + 0.01, center.z), radius * 0.72, radius * 0.72, 0.02, None, col);
    for tri in 0..2 {
        let off = rot + tri as f32 * (std::f32::consts::PI / 3.0);
        for k in 0..3 {
            let a0 = off + k as f32 * (std::f32::consts::TAU / 3.0);
            let a1 = off + (k + 1) as f32 * (std::f32::consts::TAU / 3.0);
            draw_line_3d(
                vec3(center.x + a0.cos() * radius, y + 0.02, center.z + a0.sin() * radius),
                vec3(center.x + a1.cos() * radius, y + 0.02, center.z + a1.sin() * radius),
                col,
            );
        }
    }
}

pub fn draw_spells_and_sparks_3d(spells: &[SpellEffect3D], sparks: &[Spark3D]) {
    for sp in spells {
        let u = (sp.timer / sp.duration).clamp(0.0, 1.0);
        let fade = (1.0 - u).clamp(0.0, 1.0);
        let punch = (u * 3.5).min(1.0);

        match &sp.kind {
            SpellKind3D::MeleeSlash { origin, target } => {
                // Thick razor-sharp 3D crescent blade ribbon slashing across target + cross burst!
                let dir = (*target - *origin).normalize_or_zero();
                let right = vec3(-dir.z, 0.0, dir.x).normalize_or_zero();
                let center = *target + vec3(0.0, 1.15, 0.0) - dir * 0.32;
                let mut pts = Vec::with_capacity(14);
                let mut widths = Vec::with_capacity(14);
                let sweep = 0.4 + u * 2.6;
                for i in 0..14 {
                    let k = i as f32 / 13.0;
                    let a = -1.2 + k * sweep;
                    let r = 1.65;
                    pts.push(center + right * (a.cos() * r) + vec3(0.0, a.sin() * r * 0.72, 0.0));
                    widths.push((k * std::f32::consts::PI).sin() * 0.34 * fade);
                }
                draw_ribbon_3d(
                    &pts,
                    &widths,
                    dir,
                    Color::new(0.92, 0.16, 0.22, fade * 0.85),
                    Color::new(1.0, 0.98, 0.92, fade),
                );
                // Crisp directional white-hot impact cross-star
                for &(ax, ay) in &[(1.0, 0.45), (-0.9, 0.65)] {
                    let v = (right * ax + vec3(0.0, ay, 0.0)).normalize() * (1.8 * punch);
                    draw_cone_prism_3d(center, center + v, 0.10 * fade, 0.01, 4, WHITE, Color::new(0.95, 0.2, 0.25, fade));
                    draw_cone_prism_3d(center, center - v, 0.10 * fade, 0.01, 4, WHITE, Color::new(0.95, 0.2, 0.25, fade));
                }
            }

            SpellKind3D::FireVortex { target } => {
                // Layered JRPG Fire Eruption: Crimson ground sigil + 3 coiling 3D flame ribbons + faceted triple-core flame spire!
                draw_spell_sigil_3d(
                    *target,
                    1.65 * punch,
                    u * 5.0,
                    Color::new(0.98, 0.36, 0.10, fade * 0.95),
                );

                // 3 interlocking spiraling 3D flame ribbons shooting upward!
                for strand in 0..3 {
                    let mut pts = Vec::with_capacity(16);
                    let mut widths = Vec::with_capacity(16);
                    let base_a = strand as f32 * (std::f32::consts::TAU / 3.0) + u * 11.0;
                    for i in 0..16 {
                        let k = i as f32 / 15.0;
                        let a = base_a + k * 7.5;
                        let r = (1.35 * (1.0 - k * 0.55)) * (0.65 + u * 0.55);
                        let h = k * (4.4 * punch);
                        pts.push(*target + vec3(a.cos() * r, 0.1 + h, a.sin() * r));
                        widths.push((1.0 - k * 0.7) * 0.28 * fade);
                    }
                    draw_ribbon_3d(
                        &pts,
                        &widths,
                        vec3(0.0, 1.0, 0.0),
                        Color::new(0.92, 0.14, 0.08, fade * 0.90),
                        Color::new(1.0, 0.92, 0.42, fade),
                    );
                }

                // Multi-layered faceted erupting flame spire (white-gold core -> amber mid -> jagged crimson crown)
                let spire_h = 3.8 * punch * (1.0 - u * 0.25);
                draw_cone_prism_3d(
                    *target + vec3(0.0, 0.05, 0.0),
                    *target + vec3(0.0, spire_h * 0.95, 0.0),
                    0.52 * fade,
                    0.02,
                    6,
                    Color::new(1.0, 0.96, 0.75, fade * 0.92),
                    Color::new(1.0, 0.65, 0.15, fade * 0.85),
                );
                // 5 jagged outer flame petals blooming around the base
                for k in 0..5 {
                    let a = k as f32 * (std::f32::consts::TAU / 5.0) + u * 3.0;
                    let tip = *target + vec3(a.cos() * (0.95 + u * 0.5), spire_h * 0.65, a.sin() * (0.95 + u * 0.5));
                    draw_cone_prism_3d(
                        *target + vec3(a.cos() * 0.3, 0.05, a.sin() * 0.3),
                        tip,
                        0.32 * fade,
                        0.02,
                        4,
                        Color::new(0.94, 0.22, 0.08, fade * 0.80),
                        Color::new(1.0, 0.72, 0.18, fade * 0.90),
                    );
                }
            }

            SpellKind3D::IceSpikes { target } => {
                // Freezing glacier hex sigil + 7 angled faceted ice crystal spires erupting from the stone!
                draw_spell_sigil_3d(
                    *target,
                    1.75 * punch,
                    -u * 3.0,
                    Color::new(0.68, 0.94, 1.0, fade * 0.95),
                );
                let rise = (u * 3.2).min(1.0);
                let alpha = if u > 0.62 { (1.0 - (u - 0.62) / 0.38).clamp(0.0, 1.0) } else { 1.0 };

                // Central colossal crystal needle
                draw_cone_prism_3d(
                    *target,
                    *target + vec3(0.0, 3.3 * rise, 0.0),
                    0.34,
                    0.02,
                    5,
                    Color::new(0.18, 0.56, 0.88, alpha * 0.88),
                    Color::new(0.92, 0.98, 1.0, alpha),
                );
                // 6 outward-angled jagged glacier shards bursting in a crown!
                for k in 0..6 {
                    let a = k as f32 * (std::f32::consts::TAU / 6.0) + 0.35;
                    let base = *target + vec3(a.cos() * 0.55, 0.0, a.sin() * 0.55);
                    let tip = *target + vec3(a.cos() * (1.45 * rise), (2.2 + (k % 2) as f32 * 0.55) * rise, a.sin() * (1.45 * rise));
                    draw_cone_prism_3d(
                        base,
                        tip,
                        0.26,
                        0.015,
                        5,
                        Color::new(0.24, 0.68, 0.94, alpha * 0.85),
                        Color::new(0.95, 0.99, 1.0, alpha),
                    );
                }
            }

            SpellKind3D::LightningBolt { target } => {
                // Volumetric 3D prism lightning column crashing from sky + 3 jagged forks + crackling ground dome!
                draw_spell_sigil_3d(
                    *target,
                    0.8 + u * 1.9,
                    u * 9.0,
                    Color::new(1.0, 0.86, 0.22, fade),
                );
                let mut prev = *target + vec3(0.0, 8.5, 0.0);
                for step in 1..=7 {
                    let k = step as f32 / 7.0;
                    let jitter = if step == 7 {
                        Vec3::ZERO
                    } else {
                        vec3(
                            ((step as f32 * 11.7 + (u * 18.0).floor() * 3.1).sin()) * 0.62,
                            0.0,
                            ((step as f32 * 8.3 + (u * 18.0).floor() * 2.7).cos()) * 0.62,
                        )
                    };
                    let next = (*target + vec3(0.0, 8.5 * (1.0 - k), 0.0)) + jitter;
                    // Thick white-hot core prism + wider amber outer prism!
                    draw_cone_prism_3d(prev, next, 0.14 * fade, 0.14 * fade, 5, WHITE, Color::new(1.0, 0.96, 0.68, fade));
                    draw_cone_prism_3d(
                        prev,
                        next,
                        0.32 * fade,
                        0.32 * fade,
                        5,
                        Color::new(1.0, 0.82, 0.18, fade * 0.45),
                        Color::new(1.0, 0.72, 0.12, fade * 0.45),
                    );
                    // Jagged side branch forks
                    if step == 3 || step == 5 {
                        let branch_dir = vec3(if step == 3 { 1.4 } else { -1.3 }, -1.5, 0.8);
                        draw_cone_prism_3d(
                            next,
                            next + branch_dir,
                            0.08 * fade,
                            0.01,
                            4,
                            Color::new(1.0, 0.94, 0.52, fade),
                            Color::new(1.0, 0.80, 0.18, fade * 0.5),
                        );
                    }
                    prev = next;
                }
                // Ground plasma blast ring
                draw_cylinder_wires(
                    *target + vec3(0.0, 0.15, 0.0),
                    0.5 + u * 2.5,
                    0.5 + u * 2.5,
                    0.12,
                    None,
                    Color::new(1.0, 0.88, 0.28, fade),
                );
            }

            SpellKind3D::WindCyclone { target } => {
                // 3 wide curved emerald-to-bone 3D blade ribbons spiraling into a razor tornado!
                draw_spell_sigil_3d(*target, 1.5 * punch, u * 10.0, Color::new(0.24, 0.84, 0.56, fade));
                for strand in 0..3 {
                    let mut pts = Vec::with_capacity(18);
                    let mut widths = Vec::with_capacity(18);
                    let a0 = strand as f32 * (std::f32::consts::TAU / 3.0) + u * 15.0;
                    for i in 0..18 {
                        let k = i as f32 / 17.0;
                        let a = a0 + k * 9.0;
                        let r = 0.42 + k * 1.25;
                        pts.push(*target + vec3(a.cos() * r, 0.1 + k * 3.4, a.sin() * r));
                        widths.push((k * std::f32::consts::PI).sin() * 0.26 * fade);
                    }
                    draw_ribbon_3d(
                        &pts,
                        &widths,
                        vec3(0.0, 1.0, 0.0),
                        Color::new(0.18, 0.72, 0.48, fade * 0.90),
                        Color::new(0.86, 0.98, 0.90, fade),
                    );
                }
            }

            SpellKind3D::ShadowEclipse { target } => {
                // Rotating dark crimson floor eclipse + 6 obsidian-crimson spears impaling inward!
                let center = *target + vec3(0.0, 1.25, 0.0);
                draw_spell_sigil_3d(*target, 1.8 * punch, -u * 6.0, Color::new(0.88, 0.12, 0.18, fade));
                for k in 0..6 {
                    let a = k as f32 * (std::f32::consts::TAU / 6.0) + u * 1.5;
                    let outer = center + vec3(a.cos() * 2.4, 0.6 + (k % 2) as f32 * 0.7, a.sin() * 2.4);
                    let tip = outer.lerp(center, (u * 2.2).min(1.0));
                    draw_cone_prism_3d(
                        outer,
                        tip,
                        0.16 * fade,
                        0.02,
                        4,
                        Color::new(0.06, 0.04, 0.06, fade * 0.95),
                        Color::new(0.94, 0.14, 0.22, fade),
                    );
                }
                draw_sphere_wires(center, 0.4 + u * 1.6, None, Color::new(0.92, 0.14, 0.22, fade));
            }

            SpellKind3D::EarthQuake { target } => {
                // Tectonic Seismic Eruption: Golden-ochre fault sigil + 7 erupting basalt monolith spikes + flying rock debris!
                let rise = (u * 3.8).min(1.0);
                let alpha = if u > 0.65 {
                    (1.0 - (u - 0.65) / 0.35).clamp(0.0, 1.0)
                } else {
                    1.0
                };
                draw_spell_sigil_3d(
                    *target,
                    0.9 + u * 2.1,
                    u * 2.2,
                    Color::new(0.92, 0.66, 0.24, fade * 0.96),
                );
                // Tectonic shockwave ground crack rings
                draw_cylinder_wires(
                    *target + vec3(0.0, 0.10, 0.0),
                    0.6 + u * 2.8,
                    0.6 + u * 2.8,
                    0.10,
                    None,
                    Color::new(0.86, 0.56, 0.22, fade * 0.90),
                );

                // Central colossal basalt spire jutting straight through target
                draw_cone_prism_3d(
                    *target - vec3(0.0, 0.15, 0.0),
                    *target + vec3(0.0, 3.2 * rise, 0.0),
                    0.50,
                    0.06,
                    6,
                    Color::new(0.24, 0.19, 0.15, alpha * 0.98),
                    Color::new(0.88, 0.64, 0.28, alpha),
                );

                // 6 surrounding angled obsidian-ochre stone monoliths exploding outward
                for k in 0..6 {
                    let a = k as f32 * (std::f32::consts::TAU / 6.0) + 0.22;
                    let base = *target + vec3(a.cos() * 0.62, -0.10, a.sin() * 0.62);
                    let h = (2.1 + (k % 2) as f32 * 0.70) * rise;
                    let tip = *target + vec3(a.cos() * (1.55 * rise), h, a.sin() * (1.55 * rise));
                    draw_cone_prism_3d(
                        base,
                        tip,
                        0.36,
                        0.05,
                        5,
                        Color::new(0.20, 0.16, 0.13, alpha * 0.96),
                        Color::new(0.76, 0.52, 0.24, alpha),
                    );
                    // Glowing magma-gold fault rib on each stone spike
                    draw_cone_prism_3d(
                        base + vec3(0.0, 0.1, 0.0),
                        tip,
                        0.10 * alpha,
                        0.02,
                        4,
                        Color::new(1.0, 0.80, 0.30, alpha * 0.92),
                        Color::new(1.0, 0.92, 0.52, alpha),
                    );
                }

                // 8 shattered basalt rock chunks lofted upward with gravity arc
                for k in 0..8 {
                    let fk = k as f32;
                    let a = fk * 0.785 + 0.4;
                    let dist = 0.5 + u * (2.2 + (k % 3) as f32 * 0.55);
                    let y = (u * (4.8 + (k % 2) as f32 * 1.4) - u * u * 3.6).max(0.08);
                    let sz = (0.14 + (k % 3) as f32 * 0.05) * fade.max(0.25);
                    draw_cube(
                        *target + vec3(a.cos() * dist, y, a.sin() * dist),
                        vec3(sz * 1.2, sz * 0.9, sz),
                        None,
                        Color::new(0.54, 0.40, 0.24, fade),
                    );
                }
            }

            SpellKind3D::SupportPillar { target, color } => {
                // Ascending faceted golden/jade summoning pillar + 2 rising helix ribbons!
                draw_spell_sigil_3d(*target, 1.45, u * 4.0, Color::new(color.r, color.g, color.b, fade));
                for strand in 0..2 {
                    let mut pts = Vec::with_capacity(14);
                    let mut widths = Vec::with_capacity(14);
                    let a0 = strand as f32 * std::f32::consts::PI + u * 8.0;
                    for i in 0..14 {
                        let k = i as f32 / 13.0;
                        let a = a0 + k * 6.0;
                        pts.push(*target + vec3(a.cos() * 0.95, k * 3.4 * punch, a.sin() * 0.95));
                        widths.push((1.0 - k * 0.6) * 0.18 * fade);
                    }
                    draw_ribbon_3d(
                        &pts,
                        &widths,
                        vec3(0.0, 1.0, 0.0),
                        Color::new(color.r, color.g, color.b, fade * 0.9),
                        Color::new(1.0, 0.98, 0.90, fade),
                    );
                }
            }

            SpellKind3D::ParryCounter { player, enemy } => {
                // Blinding Golden Deflection Dome around Player + Razor Gold-Crimson Counter Beam into Enemy!
                draw_spell_sigil_3d(*player, 0.9 + u * 2.0, u * 10.0, Color::new(1.0, 0.88, 0.34, fade));
                draw_sphere_wires(
                    *player + vec3(0.0, 1.1, 0.0),
                    0.8 + u * 1.9,
                    None,
                    Color::new(1.0, 0.92, 0.52, fade),
                );
                let p0 = *player + vec3(0.0, 1.15, 0.0);
                let p1 = *enemy + vec3(0.0, 1.25, 0.0);
                draw_cone_prism_3d(
                    p0,
                    p1,
                    0.18 * fade,
                    0.04,
                    5,
                    Color::new(1.0, 0.98, 0.88, fade),
                    Color::new(1.0, 0.78, 0.22, fade),
                );
                // X-slash burst on enemy
                let ctr = p1;
                for &(ax, ay) in &[(1.0, 0.7), (-1.0, 0.7)] {
                    let v = vec3(ax, ay, 0.4).normalize() * (2.1 * punch);
                    draw_cone_prism_3d(ctr - v, ctr + v, 0.03, 0.16 * fade, 4, Color::new(1.0, 0.82, 0.22, fade), WHITE);
                }
            }

            SpellKind3D::AllOutStorm { centers } => {
                // Massive crimson & white-hot crisscross blade ribbons ripping through EVERY enemy!
                for (i, &c) in centers.iter().enumerate() {
                    let ctr = c + vec3(0.0, 1.25, 0.0);
                    draw_spell_sigil_3d(c, 1.9, u * 12.0 + i as f32, Color::new(0.94, 0.14, 0.22, fade));
                    for s in 0..3 {
                        let a = i as f32 * 1.2 + s as f32 * 2.094 + u * 4.5;
                        let v = vec3(a.cos() * 2.9, (a * 1.3).sin() * 1.9, a.sin() * 1.8);
                        draw_cone_prism_3d(
                            ctr - v,
                            ctr + v,
                            0.02,
                            0.18 * fade,
                            4,
                            Color::new(0.94, 0.14, 0.22, fade),
                            Color::new(1.0, 0.96, 0.90, fade),
                        );
                    }
                }
            }
        }
    }

    // 3D particle sparks
    for s in sparks {
        let a = (s.life / s.max_life).clamp(0.0, 1.0);
        let mut c = s.color;
        c.a = a;
        draw_cube(s.pos, Vec3::splat(s.size * a.max(0.35)), None, c);
    }
}
