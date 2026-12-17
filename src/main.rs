mod battle;
mod custom_vessel;
mod data;
mod fusion;
mod net_pvp;
mod obj_loader;
mod postfx;
mod pvp_battle;
mod render3d;
mod types;

use battle::{ActiveClash, BattleEvent, BattlePhase, BattleState, ClashGrade, ClashKind, ParryKey, Side};
use custom_vessel::{
    BackPart, CrownPart, StatDelta, TailPart, VesselBlueprint, VesselFinish, VesselFrame,
    WeaponPart, custom_vessel_save_path,
};
use data::canonical_vessel_catalog;
use fusion::{
    PREMADE_COUNT, RosterFusionState, fusion_save_path, is_fused_idx, premade_nature, preview_fusion,
};
use macroquad::prelude::*;
use net_pvp::{
    DEFAULT_PVP_PORT, LanBrowser, NetEvent, PvpMsg, PvpSession, cloud_relay_status,
    detect_local_ipv4,
};
use obj_loader::LightingParams;
use postfx::PostFxPipeline;
use pvp_battle::{PvpBattleState, PvpEvent, PvpPhase, PvpSide};
use render3d::{
    CameraRig, ModelLibrary, Spark3D, SpellEffect3D, SpellKind3D, UnitMotionState,
    draw_colosseum_arena, draw_fighter_model, draw_showcase_fighter, draw_shrine_arena,
    draw_spells_and_sparks_3d, enemy_world_positions, player_world_pos, project_to_screen,
    pvp_my_pos, pvp_opp_pos, spawn_hit_sparks,
};
use types::{Affinity, Combatant, Element, SkillKind, SkillTarget};

// ==============================================================================
// PERSONA x SMT BRUTALIST TOKENS (Zero violet, obsidian/bone + 1 crimson accent)
// ==============================================================================
const C_BG_SKY: Color = Color::new(0.048, 0.054, 0.078, 1.0);
const C_INK_DARK: Color = Color::new(0.055, 0.058, 0.072, 0.90);
const C_INK_CARD: Color = Color::new(0.088, 0.092, 0.112, 0.92);
const C_INK_HOVER: Color = Color::new(0.145, 0.150, 0.178, 0.96);
const C_HAIRLINE: Color = Color::new(0.937, 0.925, 0.902, 0.18);
const C_BONE: Color = Color::new(0.945, 0.930, 0.900, 1.0);
const C_MUTED: Color = Color::new(0.620, 0.630, 0.675, 1.0);
const C_CRIMSON: Color = Color::new(0.863, 0.145, 0.215, 1.0);
const C_CRIMSON_HI: Color = Color::new(0.955, 0.205, 0.275, 1.0);
const C_ALLY_GOLD: Color = Color::new(0.925, 0.745, 0.255, 1.0);
const C_HP_OK: Color = Color::new(0.24, 0.78, 0.50, 1.0);
const C_HP_MID: Color = Color::new(0.92, 0.70, 0.18, 1.0);
const C_SP_BLUE: Color = Color::new(0.28, 0.68, 0.92, 1.0);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AppScreen {
    MainMenu,
    TeamSelect,
    FusionAltar,
    VesselForge,
    PvpLobby,
    PvpBattle,
    Battle,
}

struct FusionAltarState {
    pick_a: Option<usize>,
    pick_b: Option<usize>,
    reset_confirm_timer: f32,
    toast_msg: String,
    toast_timer: f32,
    toast_is_err: bool,
    impact_pulse: f32,
    sparks: Vec<Spark3D>,
    return_to: AppScreen,
}

impl FusionAltarState {
    fn new() -> Self {
        Self {
            pick_a: Some(6), // Craghorn (Earth)
            pick_b: Some(0), // Pyrokit (Fire) -> instant LAVA preview!
            reset_confirm_timer: 0.0,
            toast_msg: String::new(),
            toast_timer: 0.0,
            toast_is_err: false,
            impact_pulse: 0.0,
            sparks: Vec::new(),
            return_to: AppScreen::MainMenu,
        }
    }

    fn sanitize_picks(&mut self, fusion: &RosterFusionState) {
        if self.pick_a.is_some_and(|i| i >= PREMADE_COUNT || fusion.is_sacrificed(i)) {
            self.pick_a = None;
        }
        if self.pick_b.is_some_and(|i| i >= PREMADE_COUNT || fusion.is_sacrificed(i)) {
            self.pick_b = None;
        }
        if self.pick_a.is_some() && self.pick_a == self.pick_b {
            self.pick_b = None;
        }
    }

    fn set_toast(&mut self, msg: impl Into<String>, is_err: bool) {
        self.toast_msg = msg.into();
        self.toast_timer = 3.0;
        self.toast_is_err = is_err;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LobbyFocus {
    None,
    Callsign,
    JoinIp,
}

struct PvpLobbyState {
    callsign: String,
    join_ip: String,
    focus: LobbyFocus,
    session: Option<PvpSession>,
    browser: LanBrowser,
    opp_name: Option<String>,
    opp_slots: [usize; 3],
    opp_custom: Option<VesselBlueprint>,
    status_msg: String,
    status_is_err: bool,
    sent_hello: bool,
    my_rematch: bool,
    opp_rematch: bool,
    battle: Option<PvpBattleState>,
    ui: UiState,
}

impl PvpLobbyState {
    fn new() -> Self {
        Self {
            callsign: "Duelist".to_string(),
            join_ip: if cfg!(target_arch = "wasm32") {
                String::new()
            } else {
                format!("127.0.0.1:{}", DEFAULT_PVP_PORT)
            },
            focus: LobbyFocus::None,
            session: None,
            browser: LanBrowser::new(),
            opp_name: None,
            opp_slots: [1, 2, 4],
            opp_custom: None,
            status_msg: if cfg!(target_arch = "wasm32") {
                "Create a Cloud Room or 1-click Join from the Live Room Browser!".to_string()
            } else {
                "Host a LAN room or join a friend's IP below.".to_string()
            },
            status_is_err: false,
            sent_hello: false,
            my_rematch: false,
            opp_rematch: false,
            battle: None,
            ui: UiState::new(1),
        }
    }

    fn disconnect(&mut self, msg: &str, is_err: bool) {
        if let Some(ref mut sess) = self.session {
            let _ = sess.send(&PvpMsg::Leave);
        }
        self.session = None;
        self.opp_name = None;
        self.opp_custom = None;
        self.sent_hello = false;
        self.my_rematch = false;
        self.opp_rematch = false;
        self.battle = None;
        self.status_msg = msg.to_string();
        self.status_is_err = is_err;
    }

    fn build_opp_party(&self, roster: &[Combatant]) -> Vec<Combatant> {
        let mut party: Vec<Combatant> = self
            .opp_slots
            .iter()
            .filter_map(|&idx| roster.get(idx).cloned())
            .collect();
        let custom = self
            .opp_custom
            .clone()
            .unwrap_or_else(VesselBlueprint::default);
        party.push(custom.build_combatant());
        party
    }

    fn start_duel(&mut self, squad: &SquadConfig, i_go_first: bool) {
        let my_party = squad.build_party();
        let opp_party = self.build_opp_party(&squad.roster);
        let opp_n = self
            .opp_name
            .clone()
            .unwrap_or_else(|| "Challenger".to_string());
        self.battle = Some(PvpBattleState::new(
            self.callsign.clone(),
            opp_n,
            my_party,
            opp_party,
            i_go_first,
        ));
        self.ui = UiState::new(1);
        self.ui.cam_rig.current_pos = vec3(-7.6, 3.8, 7.6);
        self.ui.cam_rig.goal_pos = vec3(-6.4, 3.0, 6.8);
        self.ui.cam_rig.goal_target = vec3(0.4, 1.25, -0.3);
        self.my_rematch = false;
        self.opp_rematch = false;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ForgeTab {
    Frame,
    Back,
    Tail,
    Crown,
    Weapon,
    Finish,
}

impl ForgeTab {
    const ALL: [ForgeTab; 6] = [
        ForgeTab::Frame,
        ForgeTab::Back,
        ForgeTab::Tail,
        ForgeTab::Crown,
        ForgeTab::Weapon,
        ForgeTab::Finish,
    ];

    fn label(self) -> &'static str {
        match self {
            ForgeTab::Frame => "FRAME",
            ForgeTab::Back => "BACK",
            ForgeTab::Tail => "TAIL",
            ForgeTab::Crown => "CROWN",
            ForgeTab::Weapon => "WEAPON",
            ForgeTab::Finish => "FINISH",
        }
    }
}

struct ForgeState {
    tab: ForgeTab,
    yaw: f32,
    dragging: bool,
    last_mx: f32,
    editing_name: bool,
    sparks: Vec<Spark3D>,
    impact_pulse: f32,
    save_toast: f32,
    return_to: AppScreen,
    name_seed: usize,
}

impl ForgeState {
    fn new() -> Self {
        Self {
            tab: ForgeTab::Tail,
            yaw: -0.68,
            dragging: false,
            last_mx: 0.0,
            editing_name: false,
            sparks: Vec::new(),
            impact_pulse: 0.0,
            save_toast: 0.0,
            return_to: AppScreen::TeamSelect,
            name_seed: 0,
        }
    }

    fn trigger_forge_pulse(&mut self, color: Color, t: f32) {
        self.impact_pulse = 0.72;
        self.save_toast = 2.0;
        spawn_hit_sparks(&mut self.sparks, vec3(0.0, 1.25, 1.3), color, 22, t);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MenuTab {
    Skills,
    Switch,
    Items,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HoverTargetPreview {
    SelectedEnemy,
    AllEnemies,
    SelfAlly,
}

struct FontSet {
    ui: Option<Font>,
    display: Option<Font>,
}

impl FontSet {
    fn load() -> Self {
        #[cfg(target_arch = "wasm32")]
        {
            Self {
                ui: None,
                display: None,
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let ui = std::fs::read(r"C:\Windows\Fonts\bahnschrift.ttf")
                .ok()
                .and_then(|b| load_ttf_font_from_bytes(&b).ok())
                .or_else(|| {
                    std::fs::read(r"C:\Windows\Fonts\segoeuib.ttf")
                        .ok()
                        .and_then(|b| load_ttf_font_from_bytes(&b).ok())
                });
            let display = std::fs::read(r"C:\Windows\Fonts\impact.ttf")
                .ok()
                .and_then(|b| load_ttf_font_from_bytes(&b).ok())
                .or_else(|| ui.clone());
            Self { ui, display }
        }
    }

    fn draw(&self, text: &str, x: f32, y: f32, size: u16, color: Color) {
        draw_text_ex(
            text,
            x,
            y,
            TextParams {
                font: self.ui.as_ref(),
                font_size: size,
                color,
                ..Default::default()
            },
        );
    }

    fn draw_display(&self, text: &str, x: f32, y: f32, size: u16, color: Color) {
        draw_text_ex(
            text,
            x,
            y,
            TextParams {
                font: self.display.as_ref(),
                font_size: size,
                color,
                ..Default::default()
            },
        );
    }

    fn measure(&self, text: &str, size: u16, display: bool) -> TextDimensions {
        let f = if display {
            self.display.as_ref()
        } else {
            self.ui.as_ref()
        };
        measure_text(text, f, size, 1.0)
    }
}

fn draw_blade(x: f32, y: f32, w: f32, h: f32, skew: f32, fill: Color) {
    let tl = vec2(x, y);
    let tr = vec2(x + w, y);
    let br = vec2(x + w - skew, y + h);
    let bl = vec2(x, y + h);
    draw_triangle(tl, tr, br, fill);
    draw_triangle(tl, br, bl, fill);
}

fn draw_blade_outline(x: f32, y: f32, w: f32, h: f32, skew: f32, thickness: f32, color: Color) {
    let tl = vec2(x, y);
    let tr = vec2(x + w, y);
    let br = vec2(x + w - skew, y + h);
    let bl = vec2(x, y + h);
    draw_line(tl.x, tl.y, tr.x, tr.y, thickness, color);
    draw_line(tr.x, tr.y, br.x, br.y, thickness, color);
    draw_line(br.x, br.y, bl.x, bl.y, thickness, color);
    draw_line(bl.x, bl.y, tl.x, tl.y, thickness, color);
}

fn draw_right_plaque(x: f32, y: f32, w: f32, h: f32, skew: f32, fill: Color) {
    let tl = vec2(x + skew, y);
    let tr = vec2(x + w, y);
    let br = vec2(x + w, y + h);
    let bl = vec2(x, y + h);
    draw_triangle(tl, tr, br, fill);
    draw_triangle(tl, br, bl, fill);
}

fn draw_right_plaque_outline(x: f32, y: f32, w: f32, h: f32, skew: f32, thickness: f32, color: Color) {
    let tl = vec2(x + skew, y);
    let tr = vec2(x + w, y);
    let br = vec2(x + w, y + h);
    let bl = vec2(x, y + h);
    draw_line(tl.x, tl.y, tr.x, tr.y, thickness, color);
    draw_line(tr.x, tr.y, br.x, br.y, thickness, color);
    draw_line(br.x, br.y, bl.x, bl.y, thickness, color);
    draw_line(bl.x, bl.y, tl.x, tl.y, thickness, color);
}

struct FloatingText {
    world_pos: Vec3,
    rise: f32,
    text: String,
    color: Color,
    timer: f32,
    max_time: f32,
}

struct BannerPopup {
    text: String,
    color: Color,
    timer: f32,
    max_time: f32,
}

struct UiState {
    tab: MenuTab,
    focused_skill: usize,
    reveal_all_affinities: bool,
    enemy_step_timer: f32,
    hitstop_timer: f32,
    shader_impact: f32,
    shader_clash: f32,
    screen_flash: f32,
    screen_flash_col: Color,
    arena_dim: f32,
    shake_timer: f32,
    shake_intensity: f32,
    player_motion: UnitMotionState,
    enemy_motions: Vec<UnitMotionState>,
    spells: Vec<SpellEffect3D>,
    sparks: Vec<Spark3D>,
    popups: Vec<FloatingText>,
    banner: Option<BannerPopup>,
    cam_rig: CameraRig,
    camera_orbit_offset: f32,
    elapsed: f32,
    demo_switch_hover: Option<usize>,
}

impl UiState {
    fn new(enemy_count: usize) -> Self {
        Self {
            tab: MenuTab::Skills,
            focused_skill: 0,
            reveal_all_affinities: false,
            enemy_step_timer: 0.0,
            hitstop_timer: 0.0,
            shader_impact: 0.0,
            shader_clash: 0.0,
            screen_flash: 0.0,
            screen_flash_col: C_CRIMSON,
            arena_dim: 1.0,
            shake_timer: 0.0,
            shake_intensity: 0.0,
            player_motion: UnitMotionState::default(),
            enemy_motions: vec![UnitMotionState::default(); enemy_count],
            spells: Vec::new(),
            sparks: Vec::new(),
            popups: Vec::new(),
            banner: None,
            cam_rig: CameraRig::new(),
            camera_orbit_offset: 0.0,
            elapsed: 0.0,
            demo_switch_hover: None,
        }
    }
}

struct SquadConfig {
    /// Full canonical 17-Vessel catalog (0..9 Premades + 9..17 Nature-Combo Fusions)
    roster: Vec<Combatant>,
    /// Persistent sacrifice & unlocked Nature-Combo fusion state (`roster_fusion.cfg`)
    fusion: RosterFusionState,
    /// Canonical indices into `roster` for Slots 1..=3 (`selected[0]` is Lead)
    selected: [usize; 3],
    /// Slot 4 is exclusively bound to the player's Forged Custom Vessel!
    custom_vessel: VesselBlueprint,
    /// Currently inspected Vessel in Team Coordination (`None` = inspecting Slot 4 Forged Vessel)
    inspected: Option<usize>,
    /// Active roster slot (0..=2) being replaced when clicking a roster Vessel
    active_slot: usize,
    /// Encounter Gauntlet (false) vs Boss Rush (true)
    boss_rush: bool,
}

impl SquadConfig {
    fn new() -> Self {
        let custom_vessel = VesselBlueprint::load_from_disk(custom_vessel_save_path());
        let fusion = RosterFusionState::load_from_disk(fusion_save_path());
        let mut s = Self {
            roster: canonical_vessel_catalog(),
            fusion,
            selected: [0, 3, 6], // Pyrokit, Solblade, Craghorn + Slot 4 Custom Vessel!
            custom_vessel,
            inspected: None, // Showcase the player's Forged Custom Vessel immediately!
            active_slot: 0,
            boss_rush: false,
        };
        s.ensure_valid_selection();
        s
    }

    fn available_roster_indices(&self) -> Vec<usize> {
        self.fusion.available_indices()
    }

    fn ensure_valid_selection(&mut self) {
        let avail = self.fusion.available_indices();
        for slot in 0..3 {
            if !avail.contains(&self.selected[slot]) {
                if let Some(&pick) = avail
                    .iter()
                    .rev() // prefer unlocked fused vessels first!
                    .find(|&&cand| !self.selected.contains(&cand))
                {
                    self.selected[slot] = pick;
                } else if let Some(&fallback) = avail.first() {
                    self.selected[slot] = fallback;
                }
            }
        }
        // Deduplicate slots if two ended up equal
        for i in 0..3 {
            for j in (i + 1)..3 {
                if self.selected[i] == self.selected[j] {
                    if let Some(&pick) = avail.iter().find(|&&cand| !self.selected.contains(&cand)) {
                        self.selected[j] = pick;
                    }
                }
            }
        }
        if let Some(insp) = self.inspected {
            if !avail.contains(&insp) {
                self.inspected = Some(self.selected[0]);
            }
        }
    }

    fn save_fusion(&self) {
        let _ = self.fusion.save_to_disk(fusion_save_path());
    }

    fn execute_fusion(&mut self, a: usize, b: usize) -> Result<fusion::FusionRecipe, &'static str> {
        let recipe = self.fusion.execute_fusion(a, b)?;
        // Immediately slot the newly awakened Nature-Combo Vessel into any sacrificed slot!
        let mut placed = false;
        for slot in 0..3 {
            if self.selected[slot] == a || self.selected[slot] == b {
                if !placed {
                    self.selected[slot] = recipe.result_idx;
                    placed = true;
                } else {
                    self.selected[slot] = usize::MAX;
                }
            }
        }
        if !placed {
            self.selected[0] = recipe.result_idx;
        }
        self.ensure_valid_selection();
        self.inspected = Some(recipe.result_idx);
        self.save_fusion();
        Ok(recipe)
    }

    fn reset_fusions(&mut self) {
        self.fusion.reset();
        self.selected = [0, 3, 6];
        self.inspected = Some(6);
        self.save_fusion();
    }

    fn custom_combatant(&self) -> Combatant {
        self.custom_vessel.build_combatant()
    }

    fn build_party(&self) -> Vec<Combatant> {
        let mut party: Vec<Combatant> = self
            .selected
            .iter()
            .filter_map(|&idx| self.roster.get(idx).cloned())
            .collect();
        party.push(self.custom_combatant());
        party
    }

    fn save_custom_vessel(&self) {
        let _ = self.custom_vessel.save_to_disk(custom_vessel_save_path());
    }

    fn slot_of(&self, roster_idx: usize) -> Option<usize> {
        self.selected.iter().position(|&x| x == roster_idx)
    }

    fn assign_to_squad(&mut self, roster_idx: usize) {
        if let Some(existing_slot) = self.slot_of(roster_idx) {
            self.selected.swap(existing_slot, self.active_slot);
        } else {
            self.selected[self.active_slot] = roster_idx;
            self.active_slot = (self.active_slot + 1) % 3;
        }
    }

    fn team_has_element(&self, el: Element) -> bool {
        let custom = self.custom_combatant();
        let has_offensive = |c: &Combatant| {
            c.skills.iter().any(|s| {
                s.element == el
                    && matches!(
                        s.kind,
                        SkillKind::Damage { .. }
                            | SkillKind::Drain { .. }
                            | SkillKind::SpSiphon { .. }
                            | SkillKind::ArmorBreak { .. }
                    )
            })
        };
        has_offensive(&custom)
            || self
                .selected
                .iter()
                .any(|&idx| self.roster.get(idx).is_some_and(has_offensive))
    }
}

fn rgba(c: [f32; 4]) -> Color {
    Color::new(c[0], c[1], c[2], c[3])
}

fn window_conf() -> Conf {
    Conf {
        window_title: "ASHVEIL - PS2 3D Vessel Clash RPG".to_string(),
        window_width: 1280,
        window_height: 760,
        window_resizable: true,
        sample_count: 4,
        ..Default::default()
    }
}

struct ShotCfg {
    path: String,
    screen: AppScreen,
    wave: Option<usize>,
    demo_attack: Option<usize>,
    demo_clash: bool,
    demo_parry_clash: bool,
    demo_switch_hover: bool,
    demo_fusion: bool,
    demo_lava: bool,
    demo_custom_earth: bool,
    demo_pvp_colosseum: bool,
}

fn parse_screenshot_arg() -> Option<ShotCfg> {
    #[cfg(target_arch = "wasm32")]
    {
        return None;
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let args: Vec<String> = std::env::args().collect();
    let mut path = None;
    let mut screen = AppScreen::MainMenu;
    let mut wave = None;
    let mut demo_attack = None;
    let mut demo_clash = false;
    let mut demo_parry_clash = false;
    let mut demo_switch_hover = false;
    let mut demo_fusion = false;
    let mut demo_lava = false;
    let mut demo_custom_earth = false;
    let mut demo_pvp_colosseum = false;
    let mut i = 1;
    while i < args.len() {
        if args[i] == "--screenshot" && i + 1 < args.len() {
            path = Some(args[i + 1].clone());
            i += 2;
        } else if args[i] == "--screen" && i + 1 < args.len() {
            screen = match args[i + 1].as_str() {
                "team" => AppScreen::TeamSelect,
                "fusion" => AppScreen::FusionAltar,
                "forge" => AppScreen::VesselForge,
                "pvp-lobby" => AppScreen::PvpLobby,
                "battle" => AppScreen::Battle,
                _ => AppScreen::MainMenu,
            };
            i += 2;
        } else if args[i] == "--wave" && i + 1 < args.len() {
            wave = args[i + 1].parse::<usize>().ok();
            screen = AppScreen::Battle;
            i += 2;
        } else if args[i] == "--demo-attack" {
            let skill_i = args
                .get(i + 1)
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(1);
            demo_attack = Some(skill_i);
            screen = AppScreen::Battle;
            i += 1;
        } else if args[i] == "--demo-clash" {
            demo_clash = true;
            screen = AppScreen::Battle;
            i += 1;
        } else if args[i] == "--demo-parry-clash" {
            demo_parry_clash = true;
            screen = AppScreen::Battle;
            i += 1;
        } else if args[i] == "--demo-switch-hover" {
            demo_switch_hover = true;
            screen = AppScreen::Battle;
            i += 1;
        } else if args[i] == "--demo-fusion" {
            demo_fusion = true;
            screen = AppScreen::FusionAltar;
            i += 1;
        } else if args[i] == "--demo-lava" {
            demo_lava = true;
            screen = AppScreen::Battle;
            i += 1;
        } else if args[i] == "--demo-custom-earth" {
            demo_custom_earth = true;
            screen = AppScreen::Battle;
            i += 1;
        } else if args[i] == "--demo-pvp-colosseum" {
            demo_pvp_colosseum = true;
            screen = AppScreen::PvpBattle;
            i += 1;
        } else {
            i += 1;
        }
    }
    path.map(|p| ShotCfg {
        path: p,
        screen,
        wave,
        demo_attack,
        demo_clash,
        demo_parry_clash,
        demo_switch_hover,
        demo_fusion,
        demo_lava,
        demo_custom_earth,
        demo_pvp_colosseum,
    })
    }
}

fn start_new_battle(squad: &SquadConfig) -> (BattleState, UiState) {
    let battle = BattleState::new_with_party(squad.build_party(), squad.boss_rush);
    let ui = UiState::new(battle.enemies.len());
    (battle, ui)
}

#[macroquad::main(window_conf)]
async fn main() {
    let models = ModelLibrary::load_embedded();
    let fonts = FontSet::load();
    let mut postfx = PostFxPipeline::new(screen_width() as u32, screen_height() as u32);
    let mut squad = SquadConfig::new();
    let mut forge = ForgeState::new();
    let mut fusion_ui = FusionAltarState::new();
    let mut pvp = PvpLobbyState::new();
    let shot_cfg = parse_screenshot_arg();

    let mut screen = shot_cfg
        .as_ref()
        .map(|c| c.screen)
        .unwrap_or(AppScreen::MainMenu);
    let (mut battle, mut ui) = start_new_battle(&squad);

    if let Some(cfg) = &shot_cfg {
        if let Some(target_wave) = cfg.wave {
            while battle.current_wave < target_wave && battle.current_wave + 1 < battle.waves.len() {
                battle.phase = BattlePhase::WaveCleared;
                battle.advance_wave();
            }
            ui = UiState::new(battle.enemies.len());
        }
        if cfg.demo_custom_earth && battle.party.len() >= 4 {
            battle.active_party_idx = 3;
            battle.selected_enemy = 1.min(battle.enemies.len().saturating_sub(1));
        }
        if cfg.demo_switch_hover {
            ui.tab = MenuTab::Switch;
            ui.reveal_all_affinities = true;
            battle.parry_cooldown = 1;
            ui.demo_switch_hover = Some(3.min(battle.party.len().saturating_sub(1)));
        }
        if cfg.demo_fusion {
            fusion_ui.pick_a = Some(6); // Craghorn (Earth)
            fusion_ui.pick_b = Some(0); // Pyrokit (Fire) -> Magmarok (Lava!)
        }
        if cfg.demo_lava {
            if let Some(magma) = squad.roster.get(9).cloned() {
                battle.party[0] = magma;
                battle.active_party_idx = 0;
            }
        }
        if cfg.demo_pvp_colosseum {
            pvp.callsign = "KuroHost".to_string();
            pvp.opp_name = Some("RivalZero".to_string());
            pvp.opp_slots = [1, 2, 4];
            pvp.opp_custom = Some(VesselBlueprint {
                name: "Valkor".to_string(),
                frame: VesselFrame::Golem,
                back: BackPart::VolcanicSpines,
                tail: TailPart::SeismicSpikes,
                crown: CrownPart::BoneHalo,
                weapon: WeaponPart::Greatsword,
                finish: VesselFinish::AlabasterGold,
            });
            pvp.start_duel(&squad, true);
            if let Some(ref mut pb) = pvp.battle {
                pb.my_active = 3; // Showcase Forged Kurogane vs Forged Valkor!
                pb.opp_active = 3;
            }
        }
    }

    let mut frame_count: u32 = 0;
    let mut menu_elapsed: f32 = 0.0;

    loop {
        let raw_dt = get_frame_time().min(0.05);
        frame_count += 1;
        menu_elapsed += raw_dt;

        let w = screen_width();
        let h = screen_height();
        postfx.ensure_size(w as u32, h as u32);
        let (mx, my) = mouse_position();
        let clicked = is_mouse_button_pressed(MouseButton::Left);

        match screen {
            AppScreen::MainMenu => {
                // Slow cinematic orbiting camera over the Brutalist Shrine + Blood-Gold Eclipse + Squad!
                let angle = (menu_elapsed * 0.14).sin() * 0.28;
                let cam_pos = vec3(-5.8 + angle * 4.5, 3.0 + (menu_elapsed * 0.3).sin() * 0.18, 7.6);
                let cam_tgt = vec3(1.4, 1.55, -2.6);
                let mut cam = Camera3D {
                    position: cam_pos,
                    up: vec3(0.0, 1.0, 0.0),
                    target: cam_tgt,
                    fovy: 42.0_f32.to_radians(),
                    projection: Projection::Perspective,
                    render_target: Some(postfx.rt.clone()),
                    ..Default::default()
                };
                let light = LightingParams::shrine_default(cam.position);

                set_camera(&cam);
                clear_background(C_BG_SKY);
                draw_shrine_arena(&models, &light, 0.96, menu_elapsed);

                // Show your chosen 4-Vessel pact standing heroically on the shrine terraces!
                let party = squad.build_party();
                let spots = [
                    (vec3(2.8, 0.55, -2.3), -0.55, false),
                    (vec3(-0.9, 0.55, -3.0), -0.20, false),
                    (vec3(4.5, 1.15, -5.0), -0.62, false),
                    (vec3(0.6, 0.0, 1.35), -0.52, true), // Slot 4 Forged Custom Vessel heroically framed!
                ];
                for (i, fighter) in party.iter().enumerate() {
                    if let Some(&(pos, yaw, hero)) = spots.get(i) {
                        draw_showcase_fighter(&models, fighter, pos, yaw, hero, &light, menu_elapsed + i as f32);
                    }
                }

                // Composite through GLSL Bloom / Dither Shader!
                cam.render_target = None;
                set_default_camera();
                clear_background(BLACK);
                postfx.draw_to_screen(w, h, menu_elapsed, 0.0, 0.0);

                // Main Menu Overlay UI
                if let Some(action) = draw_main_menu_ui(&squad, &fonts, w, h, mx, my, clicked) {
                    match action {
                        MenuAction::TeamCoord => {
                            screen = AppScreen::TeamSelect;
                        }
                        MenuAction::FusionAltar => {
                            fusion_ui.return_to = AppScreen::MainMenu;
                            fusion_ui.sanitize_picks(&squad.fusion);
                            screen = AppScreen::FusionAltar;
                        }
                        MenuAction::VesselForge => {
                            forge.return_to = AppScreen::MainMenu;
                            forge.editing_name = false;
                            screen = AppScreen::VesselForge;
                        }
                        MenuAction::LocalPvp => {
                            pvp.focus = LobbyFocus::None;
                            screen = AppScreen::PvpLobby;
                        }
                        MenuAction::QuickPlay => {
                            squad.boss_rush = false;
                            let (b, u) = start_new_battle(&squad);
                            battle = b;
                            ui = u;
                            screen = AppScreen::Battle;
                        }
                        MenuAction::BossRush => {
                            squad.boss_rush = true;
                            let (b, u) = start_new_battle(&squad);
                            battle = b;
                            ui = u;
                            screen = AppScreen::Battle;
                        }
                        MenuAction::Quit => break,
                    }
                }
            }

            AppScreen::TeamSelect => {
                // Live 3D Vessel Coordination Stage: Inspected Vessel front-center on Gold Seal + 4-Vessel Pact behind!
                let cam = Camera3D {
                    position: vec3(-0.2, 2.70, 7.65),
                    up: vec3(0.0, 1.0, 0.0),
                    target: vec3(0.2, 1.40, -1.6),
                    fovy: 42.0_f32.to_radians(),
                    projection: Projection::Perspective,
                    render_target: Some(postfx.rt.clone()),
                    ..Default::default()
                };
                let light = LightingParams::shrine_default(cam.position);

                set_camera(&cam);
                clear_background(C_BG_SKY);
                draw_shrine_arena(&models, &light, 0.90, menu_elapsed);

                let custom_unit = squad.custom_combatant();
                let inspected_unit = match squad.inspected {
                    Some(idx) => &squad.roster[idx],
                    None => &custom_unit,
                };
                let spin_yaw = -0.28 + (menu_elapsed * 0.72).sin() * 0.55;
                draw_showcase_fighter(
                    &models,
                    inspected_unit,
                    vec3(0.2, 0.0, 1.4),
                    spin_yaw,
                    true,
                    &light,
                    menu_elapsed,
                );

                // All 4 active pact Vessels stand on the elevated Mid Terrace behind!
                let squad_spots = [
                    vec3(-2.7, 0.55, -2.5),
                    vec3(-0.7, 0.55, -2.9),
                    vec3(1.4, 0.55, -2.9),
                    vec3(3.4, 0.55, -2.5),
                ];
                for (slot, &r_idx) in squad.selected.iter().enumerate() {
                    let member = &squad.roster[r_idx];
                    draw_showcase_fighter(
                        &models,
                        member,
                        squad_spots[slot],
                        -0.12 + (slot as f32 - 1.5) * 0.16,
                        slot == squad.active_slot && squad.inspected.is_some(),
                        &light,
                        menu_elapsed + slot as f32 * 0.8,
                    );
                }
                // Slot 4 Forged Custom Vessel stands on the right flank of the Mid Terrace!
                draw_showcase_fighter(
                    &models,
                    &custom_unit,
                    squad_spots[3],
                    -0.36,
                    squad.inspected.is_none(),
                    &light,
                    menu_elapsed + 2.4,
                );

                // Composite through GLSL Bloom / Dither Shader!
                set_default_camera();
                clear_background(BLACK);
                postfx.draw_to_screen(w, h, menu_elapsed, 0.0, 0.0);

                if let Some(next_screen) =
                    draw_team_coordination_ui(&mut squad, &fonts, w, h, mx, my, clicked)
                {
                    if next_screen == AppScreen::Battle {
                        let (b, u) = start_new_battle(&squad);
                        battle = b;
                        ui = u;
                    } else if next_screen == AppScreen::VesselForge {
                        forge.return_to = AppScreen::TeamSelect;
                        forge.editing_name = false;
                    } else if next_screen == AppScreen::FusionAltar {
                        fusion_ui.return_to = AppScreen::TeamSelect;
                        fusion_ui.sanitize_picks(&squad.fusion);
                    }
                    screen = next_screen;
                }
            }

            AppScreen::FusionAltar => {
                fusion_ui.impact_pulse = (fusion_ui.impact_pulse - raw_dt * 2.4).max(0.0);
                fusion_ui.toast_timer = (fusion_ui.toast_timer - raw_dt).max(0.0);
                fusion_ui.reset_confirm_timer = (fusion_ui.reset_confirm_timer - raw_dt).max(0.0);
                fusion_ui.sanitize_picks(&squad.fusion);

                for sk in &mut fusion_ui.sparks {
                    sk.life -= raw_dt;
                    sk.vel.y -= 7.2 * raw_dt;
                    sk.pos += sk.vel * raw_dt;
                }
                fusion_ui.sparks.retain(|sk| sk.life > 0.0);

                // Live 3D Ritual Fusion Altar Stage: Parent A (left) + Parent B (right) -> Fused Vessel (center elevated)!
                let cam = Camera3D {
                    position: vec3(0.0, 2.75, 8.65),
                    up: vec3(0.0, 1.0, 0.0),
                    target: vec3(0.0, 1.38, -0.45),
                    fovy: 42.0_f32.to_radians(),
                    projection: Projection::Perspective,
                    render_target: Some(postfx.rt.clone()),
                    ..Default::default()
                };
                let light = LightingParams::shrine_default(cam.position);

                set_camera(&cam);
                clear_background(C_BG_SKY);
                draw_shrine_arena(&models, &light, 0.80, menu_elapsed);

                if let Some(a) = fusion_ui.pick_a {
                    if let Some(ua) = squad.roster.get(a) {
                        draw_showcase_fighter(
                            &models,
                            ua,
                            vec3(-1.38, 0.0, 1.35),
                            0.42 + (menu_elapsed * 0.5).sin() * 0.14,
                            false,
                            &light,
                            menu_elapsed,
                        );
                    }
                }
                if let Some(b) = fusion_ui.pick_b {
                    if let Some(ub) = squad.roster.get(b) {
                        draw_showcase_fighter(
                            &models,
                            ub,
                            vec3(1.38, 0.0, 1.35),
                            -0.42 - (menu_elapsed * 0.5).sin() * 0.14,
                            false,
                            &light,
                            menu_elapsed + 1.1,
                        );
                    }
                }
                let preview_recipe = match (fusion_ui.pick_a, fusion_ui.pick_b) {
                    (Some(a), Some(b)) => preview_fusion(a, b),
                    _ => None,
                };
                if let Some(rec) = preview_recipe {
                    if let Some(fused_unit) = squad.roster.get(rec.result_idx) {
                        draw_showcase_fighter(
                            &models,
                            fused_unit,
                            vec3(0.0, 0.55, -1.65),
                            menu_elapsed * 0.65,
                            true,
                            &light,
                            menu_elapsed * 1.15,
                        );
                    }
                }
                draw_spells_and_sparks_3d(&[], &fusion_ui.sparks);

                set_default_camera();
                clear_background(BLACK);
                postfx.draw_to_screen(w, h, menu_elapsed, fusion_ui.impact_pulse, 0.0);

                if let Some(next_screen) = draw_fusion_altar_ui(
                    &mut squad,
                    &mut fusion_ui,
                    &fonts,
                    w,
                    h,
                    mx,
                    my,
                    clicked,
                    menu_elapsed,
                ) {
                    screen = next_screen;
                }
            }

            AppScreen::VesselForge => {
                // Live 3D Vessel Forge Pedestal Stage!
                forge.impact_pulse = (forge.impact_pulse - raw_dt * 2.6).max(0.0);
                forge.save_toast = (forge.save_toast - raw_dt).max(0.0);

                // Interactive turntable spin (Q/E or mouse drag in center viewport)
                let in_center = mx > 400.0 && mx < w - 400.0 && my > 64.0 && my < h - 80.0;
                if is_mouse_button_pressed(MouseButton::Left) && in_center {
                    forge.dragging = true;
                    forge.last_mx = mx;
                }
                if !is_mouse_button_down(MouseButton::Left) {
                    forge.dragging = false;
                }
                if forge.dragging {
                    forge.yaw += (mx - forge.last_mx) * 0.012;
                    forge.last_mx = mx;
                } else if !forge.editing_name {
                    if is_key_down(KeyCode::Q) {
                        forge.yaw -= raw_dt * 2.2;
                    } else if is_key_down(KeyCode::E) {
                        forge.yaw += raw_dt * 2.2;
                    } else if shot_cfg.is_none() {
                        forge.yaw += raw_dt * 0.34;
                    }
                }

                for sk in &mut forge.sparks {
                    sk.life -= raw_dt;
                    sk.vel.y -= 7.5 * raw_dt;
                    sk.pos += sk.vel * raw_dt;
                }
                forge.sparks.retain(|sk| sk.life > 0.0);

                let cam = Camera3D {
                    position: vec3(0.0, 2.25, 7.10),
                    up: vec3(0.0, 1.0, 0.0),
                    target: vec3(0.0, 1.40, 1.30),
                    fovy: 40.0_f32.to_radians(),
                    projection: Projection::Perspective,
                    render_target: Some(postfx.rt.clone()),
                    ..Default::default()
                };
                let light = LightingParams::shrine_default(cam.position);

                set_camera(&cam);
                clear_background(C_BG_SKY);
                draw_shrine_arena(&models, &light, 0.84, menu_elapsed);

                let custom_unit = squad.custom_combatant();
                draw_showcase_fighter(
                    &models,
                    &custom_unit,
                    vec3(0.0, 0.0, 1.30),
                    forge.yaw,
                    true,
                    &light,
                    menu_elapsed,
                );
                draw_spells_and_sparks_3d(&[], &forge.sparks);

                set_default_camera();
                clear_background(BLACK);
                postfx.draw_to_screen(w, h, menu_elapsed, forge.impact_pulse, 0.0);

                if let Some(next_screen) = draw_vessel_forge_ui(
                    &mut squad,
                    &mut forge,
                    &fonts,
                    w,
                    h,
                    mx,
                    my,
                    clicked,
                    menu_elapsed,
                ) {
                    screen = next_screen;
                }
            }

            AppScreen::PvpLobby => {
                // Poll LAN UDP browser & active TCP session every frame!
                pvp.browser.poll();
                if let Some(mut next_scr) = poll_pvp_lobby_network(&mut pvp, &squad, raw_dt) {
                    if next_scr == AppScreen::PvpBattle {
                        screen = next_scr;
                        next_frame().await;
                        continue;
                    }
                    next_scr = AppScreen::PvpLobby;
                    let _ = next_scr;
                }

                // Live 3D Open Colosseum orbiting showcase behind the LAN Lobby!
                let orb = (menu_elapsed * 0.16).sin() * 0.34;
                let cam = Camera3D {
                    position: vec3(-6.4 + orb * 5.0, 3.25, 7.6),
                    up: vec3(0.0, 1.0, 0.0),
                    target: vec3(0.2, 1.45, -1.6),
                    fovy: 42.0_f32.to_radians(),
                    projection: Projection::Perspective,
                    render_target: Some(postfx.rt.clone()),
                    ..Default::default()
                };
                let light = LightingParams::colosseum_default(cam.position);

                set_camera(&cam);
                clear_background(C_BG_SKY);
                draw_colosseum_arena(&models, &light, 0.94, menu_elapsed);

                // Show your Forged Custom Vessel on the near Colosseum ring & Opponent's Vessel across if connected!
                let my_custom = squad.custom_combatant();
                draw_showcase_fighter(
                    &models,
                    &my_custom,
                    vec3(-1.4, 0.0, 1.2),
                    -0.38 + (menu_elapsed * 0.45).sin() * 0.25,
                    true,
                    &light,
                    menu_elapsed,
                );
                if let Some(ref opp_bp) = pvp.opp_custom {
                    let opp_unit = opp_bp.build_combatant();
                    draw_showcase_fighter(
                        &models,
                        &opp_unit,
                        vec3(2.4, 0.0, -2.0),
                        -0.65 - (menu_elapsed * 0.45).sin() * 0.25,
                        false,
                        &light,
                        menu_elapsed + 1.2,
                    );
                }

                set_default_camera();
                clear_background(BLACK);
                postfx.draw_to_screen(w, h, menu_elapsed, 0.0, 0.0);

                if let Some(dest) = draw_pvp_lobby_ui(
                    &mut pvp,
                    &squad,
                    &mut forge,
                    &fonts,
                    w,
                    h,
                    mx,
                    my,
                    clicked,
                    menu_elapsed,
                ) {
                    screen = dest;
                }
            }

            AppScreen::PvpBattle => {
                if let Some(dest) = run_pvp_battle_frame(
                    &models,
                    &fonts,
                    &mut postfx,
                    &squad,
                    &mut pvp,
                    shot_cfg.as_ref(),
                    frame_count,
                    raw_dt,
                    w,
                    h,
                    mx,
                    my,
                    clicked,
                ) {
                    screen = dest;
                }
            }

            AppScreen::Battle => {
                if is_key_pressed(KeyCode::Escape) && battle.active_clash.is_none() {
                    screen = AppScreen::MainMenu;
                } else {
                    if let Some(dest) = run_battle_frame(
                        &models,
                        &fonts,
                        &mut postfx,
                        &squad,
                        &mut battle,
                        &mut ui,
                        shot_cfg.as_ref(),
                        frame_count,
                        raw_dt,
                        w,
                        h,
                        mx,
                        my,
                        clicked,
                    ) {
                        screen = dest;
                    }
                }
            }
        }

        // Automated live screenshot capture across ANY screen!
        if let Some(cfg) = &shot_cfg {
            let capture_frame = if cfg.demo_clash {
                7
            } else if cfg.demo_attack.is_some() || cfg.demo_custom_earth {
                13
            } else {
                6
            };
            if frame_count == capture_frame {
                let img = get_screen_data();
                img.export_png(&cfg.path);
                break;
            }
        }

        next_frame().await;
    }
}

#[derive(Debug, Clone, Copy)]
enum MenuAction {
    TeamCoord,
    FusionAltar,
    VesselForge,
    LocalPvp,
    QuickPlay,
    BossRush,
    Quit,
}

/// Stylish Asymmetric Persona x SMT 3D Main Menu Overlay
fn draw_main_menu_ui(
    squad: &SquadConfig,
    fonts: &FontSet,
    w: f32,
    h: f32,
    mx: f32,
    my: f32,
    clicked: bool,
) -> Option<MenuAction> {
    // Subtle dark gradient scrim on left side only so typography pops while right 65% showcases the 3D shrine!
    draw_blade(0.0, 0.0, 480.0, h, 90.0, Color::new(0.04, 0.045, 0.06, 0.62));

    // Title Lockup (Top-Left)
    let tx = 44.0;
    let ty = 104.0;
    draw_rectangle(tx, ty - 54.0, 6.0, 114.0, C_CRIMSON);
    fonts.draw("PS2 3D VESSEL CLASH RPG  //  SR 5.0 (SSAA+CAS)", tx + 20.0, ty - 36.0, 14, C_ALLY_GOLD);
    fonts.draw_display("ASHVEIL", tx + 20.0, ty + 24.0, 68, C_CRIMSON);
    fonts.draw_display("ASHVEIL", tx + 17.0, ty + 21.0, 68, C_BONE);
    fonts.draw_display("ECLIPSE PACT", tx + 20.0, ty + 62.0, 30, C_CRIMSON_HI);

    // Menu Blades
    let items: [(&str, &str, MenuAction); 7] = [
        ("PLAY  //  VESSEL COORDINATION", "Assemble your 4-Vessel pact (9+ Vessels & Fusions)", MenuAction::TeamCoord),
        ("PACT FUSION ALTAR  //  NATURE COMBOS", "Sacrifice 2 Vessels forever to forge Lava, Blizzard, Plasma & more", MenuAction::FusionAltar),
        ("VESSEL FORGE  //  SLOT 4 EDITOR", "Craft your custom Vessel with wings, tails & weapons", MenuAction::VesselForge),
        (
            if cfg!(target_arch = "wasm32") {
                "ONLINE PVP  //  CLOUD COLOSSEUM"
            } else {
                "LOCAL PVP  //  COLOSSEUM DUEL"
            },
            if cfg!(target_arch = "wasm32") {
                "Create rooms & browse live duels globally on the Open Colosseum"
            } else {
                "Host or join a LAN server on the Open Colosseum"
            },
            MenuAction::LocalPvp,
        ),
        ("QUICK BATTLE  //  SHRINE GAUNTLET", "4 escalating encounters with your current pact", MenuAction::QuickPlay),
        ("BOSS RUSH  //  HIGH SANCTUARY", "3 high-stakes boss fights back to back", MenuAction::BossRush),
        ("QUIT", "Exit to desktop", MenuAction::Quit),
    ];

    let base_y = h * 0.295;
    let mut chosen = None;
    for (i, (label, sub, act)) in items.iter().enumerate() {
        let bw = if i == 6 { 210.0 } else { 418.0 };
        let bh = if i == 6 { 36.0 } else { 45.0 };
        let y = base_y + i as f32 * 51.0;
        let hov = mx >= tx && mx <= tx + bw && my >= y && my <= y + bh;
        let slide = if hov { 14.0 } else { 0.0 };
        let is_primary = i == 0;
        let is_featured = i == 1 || i == 2 || i == 3;

        let fill = if hov {
            C_CRIMSON
        } else if is_primary {
            C_INK_HOVER
        } else {
            C_INK_DARK
        };
        draw_blade(tx + slide, y, bw, bh, 16.0, fill);
        draw_rectangle(
            tx + slide,
            y,
            5.0,
            bh,
            if is_primary || is_featured || hov { C_ALLY_GOLD } else { C_CRIMSON },
        );
        if hov || is_primary || is_featured {
            draw_blade_outline(
                tx + slide,
                y,
                bw,
                bh,
                16.0,
                1.2,
                if hov { C_BONE } else if i == 1 || i == 3 { C_CRIMSON_HI } else if i == 2 { C_ALLY_GOLD } else { C_CRIMSON },
            );
        }

        fonts.draw(label, tx + slide + 18.0, y + 20.0, 16, C_BONE);
        if i < 6 {
            fonts.draw(
                sub,
                tx + slide + 18.0,
                y + 37.0,
                12,
                if hov { C_BONE } else { C_MUTED },
            );
        }

        if hov && clicked {
            chosen = Some(*act);
        }
    }

    if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
        chosen = Some(MenuAction::TeamCoord);
    }

    // Bottom-Right Current 4-Vessel Pact Preview Pill
    let rw = 420.0;
    let rx = w - 28.0 - rw;
    let ry = h - 78.0;
    draw_right_plaque(rx, ry, rw, 52.0, 14.0, C_INK_DARK);
    draw_rectangle(w - 32.0, ry, 4.0, 52.0, C_ALLY_GOLD);
    fonts.draw("ACTIVE 4-VESSEL PACT", rx + 24.0, ry + 19.0, 12, C_ALLY_GOLD);
    let mut names: Vec<String> = squad
        .selected
        .iter()
        .map(|&idx| squad.roster[idx].name.to_uppercase())
        .collect();
    names.push(squad.custom_vessel.name.to_uppercase());
    fonts.draw(&names.join(" / "), rx + 24.0, ry + 40.0, 15, C_BONE);

    chosen
}

/// Live 3D Vessel Coordination Screen: Pick 3 Roster Vessels + Slot 4 Forged Custom Vessel!
fn draw_team_coordination_ui(
    squad: &mut SquadConfig,
    fonts: &FontSet,
    w: f32,
    h: f32,
    mx: f32,
    my: f32,
    clicked: bool,
) -> Option<AppScreen> {
    // Top Header Bar
    let hw = 480.0;
    let hx = w * 0.5 - hw * 0.5;
    draw_blade(hx, 14.0, hw, 42.0, 14.0, C_INK_DARK);
    draw_rectangle(hx, 14.0, 4.0, 42.0, C_CRIMSON);
    fonts.draw_display("VESSEL COORDINATION", hx + 18.0, 43.0, 25, C_BONE);
    fonts.draw("3 ROSTER + SLOT 4 FORGED", hx + 272.0, 39.0, 13, C_ALLY_GOLD);

    // Back button (Top-Left)
    let bk_hov = mx >= 24.0 && mx <= 134.0 && my >= 16.0 && my <= 48.0;
    draw_blade(24.0, 16.0, 110.0, 32.0, 10.0, if bk_hov { C_INK_HOVER } else { C_INK_DARK });
    fonts.draw("ESC  MENU", 36.0, 37.0, 15, C_BONE);
    if (bk_hov && clicked) || is_key_pressed(KeyCode::Escape) {
        return Some(AppScreen::MainMenu);
    }

    // Mode Toggle (Top-Right: Shrine Gauntlet vs Boss Rush)
    let mw = 236.0;
    let mx_b = w - 24.0 - mw;
    let m_hov = mx >= mx_b && mx <= mx_b + mw && my >= 16.0 && my <= 48.0;
    draw_right_plaque(
        mx_b,
        16.0,
        mw,
        32.0,
        10.0,
        if squad.boss_rush { C_CRIMSON } else if m_hov { C_INK_HOVER } else { C_INK_DARK },
    );
    let mode_lbl = if squad.boss_rush {
        "MODE: BOSS RUSH (3 BOSSES)"
    } else {
        "MODE: SHRINE GAUNTLET (4)"
    };
    fonts.draw(mode_lbl, mx_b + 20.0, 37.0, 14, C_BONE);
    if m_hov && clicked {
        squad.boss_rush = !squad.boss_rush;
    }

    // LEFT COLUMN: All Available Vessels (Surviving Premades + Awakened Nature-Combo Fusions!)
    let lx = 24.0;
    let lw = 326.0;
    let ly0 = 74.0;
    let avail = squad.available_roster_indices();
    let row_h = if avail.len() > 7 { 50.0 } else { 62.0 };
    let gap = 5.0;

    fonts.draw(
        &format!(
            "AVAILABLE VESSELS ({})  //  [X] FUSION ALTAR",
            avail.len()
        ),
        lx,
        ly0 - 8.0,
        12,
        C_MUTED,
    );
    let mut clicked_roster = None;
    let mut hovered_roster = None;
    for (row_i, &idx) in avail.iter().enumerate() {
        let f = &squad.roster[idx];
        let y = ly0 + row_i as f32 * (row_h + gap);
        let hov = mx >= lx && mx <= lx + lw && my >= y && my <= y + row_h;
        if hov {
            hovered_roster = Some(idx);
        }
        let in_slot = squad.slot_of(idx);
        let inspected = squad.inspected == Some(idx);
        let fused = is_fused_idx(idx);
        let slide = if hov { 8.0 } else if inspected { 4.0 } else { 0.0 };

        draw_blade(
            lx + slide,
            y,
            lw,
            row_h,
            12.0,
            if inspected { C_INK_HOVER } else { C_INK_CARD },
        );
        draw_rectangle(
            lx + slide,
            y,
            5.0,
            row_h,
            if fused { C_ALLY_GOLD } else { rgba(f.visual.primary) },
        );
        if in_slot.is_some() {
            draw_blade_outline(lx + slide, y, lw, row_h, 12.0, 1.5, C_ALLY_GOLD);
        } else if inspected {
            draw_blade_outline(lx + slide, y, lw, row_h, 12.0, 1.2, C_CRIMSON);
        }

        fonts.draw(&f.name.to_uppercase(), lx + slide + 14.0, y + 20.0, 17, C_BONE);
        if fused {
            let nw = fonts.measure(&f.name.to_uppercase(), 17, false).width;
            fonts.draw("FUSED", lx + slide + 22.0 + nw, y + 19.0, 11, C_ALLY_GOLD);
        }
        fonts.draw(
            &format!("{}  |  HP {}  ATK {}  SPD {}", f.role, f.max_hp, f.attack, f.speed),
            lx + slide + 14.0,
            y + row_h - 10.0,
            11,
            C_MUTED,
        );

        if let Some(slot) = in_slot {
            let badge = if slot == 0 { "LEAD #1" } else if slot == 1 { "ALLY #2" } else { "ALLY #3" };
            draw_blade(lx + slide + lw - 92.0, y + 6.0, 74.0, 18.0, 6.0, if slot == 0 { C_ALLY_GOLD } else { C_CRIMSON });
            fonts.draw(
                badge,
                lx + slide + lw - 85.0,
                y + 19.0,
                11,
                if slot == 0 { Color::new(0.05, 0.05, 0.07, 1.0) } else { C_BONE },
            );
        }

        if hov && clicked {
            clicked_roster = Some(idx);
        }
    }
    if let Some(idx) = hovered_roster {
        squad.inspected = Some(idx);
    }
    if let Some(idx) = clicked_roster {
        squad.assign_to_squad(idx);
    }

    // Quick Fusion Altar button right below the roster list (or pressing X)
    let fus_btn_y = (ly0 + avail.len() as f32 * (row_h + gap) + 6.0).min(h - 196.0);
    let fus_hov = mx >= lx && mx <= lx + lw && my >= fus_btn_y && my <= fus_btn_y + 34.0;
    draw_blade(
        lx,
        fus_btn_y,
        lw,
        34.0,
        12.0,
        if fus_hov { C_CRIMSON } else { C_INK_DARK },
    );
    draw_blade_outline(lx, fus_btn_y, lw, 34.0, 12.0, 1.3, C_ALLY_GOLD);
    fonts.draw("X  //  OPEN PACT FUSION ALTAR", lx + 18.0, fus_btn_y + 22.0, 14, C_ALLY_GOLD);
    if (fus_hov && clicked) || is_key_pressed(KeyCode::X) {
        return Some(AppScreen::FusionAltar);
    }

    // RIGHT COLUMN: Inspected Vessel Tactical Dossier (Roster OR Slot 4 Forged Custom Vessel!)
    let custom_unit = squad.custom_combatant();
    let f = match squad.inspected {
        Some(idx) => &squad.roster[idx],
        None => &custom_unit,
    };
    let inspecting_custom = squad.inspected.is_none();

    let rw = 356.0;
    let rx = w - 24.0 - rw;
    let ry = 76.0;
    let rh = 468.0;

    draw_right_plaque(rx, ry, rw, rh, 16.0, C_INK_DARK);
    draw_right_plaque_outline(
        rx,
        ry,
        rw,
        rh,
        16.0,
        1.2,
        if inspecting_custom { C_ALLY_GOLD } else { C_HAIRLINE },
    );
    draw_rectangle(w - 28.0, ry, 4.0, rh, rgba(f.visual.primary));

    fonts.draw_display(&f.name.to_uppercase(), rx + 26.0, ry + 40.0, 32, C_BONE);
    let sub_lbl = if inspecting_custom {
        format!("{}  //  SLOT 4 CUSTOM", f.role)
    } else {
        f.role.clone()
    };
    fonts.draw(&sub_lbl, rx + 26.0, ry + 60.0, 14, C_ALLY_GOLD);

    // Compact Stat Bars
    let stats = [
        ("HP", f.max_hp, 200, C_HP_OK),
        ("SP", f.max_sp, 100, C_SP_BLUE),
        ("ATK", f.attack, 36, C_CRIMSON_HI),
        ("DEF", f.defense, 28, C_BONE),
        ("SPD", f.speed, 32, C_ALLY_GOLD),
    ];
    let mut sy = ry + 78.0;
    for (lbl, val, maxv, col) in stats {
        fonts.draw(lbl, rx + 26.0, sy + 12.0, 13, C_MUTED);
        let bx = rx + 64.0;
        let bw = rw - 122.0;
        let r = (val as f32 / maxv as f32).clamp(0.0, 1.0);
        draw_rectangle(bx, sy + 4.0, bw, 7.0, C_INK_CARD);
        draw_rectangle(bx, sy + 4.0, bw * r, 7.0, col);
        fonts.draw(&format!("{}", val), bx + bw + 10.0, sy + 12.0, 13, C_BONE);
        sy += 20.0;
    }

    // Affinities line
    let mut weaks = Vec::new();
    let mut strongs = Vec::new();
    for el in Element::ALL {
        match f.affinity_for(el) {
            Affinity::Weak => weaks.push(el.short_label()),
            Affinity::Resist => strongs.push(format!("{} RS", el.short_label())),
            Affinity::Null => strongs.push(format!("{} NU", el.short_label())),
            Affinity::Neutral => {}
        }
    }
    let aff_y = sy + 10.0;
    draw_line(rx + 24.0, aff_y - 4.0, w - 36.0, aff_y - 4.0, 1.0, C_HAIRLINE);
    fonts.draw(
        &format!("WEAK: {}", if weaks.is_empty() { "None".to_string() } else { weaks.join(" / ") }),
        rx + 26.0,
        aff_y + 13.0,
        13,
        C_CRIMSON_HI,
    );
    fonts.draw(
        &format!("GUARD: {}", if strongs.is_empty() { "None".to_string() } else { strongs.join(" / ") }),
        rx + 26.0,
        aff_y + 31.0,
        13,
        C_SP_BLUE,
    );

    // Skills List (up to 4)
    let mut sky = aff_y + 52.0;
    fonts.draw("SKILLS", rx + 26.0, sky - 4.0, 12, C_MUTED);
    for sk in &f.skills {
        draw_rectangle(rx + 24.0, sky + 4.0, rw - 42.0, 46.0, C_INK_CARD);
        draw_rectangle(rx + 24.0, sky + 4.0, 4.0, 46.0, rgba(sk.element.color_rgba()));
        fonts.draw(sk.name, rx + 36.0, sky + 22.0, 16, C_BONE);
        let cost = if sk.sp_cost == 0 {
            format!("{}  FREE", sk.element.short_label())
        } else {
            format!("{}  {} SP", sk.element.short_label(), sk.sp_cost)
        };
        let cw = fonts.measure(&cost, 12, false).width;
        fonts.draw(&cost, w - 44.0 - cw, sky + 21.0, 12, rgba(sk.element.color_rgba()));
        fonts.draw(sk.description, rx + 36.0, sky + 41.0, 12, C_MUTED);
        sky += 52.0;
    }

    // BOTTOM BAR: 4-Slot Pact Selector (Slots 1-3 Roster + Slot 4 Forged Custom Vessel) + 7-Element Coverage!
    let bot_y = h - 134.0;
    let slot_w = 166.0;
    let slot_h = 60.0;
    let slot_gap = 10.0;
    let total_slots_w = slot_w * 4.0 + slot_gap * 3.0;
    let slots_x = w * 0.5 - total_slots_w * 0.5;

    // 7-Element Team Coverage Strip right above the 4 pact slots!
    let cov_y = bot_y - 26.0;
    draw_blade(slots_x, cov_y, total_slots_w, 22.0, 8.0, C_INK_DARK);
    fonts.draw("PACT COVERAGE:", slots_x + 12.0, cov_y + 16.0, 12, C_MUTED);
    for (k, el) in Element::ALL.iter().enumerate() {
        let covered = squad.team_has_element(*el);
        let cx = slots_x + 130.0 + k as f32 * 78.0;
        let col = if covered { rgba(el.color_rgba()) } else { Color::new(0.32, 0.33, 0.36, 0.7) };
        fonts.draw(el.short_label(), cx, cov_y + 16.0, 13, col);
        if covered {
            draw_rectangle(cx, cov_y + 19.0, 36.0, 2.0, col);
        }
    }

    for slot in 0..3 {
        let sx = slots_x + slot as f32 * (slot_w + slot_gap);
        let member = &squad.roster[squad.selected[slot]];
        let selected_slot = squad.active_slot == slot && squad.inspected.is_some();
        let hov = mx >= sx && mx <= sx + slot_w && my >= bot_y && my <= bot_y + slot_h;

        draw_blade(
            sx,
            bot_y,
            slot_w,
            slot_h,
            12.0,
            if selected_slot || hov { C_INK_HOVER } else { C_INK_DARK },
        );
        draw_rectangle(sx, bot_y, 4.0, slot_h, if slot == 0 { C_ALLY_GOLD } else { rgba(member.visual.primary) });
        if selected_slot {
            draw_blade_outline(sx, bot_y, slot_w, slot_h, 12.0, 1.8, C_ALLY_GOLD);
        }

        let role_lbl = if slot == 0 { "SLOT 1 - LEAD" } else if slot == 1 { "SLOT 2 - ALLY" } else { "SLOT 3 - ALLY" };
        fonts.draw(role_lbl, sx + 12.0, bot_y + 16.0, 11, if slot == 0 { C_ALLY_GOLD } else { C_MUTED });
        fonts.draw(&member.name.to_uppercase(), sx + 12.0, bot_y + 37.0, 17, C_BONE);
        fonts.draw(&member.role, sx + 12.0, bot_y + 53.0, 12, C_MUTED);

        if hov && clicked {
            squad.active_slot = slot;
            squad.inspected = Some(squad.selected[slot]);
        }
    }

    // SLOT 4: Exclusively Locked to the Player's Forged Custom Vessel — Click to open Vessel Forge!
    let s4x = slots_x + 3.0 * (slot_w + slot_gap);
    let s4_hov = mx >= s4x && mx <= s4x + slot_w && my >= bot_y && my <= bot_y + slot_h;
    if s4_hov {
        squad.inspected = None;
    }
    draw_blade(
        s4x,
        bot_y,
        slot_w,
        slot_h,
        12.0,
        if s4_hov { C_CRIMSON } else if squad.inspected.is_none() { C_INK_HOVER } else { C_INK_DARK },
    );
    draw_rectangle(s4x, bot_y, 5.0, slot_h, C_ALLY_GOLD);
    draw_blade_outline(s4x, bot_y, slot_w, slot_h, 12.0, 1.8, if s4_hov { C_BONE } else { C_ALLY_GOLD });
    fonts.draw("SLOT 4 - FORGED", s4x + 12.0, bot_y + 16.0, 11, C_ALLY_GOLD);
    fonts.draw(&custom_unit.name.to_uppercase(), s4x + 12.0, bot_y + 37.0, 17, C_BONE);
    fonts.draw(
        if s4_hov { "CLICK TO EDIT [F]" } else { "EDIT IN FORGE [F]" },
        s4x + 12.0,
        bot_y + 53.0,
        11,
        if s4_hov { C_BONE } else { C_ALLY_GOLD },
    );

    if (s4_hov && clicked) || is_key_pressed(KeyCode::F) {
        return Some(AppScreen::VesselForge);
    }

    // Launch Battle CTA Blade!
    let go_w = 340.0;
    let go_h = 44.0;
    let go_x = w * 0.5 - go_w * 0.5;
    let go_y = h - 60.0;
    let go_hov = mx >= go_x && mx <= go_x + go_w && my >= go_y && my <= go_y + go_h;
    let slide = if go_hov { 6.0 } else { 0.0 };

    draw_blade(go_x + slide, go_y, go_w, go_h, 16.0, if go_hov { C_CRIMSON_HI } else { C_CRIMSON });
    draw_blade_outline(go_x + slide, go_y, go_w, go_h, 16.0, 1.5, C_ALLY_GOLD);
    let go_txt = if squad.boss_rush {
        "BEGIN BOSS RUSH  [ENTER]"
    } else {
        "ENTER THE SHRINE  [ENTER]"
    };
    let gd = fonts.measure(go_txt, 22, true);
    fonts.draw_display(go_txt, go_x + slide + (go_w - gd.width) * 0.5, go_y + 31.0, 22, C_BONE);

    if (go_hov && clicked) || is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
        return Some(AppScreen::Battle);
    }

    None
}

/// Live 3D Pact Fusion Altar UI: Permanently sacrifice 2 Premade Vessels to awaken a Nature-Combo Vessel!
#[allow(clippy::too_many_arguments)]
fn draw_fusion_altar_ui(
    squad: &mut SquadConfig,
    fui: &mut FusionAltarState,
    fonts: &FontSet,
    w: f32,
    h: f32,
    mx: f32,
    my: f32,
    clicked: bool,
    elapsed: f32,
) -> Option<AppScreen> {
    // Top Header Bar
    let hw = 510.0;
    let hx = w * 0.5 - hw * 0.5;
    draw_blade(hx, 14.0, hw, 42.0, 14.0, C_INK_DARK);
    draw_rectangle(hx, 14.0, 4.0, 42.0, C_CRIMSON);
    fonts.draw_display("PACT FUSION ALTAR", hx + 18.0, 43.0, 25, C_BONE);
    fonts.draw("SACRIFICE 2 PREMADES -> NATURE COMBO", hx + 236.0, 39.0, 12, C_ALLY_GOLD);

    // Back Button (Top-Left)
    let bk_hov = mx >= 24.0 && mx <= 138.0 && my >= 16.0 && my <= 48.0;
    draw_blade(24.0, 16.0, 114.0, 32.0, 10.0, if bk_hov { C_INK_HOVER } else { C_INK_DARK });
    fonts.draw("ESC  BACK", 36.0, 37.0, 15, C_BONE);
    if (bk_hov && clicked) || is_key_pressed(KeyCode::Escape) {
        return Some(fui.return_to);
    }

    // RESET ROSTER BUTTON (Top-Right, 2-click safety confirm!)
    let rw_btn = 248.0;
    let rx_btn = w - 24.0 - rw_btn;
    let rst_hov = mx >= rx_btn && mx <= rx_btn + rw_btn && my >= 16.0 && my <= 48.0;
    let confirming = fui.reset_confirm_timer > 0.0;
    let has_fusions = !squad.fusion.sacrificed.is_empty();
    let rst_fill = if confirming {
        C_CRIMSON_HI
    } else if rst_hov && has_fusions {
        C_CRIMSON
    } else {
        C_INK_DARK
    };
    draw_right_plaque(rx_btn, 16.0, rw_btn, 32.0, 10.0, rst_fill);
    draw_right_plaque_outline(
        rx_btn,
        16.0,
        rw_btn,
        32.0,
        10.0,
        1.2,
        if confirming { C_ALLY_GOLD } else if has_fusions { C_CRIMSON } else { C_HAIRLINE },
    );
    let rst_lbl = if confirming {
        "CLICK AGAIN: RESTORE ALL 9!"
    } else if has_fusions {
        "RESET ROSTER (UNDO FUSIONS)"
    } else {
        "ROSTER INTACT (9/9 PREMADE)"
    };
    fonts.draw(
        rst_lbl,
        rx_btn + 20.0,
        37.0,
        13,
        if confirming || has_fusions { C_BONE } else { C_MUTED },
    );
    if rst_hov && clicked && has_fusions {
        if confirming {
            squad.reset_fusions();
            fui.reset_confirm_timer = 0.0;
            fui.pick_a = Some(6);
            fui.pick_b = Some(0);
            fui.impact_pulse = 0.65;
            spawn_hit_sparks(&mut fui.sparks, vec3(0.0, 1.4, -1.6), C_ALLY_GOLD, 28, elapsed);
            fui.set_toast("ROSTER RESTORED! ALL 9 PREMADE VESSELS RECLAIMED.", false);
        } else {
            fui.reset_confirm_timer = 4.0;
        }
    }

    // LEFT COLUMN: All 9 Premade Vessels (surviving can be clicked as Sacrifice A / B; lost ones show SACRIFICED!)
    let lx = 24.0;
    let lw = 332.0;
    let ly0 = 76.0;
    let row_h = 54.0;
    let gap = 6.0;
    let alive_premades = PREMADE_COUNT - squad.fusion.sacrificed.len();
    fonts.draw(
        &format!(
            "PREMADE VESSELS ({}/{} ALIVE  |  {} FUSED)",
            alive_premades,
            PREMADE_COUNT,
            squad.fusion.unlocked_fusions.len()
        ),
        lx,
        ly0 - 8.0,
        12,
        C_MUTED,
    );

    for i in 0..PREMADE_COUNT {
        let f = &squad.roster[i];
        let y = ly0 + i as f32 * (row_h + gap);
        let sac = squad.fusion.is_sacrificed(i);
        let is_a = fui.pick_a == Some(i);
        let is_b = fui.pick_b == Some(i);
        let hov = !sac && mx >= lx && mx <= lx + lw && my >= y && my <= y + row_h;
        let slide = if is_a || is_b { 8.0 } else if hov { 5.0 } else { 0.0 };
        let nat = premade_nature(i);
        let nat_col = rgba(nat.color_rgba());

        let fill = if sac {
            Color::new(0.05, 0.05, 0.06, 0.72)
        } else if is_a || is_b || hov {
            C_INK_HOVER
        } else {
            C_INK_CARD
        };
        draw_blade(lx + slide, y, lw, row_h, 12.0, fill);
        draw_rectangle(
            lx + slide,
            y,
            5.0,
            row_h,
            if sac { Color::new(0.32, 0.14, 0.16, 0.7) } else { nat_col },
        );
        if is_a {
            draw_blade_outline(lx + slide, y, lw, row_h, 12.0, 1.6, C_ALLY_GOLD);
        } else if is_b {
            draw_blade_outline(lx + slide, y, lw, row_h, 12.0, 1.6, C_CRIMSON_HI);
        }

        fonts.draw(
            &f.name.to_uppercase(),
            lx + slide + 14.0,
            y + 22.0,
            17,
            if sac { Color::new(0.45, 0.44, 0.46, 0.8) } else { C_BONE },
        );
        fonts.draw(
            &format!("{}  |  {}", nat.short_label(), f.role),
            lx + slide + 14.0,
            y + 42.0,
            12,
            if sac { Color::new(0.38, 0.36, 0.38, 0.75) } else { nat_col },
        );

        let badge = if sac {
            Some(("SACRIFICED", C_CRIMSON))
        } else if is_a {
            Some(("VESSEL A", C_ALLY_GOLD))
        } else if is_b {
            Some(("VESSEL B", C_CRIMSON_HI))
        } else {
            None
        };
        if let Some((b_txt, b_col)) = badge {
            let bw = 88.0;
            draw_blade(lx + slide + lw - bw - 14.0, y + 14.0, bw, 22.0, 6.0, b_col);
            let dark_txt = is_a;
            fonts.draw(
                b_txt,
                lx + slide + lw - bw - 6.0,
                y + 29.0,
                11,
                if dark_txt { Color::new(0.05, 0.05, 0.07, 1.0) } else { C_BONE },
            );
        }

        if hov && clicked {
            if is_a {
                fui.pick_a = None;
            } else if is_b {
                fui.pick_b = None;
            } else if fui.pick_a.is_none() {
                fui.pick_a = Some(i);
            } else if fui.pick_b.is_none() {
                fui.pick_b = Some(i);
            } else {
                // Cycle oldest pick smoothly
                fui.pick_a = fui.pick_b;
                fui.pick_b = Some(i);
            }
        }
    }

    // Unlocked Fusions Counter Strip at bottom-left
    let unl_y = h - 98.0;
    draw_blade(lx, unl_y, lw, 72.0, 12.0, C_INK_DARK);
    draw_rectangle(lx, unl_y, 4.0, 72.0, C_ALLY_GOLD);
    fonts.draw("AWAKENED NATURE COMBOS:", lx + 14.0, unl_y + 18.0, 11, C_ALLY_GOLD);
    if squad.fusion.unlocked_fusions.is_empty() {
        fonts.draw("None forged yet - combine 2 natures!", lx + 14.0, unl_y + 39.0, 12, C_MUTED);
        fonts.draw("Ex: Craghorn (ERTH) + Pyrokit (FIRE) = LAVA", lx + 14.0, unl_y + 57.0, 11, C_BONE);
    } else {
        let names: Vec<String> = squad
            .fusion
            .unlocked_fusions
            .iter()
            .filter_map(|&idx| squad.roster.get(idx).map(|u| u.name.to_uppercase()))
            .collect();
        fonts.draw(&names.join(" / "), lx + 14.0, unl_y + 40.0, 13, C_BONE);
        fonts.draw(
            "Equipped automatically in Vessel Coordination & PvP!",
            lx + 14.0,
            unl_y + 58.0,
            11,
            C_HP_OK,
        );
    }

    // RIGHT COLUMN: Live Nature Combo Result Dossier (or Recipe Guide)
    let rw = 368.0;
    let rx = w - 24.0 - rw;
    let ry = 76.0;
    let rh = 520.0;
    draw_right_plaque(rx, ry, rw, rh, 16.0, C_INK_DARK);

    let fusion_check = match (fui.pick_a, fui.pick_b) {
        (Some(a), Some(b)) => Some((a, b, squad.fusion.can_fuse(a, b), preview_fusion(a, b))),
        _ => None,
    };

    if let Some((_, _, ref check_res, Some(recipe))) = fusion_check {
        let f = &squad.roster[recipe.result_idx];
        let can_do = check_res.is_ok();
        draw_right_plaque_outline(rx, ry, rw, rh, 16.0, 1.5, if can_do { C_ALLY_GOLD } else { C_CRIMSON });
        draw_rectangle(w - 28.0, ry, 4.0, rh, rgba(f.visual.primary));

        // Nature Combo Formula Banner
        draw_rectangle(rx + 18.0, ry + 14.0, rw - 34.0, 26.0, C_CRIMSON);
        fonts.draw_display(recipe.formula_label, rx + 28.0, ry + 34.0, 18, C_BONE);

        fonts.draw_display(&f.name.to_uppercase(), rx + 24.0, ry + 76.0, 34, C_ALLY_GOLD);
        fonts.draw(&f.role, rx + 24.0, ry + 96.0, 13, C_BONE);
        fonts.draw(recipe.flavor, rx + 24.0, ry + 113.0, 10, C_MUTED);

        // Stat Bars (Boss-Tier Fusion Stats!)
        let stats = [
            ("HP", f.max_hp, 210, C_HP_OK),
            ("SP", f.max_sp, 90, C_SP_BLUE),
            ("ATK", f.attack, 36, C_CRIMSON_HI),
            ("DEF", f.defense, 28, C_BONE),
            ("SPD", f.speed, 30, C_ALLY_GOLD),
        ];
        let mut sy = ry + 128.0;
        for (lbl, val, maxv, col) in stats {
            fonts.draw(lbl, rx + 24.0, sy + 12.0, 12, C_MUTED);
            let bx = rx + 62.0;
            let bw = rw - 120.0;
            let r = (val as f32 / maxv as f32).clamp(0.0, 1.0);
            draw_rectangle(bx, sy + 4.0, bw, 7.0, C_INK_CARD);
            draw_rectangle(bx, sy + 4.0, bw * r, 7.0, col);
            fonts.draw(&format!("{}", val), bx + bw + 10.0, sy + 12.0, 12, C_BONE);
            sy += 19.0;
        }

        // Affinities
        let mut weaks = Vec::new();
        let mut strongs = Vec::new();
        for el in Element::ALL {
            match f.affinity_for(el) {
                Affinity::Weak => weaks.push(el.short_label()),
                Affinity::Resist => strongs.push(format!("{} RS", el.short_label())),
                Affinity::Null => strongs.push(format!("{} NULL", el.short_label())),
                Affinity::Neutral => {}
            }
        }
        let aff_y = sy + 8.0;
        draw_line(rx + 22.0, aff_y - 4.0, w - 36.0, aff_y - 4.0, 1.0, C_HAIRLINE);
        fonts.draw(
            &format!("WEAK: {}", if weaks.is_empty() { "None".to_string() } else { weaks.join(" / ") }),
            rx + 24.0,
            aff_y + 12.0,
            12,
            C_CRIMSON_HI,
        );
        fonts.draw(
            &format!("GUARD: {}", if strongs.is_empty() { "None".to_string() } else { strongs.join(" / ") }),
            rx + 24.0,
            aff_y + 29.0,
            12,
            C_SP_BLUE,
        );

        // All 4 Signature Skills
        let mut sky = aff_y + 46.0;
        fonts.draw("SIGNATURE SKILLS", rx + 24.0, sky - 3.0, 11, C_MUTED);
        for sk in &f.skills {
            draw_rectangle(rx + 22.0, sky + 4.0, rw - 40.0, 44.0, C_INK_CARD);
            draw_rectangle(rx + 22.0, sky + 4.0, 4.0, 44.0, rgba(sk.element.color_rgba()));
            fonts.draw(sk.name, rx + 34.0, sky + 20.0, 15, C_BONE);
            let cost = if sk.sp_cost == 0 {
                format!("{}  FREE", sk.element.short_label())
            } else {
                format!("{}  {} SP", sk.element.short_label(), sk.sp_cost)
            };
            let cw = fonts.measure(&cost, 12, false).width;
            fonts.draw(&cost, w - 44.0 - cw, sky + 20.0, 12, rgba(sk.element.color_rgba()));
            fonts.draw(sk.description, rx + 34.0, sky + 38.0, 11, C_MUTED);
            sky += 50.0;
        }
    } else {
        draw_right_plaque_outline(rx, ry, rw, rh, 16.0, 1.2, C_HAIRLINE);
        fonts.draw_display("NATURE COMBO RECIPES", rx + 24.0, ry + 40.0, 24, C_ALLY_GOLD);
        fonts.draw("Select 2 premade Vessels with DIFFERENT", rx + 24.0, ry + 64.0, 13, C_BONE);
        fonts.draw("elemental natures on the left to preview!", rx + 24.0, ry + 82.0, 13, C_MUTED);

        let recipes = [
            ("EARTH + FIRE", "LAVA  ->  MAGMAROK", C_CRIMSON_HI),
            ("ICE + WIND", "BLIZZARD  ->  GLACIALIS", C_SP_BLUE),
            ("ELEC + FIRE", "PLASMA  ->  PLASMAVEX", C_ALLY_GOLD),
            ("EARTH + WIND", "SANDSTORM  ->  DUNEWRAITH", rgba(Element::Earth.color_rgba())),
            ("SHADOW + FIRE", "HELLFIRE  ->  ASHREAPER", C_CRIMSON_HI),
            ("ELEC + ICE", "SUPERCONDUCTOR  ->  CRYOSTAT", C_SP_BLUE),
            ("SHADOW + OTHER", "OBSIDIAN  ->  UMBRALITH", C_CRIMSON),
            ("THERMAL MIX", "STEAM  ->  VAPORION", C_BONE),
        ];
        let mut rcy = ry + 114.0;
        for (pair, res, col) in recipes {
            draw_rectangle(rx + 22.0, rcy, rw - 42.0, 42.0, C_INK_CARD);
            draw_rectangle(rx + 22.0, rcy, 4.0, 42.0, col);
            fonts.draw(pair, rx + 34.0, rcy + 17.0, 12, C_MUTED);
            fonts.draw(res, rx + 34.0, rcy + 34.0, 14, col);
            rcy += 48.0;
        }
    }

    // BOTTOM CENTER: Sacrifice Warning + SACRIFICE & FUSE CTA!
    let cta_w = 404.0;
    let cta_h = 48.0;
    let cta_x = w * 0.5 - cta_w * 0.5;
    let cta_y = h - 78.0;

    if let Some((a, b, ref check_res, _)) = fusion_check {
        let name_a = squad.roster[a].name.to_uppercase();
        let name_b = squad.roster[b].name.to_uppercase();
        match check_res {
            Ok(recipe) => {
                let res_name = squad.roster[recipe.result_idx].name.to_uppercase();
                let warn = format!(
                    "WARNING: PERMANENTLY SACRIFICES {} & {}!",
                    name_a, name_b
                );
                let ww = fonts.measure(&warn, 12, false).width;
                draw_blade(
                    w * 0.5 - (ww + 28.0) * 0.5,
                    cta_y - 25.0,
                    ww + 28.0,
                    20.0,
                    8.0,
                    Color::new(0.05, 0.05, 0.07, 0.90),
                );
                fonts.draw(&warn, w * 0.5 - ww * 0.5, cta_y - 11.0, 12, C_CRIMSON_HI);

                let hov = mx >= cta_x && mx <= cta_x + cta_w && my >= cta_y && my <= cta_y + cta_h;
                let slide = if hov { 6.0 } else { 0.0 };
                draw_blade(
                    cta_x + slide,
                    cta_y,
                    cta_w,
                    cta_h,
                    16.0,
                    if hov { C_CRIMSON_HI } else { C_CRIMSON },
                );
                draw_blade_outline(cta_x + slide, cta_y, cta_w, cta_h, 16.0, 1.8, C_ALLY_GOLD);
                let lbl = format!("SACRIFICE & FORGE {}  [ENTER]", res_name);
                let ld = fonts.measure(&lbl, 21, true);
                fonts.draw_display(
                    &lbl,
                    cta_x + slide + (cta_w - ld.width) * 0.5,
                    cta_y + 32.0,
                    21,
                    C_BONE,
                );

                if (hov && clicked) || is_key_pressed(KeyCode::Enter) {
                    if let Ok(done) = squad.execute_fusion(a, b) {
                        fui.pick_a = None;
                        fui.pick_b = None;
                        fui.impact_pulse = 1.0;
                        spawn_hit_sparks(&mut fui.sparks, vec3(0.0, 1.5, -1.6), C_ALLY_GOLD, 36, elapsed);
                        spawn_hit_sparks(&mut fui.sparks, vec3(0.0, 1.5, -1.6), C_CRIMSON_HI, 28, elapsed + 0.5);
                        fui.set_toast(
                            format!(
                                "AWAKENED {} [{}]! {} & {} LOST FOREVER (RESETTABLE).",
                                squad.roster[done.result_idx].name.to_uppercase(),
                                done.combo_name,
                                name_a,
                                name_b
                            ),
                            false,
                        );
                    }
                }
            }
            Err(reason) => {
                draw_blade(cta_x, cta_y, cta_w, cta_h, 16.0, C_INK_DARK);
                draw_blade_outline(cta_x, cta_y, cta_w, cta_h, 16.0, 1.2, C_CRIMSON);
                let rd = fonts.measure(reason, 13, false);
                fonts.draw(reason, w * 0.5 - rd.width * 0.5, cta_y + 29.0, 13, C_CRIMSON_HI);
            }
        }
    } else {
        draw_blade(cta_x, cta_y, cta_w, cta_h, 16.0, C_INK_DARK);
        draw_blade_outline(cta_x, cta_y, cta_w, cta_h, 16.0, 1.0, C_HAIRLINE);
        let hint = "SELECT TWO PREMADE VESSELS TO PREVIEW NATURE COMBO";
        let hd = fonts.measure(hint, 13, false);
        fonts.draw(hint, w * 0.5 - hd.width * 0.5, cta_y + 29.0, 13, C_MUTED);
    }

    // Toast Notification Banner
    if fui.toast_timer > 0.0 && !fui.toast_msg.is_empty() {
        let tw = 560.0;
        let tx = w * 0.5 - tw * 0.5;
        let ty = 66.0;
        draw_blade(tx, ty, tw, 32.0, 12.0, Color::new(0.06, 0.06, 0.08, 0.94));
        draw_rectangle(tx, ty, 4.0, 32.0, if fui.toast_is_err { C_CRIMSON } else { C_ALLY_GOLD });
        let td = fonts.measure(&fui.toast_msg, 13, false);
        fonts.draw(
            &fui.toast_msg,
            w * 0.5 - td.width * 0.5,
            ty + 21.0,
            13,
            if fui.toast_is_err { C_CRIMSON_HI } else { C_ALLY_GOLD },
        );
    }

    None
}

fn format_affinities_short(entries: &[(Element, Affinity)]) -> String {
    if entries.is_empty() {
        return "No affinity shift".to_string();
    }
    entries
        .iter()
        .map(|&(el, aff)| {
            let tag = match aff {
                Affinity::Weak => "WK",
                Affinity::Resist => "RES",
                Affinity::Null => "NULL",
                Affinity::Neutral => "-",
            };
            format!("{} {}", el.short_label(), tag)
        })
        .collect::<Vec<_>>()
        .join(" / ")
}

/// Live 3D Vessel Forge Editor: Craft Slot 4 with real stat trade-offs, affinities, skills & disk auto-save!
#[allow(clippy::too_many_arguments)]
fn draw_vessel_forge_ui(
    squad: &mut SquadConfig,
    forge: &mut ForgeState,
    fonts: &FontSet,
    w: f32,
    h: f32,
    mx: f32,
    my: f32,
    clicked: bool,
    t: f32,
) -> Option<AppScreen> {
    // Handle live keyboard text input when renaming custom Vessel
    if forge.editing_name {
        while let Some(ch) = get_char_pressed() {
            if (ch.is_ascii_alphanumeric() || ch == ' ' || ch == '-' || ch == '\'')
                && squad.custom_vessel.name.len() < 16
            {
                squad.custom_vessel.name.push(ch);
            }
        }
        if is_key_pressed(KeyCode::Backspace) {
            squad.custom_vessel.name.pop();
        }
        if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Escape) {
            if squad.custom_vessel.name.trim().is_empty() {
                squad.custom_vessel.name = "Kurogane".to_string();
            }
            forge.editing_name = false;
            squad.save_custom_vessel();
            forge.save_toast = 2.0;
        }
    }

    // Top Header Bar
    let hw = 456.0;
    let hx = w * 0.5 - hw * 0.5;
    draw_blade(hx, 14.0, hw, 42.0, 14.0, C_INK_DARK);
    draw_rectangle(hx, 14.0, 4.0, 42.0, C_ALLY_GOLD);
    fonts.draw_display("VESSEL FORGE", hx + 18.0, 43.0, 26, C_BONE);
    fonts.draw("SLOT 4 MODULAR ARCHITECT", hx + 206.0, 39.0, 13, C_ALLY_GOLD);

    // Top-Left Back Button
    let bk_hov = mx >= 24.0 && mx <= 138.0 && my >= 16.0 && my <= 48.0;
    draw_blade(24.0, 16.0, 114.0, 32.0, 10.0, if bk_hov { C_INK_HOVER } else { C_INK_DARK });
    fonts.draw("ESC  BACK", 38.0, 37.0, 15, C_BONE);
    if !forge.editing_name && ((bk_hov && clicked) || is_key_pressed(KeyCode::Escape)) {
        squad.save_custom_vessel();
        return Some(forge.return_to);
    }

    // Top-Right Spin Hint Pill
    let rw_hint = 228.0;
    let rx_hint = w - 24.0 - rw_hint;
    draw_right_plaque(rx_hint, 16.0, rw_hint, 32.0, 10.0, C_INK_DARK);
    fonts.draw("SPIN 360: DRAG OR Q / E", rx_hint + 24.0, 37.0, 13, C_MUTED);

    // =========================================================================
    // LEFT COLUMN: 6 Category Tabs + Modular Part Blades with Stat Trade-Offs!
    // =========================================================================
    let lx = 24.0;
    let lw = 374.0;
    let ty0 = 72.0;
    let tab_w = (lw - 12.0) / 3.0;
    let tab_h = 30.0;

    for (i, &tab) in ForgeTab::ALL.iter().enumerate() {
        let col = i % 3;
        let row = i / 3;
        let tx = lx + col as f32 * (tab_w + 6.0);
        let ty = ty0 + row as f32 * (tab_h + 6.0);
        let active = forge.tab == tab;
        let hov = mx >= tx && mx <= tx + tab_w && my >= ty && my <= ty + tab_h;

        draw_blade(
            tx,
            ty,
            tab_w,
            tab_h,
            8.0,
            if active { C_CRIMSON } else if hov { C_INK_HOVER } else { C_INK_DARK },
        );
        if active {
            draw_rectangle(tx, ty, tab_w - 4.0, 3.0, C_ALLY_GOLD);
        }
        let td = fonts.measure(tab.label(), 13, false);
        fonts.draw(
            tab.label(),
            tx + (tab_w - td.width) * 0.5 - 2.0,
            ty + 20.0,
            13,
            if active { C_BONE } else if hov { C_ALLY_GOLD } else { C_MUTED },
        );
        if hov && clicked {
            forge.tab = tab;
            forge.editing_name = false;
        }
    }

    let list_y = ty0 + 2.0 * (tab_h + 6.0) + 12.0;
    let card_h = 84.0;
    let card_gap = 8.0;
    let mut changed_part = false;
    let mut spark_col = C_ALLY_GOLD;

    match forge.tab {
        ForgeTab::Frame => {
            for (i, &fr) in VesselFrame::ALL.iter().enumerate() {
                let y = list_y + i as f32 * (card_h + card_gap);
                let eq = squad.custom_vessel.frame == fr;
                let hov = mx >= lx && mx <= lx + lw && my >= y && my <= y + card_h;
                let slide = if hov { 8.0 } else if eq { 4.0 } else { 0.0 };
                let bs = fr.base_stats();
                draw_forge_part_card(
                    fonts,
                    lx + slide,
                    y,
                    lw,
                    card_h,
                    fr.label(),
                    eq,
                    hov,
                    C_CRIMSON_HI,
                    &format!("HP {}  SP {}  ATK {}  DEF {}  SPD {}", bs.hp, bs.sp, bs.atk, bs.def, bs.spd),
                    &format!(
                        "{}  |  BASE: {}",
                        format_affinities_short(fr.base_affinities()),
                        fr.natural_skill().name
                    ),
                    fr.subtitle(),
                );
                if hov && clicked && !eq {
                    squad.custom_vessel.frame = fr;
                    changed_part = true;
                    spark_col = C_CRIMSON_HI;
                }
            }
        }
        ForgeTab::Back => {
            for (i, &part) in BackPart::ALL.iter().enumerate() {
                let y = list_y + i as f32 * (card_h + card_gap);
                let eq = squad.custom_vessel.back == part;
                let hov = mx >= lx && mx <= lx + lw && my >= y && my <= y + card_h;
                let slide = if hov { 8.0 } else if eq { 4.0 } else { 0.0 };
                let accent = part
                    .skill()
                    .map(|s| rgba(s.element.color_rgba()))
                    .unwrap_or(C_MUTED);
                let sk_txt = part
                    .skill()
                    .map(|s| format!("SKILL 3: {} ({})", s.name, s.element.short_label()))
                    .unwrap_or_else(|| "SKILL 3: None".to_string());
                draw_forge_part_card(
                    fonts,
                    lx + slide,
                    y,
                    lw,
                    card_h,
                    part.label(),
                    eq,
                    hov,
                    accent,
                    &part.stat_delta().format_compact(),
                    &format_affinities_short(part.affinities()),
                    &sk_txt,
                );
                if hov && clicked && !eq {
                    squad.custom_vessel.back = part;
                    changed_part = true;
                    spark_col = accent;
                }
            }
        }
        ForgeTab::Tail => {
            for (i, &part) in TailPart::ALL.iter().enumerate() {
                let y = list_y + i as f32 * (card_h + card_gap);
                let eq = squad.custom_vessel.tail == part;
                let hov = mx >= lx && mx <= lx + lw && my >= y && my <= y + card_h;
                let slide = if hov { 8.0 } else if eq { 4.0 } else { 0.0 };
                let accent = part
                    .skill()
                    .map(|s| rgba(s.element.color_rgba()))
                    .unwrap_or(C_MUTED);
                let sk_txt = part
                    .skill()
                    .map(|s| format!("SKILL 2: {} ({})", s.name, s.element.short_label()))
                    .unwrap_or_else(|| "SKILL 2: None".to_string());
                draw_forge_part_card(
                    fonts,
                    lx + slide,
                    y,
                    lw,
                    card_h,
                    part.label(),
                    eq,
                    hov,
                    accent,
                    &part.stat_delta().format_compact(),
                    &format_affinities_short(part.affinities()),
                    &sk_txt,
                );
                if hov && clicked && !eq {
                    squad.custom_vessel.tail = part;
                    changed_part = true;
                    spark_col = accent;
                }
            }
        }
        ForgeTab::Crown => {
            for (i, &part) in CrownPart::ALL.iter().enumerate() {
                let y = list_y + i as f32 * (card_h + card_gap);
                let eq = squad.custom_vessel.crown == part;
                let hov = mx >= lx && mx <= lx + lw && my >= y && my <= y + card_h;
                let slide = if hov { 8.0 } else if eq { 4.0 } else { 0.0 };
                let accent = part
                    .skill()
                    .map(|s| rgba(s.element.color_rgba()))
                    .unwrap_or(C_MUTED);
                let sk_txt = part
                    .skill()
                    .map(|s| format!("SKILL 4: {} ({})", s.name, s.element.short_label()))
                    .unwrap_or_else(|| "SKILL 4: None".to_string());
                draw_forge_part_card(
                    fonts,
                    lx + slide,
                    y,
                    lw,
                    card_h,
                    part.label(),
                    eq,
                    hov,
                    accent,
                    &part.stat_delta().format_compact(),
                    &format_affinities_short(part.affinities()),
                    &sk_txt,
                );
                if hov && clicked && !eq {
                    squad.custom_vessel.crown = part;
                    changed_part = true;
                    spark_col = accent;
                }
            }
        }
        ForgeTab::Weapon => {
            for (i, &part) in WeaponPart::ALL.iter().enumerate() {
                let y = list_y + i as f32 * (card_h + card_gap);
                let eq = squad.custom_vessel.weapon == part;
                let hov = mx >= lx && mx <= lx + lw && my >= y && my <= y + card_h;
                let slide = if hov { 8.0 } else if eq { 4.0 } else { 0.0 };
                let sk = part.primary_skill(squad.custom_vessel.frame);
                let accent = rgba(sk.element.color_rgba());
                draw_forge_part_card(
                    fonts,
                    lx + slide,
                    y,
                    lw,
                    card_h,
                    part.label(),
                    eq,
                    hov,
                    accent,
                    &part.stat_delta().format_compact(),
                    &format_affinities_short(part.affinities()),
                    &format!("0-SP STRIKE: {} ({})", sk.name, sk.element.short_label()),
                );
                if hov && clicked && !eq {
                    squad.custom_vessel.weapon = part;
                    changed_part = true;
                    spark_col = accent;
                }
            }
        }
        ForgeTab::Finish => {
            for (i, &fin) in VesselFinish::ALL.iter().enumerate() {
                let y = list_y + i as f32 * (card_h + card_gap);
                let eq = squad.custom_vessel.finish == fin;
                let hov = mx >= lx && mx <= lx + lw && my >= y && my <= y + card_h;
                let slide = if hov { 8.0 } else if eq { 4.0 } else { 0.0 };
                let pal = fin.palette();
                let sec_col = Color::new(pal.secondary[0], pal.secondary[1], pal.secondary[2], 1.0);
                draw_forge_part_card(
                    fonts,
                    lx + slide,
                    y,
                    lw,
                    card_h,
                    fin.label(),
                    eq,
                    hov,
                    sec_col,
                    "Recolors Chassis, Armor Plates & Trim live",
                    "PS2 Nearest-Neighbor Brushed Metal + Stone",
                    "Cosmetic Finish (zero stat penalty)",
                );
                // Color Swatches
                for (si, rgb) in [pal.primary, pal.secondary, pal.accent].iter().enumerate() {
                    let sx = lx + slide + lw - 92.0 + si as f32 * 24.0;
                    draw_rectangle(sx, y + 48.0, 18.0, 18.0, Color::new(rgb[0], rgb[1], rgb[2], 1.0));
                    draw_rectangle_lines(sx, y + 48.0, 18.0, 18.0, 1.0, C_BONE);
                }
                if hov && clicked && !eq {
                    squad.custom_vessel.finish = fin;
                    changed_part = true;
                    spark_col = sec_col;
                }
            }
        }
    }

    if changed_part {
        forge.trigger_forge_pulse(spark_col, t);
        squad.save_custom_vessel();
    }

    // =========================================================================
    // RIGHT COLUMN: Live Vessel Name Editor + Stat Delta Bars + Affinities + 4 Skills!
    // =========================================================================
    let unit = squad.custom_combatant();
    let base = squad.custom_vessel.frame.base_stats();
    let total = squad.custom_vessel.compute_stats();
    let net_delta = StatDelta {
        hp: total.hp - base.hp,
        sp: total.sp - base.sp,
        atk: total.atk - base.atk,
        def: total.def - base.def,
        spd: total.spd - base.spd,
    };

    let rw = 368.0;
    let rx = w - 24.0 - rw;
    let ry = 72.0;
    let rh = 556.0;

    draw_right_plaque(rx, ry, rw, rh, 16.0, C_INK_DARK);
    draw_right_plaque_outline(rx, ry, rw, rh, 16.0, 1.2, C_ALLY_GOLD);
    draw_rectangle(w - 28.0, ry, 4.0, rh, rgba(unit.visual.primary));

    // Name Input Box + Randomize Button
    fonts.draw("VESSEL DESIGNATION (CLICK TO RENAME)", rx + 26.0, ry + 22.0, 11, C_MUTED);
    let nb_x = rx + 24.0;
    let nb_y = ry + 29.0;
    let nb_w = rw - 110.0;
    let nb_h = 34.0;
    let nb_hov = mx >= nb_x && mx <= nb_x + nb_w && my >= nb_y && my <= nb_y + nb_h;
    draw_rectangle(nb_x, nb_y, nb_w, nb_h, if forge.editing_name { C_INK_HOVER } else { C_INK_CARD });
    draw_rectangle_lines(
        nb_x,
        nb_y,
        nb_w,
        nb_h,
        1.4,
        if forge.editing_name { C_ALLY_GOLD } else if nb_hov { C_BONE } else { C_HAIRLINE },
    );
    let cursor = if forge.editing_name && ((t * 3.0) as i32 % 2 == 0) { "_" } else { "" };
    fonts.draw_display(
        &format!("{}{}", squad.custom_vessel.name.to_uppercase(), cursor),
        nb_x + 10.0,
        nb_y + 25.0,
        22,
        C_BONE,
    );
    if clicked {
        if nb_hov {
            forge.editing_name = true;
        } else if mx > rx || mx < 400.0 {
            if forge.editing_name {
                squad.save_custom_vessel();
            }
            forge.editing_name = false;
        }
    }

    let rnd_x = nb_x + nb_w + 8.0;
    let rnd_w = 56.0;
    let rnd_hov = mx >= rnd_x && mx <= rnd_x + rnd_w && my >= nb_y && my <= nb_y + nb_h;
    draw_rectangle(rnd_x, nb_y, rnd_w, nb_h, if rnd_hov { C_CRIMSON } else { C_INK_CARD });
    draw_rectangle_lines(rnd_x, nb_y, rnd_w, nb_h, 1.0, C_HAIRLINE);
    fonts.draw("RND", rnd_x + 14.0, nb_y + 22.0, 13, C_BONE);
    if rnd_hov && clicked {
        let names = VesselBlueprint::random_names();
        forge.name_seed = (forge.name_seed + 1) % names.len();
        squad.custom_vessel.name = names[forge.name_seed].to_string();
        forge.editing_name = false;
        squad.save_custom_vessel();
        forge.trigger_forge_pulse(C_ALLY_GOLD, t);
    }

    fonts.draw(
        &format!("{}  |  {}", squad.custom_vessel.frame.label(), squad.custom_vessel.finish.label()),
        rx + 26.0,
        ry + 82.0,
        13,
        C_ALLY_GOLD,
    );

    // Live Stat Bars with Net Modification Deltas!
    let stats = [
        ("HP", total.hp, net_delta.hp, 210, C_HP_OK),
        ("SP", total.sp, net_delta.sp, 110, C_SP_BLUE),
        ("ATK", total.atk, net_delta.atk, 38, C_CRIMSON_HI),
        ("DEF", total.def, net_delta.def, 28, C_BONE),
        ("SPD", total.spd, net_delta.spd, 32, C_ALLY_GOLD),
    ];
    let mut sy = ry + 96.0;
    for (lbl, val, delta, maxv, col) in stats {
        fonts.draw(lbl, rx + 26.0, sy + 12.0, 13, C_MUTED);
        let bx = rx + 64.0;
        let bw = rw - 166.0;
        let r = (val as f32 / maxv as f32).clamp(0.0, 1.0);
        draw_rectangle(bx, sy + 4.0, bw, 8.0, C_INK_CARD);
        draw_rectangle(bx, sy + 4.0, bw * r, 8.0, col);
        fonts.draw(&format!("{}", val), bx + bw + 10.0, sy + 13.0, 14, C_BONE);
        if delta != 0 {
            let (dtxt, dcol) = if delta > 0 {
                (format!("+{}", delta), C_HP_OK)
            } else {
                (format!("{}", delta), C_CRIMSON_HI)
            };
            fonts.draw(&dtxt, bx + bw + 44.0, sy + 13.0, 12, dcol);
        }
        sy += 23.0;
    }

    // Live Affinities (Weak / Resist / Null)
    let mut weaks = Vec::new();
    let mut strongs = Vec::new();
    for el in Element::ALL {
        match unit.affinity_for(el) {
            Affinity::Weak => weaks.push(el.short_label()),
            Affinity::Resist => strongs.push(format!("{} RS", el.short_label())),
            Affinity::Null => strongs.push(format!("{} NU", el.short_label())),
            Affinity::Neutral => {}
        }
    }
    let aff_y = sy + 10.0;
    draw_line(rx + 24.0, aff_y - 4.0, w - 36.0, aff_y - 4.0, 1.0, C_HAIRLINE);
    fonts.draw(
        &format!("WEAK: {}", if weaks.is_empty() { "None".to_string() } else { weaks.join(" / ") }),
        rx + 26.0,
        aff_y + 13.0,
        13,
        C_CRIMSON_HI,
    );
    fonts.draw(
        &format!("GUARD: {}", if strongs.is_empty() { "None".to_string() } else { strongs.join(" / ") }),
        rx + 26.0,
        aff_y + 31.0,
        13,
        C_SP_BLUE,
    );

    // Live Forged Skills (up to 4)
    let mut sky = aff_y + 54.0;
    fonts.draw("FORGED SKILLS (WEAPON / TAIL / BACK / CROWN)", rx + 26.0, sky - 4.0, 11, C_MUTED);
    for sk in &unit.skills {
        draw_rectangle(rx + 24.0, sky + 4.0, rw - 42.0, 52.0, C_INK_CARD);
        draw_rectangle(rx + 24.0, sky + 4.0, 4.0, 52.0, rgba(sk.element.color_rgba()));
        fonts.draw(sk.name, rx + 36.0, sky + 23.0, 16, C_BONE);
        let cost = if sk.sp_cost == 0 {
            format!("{}  FREE", sk.element.short_label())
        } else {
            format!("{}  {} SP", sk.element.short_label(), sk.sp_cost)
        };
        let cw = fonts.measure(&cost, 12, false).width;
        fonts.draw(&cost, w - 44.0 - cw, sky + 22.0, 12, rgba(sk.element.color_rgba()));
        fonts.draw(sk.description, rx + 36.0, sky + 44.0, 12, C_MUTED);
        sky += 58.0;
    }

    // Bottom Center Save & Equip CTA Blade
    let cta_w = 340.0;
    let cta_h = 46.0;
    let cta_x = w * 0.5 - cta_w * 0.5;
    let cta_y = h - 64.0;
    let cta_hov = mx >= cta_x && mx <= cta_x + cta_w && my >= cta_y && my <= cta_y + cta_h;
    let slide = if cta_hov { 6.0 } else { 0.0 };

    if forge.save_toast > 0.0 {
        let msg = "SAVED TO custom_vessel.cfg";
        let md = fonts.measure(msg, 12, false);
        fonts.draw(msg, w * 0.5 - md.width * 0.5, cta_y - 10.0, 12, C_HP_OK);
    }

    draw_blade(cta_x + slide, cta_y, cta_w, cta_h, 16.0, if cta_hov { C_CRIMSON_HI } else { C_CRIMSON });
    draw_blade_outline(cta_x + slide, cta_y, cta_w, cta_h, 16.0, 1.5, C_ALLY_GOLD);
    let cta_txt = "SAVE & EQUIP SLOT 4  [ENTER]";
    let cd = fonts.measure(cta_txt, 21, true);
    fonts.draw_display(cta_txt, cta_x + slide + (cta_w - cd.width) * 0.5, cta_y + 32.0, 21, C_BONE);

    if !forge.editing_name && ((cta_hov && clicked) || is_key_pressed(KeyCode::Enter)) {
        squad.save_custom_vessel();
        squad.inspected = None;
        return Some(forge.return_to);
    }

    None
}

#[allow(clippy::too_many_arguments)]
fn draw_forge_part_card(
    fonts: &FontSet,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    title: &str,
    equipped: bool,
    hovered: bool,
    accent: Color,
    stat_line: &str,
    aff_line: &str,
    skill_line: &str,
) {
    draw_blade(x, y, w, h, 14.0, if equipped || hovered { C_INK_HOVER } else { C_INK_CARD });
    draw_rectangle(x, y, 5.0, h, accent);
    if equipped {
        draw_blade_outline(x, y, w, h, 14.0, 1.6, C_ALLY_GOLD);
    } else if hovered {
        draw_blade_outline(x, y, w, h, 14.0, 1.1, C_CRIMSON);
    }

    fonts.draw(&title.to_uppercase(), x + 16.0, y + 22.0, 17, C_BONE);
    if equipped {
        draw_blade(x + w - 98.0, y + 6.0, 82.0, 19.0, 6.0, C_ALLY_GOLD);
        fonts.draw("EQUIPPED", x + w - 89.0, y + 20.0, 11, Color::new(0.05, 0.05, 0.07, 1.0));
    }

    fonts.draw(stat_line, x + 16.0, y + 42.0, 12, C_ALLY_GOLD);
    fonts.draw(aff_line, x + 16.0, y + 59.0, 12, C_MUTED);
    fonts.draw(skill_line, x + 16.0, y + 76.0, 12, C_BONE);
}

#[allow(clippy::too_many_arguments)]
fn run_battle_frame(
    models: &ModelLibrary,
    fonts: &FontSet,
    postfx: &mut PostFxPipeline,
    squad: &SquadConfig,
    battle: &mut BattleState,
    ui: &mut UiState,
    shot_cfg: Option<&ShotCfg>,
    frame_count: u32,
    raw_dt: f32,
    w: f32,
    h: f32,
    mx: f32,
    my: f32,
    clicked: bool,
) -> Option<AppScreen> {
    let dt = if ui.hitstop_timer > 0.0 {
        ui.hitstop_timer = (ui.hitstop_timer - raw_dt).max(0.0);
        raw_dt * 0.07
    } else if battle.active_clash.is_some() {
        raw_dt * 0.35
    } else {
        raw_dt
    };
    ui.elapsed += dt;

    if ui.enemy_motions.len() != battle.enemies.len() {
        ui.enemy_motions = vec![UnitMotionState::default(); battle.enemies.len()];
    }

    if let Some(cfg) = shot_cfg {
        if cfg.demo_clash && frame_count == 4 {
            let _ = battle.begin_player_skill_clash(1, 0);
            if let Some(c) = &mut battle.active_clash {
                c.elapsed = c.duration * 0.62;
            }
        } else if cfg.demo_parry_clash && frame_count == 4 {
            battle.phase = BattlePhase::EnemyTurn;
            battle.active_clash = Some(ActiveClash {
                kind: ClashKind::Parry {
                    enemy_idx: 0,
                    skill_idx: 0,
                    key: ParryKey::V,
                },
                elapsed: 1.05 * 0.66,
                duration: 1.05,
                sweet_center: 0.74,
                perfect_half: 0.095,
                good_half: 0.21,
            });
        } else if cfg.demo_custom_earth {
            if frame_count == 4 {
                let tgt = 1.min(battle.enemies.len().saturating_sub(1));
                let _ = battle.player_use_skill_with_grade(1, tgt, ClashGrade::Perfect);
            }
        } else if let Some(skill_i) = cfg.demo_attack {
            if frame_count == 4 {
                let _ = battle.player_use_skill_with_grade(skill_i, 0, ClashGrade::Perfect);
            }
        }
    }

    // --- RTE CLASH UPDATE ---
    if let Some(mut clash) = battle.active_clash {
        let demo_freeze = shot_cfg.is_some_and(|c| c.demo_clash || c.demo_parry_clash);
        if !demo_freeze {
            clash.elapsed += raw_dt;
        }
        battle.active_clash = Some(clash);

        if !demo_freeze {
            if let Some((grade, wrong_key)) = poll_clash_input(&clash) {
                if wrong_key {
                    ui.popups.push(FloatingText {
                        world_pos: player_world_pos() + vec3(-0.35, 2.35, 0.0),
                        rise: 0.0,
                        text: "WRONG KEY!".to_string(),
                        color: C_CRIMSON_HI,
                        timer: 1.0,
                        max_time: 1.0,
                    });
                } else if grade == ClashGrade::Perfect {
                    ui.shader_impact = 1.0;
                } else if grade == ClashGrade::Good {
                    ui.shader_impact = 0.55;
                }
                battle.resolve_active_clash(grade);
            } else if clash.elapsed >= clash.duration {
                battle.resolve_active_clash(ClashGrade::Miss);
            }
        }
    }

    if ui.shake_timer > 0.0 {
        ui.shake_timer = (ui.shake_timer - raw_dt).max(0.0);
    }
    if ui.screen_flash > 0.0 {
        ui.screen_flash = (ui.screen_flash - raw_dt * 3.8).max(0.0);
    }
    ui.shader_impact = (ui.shader_impact - raw_dt * 2.8).max(0.0);
    let target_clash = if battle.active_clash.is_some() { 1.0 } else { 0.0 };
    ui.shader_clash += (target_clash - ui.shader_clash) * (raw_dt * 12.0).clamp(0.0, 1.0);

    let target_dim = if !ui.spells.is_empty() || battle.active_clash.is_some() {
        0.54
    } else {
        1.0
    };
    ui.arena_dim += (target_dim - ui.arena_dim) * (raw_dt * 8.0).clamp(0.0, 1.0);

    ui.player_motion.update(dt, battle.active_player().is_down);
    for (i, enemy) in battle.enemies.iter().enumerate() {
        ui.enemy_motions[i].update(dt, enemy.is_down);
    }

    for sp in &mut ui.spells {
        sp.timer += dt;
    }
    ui.spells.retain(|sp| sp.timer < sp.duration);

    for sk in &mut ui.sparks {
        sk.life -= dt;
        sk.vel.y -= 9.5 * dt;
        sk.pos += sk.vel * dt;
        if sk.pos.y < 0.04 {
            sk.pos.y = 0.04;
            sk.vel.y *= -0.35;
            sk.vel.x *= 0.7;
            sk.vel.z *= 0.7;
        }
    }
    ui.sparks.retain(|sk| sk.life > 0.0);

    for p in &mut ui.popups {
        p.timer -= dt;
        p.rise += 1.25 * dt;
    }
    ui.popups.retain(|p| p.timer > 0.0);

    if let Some(b) = &mut ui.banner {
        b.timer -= raw_dt;
        if b.timer <= 0.0 {
            ui.banner = None;
        }
    }

    if battle.active_clash.is_none() {
        if is_key_down(KeyCode::Q) {
            ui.camera_orbit_offset -= raw_dt * 1.15;
        }
        if is_key_down(KeyCode::E) {
            ui.camera_orbit_offset += raw_dt * 1.15;
        }
        ui.camera_orbit_offset = ui.camera_orbit_offset.clamp(-0.75, 0.85);
    }

    if battle.active_clash.is_none() {
        if is_key_pressed(KeyCode::Tab) {
            ui.reveal_all_affinities = !ui.reveal_all_affinities;
        }
        if is_key_pressed(KeyCode::R)
            && matches!(battle.phase, BattlePhase::Victory | BattlePhase::Defeat)
        {
            let (b, u) = start_new_battle(squad);
            *battle = b;
            *ui = u;
        }
        if battle.phase == BattlePhase::WaveCleared
            && (is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space))
        {
            battle.advance_wave();
            ui.enemy_motions = vec![UnitMotionState::default(); battle.enemies.len()];
            ui.tab = MenuTab::Skills;
            ui.focused_skill = 0;
            ui.cam_rig.trigger_entrance();
        }

        if battle.phase == BattlePhase::PlayerTurn {
            if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A) {
                cycle_target(battle, -1);
            }
            if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D) {
                cycle_target(battle, 1);
            }
            if is_key_pressed(KeyCode::Key1) {
                ui.tab = MenuTab::Skills;
            }
            if is_key_pressed(KeyCode::Key2) {
                ui.tab = MenuTab::Switch;
            }
            if is_key_pressed(KeyCode::Key3) {
                ui.tab = MenuTab::Items;
            }
            if is_key_pressed(KeyCode::G) {
                let _ = battle.player_guard();
            }
            if is_key_pressed(KeyCode::F) && battle.can_all_out_attack() {
                let _ = battle.begin_all_out_clash();
            }
        }
    }

    if battle.phase == BattlePhase::EnemyTurn && battle.active_clash.is_none() {
        ui.enemy_step_timer -= raw_dt;
        if ui.enemy_step_timer <= 0.0 {
            battle.step_enemy_turn_with_clash();
            ui.enemy_step_timer = 0.88;
        }
    } else if battle.phase != BattlePhase::EnemyTurn {
        ui.enemy_step_timer = 0.65;
    }

    let p_world = player_world_pos();
    let e_worlds = enemy_world_positions(&battle.enemies);

    for ev in battle.drain_events() {
        match ev {
            BattleEvent::DamagePopup { target, text, color } => {
                let wp = match target {
                    Side::Player => p_world + vec3(-0.35, 2.0, 0.0),
                    Side::Enemy(i) => {
                        e_worlds.get(i).copied().unwrap_or(vec3(2.2, 0.55, -2.6))
                            + vec3(0.55, 1.85, 0.0)
                    }
                };
                ui.popups.push(FloatingText {
                    world_pos: wp,
                    rise: 0.0,
                    text,
                    color: rgba(color),
                    timer: 1.25,
                    max_time: 1.25,
                });
            }
            BattleEvent::Banner { text, color } => {
                ui.banner = Some(BannerPopup {
                    text,
                    color: rgba(color),
                    timer: 1.35,
                    max_time: 1.35,
                });
            }
            BattleEvent::HitFlash { target } => match target {
                Side::Player => {
                    let push = (p_world - vec3(2.0, 0.55, -2.5)).normalize_or_zero();
                    ui.player_motion.trigger_hit(push);
                    spawn_hit_sparks(&mut ui.sparks, p_world + vec3(0.0, 1.1, 0.0), C_CRIMSON, 16, ui.elapsed);
                }
                Side::Enemy(i) => {
                    if let Some(&ep) = e_worlds.get(i) {
                        let push = (ep - p_world).normalize_or_zero();
                        if let Some(m) = ui.enemy_motions.get_mut(i) {
                            m.trigger_hit(push);
                        }
                        spawn_hit_sparks(&mut ui.sparks, ep + vec3(0.0, 1.1, 0.0), C_ALLY_GOLD, 18, ui.elapsed + i as f32);
                    }
                }
            },
            BattleEvent::AttackVfx {
                attacker,
                target,
                element,
                is_weak,
            } => {
                let origin = match attacker {
                    Side::Player => p_world,
                    Side::Enemy(i) => e_worlds.get(i).copied().unwrap_or(vec3(2.0, 0.55, -2.6)),
                };
                let dest = match target {
                    Side::Player => p_world,
                    Side::Enemy(i) => e_worlds.get(i).copied().unwrap_or(vec3(2.0, 0.55, -2.6)),
                };

                if element == Element::Physical {
                    match attacker {
                        Side::Player => ui.player_motion.trigger_melee_dash(dest),
                        Side::Enemy(i) => {
                            if let Some(m) = ui.enemy_motions.get_mut(i) {
                                m.trigger_melee_dash(dest);
                            }
                        }
                    }
                } else {
                    match attacker {
                        Side::Player => ui.player_motion.trigger_cast(),
                        Side::Enemy(i) => {
                            if let Some(m) = ui.enemy_motions.get_mut(i) {
                                m.trigger_cast();
                            }
                        }
                    }
                }

                let (kind, duration) = match element {
                    Element::Physical => (SpellKind3D::MeleeSlash { origin, target: dest }, 0.45),
                    Element::Fire => (SpellKind3D::FireVortex { target: dest }, 0.72),
                    Element::Ice => (SpellKind3D::IceSpikes { target: dest }, 0.70),
                    Element::Electric => (SpellKind3D::LightningBolt { target: dest }, 0.52),
                    Element::Wind => (SpellKind3D::WindCyclone { target: dest }, 0.68),
                    Element::Shadow => (SpellKind3D::ShadowEclipse { target: dest }, 0.64),
                    Element::Earth => (SpellKind3D::EarthQuake { target: dest }, 0.78),
                };
                ui.spells.push(SpellEffect3D {
                    kind,
                    timer: 0.0,
                    duration,
                });
                spawn_hit_sparks(
                    &mut ui.sparks,
                    dest + vec3(0.0, 1.15, 0.0),
                    rgba(element.color_rgba()),
                    if is_weak { 28 } else { 14 },
                    ui.elapsed,
                );

                if is_weak {
                    ui.hitstop_timer = 0.075;
                    ui.shader_impact = 1.0;
                    ui.screen_flash = 0.48;
                    ui.screen_flash_col = C_CRIMSON;
                    let cut_pos = dest + vec3(-4.0, 2.3, 4.8);
                    ui.cam_rig.trigger_action_cut(cut_pos, dest + vec3(0.0, 1.15, 0.0), 0.48);
                } else {
                    ui.shader_impact = ui.shader_impact.max(0.42);
                }
            }
            BattleEvent::ParryCounterVfx { enemy_idx } => {
                let ep = e_worlds.get(enemy_idx).copied().unwrap_or(vec3(2.0, 0.55, -2.6));
                ui.player_motion.trigger_melee_dash(ep);
                ui.spells.push(SpellEffect3D {
                    kind: SpellKind3D::ParryCounter {
                        player: p_world,
                        enemy: ep,
                    },
                    timer: 0.0,
                    duration: 0.62,
                });
                spawn_hit_sparks(&mut ui.sparks, p_world + vec3(0.0, 1.1, 0.0), C_ALLY_GOLD, 24, ui.elapsed);
                spawn_hit_sparks(&mut ui.sparks, ep + vec3(0.0, 1.2, 0.0), WHITE, 24, ui.elapsed + 3.0);
                ui.hitstop_timer = 0.085;
                ui.shader_impact = 1.0;
                ui.screen_flash = 0.55;
                ui.screen_flash_col = C_ALLY_GOLD;
                ui.cam_rig.trigger_action_cut(
                    vec3(-5.2, 2.2, 4.8),
                    p_world.lerp(ep, 0.5) + vec3(0.0, 1.2, 0.0),
                    0.55,
                );
            }
            BattleEvent::SupportVfx { target, color } => {
                let wp = match target {
                    Side::Player => {
                        ui.player_motion.trigger_cast();
                        p_world
                    }
                    Side::Enemy(i) => e_worlds.get(i).copied().unwrap_or(vec3(2.0, 0.55, -2.6)),
                };
                ui.spells.push(SpellEffect3D {
                    kind: SpellKind3D::SupportPillar {
                        target: wp,
                        color: rgba(color),
                    },
                    timer: 0.0,
                    duration: 0.75,
                });
            }
            BattleEvent::SwitchVfx { is_baton_pass } => {
                ui.player_motion.trigger_drop_in();
                let col = if is_baton_pass { C_ALLY_GOLD } else { C_SP_BLUE };
                ui.spells.push(SpellEffect3D {
                    kind: SpellKind3D::SupportPillar {
                        target: p_world,
                        color: col,
                    },
                    timer: 0.0,
                    duration: 0.65,
                });
                spawn_hit_sparks(&mut ui.sparks, p_world + vec3(0.0, 0.3, 0.0), col, 20, ui.elapsed);
                if is_baton_pass {
                    ui.shader_impact = 0.55;
                }
            }
            BattleEvent::AllOutVfx => {
                let centers: Vec<Vec3> = battle
                    .enemies
                    .iter()
                    .enumerate()
                    .filter_map(|(i, _)| e_worlds.get(i).copied())
                    .collect();
                ui.spells.push(SpellEffect3D {
                    kind: SpellKind3D::AllOutStorm { centers },
                    timer: 0.0,
                    duration: 0.85,
                });
                ui.hitstop_timer = 0.10;
                ui.shader_impact = 1.0;
                ui.screen_flash = 0.75;
                ui.screen_flash_col = C_CRIMSON;
                ui.cam_rig.trigger_action_cut(
                    vec3(-3.8, 2.5, 4.9),
                    vec3(2.0, 1.5, -3.6),
                    0.72,
                );
            }
            BattleEvent::ScreenShake { intensity } => {
                ui.shake_timer = 0.24;
                ui.shake_intensity = intensity * 0.042;
            }
        }
    }

    let hover_preview = if battle.phase == BattlePhase::PlayerTurn
        && ui.tab == MenuTab::Skills
        && battle.active_clash.is_none()
    {
        match battle
            .active_player()
            .skills
            .get(ui.focused_skill)
            .map(|s| s.target)
        {
            Some(SkillTarget::AllEnemies) => HoverTargetPreview::AllEnemies,
            Some(SkillTarget::SelfUnit | SkillTarget::AllAllies) => HoverTargetPreview::SelfAlly,
            _ => HoverTargetPreview::SelectedEnemy,
        }
    } else {
        HoverTargetPreview::SelectedEnemy
    };

    let selected_ep = e_worlds
        .get(battle.selected_enemy)
        .copied()
        .unwrap_or(vec3(2.2, 0.55, -2.7));

    let (base_cam_pos, base_cam_target) = if let Some(clash) = battle.active_clash {
        match clash.kind {
            ClashKind::Strike { target_enemy, .. } => {
                let ep = e_worlds.get(target_enemy).copied().unwrap_or(selected_ep);
                (ep + vec3(-4.2, 2.0, 4.4), ep + vec3(0.0, 1.15, 0.0))
            }
            ClashKind::Parry { enemy_idx, .. } => {
                let ep = e_worlds.get(enemy_idx).copied().unwrap_or(selected_ep);
                (p_world + vec3(-3.4, 2.1, 3.6), p_world.lerp(ep, 0.35) + vec3(0.0, 1.1, 0.0))
            }
            ClashKind::AllOutFinisher => (vec3(-4.4, 2.1, 5.0), vec3(1.8, 1.5, -3.6)),
        }
    } else if battle.can_all_out_attack() {
        (vec3(-4.8, 2.4, 5.6), vec3(1.6, 1.5, -3.4))
    } else if battle.phase == BattlePhase::EnemyTurn {
        (vec3(-7.0, 4.0, 6.8), vec3(0.6, 1.25, -1.6))
    } else if battle.one_more {
        (
            vec3(-6.0, 2.9, 6.4) + vec3((selected_ep.x - 1.5) * 0.12, 0.0, 0.0),
            vec3(0.5, 1.25, -1.6).lerp(selected_ep + vec3(0.0, 1.0, 0.0), 0.28),
        )
    } else {
        (
            vec3(-6.5, 3.2, 7.0) + vec3((selected_ep.x - 1.5) * 0.10, 0.0, 0.0),
            vec3(0.8, 1.30, -1.7).lerp(selected_ep + vec3(0.0, 0.9, 0.0), 0.22),
        )
    };

    let pivot = vec3(0.4, 1.2, -1.4);
    let rel = base_cam_pos - pivot;
    let cos_a = ui.camera_orbit_offset.cos();
    let sin_a = ui.camera_orbit_offset.sin();
    ui.cam_rig.goal_pos = pivot
        + vec3(
            rel.x * cos_a - rel.z * sin_a,
            rel.y,
            rel.x * sin_a + rel.z * cos_a,
        );
    ui.cam_rig.goal_target = base_cam_target;

    if shot_cfg.is_some() && (frame_count <= 2 || (shot_cfg.is_some_and(|c| c.demo_clash) && frame_count <= 5)) {
        ui.cam_rig.current_pos = ui.cam_rig.goal_pos;
        ui.cam_rig.current_target = ui.cam_rig.goal_target;
        ui.cam_rig.entrance_timer = 0.0;
    }

    let shake_3d = if ui.shake_timer > 0.0 {
        let decay = ui.shake_timer / 0.24;
        let amp = ui.shake_intensity * decay;
        vec3(
            (ui.elapsed * 95.0).sin() * amp,
            (ui.elapsed * 120.0).cos() * amp * 0.7,
            (ui.elapsed * 80.0).sin() * amp * 0.5,
        )
    } else {
        Vec3::ZERO
    };

    let mut cam = ui.cam_rig.update(dt, ui.elapsed, shake_3d);
    let light = LightingParams::shrine_default(cam.position);

    // PASS 1: 3D World -> Offscreen RenderTarget
    cam.render_target = Some(postfx.rt.clone());
    set_camera(&cam);
    clear_background(Color::new(
        C_BG_SKY.r * ui.arena_dim,
        C_BG_SKY.g * ui.arena_dim,
        C_BG_SKY.b * ui.arena_dim,
        1.0,
    ));

    draw_shrine_arena(models, &light, ui.arena_dim, ui.elapsed);

    draw_fighter_model(
        models,
        battle.active_player(),
        p_world,
        true,
        hover_preview == HoverTargetPreview::SelfAlly,
        &ui.player_motion,
        &light,
        ui.elapsed,
    );

    for (idx, enemy) in battle.enemies.iter().enumerate() {
        let ep = e_worlds[idx];
        let is_highlighted = enemy.is_alive()
            && match hover_preview {
                HoverTargetPreview::AllEnemies => true,
                HoverTargetPreview::SelectedEnemy => idx == battle.selected_enemy,
                HoverTargetPreview::SelfAlly => false,
            };
        draw_fighter_model(
            models,
            enemy,
            ep,
            false,
            is_highlighted,
            &ui.enemy_motions[idx],
            &light,
            ui.elapsed + idx as f32 * 0.9,
        );
    }

    draw_spells_and_sparks_3d(&ui.spells, &ui.sparks);

    // PASS 2: PostFX GLSL Composite
    set_default_camera();
    clear_background(BLACK);
    postfx.draw_to_screen(w, h, ui.elapsed, ui.shader_impact, ui.shader_clash);

    // PASS 3: Minimal 3-Zone HUD & RTE Clash
    if ui.screen_flash > 0.0 {
        let mut fc = ui.screen_flash_col;
        fc.a = ui.screen_flash * 0.20;
        draw_rectangle(0.0, 0.0, w, h, fc);
    }

    let mut proj_cam = cam;
    proj_cam.render_target = None;

    if battle.active_clash.is_none() {
        for (idx, enemy) in battle.enemies.iter().enumerate() {
            if !enemy.is_alive() {
                continue;
            }
            let ep = e_worlds[idx];
            let top_h = if enemy.visual.is_boss_tier { 2.85 } else { 2.15 } * enemy.visual.scale;
            let body_world = ep + vec3(0.0, top_h * 0.52, 0.0);
            let head_world = ep + vec3(0.0, top_h + 0.14, 0.0);

            if let Some(bs) = project_to_screen(&proj_cam, body_world, w, h) {
                let in_menu = mx < 370.0 && my > h - 300.0;
                if clicked
                    && !in_menu
                    && (mx - bs.x).abs() < 68.0
                    && (my - bs.y).abs() < 92.0
                    && my > 80.0
                {
                    battle.selected_enemy = idx;
                }

                let show_reticle = match hover_preview {
                    HoverTargetPreview::AllEnemies => true,
                    HoverTargetPreview::SelectedEnemy => idx == battle.selected_enemy,
                    HoverTargetPreview::SelfAlly => false,
                };
                if show_reticle {
                    draw_persona_reticle(bs, ui.elapsed);
                }
            }

            if enemy.is_down || enemy.hp < enemy.max_hp || enemy.def_debuff_turns > 0 {
                if let Some(hs) = project_to_screen(&proj_cam, head_world, w, h) {
                    let sw = 62.0;
                    let sx = hs.x - sw * 0.5;
                    let sy = hs.y - 8.0;
                    let ratio = (enemy.hp as f32 / enemy.max_hp as f32).clamp(0.0, 1.0);
                    draw_rectangle(sx - 1.0, sy - 1.0, sw + 2.0, 6.0, C_INK_DARK);
                    draw_rectangle(sx, sy, sw * ratio, 4.0, C_CRIMSON);
                    let mut tag_x = sx;
                    if enemy.is_down {
                        draw_blade(tag_x, sy - 19.0, 50.0, 16.0, 5.0, C_CRIMSON);
                        fonts.draw("DOWN!", tag_x + 5.0, sy - 7.0, 12, C_BONE);
                        tag_x += 54.0;
                    }
                    if enemy.def_debuff_turns > 0 {
                        draw_blade(tag_x, sy - 19.0, 44.0, 16.0, 5.0, C_SP_BLUE);
                        fonts.draw("DEF-", tag_x + 6.0, sy - 7.0, 12, Color::new(0.05, 0.05, 0.07, 1.0));
                    }
                }
            }
        }
    }

    draw_minimal_top_strip(battle, ui, fonts, w, mx, my, clicked);

    if battle.active_clash.is_none() {
        draw_compact_command_menu(battle, ui, fonts, h, mx, my, clicked);
    }

    draw_compact_party_corner(battle, fonts, w, h);

    if let Some(clash) = battle.active_clash {
        let focus_world = match clash.kind {
            ClashKind::Strike { target_enemy, .. } => {
                e_worlds.get(target_enemy).copied().unwrap_or(selected_ep) + vec3(0.0, 1.2, 0.0)
            }
            ClashKind::Parry { .. } => p_world + vec3(0.0, 1.25, 0.0),
            ClashKind::AllOutFinisher => vec3(1.8, 1.5, -3.5),
        };
        let anchor = project_to_screen(&proj_cam, focus_world, w, h)
            .unwrap_or(vec2(w * 0.5, h * 0.45));
        draw_rte_clash_overlay(&clash, anchor, fonts, w, h);
    }

    for p in &ui.popups {
        if let Some(sp) = project_to_screen(&proj_cam, p.world_pos + vec3(0.0, p.rise, 0.0), w, h) {
            let alpha = (p.timer / p.max_time).clamp(0.0, 1.0);
            let mut c = p.color;
            c.a = alpha;
            let dims = fonts.measure(&p.text, 32, true);
            fonts.draw_display(
                &p.text,
                sp.x - dims.width * 0.5 + 2.0,
                sp.y + 2.0,
                32,
                Color::new(0.03, 0.03, 0.04, alpha * 0.92),
            );
            fonts.draw_display(&p.text, sp.x - dims.width * 0.5, sp.y, 32, c);
        }
    }

    if let Some(b) = &ui.banner {
        let progress = 1.0 - (b.timer / b.max_time).clamp(0.0, 1.0);
        let slide = (1.0 - (progress * 5.0).min(1.0)).powi(2) * 140.0;
        let alpha = (b.timer / 0.28).clamp(0.0, 1.0);
        let by = 98.0;
        let bw = 380.0;
        let bx = w * 0.5 - bw * 0.5 - slide;
        draw_blade(bx, by, bw, 46.0, 20.0, Color::new(0.05, 0.05, 0.07, 0.92 * alpha));
        draw_blade(bx, by, 8.0, 46.0, 3.0, Color::new(b.color.r, b.color.g, b.color.b, alpha));
        let dims = fonts.measure(&b.text, 32, true);
        fonts.draw_display(
            &b.text,
            bx + (bw - dims.width) * 0.5,
            by + 34.0,
            32,
            Color::new(b.color.r, b.color.g, b.color.b, alpha),
        );
    }

    draw_phase_overlay(battle, ui, squad, fonts, w, h, mx, my, clicked)
}

fn parry_key_to_keycode(k: ParryKey) -> KeyCode {
    match k {
        ParryKey::E => KeyCode::E,
        ParryKey::V => KeyCode::V,
        ParryKey::A => KeyCode::A,
        ParryKey::Q => KeyCode::Q,
    }
}

/// Evaluates frame input for an active RTE clash.
/// Returns `Some((grade, wrong_parry_key))`.
/// Parry Clashes strictly require the randomly chosen key from `[E, V, A, Q]` — pressing a
/// different key from the pool fails the parry immediately so keys cannot be mashed.
fn poll_clash_input(clash: &ActiveClash) -> Option<(ClashGrade, bool)> {
    match clash.kind {
        ClashKind::Parry { key, .. } => {
            if is_key_pressed(parry_key_to_keycode(key)) {
                return Some((clash.evaluate_press(), false));
            }
            for &other in &ParryKey::POOL {
                if other != key && is_key_pressed(parry_key_to_keycode(other)) {
                    return Some((ClashGrade::Miss, true));
                }
            }
            None
        }
        ClashKind::Strike { .. } | ClashKind::AllOutFinisher => {
            let pressed = is_key_pressed(KeyCode::Space)
                || is_key_pressed(KeyCode::Enter)
                || (clash.elapsed > 0.14 && is_mouse_button_pressed(MouseButton::Left));
            if pressed {
                Some((clash.evaluate_press(), false))
            } else {
                None
            }
        }
    }
}

fn draw_rte_clash_overlay(clash: &ActiveClash, anchor: Vec2, fonts: &FontSet, w: f32, h: f32) {
    let p = clash.progress();
    let (title, sub, key_txt, accent, is_parry) = match clash.kind {
        ClashKind::Strike { .. } => (
            "STRIKE CLASH  //  PRESS [SPACE]".to_string(),
            "PERFECT = 1.35x DMG + 4 SP",
            "SPACE".to_string(),
            C_ALLY_GOLD,
            false,
        ),
        ClashKind::Parry { key, .. } => (
            format!("PARRY CLASH!  //  PRESS [{}]", key.label()),
            "PERFECT = 0 DMG + COUNTER!  //  1T COOLDOWN AFTER PARRY",
            key.label().to_string(),
            C_CRIMSON_HI,
            true,
        ),
        ClashKind::AllOutFinisher => (
            "FINISHER CLASH  //  PRESS [SPACE]".to_string(),
            "PERFECT = 1.45x OVERKILL!",
            "SPACE".to_string(),
            C_CRIMSON_HI,
            false,
        ),
    };

    let cx = anchor.x.clamp(190.0, w - 190.0);
    let cy = anchor.y.clamp(160.0, h - 220.0);

    let target_r = 52.0;
    let in_perfect = (p - clash.sweet_center).abs() <= clash.perfect_half;
    let in_good = (p - clash.sweet_center).abs() <= clash.good_half;

    draw_circle_lines(cx, cy, target_r + 12.0, 1.5, Color::new(accent.r, accent.g, accent.b, 0.35));
    draw_circle_lines(
        cx,
        cy,
        target_r,
        if in_perfect { 5.0 } else { 3.0 },
        if in_perfect { WHITE } else { accent },
    );

    let current_r = if p <= clash.sweet_center {
        let k = p / clash.sweet_center;
        175.0 + (target_r - 175.0) * k
    } else {
        let k = (p - clash.sweet_center) / (1.0 - clash.sweet_center);
        target_r + (18.0 - target_r) * k
    };
    let ring_col = if in_perfect {
        WHITE
    } else if in_good {
        C_ALLY_GOLD
    } else {
        Color::new(0.95, 0.93, 0.90, 0.92)
    };
    draw_circle_lines(cx, cy, current_r, 3.5, ring_col);
    for k in 0..4 {
        let a = k as f32 * std::f32::consts::FRAC_PI_2 + p * 3.0;
        let p0 = vec2(cx + a.cos() * (current_r - 8.0), cy + a.sin() * (current_r - 8.0));
        let p1 = vec2(cx + a.cos() * (current_r + 8.0), cy + a.sin() * (current_r + 8.0));
        draw_line(p0.x, p0.y, p1.x, p1.y, 2.5, accent);
    }

    if is_parry {
        // Bold keycap right at the heart of the ring so the player reads E / V / A / Q instantly!
        let bw = 64.0;
        let bh = 52.0;
        let fill = if in_perfect { C_ALLY_GOLD } else { C_CRIMSON };
        draw_blade(cx - bw * 0.5, cy - bh * 0.5, bw, bh, 10.0, fill);
        draw_blade_outline(cx - bw * 0.5, cy - bh * 0.5, bw, bh, 10.0, 2.0, WHITE);
        let kd = fonts.measure(&key_txt, 38, true);
        fonts.draw_display(
            &key_txt,
            cx - kd.width * 0.5,
            cy + 14.0,
            38,
            if in_perfect { Color::new(0.05, 0.05, 0.07, 1.0) } else { WHITE },
        );
    } else {
        let kd = fonts.measure(&key_txt, 22, true);
        draw_blade(cx - 42.0, cy - 16.0, 88.0, 32.0, 10.0, if in_perfect { accent } else { C_INK_DARK });
        fonts.draw_display(
            &key_txt,
            cx - kd.width * 0.5,
            cy + 9.0,
            22,
            if in_perfect { Color::new(0.05, 0.05, 0.07, 1.0) } else { C_BONE },
        );
    }

    let bar_w = 360.0;
    let bar_h = 14.0;
    let bx = w * 0.5 - bar_w * 0.5;
    let by = h - 134.0;

    let td = fonts.measure(&title, 26, true);
    draw_blade(bx - 12.0, by - 46.0, bar_w + 28.0, 38.0, 14.0, C_INK_DARK);
    draw_rectangle(bx - 12.0, by - 46.0, 5.0, 38.0, accent);
    fonts.draw_display(&title, w * 0.5 - td.width * 0.5, by - 17.0, 26, accent);

    draw_rectangle(bx, by, bar_w, bar_h, C_INK_DARK);
    draw_rectangle_lines(bx, by, bar_w, bar_h, 1.0, C_HAIRLINE);

    let good_x = bx + (clash.sweet_center - clash.good_half).max(0.0) * bar_w;
    let good_w = (clash.good_half * 2.0 * bar_w).min(bar_w);
    draw_rectangle(good_x, by + 1.0, good_w, bar_h - 2.0, Color::new(accent.r, accent.g, accent.b, 0.42));

    let perf_x = bx + (clash.sweet_center - clash.perfect_half).max(0.0) * bar_w;
    let perf_w = clash.perfect_half * 2.0 * bar_w;
    draw_rectangle(perf_x, by + 1.0, perf_w, bar_h - 2.0, Color::new(1.0, 0.96, 0.85, 0.92));

    let nx = bx + p * bar_w;
    draw_rectangle(nx - 2.5, by - 6.0, 5.0, bar_h + 12.0, WHITE);
    draw_rectangle(nx - 1.0, by - 6.0, 2.0, bar_h + 12.0, C_CRIMSON);

    let sd = fonts.measure(sub, 14, false);
    fonts.draw(sub, w * 0.5 - sd.width * 0.5, by + 34.0, 14, C_BONE);
}

fn cycle_target(battle: &mut BattleState, dir: i32) {
    let len = battle.enemies.len();
    if len == 0 {
        return;
    }
    for step in 1..=len {
        let idx = ((battle.selected_enemy as i32 + dir * step as i32).rem_euclid(len as i32)) as usize;
        if battle.enemies[idx].is_alive() {
            battle.selected_enemy = idx;
            return;
        }
    }
}

fn draw_persona_reticle(center: Vec2, t: f32) {
    let r = 34.0 + (t * 6.0).sin() * 3.0;
    let len = 11.0;
    let col = C_CRIMSON;
    let bone = Color::new(0.95, 0.93, 0.90, 0.85);

    for &(sx, sy) in &[(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let cx = center.x + sx * r;
        let cy = center.y + sy * r;
        draw_line(cx, cy, cx - sx * len, cy, 2.5, col);
        draw_line(cx, cy, cx, cy - sy * len, 2.5, col);
    }
    let p = 5.5;
    draw_line(center.x, center.y - p, center.x + p, center.y, 1.5, bone);
    draw_line(center.x + p, center.y, center.x, center.y + p, 1.5, bone);
    draw_line(center.x, center.y + p, center.x - p, center.y, 1.5, bone);
    draw_line(center.x - p, center.y, center.x, center.y - p, 1.5, bone);
}

fn draw_minimal_top_strip(
    battle: &BattleState,
    ui: &mut UiState,
    fonts: &FontSet,
    w: f32,
    mx: f32,
    my: f32,
    clicked: bool,
) {
    let tw = 520.0;
    let tx = w * 0.5 - tw * 0.5;
    let ty = 14.0;
    let th = 62.0;

    draw_blade(tx, ty, tw, th, 16.0, C_INK_DARK);
    draw_blade_outline(tx, ty, tw, th, 16.0, 1.0, C_HAIRLINE);
    draw_rectangle(tx, ty, 4.0, th, C_CRIMSON);

    if let Some(target) = battle.enemies.get(battle.selected_enemy) {
        let name = target.name.to_uppercase();
        fonts.draw(&name, tx + 14.0, ty + 21.0, 19, C_BONE);
        let hp_str = format!("{}/{} HP", target.hp, target.max_hp);
        fonts.draw(&hp_str, tx + 166.0, ty + 20.0, 15, C_MUTED);

        let turn_txt = format!("T{:02}", battle.turn_number);
        fonts.draw(&turn_txt, tx + tw - 122.0, ty + 20.0, 15, C_ALLY_GOLD);

        let sx = tx + tw - 88.0;
        let sy = ty + 6.0;
        let sw = 68.0;
        let sh = 20.0;
        let hov = battle.active_clash.is_none()
            && mx >= sx
            && mx <= sx + sw
            && my >= sy
            && my <= sy + sh;
        draw_rectangle(
            sx,
            sy,
            sw,
            sh,
            if ui.reveal_all_affinities { C_CRIMSON } else if hov { C_INK_HOVER } else { C_INK_CARD },
        );
        fonts.draw(
            if ui.reveal_all_affinities { "SCAN ON" } else { "TAB SCAN" },
            sx + 6.0,
            sy + 14.0,
            12,
            C_BONE,
        );
        if hov && clicked {
            ui.reveal_all_affinities = !ui.reveal_all_affinities;
        }

        let bar_w = tw - 36.0;
        let ratio = (target.hp as f32 / target.max_hp as f32).clamp(0.0, 1.0);
        draw_rectangle(tx + 14.0, ty + 29.0, bar_w, 5.0, Color::new(0.16, 0.17, 0.20, 1.0));
        draw_rectangle(tx + 14.0, ty + 29.0, bar_w * ratio, 5.0, C_CRIMSON);

        let mut weaks: Vec<&str> = Vec::new();
        let mut resists: Vec<&str> = Vec::new();
        for el in Element::ALL {
            if ui.reveal_all_affinities || target.is_affinity_known(el) {
                match target.affinity_for(el) {
                    Affinity::Weak => weaks.push(el.short_label()),
                    Affinity::Resist | Affinity::Null => resists.push(el.short_label()),
                    Affinity::Neutral => {}
                }
            }
        }
        let weak_line = if weaks.is_empty() {
            "Weak: ?  (Tab scan)".to_string()
        } else {
            format!("WEAK: {}", weaks.join(" / "))
        };
        fonts.draw(
            &weak_line,
            tx + 14.0,
            ty + 52.0,
            14,
            if weaks.is_empty() { C_MUTED } else { C_CRIMSON_HI },
        );

        if !resists.is_empty() {
            let r_txt = format!("Resists: {}", resists.join(" / "));
            let rw = fonts.measure(&r_txt, 13, false).width;
            fonts.draw(&r_txt, tx + tw - rw - 24.0, ty + 52.0, 13, C_SP_BLUE);
        } else {
            let ew = fonts.measure(battle.wave_title(), 13, false).width;
            fonts.draw(battle.wave_title(), tx + tw - ew - 24.0, ty + 52.0, 13, C_MUTED);
        }
    }

    if battle.one_more {
        let bx = tx + tw + 8.0;
        draw_blade(bx, ty + 6.0, 102.0, 26.0, 10.0, C_CRIMSON);
        fonts.draw_display("1 MORE!", bx + 16.0, ty + 25.0, 18, C_BONE);
    }
    if battle.baton_pass_bonus {
        let bx = tx + tw + 8.0;
        draw_blade(bx, ty + 36.0, 118.0, 22.0, 8.0, C_ALLY_GOLD);
        fonts.draw("BATON +25%", bx + 12.0, ty + 52.0, 14, Color::new(0.06, 0.06, 0.08, 1.0));
    }
}

fn draw_compact_command_menu(
    battle: &mut BattleState,
    ui: &mut UiState,
    fonts: &FontSet,
    h: f32,
    mx: f32,
    my: f32,
    clicked: bool,
) {
    let is_player = battle.phase == BattlePhase::PlayerTurn;
    let x = 24.0;
    let menu_w = 352.0;
    let list_y = h - 224.0;

    if battle.can_all_out_attack() {
        let ay = list_y - 84.0;
        let aw = menu_w;
        let ah = 38.0;
        let hov = mx >= x && mx <= x + aw && my >= ay && my <= ay + ah;
        let slide = if hov { 8.0 } else { (ui.elapsed * 8.0).sin() * 2.0 };
        draw_blade(x + slide, ay, aw, ah, 14.0, if hov { C_CRIMSON_HI } else { C_CRIMSON });
        draw_blade_outline(x + slide, ay, aw, ah, 14.0, 1.5, C_ALLY_GOLD);
        fonts.draw_display("F  //  ALL-OUT CLASH (ALL FOES)", x + slide + 16.0, ay + 26.0, 19, C_BONE);
        if hov && clicked {
            let _ = battle.begin_all_out_clash();
        }
    }

    let tab_y = list_y - 36.0;
    let tab_h = 28.0;
    let tabs: [(&str, Option<MenuTab>, f32); 4] = [
        ("1 Skills", Some(MenuTab::Skills), 80.0),
        ("2 Switch", Some(MenuTab::Switch), 82.0),
        ("3 Items", Some(MenuTab::Items), 74.0),
        ("G Guard", None, 80.0),
    ];
    let mut tx = x;
    for (label, tab_opt, tw) in tabs {
        let active = tab_opt.is_some_and(|t| t == ui.tab);
        let hov = mx >= tx && mx <= tx + tw && my >= tab_y && my <= tab_y + tab_h;
        let fill = if active {
            C_CRIMSON
        } else if hov && is_player {
            C_INK_HOVER
        } else {
            C_INK_DARK
        };
        draw_blade(tx, tab_y, tw, tab_h, 8.0, fill);
        fonts.draw(
            label,
            tx + 10.0,
            tab_y + 19.0,
            14,
            if active || is_player { C_BONE } else { C_MUTED },
        );
        if hov && clicked {
            if let Some(t) = tab_opt {
                ui.tab = t;
            } else if is_player {
                let _ = battle.player_guard();
            }
        }
        tx += tw + 5.0;
    }

    if !is_player {
        let on_cd = battle.parry_cooldown > 0;
        draw_blade(x, list_y, 336.0, 38.0, 12.0, C_INK_DARK);
        draw_rectangle(x, list_y, 4.0, 38.0, if on_cd { C_CRIMSON } else { C_ALLY_GOLD });
        let msg = if on_cd {
            "Enemy phase  //  PARRY ON COOLDOWN (1T)"
        } else {
            "Enemy phase  //  Watch for PARRY key [E/V/A/Q]!"
        };
        fonts.draw(msg, x + 14.0, list_y + 24.0, 14, if on_cd { C_CRIMSON_HI } else { C_ALLY_GOLD });
        return;
    }

    match ui.tab {
        MenuTab::Skills => {
            let skills = battle.active_player().skills.clone();
            let current_sp = battle.active_player().sp;
            let row_h = 38.0;
            let gap = 6.0;

            for (i, skill) in skills.iter().enumerate() {
                let y = list_y + i as f32 * (row_h + gap);
                let affordable = current_sp >= skill.sp_cost;
                let hovered = mx >= x && mx <= x + menu_w && my >= y && my <= y + row_h;
                if hovered {
                    ui.focused_skill = i;
                }
                let is_focused = ui.focused_skill == i;
                let slide = if hovered { 8.0 } else if is_focused { 4.0 } else { 0.0 };
                let el_col = rgba(skill.element.color_rgba());

                draw_blade(
                    x + slide,
                    y,
                    menu_w,
                    row_h,
                    12.0,
                    if hovered || is_focused { C_INK_HOVER } else { C_INK_CARD },
                );
                draw_rectangle(x + slide, y, 4.0, row_h, el_col);
                if hovered || is_focused {
                    draw_blade_outline(x + slide, y, menu_w, row_h, 12.0, 1.2, C_CRIMSON);
                }

                fonts.draw(
                    skill.name,
                    x + slide + 14.0,
                    y + 24.0,
                    17,
                    if affordable { C_BONE } else { C_MUTED },
                );

                let kind_badge = match (skill.kind, skill.target) {
                    (SkillKind::Damage { .. }, SkillTarget::AllEnemies) => "ALL FOES",
                    (SkillKind::Damage { .. }, _) => "1 FOE",
                    (SkillKind::Drain { .. }, _) => "DRAIN HP",
                    (SkillKind::SpSiphon { .. }, _) => "+SP HIT",
                    (SkillKind::ArmorBreak { .. }, SkillTarget::AllEnemies) => "ALL DEF-",
                    (SkillKind::ArmorBreak { .. }, _) => "DEF-",
                    (SkillKind::Heal { .. }, _) => "HEAL",
                    (SkillKind::TeamHeal { .. }, _) => "SQUAD HEAL",
                    (SkillKind::BuffAttack { .. }, _) => "+35% ATK",
                };
                fonts.draw(kind_badge, x + slide + 132.0, y + 23.0, 12, C_MUTED);

                if let Some((_, Some(aff))) =
                    battle.preview_skill(i, battle.selected_enemy, ui.reveal_all_affinities)
                {
                    let (tag, tc) = match aff {
                        Affinity::Weak => ("WEAK!", C_CRIMSON_HI),
                        Affinity::Resist => ("RES", C_SP_BLUE),
                        Affinity::Null => ("NULL", C_MUTED),
                        Affinity::Neutral => ("", C_MUTED),
                    };
                    if !tag.is_empty() {
                        fonts.draw(tag, x + slide + 206.0, y + 23.0, 13, tc);
                    }
                }

                let cost = if skill.sp_cost == 0 {
                    format!("{}  FREE", skill.element.short_label())
                } else {
                    format!("{}  {} SP", skill.element.short_label(), skill.sp_cost)
                };
                let cw = fonts.measure(&cost, 13, false).width;
                fonts.draw(
                    &cost,
                    x + slide + menu_w - cw - 18.0,
                    y + 23.0,
                    13,
                    if affordable { el_col } else { C_CRIMSON },
                );

                if affordable && hovered && clicked {
                    let target = battle.selected_enemy;
                    let _ = battle.begin_player_skill_clash(i, target);
                }
            }

            let info_y = list_y + 4.0 * (row_h + gap) + 4.0;
            if let Some((summary, aff_opt)) =
                battle.preview_skill(ui.focused_skill, battle.selected_enemy, ui.reveal_all_affinities)
            {
                let info_w = 450.0;
                draw_blade(x, info_y, info_w, 28.0, 10.0, C_INK_DARK);
                let accent = match aff_opt {
                    Some(Affinity::Weak) => C_CRIMSON_HI,
                    Some(Affinity::Resist) => C_SP_BLUE,
                    _ => C_ALLY_GOLD,
                };
                draw_rectangle(x, info_y, 3.0, 28.0, accent);
                fonts.draw(&summary, x + 12.0, info_y + 19.0, 14, C_BONE);
            }
        }
        MenuTab::Switch => {
            let row_h = 44.0;
            let gap = 5.0;
            let mut hovered_vessel_idx: Option<usize> = None;
            let mut switched_idx: Option<usize> = None;
            for i in 0..battle.party.len() {
                let m = &battle.party[i];
                let y = list_y + i as f32 * (row_h + gap);
                let is_active = i == battle.active_party_idx;
                let can_switch = !is_active && m.is_alive();
                let card_hovered = mx >= x && mx <= x + menu_w && my >= y && my <= y + row_h;
                if card_hovered {
                    hovered_vessel_idx = Some(i);
                }
                let is_inspected = card_hovered || ui.demo_switch_hover == Some(i);
                let slide = if card_hovered && can_switch {
                    8.0
                } else if is_inspected {
                    4.0
                } else {
                    0.0
                };

                draw_blade(
                    x + slide,
                    y,
                    menu_w,
                    row_h,
                    12.0,
                    if is_inspected { C_INK_HOVER } else { C_INK_CARD },
                );
                draw_rectangle(
                    x + slide,
                    y,
                    4.0,
                    row_h,
                    if is_active { C_ALLY_GOLD } else { rgba(m.visual.primary) },
                );
                if is_inspected {
                    draw_blade_outline(
                        x + slide,
                        y,
                        menu_w,
                        row_h,
                        12.0,
                        1.2,
                        if is_active { C_ALLY_GOLD } else { C_CRIMSON },
                    );
                }
                fonts.draw(&m.name, x + slide + 14.0, y + 21.0, 17, C_BONE);
                let tag = if is_active {
                    "ACTIVE"
                } else if !m.is_alive() {
                    "KO"
                } else if battle.one_more {
                    "BATON PASS +25%"
                } else {
                    "SWITCH"
                };
                let tw = fonts.measure(tag, 13, false).width;
                fonts.draw(
                    tag,
                    x + slide + menu_w - tw - 18.0,
                    y + 20.0,
                    13,
                    if is_active || (battle.one_more && can_switch) { C_ALLY_GOLD } else { C_MUTED },
                );
                fonts.draw(
                    &format!("{}  |  HP {}/{}  SP {}/{}", m.role, m.hp, m.max_hp, m.sp, m.max_sp),
                    x + slide + 14.0,
                    y + 39.0,
                    13,
                    C_MUTED,
                );

                if card_hovered && can_switch && clicked {
                    switched_idx = Some(i);
                }
            }

            if let Some(inspect_i) = hovered_vessel_idx.or(ui.demo_switch_hover) {
                if let Some(unit) = battle.party.get(inspect_i) {
                    let target = battle.enemies.get(battle.selected_enemy);
                    draw_switch_vessel_popup(
                        unit,
                        target,
                        ui.reveal_all_affinities,
                        inspect_i == battle.active_party_idx,
                        battle.one_more,
                        fonts,
                        x + menu_w + 18.0,
                        h - 24.0,
                    );
                }
            }

            if let Some(sw_i) = switched_idx {
                let _ = battle.player_switch(sw_i);
                ui.tab = MenuTab::Skills;
                ui.focused_skill = 0;
            }
        }
        MenuTab::Items => {
            let row_h = 48.0;
            let gap = 7.0;
            for i in 0..battle.items.len() {
                let item = battle.items[i].clone();
                let y = list_y + i as f32 * (row_h + gap);
                let usable = item.quantity > 0;
                let hovered = usable && mx >= x && mx <= x + menu_w && my >= y && my <= y + row_h;
                let slide = if hovered { 8.0 } else { 0.0 };

                draw_blade(x + slide, y, menu_w, row_h, 12.0, if hovered { C_INK_HOVER } else { C_INK_CARD });
                draw_rectangle(x + slide, y, 4.0, row_h, if usable { C_HP_OK } else { C_MUTED });
                fonts.draw(
                    &format!("{}  x{}", item.name, item.quantity),
                    x + slide + 14.0,
                    y + 21.0,
                    17,
                    if usable { C_BONE } else { C_MUTED },
                );
                fonts.draw(item.description, x + slide + 14.0, y + 39.0, 13, C_MUTED);

                if hovered && clicked {
                    let _ = battle.player_use_item(i);
                    ui.tab = MenuTab::Skills;
                    break;
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_switch_vessel_popup(
    unit: &Combatant,
    target: Option<&Combatant>,
    reveal_all: bool,
    is_active: bool,
    one_more: bool,
    fonts: &FontSet,
    px: f32,
    bottom_y: f32,
) {
    let pw = 456.0;
    let ph = 264.0;
    let py = bottom_y - ph;
    let accent = if is_active { C_ALLY_GOLD } else { rgba(unit.visual.primary) };

    draw_blade(px, py, pw, ph, 14.0, Color::new(0.06, 0.06, 0.08, 0.96));
    draw_blade_outline(px, py, pw, ph, 14.0, 1.3, C_HAIRLINE);
    draw_rectangle(px, py, 4.0, ph, accent);

    // Header: Vessel Name + Role + Status Pill
    fonts.draw_display(&unit.name.to_uppercase(), px + 16.0, py + 24.0, 21, C_BONE);
    let name_w = fonts.measure(&unit.name.to_uppercase(), 21, true).width;
    fonts.draw(&unit.role, px + 24.0 + name_w, py + 22.0, 12, C_MUTED);

    let (status_txt, status_col) = if is_active {
        ("ACTIVE", C_ALLY_GOLD)
    } else if !unit.is_alive() {
        ("KO", C_CRIMSON_HI)
    } else if one_more {
        ("BATON +25%", C_ALLY_GOLD)
    } else {
        ("READY", C_HP_OK)
    };
    let sw = fonts.measure(status_txt, 12, false).width;
    fonts.draw(status_txt, px + pw - sw - 20.0, py + 21.0, 12, status_col);

    // Stats Row (generous breathing room)
    let stat_line = format!(
        "HP {}/{}   |   SP {}/{}   |   ATK {}   |   DEF {}",
        unit.hp, unit.max_hp, unit.sp, unit.max_sp, unit.attack, unit.defense
    );
    fonts.draw(&stat_line, px + 16.0, py + 42.0, 12, C_BONE);

    // Affinities Row (dedicated line so even 3-4 resistances never crowd stats!)
    let mut weaks = Vec::new();
    let mut resists = Vec::new();
    for el in [
        Element::Physical,
        Element::Fire,
        Element::Ice,
        Element::Electric,
        Element::Wind,
        Element::Shadow,
        Element::Earth,
    ] {
        match unit.affinity_for(el) {
            Affinity::Weak => weaks.push(el.short_label()),
            Affinity::Resist | Affinity::Null => resists.push(el.short_label()),
            Affinity::Neutral => {}
        }
    }
    let wk_str = format!(
        "WEAK: {}",
        if weaks.is_empty() { "NONE".to_string() } else { weaks.join(" / ") }
    );
    fonts.draw(
        &wk_str,
        px + 16.0,
        py + 58.0,
        11,
        if weaks.is_empty() { C_MUTED } else { C_CRIMSON_HI },
    );
    let rs_str = format!(
        "RESIST: {}",
        if resists.is_empty() { "NONE".to_string() } else { resists.join(" / ") }
    );
    let rsw = fonts.measure(&rs_str, 11, false).width;
    fonts.draw(
        &rs_str,
        px + pw - rsw - 22.0,
        py + 58.0,
        11,
        if resists.is_empty() { C_MUTED } else { C_SP_BLUE },
    );

    draw_line(px + 14.0, py + 68.0, px + pw - 22.0, py + 68.0, 1.0, C_HAIRLINE);

    // Column Labels
    fonts.draw("SKILL", px + 18.0, py + 83.0, 11, C_MUTED);
    fonts.draw("DMG / EFFECT", px + 196.0, py + 83.0, 11, C_MUTED);
    let sp_hdr = "COST";
    let shw = fonts.measure(sp_hdr, 11, false).width;
    fonts.draw(sp_hdr, px + pw - shw - 22.0, py + 83.0, 11, C_MUTED);

    // 4 Skill Rows
    let row_y0 = py + 90.0;
    let row_h = 37.0;
    let row_gap = 5.0;
    for (idx, skill) in unit.skills.iter().take(4).enumerate() {
        let ry = row_y0 + idx as f32 * (row_h + row_gap);
        let affordable = unit.sp >= skill.sp_cost;
        let el_col = rgba(skill.element.color_rgba());

        draw_rectangle(px + 14.0, ry, pw - 34.0, row_h, C_INK_CARD);
        draw_rectangle(px + 14.0, ry, 4.0, row_h, if affordable { el_col } else { C_MUTED });

        // Skill Name + Element Tag
        fonts.draw(
            skill.name,
            px + 25.0,
            ry + 16.0,
            14,
            if affordable { C_BONE } else { C_MUTED },
        );
        let target_lbl = match skill.target {
            SkillTarget::AllEnemies => "ALL FOES",
            SkillTarget::SingleEnemy => "1 FOE",
            SkillTarget::SelfUnit => "SELF",
            SkillTarget::AllAllies => "ALL ALLIES",
        };
        fonts.draw(
            &format!("{}  |  {}", skill.element.short_label(), target_lbl),
            px + 25.0,
            ry + 31.0,
            11,
            if affordable { el_col } else { C_MUTED },
        );

        // Live Estimated Damage / Effect
        let (dmg_txt, dmg_col, badge_opt): (String, Color, Option<(&str, Color)>) = match skill.kind {
            SkillKind::Damage { power }
            | SkillKind::Drain { power, .. }
            | SkillKind::SpSiphon { power, .. }
            | SkillKind::ArmorBreak { power, .. } => {
                let extra = match skill.kind {
                    SkillKind::Drain { heal_pct, .. } => format!(" (+{}% HP)", heal_pct),
                    SkillKind::SpSiphon { sp_gain, .. } => format!(" (+{} SP)", sp_gain),
                    SkillKind::ArmorBreak { .. } => " (DEF-)".to_string(),
                    _ => String::new(),
                };
                if let Some(t) = target {
                    let known = reveal_all || t.is_affinity_known(skill.element);
                    let aff = t.affinity_for(skill.element);
                    let raw = (power as f32 + unit.effective_attack() * 1.25 - t.defense as f32 * 0.45)
                        .max(8.0);
                    if known && aff == Affinity::Null {
                        ("0 DMG".to_string(), C_MUTED, Some(("NULL", C_MUTED)))
                    } else {
                        let mult = if known {
                            aff.multiplier() * t.incoming_vuln_mult()
                        } else {
                            t.incoming_vuln_mult()
                        };
                        let est = (raw * mult).round() as i32;
                        let badge = if known {
                            match aff {
                                Affinity::Weak => Some(("WEAK!", C_CRIMSON_HI)),
                                Affinity::Resist => Some(("RES", C_SP_BLUE)),
                                _ => None,
                            }
                        } else {
                            None
                        };
                        let col = if badge.is_some_and(|(b, _)| b == "WEAK!") {
                            C_ALLY_GOLD
                        } else {
                            C_BONE
                        };
                        (format!("~{} DMG{}", est, extra), col, badge)
                    }
                } else {
                    (format!("{} POW{}", power, extra), C_BONE, None)
                }
            }
            SkillKind::Heal { amount } => (format!("HEAL +{} HP", amount), C_HP_OK, None),
            SkillKind::TeamHeal { amount } => (format!("PACT +{} HP", amount), C_HP_OK, None),
            SkillKind::BuffAttack { turns } => (format!("+35% ATK ({}T)", turns), C_ALLY_GOLD, None),
        };

        fonts.draw(&dmg_txt, px + 196.0, ry + 17.0, 14, dmg_col);
        if let Some((b_txt, b_col)) = badge_opt {
            fonts.draw(b_txt, px + 196.0, ry + 32.0, 11, b_col);
        }

        // SP Cost
        let cost_txt = if skill.sp_cost == 0 {
            "FREE".to_string()
        } else {
            format!("{} SP", skill.sp_cost)
        };
        let cw = fonts.measure(&cost_txt, 14, false).width;
        let cost_col = if skill.sp_cost == 0 {
            C_MUTED
        } else if affordable {
            C_SP_BLUE
        } else {
            C_CRIMSON_HI
        };
        fonts.draw(&cost_txt, px + pw - cw - 24.0, ry + 23.0, 14, cost_col);
    }
}

fn draw_parry_status_badge(parry_cd: u8, fonts: &FontSet, right_edge: f32, y: f32) {
    let bw = 204.0;
    let bh = 24.0;
    let bx = right_edge - bw;
    let on_cd = parry_cd > 0;
    let accent = if on_cd { C_CRIMSON_HI } else { C_ALLY_GOLD };
    draw_right_plaque(bx, y, bw, bh, 10.0, C_INK_DARK);
    draw_right_plaque_outline(bx, y, bw, bh, 10.0, 1.1, accent);
    draw_rectangle(right_edge - 4.0, y, 4.0, bh, accent);
    let label = if on_cd {
        format!("PARRY CD: {}T  //  GUARD", parry_cd)
    } else {
        "PARRY READY  [E/V/A/Q]".to_string()
    };
    let lw = fonts.measure(&label, 12, false).width;
    fonts.draw(&label, right_edge - lw - 12.0, y + 16.0, 12, accent);
}

fn draw_compact_party_corner(battle: &BattleState, fonts: &FontSet, w: f32, h: f32) {
    let right_edge = w - 24.0;
    let card_h = 39.0;
    let gap = 5.0;
    let start_y = h - 22.0 - (battle.party.len() as f32 * (card_h + gap) - gap);
    draw_parry_status_badge(battle.parry_cooldown, fonts, right_edge, start_y - 30.0);

    for (idx, m) in battle.party.iter().enumerate() {
        let active = idx == battle.active_party_idx;
        let pw = if active { 244.0 } else { 220.0 };
        let px = right_edge - pw;
        let py = start_y + idx as f32 * (card_h + gap);

        draw_right_plaque(px, py, pw, card_h, 12.0, if active { C_INK_HOVER } else { C_INK_DARK });
        if active {
            draw_right_plaque_outline(px, py, pw, card_h, 12.0, 1.2, C_ALLY_GOLD);
            draw_rectangle(right_edge - 4.0, py, 4.0, card_h, C_ALLY_GOLD);
        } else {
            draw_rectangle(right_edge - 3.0, py, 3.0, card_h, rgba(m.visual.primary));
        }

        let name_col = if !m.is_alive() { C_MUTED } else { C_BONE };
        fonts.draw(&m.name.to_uppercase(), px + 18.0, py + 15.0, if active { 15 } else { 14 }, name_col);
        if m.is_guarding {
            fonts.draw("GUARD", right_edge - 52.0, py + 15.0, 11, C_SP_BLUE);
        } else if active {
            fonts.draw("YOU", right_edge - 36.0, py + 15.0, 11, C_ALLY_GOLD);
        }

        let bx = px + 18.0;
        let bw = pw - 92.0;
        let hp_r = (m.hp as f32 / m.max_hp as f32).clamp(0.0, 1.0);
        let sp_r = (m.sp as f32 / m.max_sp as f32).clamp(0.0, 1.0);

        draw_rectangle(bx, py + 21.0, bw, 5.0, Color::new(0.14, 0.15, 0.18, 1.0));
        draw_rectangle(
            bx,
            py + 21.0,
            bw * hp_r,
            5.0,
            if hp_r > 0.45 { C_HP_OK } else if hp_r > 0.22 { C_HP_MID } else { C_CRIMSON },
        );
        fonts.draw(&format!("{} HP", m.hp), bx + bw + 7.0, py + 26.0, 11, C_BONE);

        draw_rectangle(bx, py + 29.0, bw, 4.0, Color::new(0.14, 0.15, 0.18, 1.0));
        draw_rectangle(bx, py + 29.0, bw * sp_r, 4.0, C_SP_BLUE);
        fonts.draw(&format!("{} SP", m.sp), bx + bw + 7.0, py + 35.0, 11, C_SP_BLUE);
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_phase_overlay(
    battle: &mut BattleState,
    ui: &mut UiState,
    squad: &SquadConfig,
    fonts: &FontSet,
    w: f32,
    h: f32,
    mx: f32,
    my: f32,
    clicked: bool,
) -> Option<AppScreen> {
    let (title, subtitle, btn_label) = match battle.phase {
        BattlePhase::WaveCleared => (
            "ENCOUNTER CLEARED",
            "Party recovers 30% HP and SP before ascending the shrine.",
            "ASCEND SHRINE (ENTER)",
        ),
        BattlePhase::Victory => (
            "SANCTUARY CONQUERED",
            "Every guardian of the Brutalist Shrine has fallen.",
            "NEW RUN (R)",
        ),
        BattlePhase::Defeat => (
            "PARTY DEFEATED",
            "Time [SPACE] on incoming hits to Parry & Counter-Clash!",
            "RETRY (R)",
        ),
        _ => return None,
    };

    draw_rectangle(0.0, 0.0, w, h, Color::new(0.03, 0.03, 0.04, 0.72));
    let bw = 530.0;
    let bh = 200.0;
    let bx = (w - bw) * 0.5;
    let by = (h - bh) * 0.5 - 20.0;

    draw_blade(bx, by, bw, bh, 22.0, C_INK_DARK);
    draw_blade_outline(bx, by, bw, bh, 22.0, 1.5, C_HAIRLINE);
    draw_rectangle(bx, by, 5.0, bh, C_CRIMSON);

    fonts.draw_display(title, bx + 26.0, by + 52.0, 32, C_BONE);
    fonts.draw(subtitle, bx + 26.0, by + 84.0, 15, C_MUTED);

    let btn_w = 232.0;
    let btn_h = 42.0;
    let btn_x = bx + 26.0;
    let btn_y = by + 122.0;
    let hov = mx >= btn_x && mx <= btn_x + btn_w && my >= btn_y && my <= btn_y + btn_h;
    let slide = if hov { 6.0 } else { 0.0 };

    draw_blade(btn_x + slide, btn_y, btn_w, btn_h, 14.0, if hov { C_CRIMSON_HI } else { C_CRIMSON });
    fonts.draw(btn_label, btn_x + slide + 16.0, btn_y + 27.0, 15, C_BONE);

    // Secondary button: Return to Team Coordination!
    let t_x = btn_x + btn_w + 14.0;
    let t_w = 212.0;
    let t_hov = mx >= t_x && mx <= t_x + t_w && my >= btn_y && my <= btn_y + btn_h;
    draw_blade(t_x, btn_y, t_w, btn_h, 12.0, if t_hov { C_INK_HOVER } else { C_INK_CARD });
    draw_blade_outline(t_x, btn_y, t_w, btn_h, 12.0, 1.0, C_HAIRLINE);
    fonts.draw("CHANGE SQUAD", t_x + 28.0, btn_y + 27.0, 15, C_BONE);

    if t_hov && clicked {
        return Some(AppScreen::TeamSelect);
    }

    if hov && clicked {
        match battle.phase {
            BattlePhase::WaveCleared => {
                battle.advance_wave();
                ui.enemy_motions = vec![UnitMotionState::default(); battle.enemies.len()];
                ui.tab = MenuTab::Skills;
                ui.focused_skill = 0;
                ui.cam_rig.trigger_entrance();
            }
            BattlePhase::Victory | BattlePhase::Defeat => {
                let (b, u) = start_new_battle(squad);
                *battle = b;
                *ui = u;
            }
            _ => {}
        }
    }

    None
}

// ==============================================================================
// LOCAL LAN PVP LOBBY & OPEN COLOSSEUM DUEL SCREENS
// ==============================================================================

fn send_hello_if_needed(pvp: &mut PvpLobbyState, squad: &SquadConfig) {
    if !pvp.sent_hello {
        if let Some(ref mut sess) = pvp.session {
            if sess.is_connected() {
                let msg = PvpMsg::Hello {
                    player_name: pvp.callsign.clone(),
                    slots: squad.selected,
                    custom: squad.custom_vessel.clone(),
                };
                if sess.send(&msg).is_ok() {
                    pvp.sent_hello = true;
                }
            }
        }
    }
}

fn poll_pvp_lobby_network(
    pvp: &mut PvpLobbyState,
    squad: &SquadConfig,
    dt: f32,
) -> Option<AppScreen> {
    let events = if let Some(ref mut sess) = pvp.session {
        sess.poll(dt, &pvp.callsign, &squad.custom_vessel.name)
    } else {
        return None;
    };

    let mut start_match_first: Option<bool> = None;
    for ev in events {
        match ev {
            NetEvent::PeerConnected(addr) => {
                pvp.status_msg = format!("Challenger joined from {}! Exchanging pacts...", addr);
                pvp.status_is_err = false;
                pvp.sent_hello = false;
            }
            NetEvent::Message(msg) => match msg {
                PvpMsg::Hello {
                    player_name,
                    slots,
                    custom,
                } => {
                    pvp.opp_name = Some(player_name.clone());
                    pvp.opp_slots = slots;
                    pvp.opp_custom = Some(custom);
                    pvp.status_msg = format!("Connected to {}! Ready for Colosseum Duel.", player_name);
                    pvp.status_is_err = false;
                }
                PvpMsg::StartMatch { host_goes_first } => {
                    let is_host = pvp.session.as_ref().is_some_and(|s| s.is_host());
                    start_match_first = Some(if is_host { host_goes_first } else { !host_goes_first });
                }
                PvpMsg::Leave => {
                    pvp.disconnect("Opponent left the lobby.", true);
                    return None;
                }
                _ => {}
            },
            NetEvent::Disconnected(reason) => {
                pvp.disconnect(&reason, true);
                return None;
            }
        }
    }

    send_hello_if_needed(pvp, squad);

    if let Some(i_go_first) = start_match_first {
        pvp.start_duel(squad, i_go_first);
        return Some(AppScreen::PvpBattle);
    }

    None
}

#[allow(clippy::too_many_arguments)]
fn draw_pvp_lobby_ui(
    pvp: &mut PvpLobbyState,
    squad: &SquadConfig,
    forge: &mut ForgeState,
    fonts: &FontSet,
    w: f32,
    h: f32,
    mx: f32,
    my: f32,
    clicked: bool,
    t: f32,
) -> Option<AppScreen> {
    // Handle live keyboard text input for Callsign or Join IP
    if pvp.focus != LobbyFocus::None {
        while let Some(ch) = get_char_pressed() {
            match pvp.focus {
                LobbyFocus::Callsign => {
                    if (ch.is_ascii_alphanumeric() || ch == ' ' || ch == '-' || ch == '_')
                        && pvp.callsign.len() < 14
                    {
                        pvp.callsign.push(ch);
                    }
                }
                LobbyFocus::JoinIp => {
                    let allowed = if cfg!(target_arch = "wasm32") {
                        ch.is_ascii_alphanumeric() || ch == '-'
                    } else {
                        ch.is_ascii_digit() || ch == '.' || ch == ':'
                    };
                    if allowed && pvp.join_ip.len() < 22 {
                        let c = if cfg!(target_arch = "wasm32") {
                            ch.to_ascii_uppercase()
                        } else {
                            ch
                        };
                        pvp.join_ip.push(c);
                    }
                }
                LobbyFocus::None => {}
            }
        }
        if is_key_pressed(KeyCode::Backspace) {
            match pvp.focus {
                LobbyFocus::Callsign => {
                    pvp.callsign.pop();
                }
                LobbyFocus::JoinIp => {
                    pvp.join_ip.pop();
                }
                LobbyFocus::None => {}
            }
        }
        if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Escape) {
            if pvp.callsign.trim().is_empty() {
                pvp.callsign = "Duelist".to_string();
            }
            pvp.focus = LobbyFocus::None;
        }
    }

    let is_web = cfg!(target_arch = "wasm32");

    // Top Header Bar
    let hw = 516.0;
    let hx = w * 0.5 - hw * 0.5;
    draw_blade(hx, 14.0, hw, 42.0, 14.0, C_INK_DARK);
    draw_rectangle(hx, 14.0, 4.0, 42.0, C_CRIMSON);
    fonts.draw_display(
        if is_web { "ONLINE PVP COLOSSEUM" } else { "LOCAL PVP COLOSSEUM" },
        hx + 18.0,
        43.0,
        25,
        C_BONE,
    );
    fonts.draw(
        if is_web { "CLOUD ROOMS  |  4v4 RELAY" } else { "LAN HOST & JOIN  |  4v4 RELAY" },
        hx + 286.0,
        39.0,
        13,
        C_ALLY_GOLD,
    );

    // Top-Left Back Button
    let bk_hov = mx >= 24.0 && mx <= 134.0 && my >= 16.0 && my <= 48.0;
    draw_blade(24.0, 16.0, 110.0, 32.0, 10.0, if bk_hov { C_INK_HOVER } else { C_INK_DARK });
    fonts.draw("ESC  MENU", 36.0, 37.0, 15, C_BONE);
    if pvp.focus == LobbyFocus::None && ((bk_hov && clicked) || is_key_pressed(KeyCode::Escape)) {
        pvp.disconnect(
            if is_web { "Ready to create or join a cloud room." } else { "Ready to host or join a LAN duel." },
            false,
        );
        return Some(AppScreen::MainMenu);
    }

    // Top-Right Status Badge (Cloud Relay Status on Web, Local LAN IP on Desktop)
    let ibw = 270.0;
    let ibx = w - 24.0 - ibw;
    draw_right_plaque(ibx, 16.0, ibw, 32.0, 10.0, C_INK_DARK);
    if is_web {
        let (lbl, col) = match cloud_relay_status() {
            1 => ("CLOUD RELAY: ONLINE", C_HP_OK),
            2 => ("CLOUD RELAY: RECONNECTING...", C_CRIMSON_HI),
            _ => ("CLOUD RELAY: CONNECTING...", C_ALLY_GOLD),
        };
        draw_rectangle(w - 28.0, 16.0, 4.0, 32.0, col);
        fonts.draw(lbl, ibx + 26.0, 37.0, 13, col);
    } else {
        let local_ip = detect_local_ipv4();
        let ip_badge = format!("YOUR LAN IP: {}:{}", local_ip, DEFAULT_PVP_PORT);
        fonts.draw(&ip_badge, ibx + 22.0, 37.0, 13, C_ALLY_GOLD);
    }

    // =========================================================================
    // LEFT PANEL: Callsign + Create Local Server + Join by IP + LAN Discovery!
    // =========================================================================
    let lx = 24.0;
    let lw = 390.0;
    let ly = 72.0;
    let lh = 568.0;
    draw_blade(lx, ly, lw, lh, 16.0, C_INK_DARK);
    draw_blade_outline(lx, ly, lw, lh, 16.0, 1.0, C_HAIRLINE);
    draw_rectangle(lx, ly, 4.0, lh, C_CRIMSON);

    // Callsign Box
    fonts.draw("YOUR CALLSIGN (CLICK TO EDIT)", lx + 18.0, ly + 24.0, 11, C_MUTED);
    let cs_x = lx + 18.0;
    let cs_y = ly + 31.0;
    let cs_w = lw - 44.0;
    let cs_h = 34.0;
    let cs_hov = mx >= cs_x && mx <= cs_x + cs_w && my >= cs_y && my <= cs_y + cs_h;
    let cs_active = pvp.focus == LobbyFocus::Callsign;
    draw_rectangle(cs_x, cs_y, cs_w, cs_h, if cs_active { C_INK_HOVER } else { C_INK_CARD });
    draw_rectangle_lines(
        cs_x,
        cs_y,
        cs_w,
        cs_h,
        1.2,
        if cs_active { C_ALLY_GOLD } else if cs_hov { C_BONE } else { C_HAIRLINE },
    );
    let c_cur = if cs_active && ((t * 3.0) as i32 % 2 == 0) { "_" } else { "" };
    fonts.draw(&format!("{}{}", pvp.callsign, c_cur), cs_x + 12.0, cs_y + 23.0, 17, C_BONE);
    if cs_hov && clicked {
        pvp.focus = LobbyFocus::Callsign;
    }

    let is_hosting_or_joined = pvp.session.is_some();
    let mut cur_y = cs_y + 52.0;

    if !is_hosting_or_joined {
        // CREATE SERVER / CLOUD ROOM CTA
        fonts.draw(
            if is_web { "1. CREATE CLOUD ROOM" } else { "1. CREATE LOCAL SERVER" },
            lx + 18.0,
            cur_y,
            12,
            C_ALLY_GOLD,
        );
        cur_y += 8.0;
        let hb_w = lw - 44.0;
        let hb_h = 46.0;
        let hb_hov = mx >= cs_x && mx <= cs_x + hb_w && my >= cur_y && my <= cur_y + hb_h;
        draw_blade(
            cs_x,
            cur_y,
            hb_w,
            hb_h,
            12.0,
            if hb_hov { C_CRIMSON_HI } else { C_CRIMSON },
        );
        draw_blade_outline(cs_x, cur_y, hb_w, hb_h, 12.0, 1.4, C_ALLY_GOLD);
        fonts.draw_display(
            if is_web { "CREATE PUBLIC ROOM" } else { "HOST LAN SERVER  (PORT 7878)" },
            cs_x + 16.0,
            cur_y + 31.0,
            20,
            C_BONE,
        );
        if hb_hov && clicked {
            pvp.focus = LobbyFocus::None;
            match PvpSession::host_room(&pvp.callsign, &squad.custom_vessel.name) {
                Ok(sess) => {
                    let disp = sess.host_display_addr().unwrap_or_else(|| "127.0.0.1:7878".into());
                    pvp.session = Some(sess);
                    pvp.sent_hello = false;
                    pvp.opp_name = None;
                    pvp.opp_custom = None;
                    pvp.status_msg = if is_web {
                        format!("Room {} is LIVE in Room Browser!", disp)
                    } else {
                        format!("Hosting on {} - Waiting for challenger...", disp)
                    };
                    pvp.status_is_err = false;
                }
                Err(e) => {
                    pvp.status_msg = e;
                    pvp.status_is_err = true;
                }
            }
        }

        cur_y += 66.0;
        draw_line(cs_x, cur_y - 10.0, cs_x + hb_w, cur_y - 10.0, 1.0, C_HAIRLINE);

        // JOIN BY ROOM CODE (Web) OR IP ADDRESS (Desktop)
        fonts.draw(
            if is_web { "2. JOIN BY ROOM CODE" } else { "2. JOIN SERVER BY IP ADDRESS" },
            lx + 18.0,
            cur_y + 4.0,
            12,
            C_ALLY_GOLD,
        );
        cur_y += 14.0;
        let ip_w = hb_w - 110.0;
        let ip_h = 36.0;
        let ip_hov = mx >= cs_x && mx <= cs_x + ip_w && my >= cur_y && my <= cur_y + ip_h;
        let ip_active = pvp.focus == LobbyFocus::JoinIp;
        draw_rectangle(cs_x, cur_y, ip_w, ip_h, if ip_active { C_INK_HOVER } else { C_INK_CARD });
        draw_rectangle_lines(
            cs_x,
            cur_y,
            ip_w,
            ip_h,
            1.2,
            if ip_active { C_ALLY_GOLD } else if ip_hov { C_BONE } else { C_HAIRLINE },
        );
        let icur = if ip_active && ((t * 3.0) as i32 % 2 == 0) { "_" } else { "" };
        if is_web && pvp.join_ip.is_empty() && !ip_active {
            fonts.draw("e.g. ASH-4821", cs_x + 10.0, cur_y + 24.0, 15, C_MUTED);
        } else {
            fonts.draw(&format!("{}{}", pvp.join_ip, icur), cs_x + 10.0, cur_y + 24.0, 16, C_BONE);
        }
        if ip_hov && clicked {
            pvp.focus = LobbyFocus::JoinIp;
        }

        let jx = cs_x + ip_w + 8.0;
        let jw = 102.0;
        let j_hov = mx >= jx && mx <= jx + jw && my >= cur_y && my <= cur_y + ip_h;
        draw_blade(jx, cur_y, jw, ip_h, 10.0, if j_hov { C_CRIMSON } else { C_INK_HOVER });
        draw_blade_outline(jx, cur_y, jw, ip_h, 10.0, 1.2, C_ALLY_GOLD);
        fonts.draw("JOIN", jx + 28.0, cur_y + 24.0, 15, C_BONE);
        if j_hov && clicked {
            pvp.focus = LobbyFocus::None;
            let addr = pvp.join_ip.clone();
            match PvpSession::connect(&addr) {
                Ok(sess) => {
                    pvp.session = Some(sess);
                    pvp.sent_hello = false;
                    pvp.opp_name = None;
                    pvp.opp_custom = None;
                    pvp.status_msg = if is_web {
                        format!("Joining room {}... handshaking with Host!", addr.to_ascii_uppercase())
                    } else {
                        format!("Connected to {}! Sending pact...", addr)
                    };
                    pvp.status_is_err = false;
                }
                Err(e) => {
                    pvp.status_msg = e;
                    pvp.status_is_err = true;
                }
            }
        }

        // LIVE ROOM BROWSER (Web Cloud) / NEARBY LAN SERVERS (Desktop)
        cur_y += 58.0;
        fonts.draw(
            if is_web {
                "LIVE ROOM BROWSER (1-CLICK JOIN)"
            } else {
                "NEARBY LAN SERVERS (1-CLICK JOIN)"
            },
            lx + 18.0,
            cur_y,
            12,
            if is_web { C_ALLY_GOLD } else { C_MUTED },
        );
        cur_y += 12.0;
        if pvp.browser.servers.is_empty() {
            draw_rectangle(cs_x, cur_y, hb_w, 60.0, C_INK_CARD);
            if is_web {
                fonts.draw("No open rooms right now.", cs_x + 12.0, cur_y + 24.0, 13, C_BONE);
                fonts.draw(
                    "Click CREATE PUBLIC ROOM above - it appears here live!",
                    cs_x + 12.0,
                    cur_y + 44.0,
                    11,
                    C_MUTED,
                );
            } else {
                fonts.draw("Scanning local Wi-Fi / LAN (UDP 7879)...", cs_x + 12.0, cur_y + 24.0, 13, C_MUTED);
                fonts.draw("Have a friend click HOST, or enter their IP above.", cs_x + 12.0, cur_y + 43.0, 12, C_MUTED);
            }
        } else {
            let mut join_target: Option<String> = None;
            for srv in pvp.browser.servers.iter().take(4) {
                let sh = 54.0;
                let shov = mx >= cs_x && mx <= cs_x + hb_w && my >= cur_y && my <= cur_y + sh;
                draw_blade(cs_x, cur_y, hb_w, sh, 10.0, if shov { C_INK_HOVER } else { C_INK_CARD });
                draw_rectangle(cs_x, cur_y, 4.0, sh, C_HP_OK);
                fonts.draw(
                    &format!("{}'s ROOM", srv.host_name.to_uppercase()),
                    cs_x + 14.0,
                    cur_y + 22.0,
                    15,
                    C_BONE,
                );
                fonts.draw(
                    &format!("Slot 4: {}  |  {}", srv.vessel_name, srv.addr),
                    cs_x + 14.0,
                    cur_y + 42.0,
                    12,
                    C_ALLY_GOLD,
                );
                fonts.draw("JOIN", cs_x + hb_w - 58.0, cur_y + 32.0, 14, C_HP_OK);
                if shov && clicked {
                    join_target = Some(srv.addr.clone());
                }
                cur_y += sh + 8.0;
            }
            if let Some(addr) = join_target {
                pvp.join_ip = addr.clone();
                match PvpSession::connect(&addr) {
                    Ok(sess) => {
                        pvp.session = Some(sess);
                        pvp.sent_hello = false;
                        pvp.status_msg = format!("Joining {}...", addr);
                        pvp.status_is_err = false;
                    }
                    Err(e) => {
                        pvp.status_msg = e;
                        pvp.status_is_err = true;
                    }
                }
            }
        }
    } else {
        // ACTIVE SERVER / CLOUD ROOM SESSION PANEL
        let is_host = pvp.session.as_ref().is_some_and(|s| s.is_host());
        let addr_disp = pvp
            .session
            .as_ref()
            .and_then(|s| s.host_display_addr())
            .unwrap_or_else(|| "127.0.0.1:7878".to_string());
        let hb_w = lw - 44.0;
        draw_rectangle(cs_x, cur_y, hb_w, 124.0, C_INK_CARD);
        draw_rectangle(cs_x, cur_y, 4.0, 124.0, C_HP_OK);
        fonts.draw(
            if is_host {
                if is_web { "ROOM LIVE // SHARE CODE OR BROWSER" } else { "SERVER ACTIVE // SHARE THIS IP" }
            } else if is_web {
                "JOINED CLOUD ROOM"
            } else {
                "CONNECTED TO SERVER"
            },
            cs_x + 14.0,
            cur_y + 24.0,
            12,
            C_HP_OK,
        );
        fonts.draw_display(&addr_disp, cs_x + 14.0, cur_y + 64.0, 30, C_BONE);
        fonts.draw(
            if is_host {
                if is_web {
                    "Visible in Live Room Browser! Share code with friends."
                } else {
                    "Auto-broadcasting on LAN. Same-PC test: 127.0.0.1:7878"
                }
            } else {
                "Synced 4-Vessel Pact with Host."
            },
            cs_x + 14.0,
            cur_y + 92.0,
            12,
            C_MUTED,
        );
        fonts.draw(
            if pvp.opp_name.is_some() {
                "STATUS: CHALLENGER LINKED!"
            } else {
                "STATUS: WAITING FOR PLAYER 2..."
            },
            cs_x + 14.0,
            cur_y + 112.0,
            13,
            if pvp.opp_name.is_some() { C_ALLY_GOLD } else { C_MUTED },
        );

        cur_y += 140.0;
        let dc_hov = mx >= cs_x && mx <= cs_x + 210.0 && my >= cur_y && my <= cur_y + 36.0;
        draw_blade(cs_x, cur_y, 210.0, 36.0, 10.0, if dc_hov { C_CRIMSON } else { C_INK_CARD });
        fonts.draw(
            if is_host {
                if is_web { "CLOSE ROOM" } else { "STOP SERVER" }
            } else {
                "LEAVE ROOM"
            },
            cs_x + 18.0,
            cur_y + 23.0,
            14,
            C_BONE,
        );
        if dc_hov && clicked {
            pvp.disconnect(if is_web { "Closed cloud room." } else { "Closed LAN session." }, false);
        }
    }

    // Bottom status bar inside left panel
    let st_y = ly + lh - 46.0;
    draw_rectangle(cs_x, st_y, lw - 44.0, 32.0, C_INK_CARD);
    draw_rectangle(cs_x, st_y, 4.0, 32.0, if pvp.status_is_err { C_CRIMSON } else { C_ALLY_GOLD });
    fonts.draw(
        &pvp.status_msg,
        cs_x + 12.0,
        st_y + 21.0,
        12,
        if pvp.status_is_err { C_CRIMSON_HI } else { C_BONE },
    );

    // =========================================================================
    // RIGHT PANEL: YOUR 4-VESSEL PACT vs OPPONENT'S 4-VESSEL PACT!
    // =========================================================================
    let rw = 376.0;
    let rx = w - 24.0 - rw;
    let ry = 72.0;
    let rh = 568.0;
    draw_right_plaque(rx, ry, rw, rh, 16.0, C_INK_DARK);
    draw_right_plaque_outline(rx, ry, rw, rh, 16.0, 1.0, C_HAIRLINE);
    draw_rectangle(w - 28.0, ry, 4.0, rh, C_ALLY_GOLD);

    let my_party = squad.build_party();
    fonts.draw(
        &format!("YOUR PACT  //  {}", pvp.callsign.to_uppercase()),
        rx + 26.0,
        ry + 28.0,
        13,
        C_ALLY_GOLD,
    );
    let mut py = ry + 38.0;
    for (idx, m) in my_party.iter().enumerate() {
        draw_rectangle(rx + 24.0, py, rw - 42.0, 42.0, C_INK_CARD);
        draw_rectangle(rx + 24.0, py, 4.0, 42.0, if idx == 3 { C_ALLY_GOLD } else { rgba(m.visual.primary) });
        fonts.draw(
            &format!("#{}  {}", idx + 1, m.name.to_uppercase()),
            rx + 36.0,
            py + 19.0,
            15,
            C_BONE,
        );
        fonts.draw(
            &format!("{}  |  HP {}  ATK {}  SPD {}", m.role, m.max_hp, m.attack, m.speed),
            rx + 36.0,
            py + 35.0,
            11,
            C_MUTED,
        );
        py += 48.0;
    }

    // Quick Team / Forge shortcut buttons (only when not mid-connection or anytime before start)
    let btn_w = (rw - 50.0) * 0.5;
    let b1_hov = mx >= rx + 24.0 && mx <= rx + 24.0 + btn_w && my >= py && my <= py + 30.0;
    draw_rectangle(rx + 24.0, py, btn_w, 30.0, if b1_hov { C_INK_HOVER } else { C_INK_CARD });
    draw_rectangle_lines(rx + 24.0, py, btn_w, 30.0, 1.0, C_HAIRLINE);
    fonts.draw("EDIT PACT", rx + 58.0, py + 20.0, 13, C_BONE);
    if b1_hov && clicked {
        return Some(AppScreen::TeamSelect);
    }

    let b2x = rx + 32.0 + btn_w;
    let b2_hov = mx >= b2x && mx <= b2x + btn_w && my >= py && my <= py + 30.0;
    draw_rectangle(b2x, py, btn_w, 30.0, if b2_hov { C_INK_HOVER } else { C_INK_CARD });
    draw_rectangle_lines(b2x, py, btn_w, 30.0, 1.0, C_ALLY_GOLD);
    fonts.draw("FORGE SLOT 4", b2x + 36.0, py + 20.0, 13, C_ALLY_GOLD);
    if b2_hov && clicked {
        forge.return_to = AppScreen::PvpLobby;
        return Some(AppScreen::VesselForge);
    }

    py += 48.0;
    draw_line(rx + 24.0, py - 8.0, w - 36.0, py - 8.0, 1.0, C_HAIRLINE);

    // Opponent Pact Preview
    if let Some(ref opp_n) = pvp.opp_name {
        let opp_party = pvp.build_opp_party(&squad.roster);
        fonts.draw(
            &format!("OPPONENT PACT  //  {}", opp_n.to_uppercase()),
            rx + 26.0,
            py + 8.0,
            13,
            C_CRIMSON_HI,
        );
        py += 18.0;
        for (idx, m) in opp_party.iter().enumerate() {
            draw_rectangle(rx + 24.0, py, rw - 42.0, 40.0, C_INK_CARD);
            draw_rectangle(rx + 24.0, py, 4.0, 40.0, C_CRIMSON);
            fonts.draw(
                &format!("#{}  {}", idx + 1, m.name.to_uppercase()),
                rx + 36.0,
                py + 18.0,
                14,
                C_BONE,
            );
            fonts.draw(
                &format!("{}  |  HP {}  SPD {}", m.role, m.max_hp, m.speed),
                rx + 36.0,
                py + 34.0,
                11,
                C_MUTED,
            );
            py += 46.0;
        }
    } else {
        fonts.draw("OPPONENT PACT", rx + 26.0, py + 8.0, 13, C_MUTED);
        draw_rectangle(rx + 24.0, py + 18.0, rw - 42.0, 174.0, C_INK_CARD);
        fonts.draw("Awaiting challenger...", rx + 44.0, py + 96.0, 16, C_MUTED);
        fonts.draw("Their 4 Vessels (including their", rx + 44.0, py + 122.0, 12, C_MUTED);
        fonts.draw("Forged Slot 4) will appear here!", rx + 44.0, py + 140.0, 12, C_MUTED);
    }

    // Bottom Center START DUEL CTA (when Host & Opponent are both linked!)
    let both_ready = pvp.session.as_ref().is_some_and(|s| s.is_connected()) && pvp.opp_name.is_some();
    if both_ready {
        let is_host = pvp.session.as_ref().is_some_and(|s| s.is_host());
        let cta_w = 360.0;
        let cta_h = 46.0;
        let cta_x = w * 0.5 - cta_w * 0.5;
        let cta_y = h - 64.0;
        if is_host {
            let hov = mx >= cta_x && mx <= cta_x + cta_w && my >= cta_y && my <= cta_y + cta_h;
            let slide = if hov { 6.0 } else { 0.0 };
            draw_blade(cta_x + slide, cta_y, cta_w, cta_h, 16.0, if hov { C_CRIMSON_HI } else { C_CRIMSON });
            draw_blade_outline(cta_x + slide, cta_y, cta_w, cta_h, 16.0, 1.5, C_ALLY_GOLD);
            let txt = "START COLOSSEUM DUEL  [ENTER]";
            let td = fonts.measure(txt, 21, true);
            fonts.draw_display(txt, cta_x + slide + (cta_w - td.width) * 0.5, cta_y + 32.0, 21, C_BONE);
            if pvp.focus == LobbyFocus::None && ((hov && clicked) || is_key_pressed(KeyCode::Enter)) {
                let opp_party = pvp.build_opp_party(&squad.roster);
                let host_first = my_party[0].speed >= opp_party[0].speed;
                if let Some(ref mut sess) = pvp.session {
                    let _ = sess.send(&PvpMsg::StartMatch {
                        host_goes_first: host_first,
                    });
                }
                pvp.start_duel(squad, host_first);
                return Some(AppScreen::PvpBattle);
            }
        } else {
            draw_blade(cta_x, cta_y, cta_w, cta_h, 16.0, C_INK_DARK);
            draw_blade_outline(cta_x, cta_y, cta_w, cta_h, 16.0, 1.2, C_ALLY_GOLD);
            let txt = "CONNECTED  //  WAITING FOR HOST...";
            let td = fonts.measure(txt, 17, false);
            fonts.draw(txt, cta_x + (cta_w - td.width) * 0.5, cta_y + 29.0, 17, C_ALLY_GOLD);
        }
    }

    None
}

#[allow(clippy::too_many_arguments)]
fn run_pvp_battle_frame(
    models: &ModelLibrary,
    fonts: &FontSet,
    postfx: &mut PostFxPipeline,
    squad: &SquadConfig,
    pvp: &mut PvpLobbyState,
    shot_cfg: Option<&ShotCfg>,
    frame_count: u32,
    raw_dt: f32,
    w: f32,
    h: f32,
    mx: f32,
    my: f32,
    clicked: bool,
) -> Option<AppScreen> {
    // 1. Poll live TCP messages from Opponent!
    let net_events = if let Some(ref mut sess) = pvp.session {
        sess.poll(raw_dt, &pvp.callsign, &squad.custom_vessel.name)
    } else {
        Vec::new()
    };

    let mut outgoing: Vec<PvpMsg> = Vec::new();
    let mut disconnected = false;
    for ev in net_events {
        match ev {
            NetEvent::Message(msg) => match msg {
                PvpMsg::UseSkill {
                    skill_idx,
                    strike_grade,
                } => {
                    if let Some(ref mut pb) = pvp.battle {
                        pb.on_opponent_skill(skill_idx, strike_grade);
                    }
                }
                PvpMsg::ParryResult { parry_grade } => {
                    if let Some(ref mut pb) = pvp.battle {
                        pb.on_opponent_parry(parry_grade);
                    }
                }
                PvpMsg::SwitchUnit { party_idx } => {
                    if let Some(ref mut pb) = pvp.battle {
                        let _ = pb.apply_switch(PvpSide::Opponent, party_idx);
                    }
                }
                PvpMsg::Guard => {
                    if let Some(ref mut pb) = pvp.battle {
                        let _ = pb.apply_guard(PvpSide::Opponent);
                    }
                }
                PvpMsg::Rematch => {
                    pvp.opp_rematch = true;
                }
                PvpMsg::StartMatch { host_goes_first } => {
                    let is_host = pvp.session.as_ref().is_some_and(|s| s.is_host());
                    pvp.start_duel(squad, if is_host { host_goes_first } else { !host_goes_first });
                }
                PvpMsg::Leave => {
                    pvp.disconnect("Opponent left the Colosseum.", true);
                    disconnected = true;
                }
                _ => {}
            },
            NetEvent::Disconnected(reason) => {
                pvp.disconnect(&reason, true);
                disconnected = true;
            }
            _ => {}
        }
    }
    if disconnected {
        return Some(AppScreen::PvpLobby);
    }

    // Check mutual Rematch
    if pvp.my_rematch && pvp.opp_rematch {
        let is_host = pvp.session.as_ref().is_some_and(|s| s.is_host());
        if is_host {
            let my_party = squad.build_party();
            let opp_party = pvp.build_opp_party(&squad.roster);
            let host_first = my_party[0].speed >= opp_party[0].speed;
            outgoing.push(PvpMsg::StartMatch {
                host_goes_first: host_first,
            });
            pvp.start_duel(squad, host_first);
        }
    }

    let Some(ref mut pb) = pvp.battle else {
        return Some(AppScreen::PvpLobby);
    };
    let ui = &mut pvp.ui;

    let dt = if ui.hitstop_timer > 0.0 {
        ui.hitstop_timer = (ui.hitstop_timer - raw_dt).max(0.0);
        raw_dt * 0.07
    } else if pb.active_clash.is_some() {
        raw_dt * 0.35
    } else {
        raw_dt
    };
    ui.elapsed += dt;

    if ui.enemy_motions.is_empty() {
        ui.enemy_motions = vec![UnitMotionState::default()];
    }

    // Update live Strike / Parry RTE Clash in PvP!
    if let Some(mut clash) = pb.active_clash {
        clash.elapsed += raw_dt;
        pb.active_clash = Some(clash);

        let finished = if let Some((grade, wrong_key)) = poll_clash_input(&clash) {
            Some((grade, wrong_key))
        } else if clash.elapsed >= clash.duration {
            Some((ClashGrade::Miss, false))
        } else {
            None
        };

        if let Some((grade, wrong_key)) = finished {
            if wrong_key {
                ui.popups.push(FloatingText {
                    world_pos: pvp_my_pos() + vec3(-0.35, 2.35, 0.0),
                    rise: 0.0,
                    text: "WRONG KEY!".to_string(),
                    color: C_CRIMSON_HI,
                    timer: 1.0,
                    max_time: 1.0,
                });
            } else if grade == ClashGrade::Perfect {
                ui.shader_impact = 1.0;
            } else if grade == ClashGrade::Good {
                ui.shader_impact = 0.55;
            }
            match pb.phase {
                PvpPhase::MyStrikeClash { .. } => {
                    if let Some((skill_idx, sg)) = pb.finish_my_strike_clash(grade) {
                        outgoing.push(PvpMsg::UseSkill {
                            skill_idx,
                            strike_grade: sg,
                        });
                    }
                }
                PvpPhase::MyParryClash { .. } => {
                    if let Some(pg) = pb.finish_my_parry_clash(grade) {
                        outgoing.push(PvpMsg::ParryResult { parry_grade: pg });
                    }
                }
                _ => {
                    pb.active_clash = None;
                }
            }
        }
    }

    // Keyboard shortcuts during MyTurn
    if pb.phase == PvpPhase::MyTurn && pb.active_clash.is_none() {
        if is_key_pressed(KeyCode::Key1) {
            ui.tab = MenuTab::Skills;
        }
        if is_key_pressed(KeyCode::Key2) {
            ui.tab = MenuTab::Switch;
        }
        if is_key_pressed(KeyCode::G) && pb.apply_guard(PvpSide::Me).is_ok() {
            outgoing.push(PvpMsg::Guard);
        }
    }

    if pb.active_clash.is_none() {
        if is_key_down(KeyCode::Q) {
            ui.camera_orbit_offset -= raw_dt * 1.15;
        }
        if is_key_down(KeyCode::E) {
            ui.camera_orbit_offset += raw_dt * 1.15;
        }
        ui.camera_orbit_offset = ui.camera_orbit_offset.clamp(-0.80, 0.80);
    }

    // Update motion, particles, popups & shaders
    if ui.shake_timer > 0.0 {
        ui.shake_timer = (ui.shake_timer - raw_dt).max(0.0);
    }
    if ui.screen_flash > 0.0 {
        ui.screen_flash = (ui.screen_flash - raw_dt * 3.8).max(0.0);
    }
    ui.shader_impact = (ui.shader_impact - raw_dt * 2.8).max(0.0);
    let target_clash = if pb.active_clash.is_some() { 1.0 } else { 0.0 };
    ui.shader_clash += (target_clash - ui.shader_clash) * (raw_dt * 12.0).clamp(0.0, 1.0);
    let target_dim = if !ui.spells.is_empty() || pb.active_clash.is_some() { 0.56 } else { 1.0 };
    ui.arena_dim += (target_dim - ui.arena_dim) * (raw_dt * 8.0).clamp(0.0, 1.0);

    ui.player_motion.update(dt, pb.me().is_down);
    ui.enemy_motions[0].update(dt, pb.opp().is_down);

    for sp in &mut ui.spells {
        sp.timer += dt;
    }
    ui.spells.retain(|sp| sp.timer < sp.duration);

    for sk in &mut ui.sparks {
        sk.life -= dt;
        sk.vel.y -= 9.5 * dt;
        sk.pos += sk.vel * dt;
        if sk.pos.y < 0.04 {
            sk.pos.y = 0.04;
            sk.vel.y *= -0.35;
        }
    }
    ui.sparks.retain(|sk| sk.life > 0.0);

    for p in &mut ui.popups {
        p.timer -= dt;
        p.rise += 1.25 * dt;
    }
    ui.popups.retain(|p| p.timer > 0.0);

    if let Some(b) = &mut ui.banner {
        b.timer -= raw_dt;
        if b.timer <= 0.0 {
            ui.banner = None;
        }
    }

    let my_pos = pvp_my_pos();
    let opp_pos = pvp_opp_pos();

    // Drain PvP Battle Events -> 3D Spells, Sparks, Motion & Popups!
    for ev in pb.drain_events() {
        match ev {
            PvpEvent::DamagePopup { target, text, color } => {
                let wp = match target {
                    PvpSide::Me => my_pos + vec3(-0.35, 2.05, 0.0),
                    PvpSide::Opponent => opp_pos + vec3(0.45, 2.05, 0.0),
                };
                ui.popups.push(FloatingText {
                    world_pos: wp,
                    rise: 0.0,
                    text,
                    color: rgba(color),
                    timer: 1.25,
                    max_time: 1.25,
                });
            }
            PvpEvent::Banner { text, color } => {
                ui.banner = Some(BannerPopup {
                    text,
                    color: rgba(color),
                    timer: 1.35,
                    max_time: 1.35,
                });
            }
            PvpEvent::HitFlash { target } => match target {
                PvpSide::Me => {
                    ui.player_motion.trigger_hit((my_pos - opp_pos).normalize_or_zero());
                    spawn_hit_sparks(&mut ui.sparks, my_pos + vec3(0.0, 1.15, 0.0), C_CRIMSON, 18, ui.elapsed);
                }
                PvpSide::Opponent => {
                    ui.enemy_motions[0].trigger_hit((opp_pos - my_pos).normalize_or_zero());
                    spawn_hit_sparks(&mut ui.sparks, opp_pos + vec3(0.0, 1.15, 0.0), C_ALLY_GOLD, 18, ui.elapsed);
                }
            },
            PvpEvent::AttackVfx {
                attacker,
                target,
                element,
                is_weak,
            } => {
                let origin = if attacker == PvpSide::Me { my_pos } else { opp_pos };
                let dest = if target == PvpSide::Me { my_pos } else { opp_pos };
                if element == Element::Physical {
                    if attacker == PvpSide::Me {
                        ui.player_motion.trigger_melee_dash(dest);
                    } else {
                        ui.enemy_motions[0].trigger_melee_dash(dest);
                    }
                } else if attacker == PvpSide::Me {
                    ui.player_motion.trigger_cast();
                } else {
                    ui.enemy_motions[0].trigger_cast();
                }
                let (kind, duration) = match element {
                    Element::Physical => (SpellKind3D::MeleeSlash { origin, target: dest }, 0.45),
                    Element::Fire => (SpellKind3D::FireVortex { target: dest }, 0.72),
                    Element::Ice => (SpellKind3D::IceSpikes { target: dest }, 0.70),
                    Element::Electric => (SpellKind3D::LightningBolt { target: dest }, 0.52),
                    Element::Wind => (SpellKind3D::WindCyclone { target: dest }, 0.68),
                    Element::Shadow => (SpellKind3D::ShadowEclipse { target: dest }, 0.64),
                    Element::Earth => (SpellKind3D::EarthQuake { target: dest }, 0.78),
                };
                ui.spells.push(SpellEffect3D {
                    kind,
                    timer: 0.0,
                    duration,
                });
                spawn_hit_sparks(
                    &mut ui.sparks,
                    dest + vec3(0.0, 1.15, 0.0),
                    rgba(element.color_rgba()),
                    if is_weak { 28 } else { 14 },
                    ui.elapsed,
                );
                if is_weak {
                    ui.hitstop_timer = 0.07;
                    ui.shader_impact = 1.0;
                    ui.screen_flash = 0.45;
                    ui.screen_flash_col = C_CRIMSON;
                }
            }
            PvpEvent::ParryCounterVfx { defender, attacker } => {
                let def_p = if defender == PvpSide::Me { my_pos } else { opp_pos };
                let atk_p = if attacker == PvpSide::Me { my_pos } else { opp_pos };
                if defender == PvpSide::Me {
                    ui.player_motion.trigger_melee_dash(atk_p);
                } else {
                    ui.enemy_motions[0].trigger_melee_dash(atk_p);
                }
                ui.spells.push(SpellEffect3D {
                    kind: SpellKind3D::ParryCounter {
                        player: def_p,
                        enemy: atk_p,
                    },
                    timer: 0.0,
                    duration: 0.62,
                });
                ui.hitstop_timer = 0.085;
                ui.shader_impact = 1.0;
                ui.screen_flash = 0.55;
                ui.screen_flash_col = C_ALLY_GOLD;
            }
            PvpEvent::SupportVfx { target, color } => {
                let wp = if target == PvpSide::Me {
                    ui.player_motion.trigger_cast();
                    my_pos
                } else {
                    ui.enemy_motions[0].trigger_cast();
                    opp_pos
                };
                ui.spells.push(SpellEffect3D {
                    kind: SpellKind3D::SupportPillar {
                        target: wp,
                        color: rgba(color),
                    },
                    timer: 0.0,
                    duration: 0.72,
                });
            }
            PvpEvent::SwitchVfx {
                side,
                is_baton_pass,
            } => {
                let wp = if side == PvpSide::Me {
                    ui.player_motion.trigger_drop_in();
                    my_pos
                } else {
                    ui.enemy_motions[0].trigger_drop_in();
                    opp_pos
                };
                let col = if is_baton_pass { C_ALLY_GOLD } else { C_SP_BLUE };
                ui.spells.push(SpellEffect3D {
                    kind: SpellKind3D::SupportPillar {
                        target: wp,
                        color: col,
                    },
                    timer: 0.0,
                    duration: 0.62,
                });
                spawn_hit_sparks(&mut ui.sparks, wp + vec3(0.0, 0.3, 0.0), col, 20, ui.elapsed);
            }
            PvpEvent::ScreenShake { intensity } => {
                ui.shake_timer = 0.24;
                ui.shake_intensity = intensity * 0.042;
            }
        }
    }

    // Colosseum Camera Framing (dramatic over-the-shoulder diagonal duel view — zero overlap!)
    let (base_pos, base_tgt) = match pb.phase {
        PvpPhase::MyStrikeClash { .. } => (opp_pos + vec3(-4.4, 2.1, 4.2), opp_pos + vec3(0.0, 1.25, 0.0)),
        PvpPhase::MyParryClash { .. } => (my_pos + vec3(-3.8, 2.1, 3.6), my_pos.lerp(opp_pos, 0.35) + vec3(0.0, 1.15, 0.0)),
        _ => (vec3(-7.8, 3.25, 4.9), vec3(0.6, 1.25, -0.4)),
    };
    let pivot = vec3(0.0, 1.2, 0.0);
    let rel = base_pos - pivot;
    let ca = ui.camera_orbit_offset.cos();
    let sa = ui.camera_orbit_offset.sin();
    ui.cam_rig.goal_pos = pivot + vec3(rel.x * ca - rel.z * sa, rel.y, rel.x * sa + rel.z * ca);
    ui.cam_rig.goal_target = base_tgt;
    if shot_cfg.is_some() && frame_count <= 2 {
        ui.cam_rig.current_pos = ui.cam_rig.goal_pos;
        ui.cam_rig.current_target = ui.cam_rig.goal_target;
        ui.cam_rig.entrance_timer = 0.0;
    }

    let shake_3d = if ui.shake_timer > 0.0 {
        let decay = ui.shake_timer / 0.24;
        let amp = ui.shake_intensity * decay;
        vec3(
            (ui.elapsed * 95.0).sin() * amp,
            (ui.elapsed * 120.0).cos() * amp * 0.7,
            0.0,
        )
    } else {
        Vec3::ZERO
    };
    let mut cam = ui.cam_rig.update(dt, ui.elapsed, shake_3d);
    let light = LightingParams::colosseum_default(cam.position);

    // PASS 1: 3D Open Colosseum + Both Active Vessels -> PostFX RenderTarget
    cam.render_target = Some(postfx.rt.clone());
    set_camera(&cam);
    clear_background(Color::new(
        C_BG_SKY.r * ui.arena_dim,
        C_BG_SKY.g * ui.arena_dim,
        C_BG_SKY.b * ui.arena_dim,
        1.0,
    ));

    draw_colosseum_arena(models, &light, ui.arena_dim, ui.elapsed);
    draw_fighter_model(
        models,
        pb.me(),
        my_pos,
        true,
        pb.phase == PvpPhase::MyTurn,
        &ui.player_motion,
        &light,
        ui.elapsed,
    );
    draw_fighter_model(
        models,
        pb.opp(),
        opp_pos,
        false,
        true,
        &ui.enemy_motions[0],
        &light,
        ui.elapsed + 0.8,
    );
    draw_spells_and_sparks_3d(&ui.spells, &ui.sparks);

    // PASS 2: PostFX Shader Composite
    set_default_camera();
    clear_background(BLACK);
    postfx.draw_to_screen(w, h, ui.elapsed, ui.shader_impact, ui.shader_clash);

    if ui.screen_flash > 0.0 {
        let mut fc = ui.screen_flash_col;
        fc.a = ui.screen_flash * 0.20;
        draw_rectangle(0.0, 0.0, w, h, fc);
    }

    let mut proj_cam = cam;
    proj_cam.render_target = None;

    // PASS 3: Clean 3-Zone PvP HUD
    // Zone 1 (Top-Center): Opponent Active Vessel + 4-Vessel Remaining Pips
    let tw = 520.0;
    let tx = w * 0.5 - tw * 0.5;
    let opp = pb.opp();
    draw_blade(tx, 14.0, tw, 52.0, 14.0, C_INK_DARK);
    draw_rectangle(tx, 14.0, 4.0, 52.0, C_CRIMSON);
    fonts.draw(&opp.name.to_uppercase(), tx + 16.0, 35.0, 20, C_BONE);
    fonts.draw(
        &format!("VS {}  |  T{:02}", pb.opp_name.to_uppercase(), pb.turn_number),
        tx + 188.0,
        34.0,
        13,
        C_ALLY_GOLD,
    );
    let opp_hp_txt = format!("{}/{} HP", opp.hp, opp.max_hp);
    let ohw = fonts.measure(&opp_hp_txt, 14, false).width;
    fonts.draw(&opp_hp_txt, tx + tw - ohw - 22.0, 34.0, 14, C_BONE);

    let hp_r = (opp.hp as f32 / opp.max_hp as f32).clamp(0.0, 1.0);
    draw_rectangle(tx + 16.0, 43.0, tw - 44.0, 5.0, C_INK_CARD);
    draw_rectangle(tx + 16.0, 43.0, (tw - 44.0) * hp_r, 5.0, C_CRIMSON);

    // Opponent 4-Vessel Remaining Pips
    fonts.draw("OPP PACT:", tx + 16.0, 61.0, 11, C_MUTED);
    for (i, m) in pb.opp_party.iter().enumerate() {
        let px = tx + 86.0 + i as f32 * 22.0;
        let col = if !m.is_alive() {
            Color::new(0.24, 0.24, 0.28, 0.7)
        } else if i == pb.opp_active {
            C_CRIMSON_HI
        } else {
            C_ALLY_GOLD
        };
        draw_rectangle(px, 53.0, 14.0, 7.0, col);
    }
    let turn_badge = match pb.phase {
        PvpPhase::MyTurn => if pb.my_one_more { "YOUR 1 MORE!" } else { "YOUR TURN" },
        PvpPhase::OppTurn => "OPPONENT'S TURN",
        PvpPhase::WaitingOppParry { .. } => "OPPONENT PARRYING...",
        PvpPhase::MyStrikeClash { .. } => "STRIKE CLASH!",
        PvpPhase::MyParryClash { .. } => "PARRY NOW!",
        PvpPhase::Victory => "VICTORY",
        PvpPhase::Defeat => "DEFEAT",
    };
    let tbw = fonts.measure(turn_badge, 12, false).width;
    fonts.draw(turn_badge, tx + tw - tbw - 22.0, 61.0, 12, C_ALLY_GOLD);
    if pb.opp_parry_cd > 0 {
        let bx = tx + tw + 8.0;
        draw_blade(bx, 22.0, 148.0, 24.0, 9.0, C_INK_DARK);
        draw_rectangle(bx, 22.0, 3.0, 24.0, C_ALLY_GOLD);
        fonts.draw("OPP PARRY CD: 1T", bx + 12.0, 38.0, 12, C_ALLY_GOLD);
    }

    // Zone 2 (Bottom-Left): Action Dock (MyTurn) OR Waiting Banner (OppTurn)
    if pb.active_clash.is_none() && !matches!(pb.phase, PvpPhase::Victory | PvpPhase::Defeat) {
        let x = 24.0;
        let menu_w = 342.0;
        let tab_y = h - 252.0;
        if pb.phase == PvpPhase::MyTurn {
            let tabs = [
                ("1 Skills", Some(MenuTab::Skills)),
                ("2 Switch", Some(MenuTab::Switch)),
                ("G Guard", None),
            ];
            let mut tx_tab = x;
            for (lbl, tab_opt) in tabs {
                let bw = 96.0;
                let active = tab_opt == Some(ui.tab);
                let hov = mx >= tx_tab && mx <= tx_tab + bw && my >= tab_y && my <= tab_y + 28.0;
                draw_blade(
                    tx_tab,
                    tab_y,
                    bw,
                    28.0,
                    9.0,
                    if active { C_CRIMSON } else if hov { C_INK_HOVER } else { C_INK_DARK },
                );
                fonts.draw(lbl, tx_tab + 12.0, tab_y + 19.0, 14, C_BONE);
                if hov && clicked {
                    if let Some(t_sel) = tab_opt {
                        ui.tab = t_sel;
                    } else if pb.apply_guard(PvpSide::Me).is_ok() {
                        outgoing.push(PvpMsg::Guard);
                    }
                }
                tx_tab += bw + 6.0;
            }

            let list_y = tab_y + 38.0;
            match ui.tab {
                MenuTab::Skills | MenuTab::Items => {
                    let row_h = 36.0;
                    let gap = 6.0;
                    let active_sp = pb.me().sp;
                    let skills = pb.me().skills.clone();
                    for (i, skill) in skills.iter().enumerate() {
                        let y = list_y + i as f32 * (row_h + gap);
                        let affordable = active_sp >= skill.sp_cost;
                        let hov = mx >= x && mx <= x + menu_w && my >= y && my <= y + row_h;
                        if hov {
                            ui.focused_skill = i;
                        }
                        let slide = if hov && affordable { 8.0 } else { 0.0 };
                        let el_col = rgba(skill.element.color_rgba());

                        draw_blade(
                            x + slide,
                            y,
                            menu_w,
                            row_h,
                            12.0,
                            if hov && affordable { C_INK_HOVER } else { C_INK_CARD },
                        );
                        draw_rectangle(x + slide, y, 4.0, row_h, if affordable { el_col } else { C_MUTED });
                        fonts.draw(
                            skill.name,
                            x + slide + 14.0,
                            y + 23.0,
                            16,
                            if affordable { C_BONE } else { C_MUTED },
                        );
                        let cost = if skill.sp_cost == 0 {
                            format!("{} FREE", skill.element.short_label())
                        } else {
                            format!("{} {} SP", skill.element.short_label(), skill.sp_cost)
                        };
                        let cw = fonts.measure(&cost, 13, false).width;
                        fonts.draw(
                            &cost,
                            x + slide + menu_w - cw - 18.0,
                            y + 23.0,
                            13,
                            if affordable { el_col } else { C_CRIMSON },
                        );

                        if affordable && hov && clicked {
                            if let Ok(Some(instant_grade)) = pb.begin_my_skill(i) {
                                outgoing.push(PvpMsg::UseSkill {
                                    skill_idx: i,
                                    strike_grade: instant_grade,
                                });
                            }
                        }
                    }

                    let info_y = list_y + 4.0 * (row_h + gap) + 4.0;
                    if let Some((summary, _)) = pb.preview_skill(ui.focused_skill) {
                        draw_blade(x, info_y, 440.0, 28.0, 10.0, C_INK_DARK);
                        draw_rectangle(x, info_y, 3.0, 28.0, C_ALLY_GOLD);
                        fonts.draw(&summary, x + 12.0, info_y + 19.0, 13, C_BONE);
                    }
                }
                MenuTab::Switch => {
                    let row_h = 42.0;
                    let gap = 5.0;
                    let mut hovered_vessel_idx: Option<usize> = None;
                    let mut switched_idx: Option<usize> = None;
                    for i in 0..pb.my_party.len() {
                        let m = &pb.my_party[i];
                        let y = list_y + i as f32 * (row_h + gap);
                        let is_act = i == pb.my_active;
                        let can_sw = !is_act && m.is_alive();
                        let card_hov = mx >= x && mx <= x + menu_w && my >= y && my <= y + row_h;
                        if card_hov {
                            hovered_vessel_idx = Some(i);
                        }
                        let slide = if card_hov && can_sw {
                            8.0
                        } else if card_hov {
                            4.0
                        } else {
                            0.0
                        };
                        draw_blade(
                            x + slide,
                            y,
                            menu_w,
                            row_h,
                            12.0,
                            if card_hov { C_INK_HOVER } else { C_INK_CARD },
                        );
                        draw_rectangle(
                            x + slide,
                            y,
                            4.0,
                            row_h,
                            if is_act { C_ALLY_GOLD } else { rgba(m.visual.primary) },
                        );
                        if card_hov {
                            draw_blade_outline(
                                x + slide,
                                y,
                                menu_w,
                                row_h,
                                12.0,
                                1.2,
                                if is_act { C_ALLY_GOLD } else { C_CRIMSON },
                            );
                        }
                        fonts.draw(&m.name.to_uppercase(), x + slide + 14.0, y + 19.0, 15, C_BONE);
                        let tag = if is_act {
                            "ACTIVE"
                        } else if !m.is_alive() {
                            "KO"
                        } else if pb.my_one_more {
                            "BATON +25%"
                        } else {
                            "SWITCH"
                        };
                        let tw_tag = fonts.measure(tag, 12, false).width;
                        fonts.draw(
                            tag,
                            x + slide + menu_w - tw_tag - 16.0,
                            y + 18.0,
                            12,
                            if is_act || (pb.my_one_more && can_sw) { C_ALLY_GOLD } else { C_MUTED },
                        );
                        fonts.draw(
                            &format!("HP {}/{}  SP {}/{}", m.hp, m.max_hp, m.sp, m.max_sp),
                            x + slide + 14.0,
                            y + 35.0,
                            12,
                            C_MUTED,
                        );
                        if card_hov && can_sw && clicked {
                            switched_idx = Some(i);
                        }
                    }

                    if let Some(inspect_i) = hovered_vessel_idx {
                        if let Some(unit) = pb.my_party.get(inspect_i) {
                            draw_switch_vessel_popup(
                                unit,
                                Some(pb.opp()),
                                false,
                                inspect_i == pb.my_active,
                                pb.my_one_more,
                                fonts,
                                x + menu_w + 18.0,
                                h - 24.0,
                            );
                        }
                    }

                    if let Some(sw_i) = switched_idx {
                        if pb.apply_switch(PvpSide::Me, sw_i).is_ok() {
                            outgoing.push(PvpMsg::SwitchUnit { party_idx: sw_i });
                            ui.tab = MenuTab::Skills;
                        }
                    }
                }
            }
        } else {
            let wait_y = h - 76.0;
            draw_blade(x, wait_y, 424.0, 48.0, 14.0, C_INK_DARK);
            draw_rectangle(x, wait_y, 4.0, 48.0, C_CRIMSON);
            let w_txt = match pb.phase {
                PvpPhase::WaitingOppParry { .. } => "STRIKE SENT  //  OPPONENT PARRYING...",
                _ if pb.my_parry_cd > 0 => "OPPONENT'S TURN  //  PARRY ON COOLDOWN (1T)",
                _ => "OPPONENT'S TURN  //  WATCH PARRY KEY [E/V/A/Q]",
            };
            fonts.draw(w_txt, x + 16.0, wait_y + 30.0, 15, C_BONE);
        }
    }

    // Zone 3 (Bottom-Right): Your 4-Vessel Pact Corner!
    let right_edge = w - 24.0;
    let card_h = 39.0;
    let gap = 5.0;
    let start_y = h - 22.0 - (pb.my_party.len() as f32 * (card_h + gap) - gap);
    draw_parry_status_badge(pb.my_parry_cd, fonts, right_edge, start_y - 30.0);
    for (idx, m) in pb.my_party.iter().enumerate() {
        let active = idx == pb.my_active;
        let pw = if active { 244.0 } else { 220.0 };
        let px = right_edge - pw;
        let py = start_y + idx as f32 * (card_h + gap);
        draw_right_plaque(px, py, pw, card_h, 12.0, if active { C_INK_HOVER } else { C_INK_DARK });
        if active {
            draw_right_plaque_outline(px, py, pw, card_h, 12.0, 1.2, C_ALLY_GOLD);
            draw_rectangle(right_edge - 4.0, py, 4.0, card_h, C_ALLY_GOLD);
        } else {
            draw_rectangle(right_edge - 3.0, py, 3.0, card_h, rgba(m.visual.primary));
        }
        fonts.draw(
            &m.name.to_uppercase(),
            px + 18.0,
            py + 15.0,
            if active { 15 } else { 14 },
            if m.is_alive() { C_BONE } else { C_MUTED },
        );
        if active {
            fonts.draw("YOU", right_edge - 36.0, py + 15.0, 11, C_ALLY_GOLD);
        }
        let bx = px + 18.0;
        let bw = pw - 92.0;
        let hr = (m.hp as f32 / m.max_hp as f32).clamp(0.0, 1.0);
        let sr = (m.sp as f32 / m.max_sp as f32).clamp(0.0, 1.0);
        draw_rectangle(bx, py + 21.0, bw, 5.0, Color::new(0.14, 0.15, 0.18, 1.0));
        draw_rectangle(bx, py + 21.0, bw * hr, 5.0, if hr > 0.45 { C_HP_OK } else if hr > 0.22 { C_HP_MID } else { C_CRIMSON });
        fonts.draw(&format!("{} HP", m.hp), bx + bw + 7.0, py + 26.0, 11, C_BONE);
        draw_rectangle(bx, py + 29.0, bw, 4.0, Color::new(0.14, 0.15, 0.18, 1.0));
        draw_rectangle(bx, py + 29.0, bw * sr, 4.0, C_SP_BLUE);
        fonts.draw(&format!("{} SP", m.sp), bx + bw + 7.0, py + 35.0, 11, C_SP_BLUE);
    }

    // Active RTE Clash Overlay (Strike or Parry!)
    if let Some(clash) = pb.active_clash {
        let focus_world = match clash.kind {
            ClashKind::Strike { .. } => opp_pos + vec3(0.0, 1.25, 0.0),
            _ => my_pos + vec3(0.0, 1.25, 0.0),
        };
        let anchor = project_to_screen(&proj_cam, focus_world, w, h)
            .unwrap_or(vec2(w * 0.5, h * 0.45));
        draw_rte_clash_overlay(&clash, anchor, fonts, w, h);
    }

    // Floating Damage Popups & Banner
    for p in &ui.popups {
        if let Some(sp) = project_to_screen(&proj_cam, p.world_pos + vec3(0.0, p.rise, 0.0), w, h) {
            let alpha = (p.timer / p.max_time).clamp(0.0, 1.0);
            let mut c = p.color;
            c.a = alpha;
            let dims = fonts.measure(&p.text, 30, true);
            fonts.draw_display(&p.text, sp.x - dims.width * 0.5, sp.y, 30, c);
        }
    }
    if let Some(b) = &ui.banner {
        let alpha = (b.timer / 0.28).clamp(0.0, 1.0);
        let bw = 410.0;
        let bx = w * 0.5 - bw * 0.5;
        draw_blade(bx, 86.0, bw, 44.0, 18.0, Color::new(0.05, 0.05, 0.07, 0.92 * alpha));
        draw_blade(bx, 86.0, 8.0, 44.0, 3.0, Color::new(b.color.r, b.color.g, b.color.b, alpha));
        let dims = fonts.measure(&b.text, 28, true);
        fonts.draw_display(
            &b.text,
            bx + (bw - dims.width) * 0.5,
            118.0,
            28,
            Color::new(b.color.r, b.color.g, b.color.b, alpha),
        );
    }

    // Victory / Defeat Rematch Overlay
    let mut leave_to_lobby = false;
    if matches!(pb.phase, PvpPhase::Victory | PvpPhase::Defeat) {
        draw_rectangle(0.0, 0.0, w, h, Color::new(0.03, 0.03, 0.04, 0.72));
        let bw = 510.0;
        let bh = 194.0;
        let bx = (w - bw) * 0.5;
        let by = (h - bh) * 0.5 - 10.0;
        draw_blade(bx, by, bw, bh, 20.0, C_INK_DARK);
        draw_blade_outline(bx, by, bw, bh, 20.0, 1.5, C_ALLY_GOLD);
        draw_rectangle(bx, by, 5.0, bh, C_CRIMSON);
        let title = if pb.phase == PvpPhase::Victory {
            "COLOSSEUM VICTORY"
        } else {
            "COLOSSEUM DEFEAT"
        };
        fonts.draw_display(title, bx + 26.0, by + 50.0, 32, C_BONE);
        let sub = if pvp.my_rematch {
            "Waiting for opponent to accept rematch..."
        } else if pvp.opp_rematch {
            "Opponent wants a REMATCH!"
        } else {
            "Challenge again or return to the LAN Lobby."
        };
        fonts.draw(sub, bx + 26.0, by + 84.0, 15, C_ALLY_GOLD);

        let r_hov = mx >= bx + 26.0 && mx <= bx + 236.0 && my >= by + 118.0 && my <= by + 160.0;
        draw_blade(bx + 26.0, by + 118.0, 210.0, 42.0, 12.0, if r_hov { C_CRIMSON_HI } else { C_CRIMSON });
        fonts.draw(if pvp.my_rematch { "REMATCH READY" } else { "REMATCH" }, bx + 54.0, by + 145.0, 16, C_BONE);
        if r_hov && clicked && !pvp.my_rematch {
            pvp.my_rematch = true;
            outgoing.push(PvpMsg::Rematch);
        }

        let l_hov = mx >= bx + 256.0 && mx <= bx + 466.0 && my >= by + 118.0 && my <= by + 160.0;
        draw_blade(bx + 256.0, by + 118.0, 210.0, 42.0, 12.0, if l_hov { C_INK_HOVER } else { C_INK_CARD });
        fonts.draw("RETURN TO LOBBY", bx + 286.0, by + 145.0, 15, C_BONE);
        if l_hov && clicked {
            leave_to_lobby = true;
        }
    }

    if is_key_pressed(KeyCode::Escape) && pb.active_clash.is_none() {
        leave_to_lobby = true;
    }

    // Flush outgoing TCP messages
    if let Some(ref mut sess) = pvp.session {
        for msg in outgoing {
            let _ = sess.send(&msg);
        }
    }

    if leave_to_lobby {
        return Some(AppScreen::PvpLobby);
    }

    None
}
