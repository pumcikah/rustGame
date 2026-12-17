use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::types::{
    Affinity, Combatant, Element, ModelVisual, Skill, SkillKind, SkillTarget,
};

pub const CUSTOM_VESSEL_SAVE_FILE: &str = "custom_vessel.cfg";

/// Resolves `custom_vessel.cfg` right beside the executable for true portable USB/ZIP usage!
pub fn custom_vessel_save_path() -> PathBuf {
    #[cfg(target_arch = "wasm32")]
    {
        return PathBuf::from(CUSTOM_VESSEL_SAVE_FILE);
    }
    #[cfg(not(target_arch = "wasm32"))]
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|dir| dir.join(CUSTOM_VESSEL_SAVE_FILE)))
        .unwrap_or_else(|| PathBuf::from(CUSTOM_VESSEL_SAVE_FILE))
}

#[derive(Debug, Clone, Copy, Default)]
pub struct StatDelta {
    pub hp: i32,
    pub sp: i32,
    pub atk: i32,
    pub def: i32,
    pub spd: i32,
}

impl StatDelta {
    pub fn format_compact(self) -> String {
        let mut parts = Vec::new();
        for (val, tag) in [
            (self.hp, "HP"),
            (self.sp, "SP"),
            (self.atk, "ATK"),
            (self.def, "DEF"),
            (self.spd, "SPD"),
        ] {
            if val > 0 {
                parts.push(format!("+{} {}", val, tag));
            } else if val < 0 {
                parts.push(format!("{} {}", val, tag));
            }
        }
        if parts.is_empty() {
            "Balanced (no stat shift)".to_string()
        } else {
            parts.join("  ")
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FinishPalette {
    pub primary: [f32; 3],
    pub secondary: [f32; 3],
    pub accent: [f32; 3],
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameSockets {
    pub back: [f32; 3],
    pub tail: [f32; 3],
    pub crown: [f32; 3],
    pub weapon: [f32; 3],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VesselFrame {
    Imp,
    Golem,
    Acolyte,
    Knight,
}

impl VesselFrame {
    pub const ALL: [VesselFrame; 4] = [
        VesselFrame::Imp,
        VesselFrame::Golem,
        VesselFrame::Acolyte,
        VesselFrame::Knight,
    ];

    pub fn key(self) -> &'static str {
        match self {
            VesselFrame::Imp => "imp",
            VesselFrame::Golem => "golem",
            VesselFrame::Acolyte => "acolyte",
            VesselFrame::Knight => "knight",
        }
    }

    pub fn from_key(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "imp" => VesselFrame::Imp,
            "golem" => VesselFrame::Golem,
            "acolyte" => VesselFrame::Acolyte,
            _ => VesselFrame::Knight,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            VesselFrame::Imp => "Imp Chassis",
            VesselFrame::Golem => "Golem Chassis",
            VesselFrame::Acolyte => "Acolyte Chassis",
            VesselFrame::Knight => "Knight Chassis",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            VesselFrame::Imp => "Agile fiend husk. High SPD, fragile guard.",
            VesselFrame::Golem => "Armored iron sentinel. Massive HP & DEF, slow.",
            VesselFrame::Acolyte => "Floating ritual vessel. Deep SP pool, arcane edge.",
            VesselFrame::Knight => "Dread paladin armor. Balanced executioner.",
        }
    }

    pub fn model_id(self) -> &'static str {
        match self {
            VesselFrame::Imp => "frame_imp",
            VesselFrame::Golem => "frame_golem",
            VesselFrame::Acolyte => "frame_acolyte",
            VesselFrame::Knight => "frame_knight",
        }
    }

    pub fn base_stats(self) -> StatDelta {
        match self {
            VesselFrame::Imp => StatDelta { hp: 98, sp: 52, atk: 21, def: 11, spd: 21 },
            VesselFrame::Golem => StatDelta { hp: 148, sp: 38, atk: 23, def: 19, spd: 10 },
            VesselFrame::Acolyte => StatDelta { hp: 106, sp: 68, atk: 20, def: 12, spd: 17 },
            VesselFrame::Knight => StatDelta { hp: 124, sp: 48, atk: 22, def: 16, spd: 15 },
        }
    }

    pub fn base_affinities(self) -> &'static [(Element, Affinity)] {
        match self {
            VesselFrame::Imp => &[(Element::Fire, Affinity::Resist), (Element::Ice, Affinity::Weak)],
            VesselFrame::Golem => &[(Element::Physical, Affinity::Resist), (Element::Electric, Affinity::Weak)],
            VesselFrame::Acolyte => &[(Element::Shadow, Affinity::Resist), (Element::Fire, Affinity::Weak)],
            VesselFrame::Knight => &[(Element::Shadow, Affinity::Resist), (Element::Wind, Affinity::Weak)],
        }
    }

    pub fn natural_skill(self) -> Skill {
        match self {
            VesselFrame::Imp => Skill {
                name: "Cinder Claw",
                element: Element::Fire,
                sp_cost: 0,
                target: SkillTarget::SingleEnemy,
                kind: SkillKind::Damage { power: 19 },
                description: "Swift scorching rake, zero SP.",
            },
            VesselFrame::Golem => Skill {
                name: "Basalt Fist",
                element: Element::Physical,
                sp_cost: 0,
                target: SkillTarget::SingleEnemy,
                kind: SkillKind::Damage { power: 22 },
                description: "Crushing iron-knuckle punch, zero SP.",
            },
            VesselFrame::Acolyte => Skill {
                name: "Rite Bolt",
                element: Element::Shadow,
                sp_cost: 0,
                target: SkillTarget::SingleEnemy,
                kind: SkillKind::SpSiphon { power: 17, sp_gain: 6 },
                description: "Ritual hex that restores +6 SP.",
            },
            VesselFrame::Knight => Skill {
                name: "Oath Slash",
                element: Element::Physical,
                sp_cost: 0,
                target: SkillTarget::SingleEnemy,
                kind: SkillKind::Damage { power: 21 },
                description: "Disciplined dark-steel strike, zero SP.",
            },
        }
    }

    pub fn scale_and_hover(self) -> (f32, f32) {
        match self {
            VesselFrame::Imp => (1.02, 0.0),
            VesselFrame::Golem => (1.02, -0.04),
            VesselFrame::Acolyte => (1.00, 0.18),
            VesselFrame::Knight => (1.02, 0.0),
        }
    }

    /// Exact Blender 5.3 socket anchors authored in `tools/blender/build_vessel_parts.py`
    pub fn sockets(self) -> FrameSockets {
        match self {
            VesselFrame::Imp => FrameSockets {
                back: [0.0, 1.02, -0.06],
                tail: [0.0, 0.58, -0.14],
                crown: [0.0, 1.54, 0.18],
                weapon: [0.38, 0.74, 0.40],
            },
            VesselFrame::Golem => FrameSockets {
                back: [0.0, 1.56, -0.34],
                tail: [0.0, 0.84, -0.26],
                crown: [0.0, 2.34, 0.08],
                weapon: [0.88, 0.82, 0.30],
            },
            VesselFrame::Acolyte => FrameSockets {
                back: [0.0, 1.48, -0.16],
                tail: [0.0, 0.55, -0.24],
                crown: [0.0, 2.02, 0.00],
                weapon: [0.48, 1.18, 0.36],
            },
            VesselFrame::Knight => FrameSockets {
                back: [0.0, 1.68, -0.14],
                tail: [0.0, 0.96, -0.18],
                crown: [0.0, 2.32, 0.04],
                weapon: [0.58, 1.12, 0.38],
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BackPart {
    None,
    GaleWings,
    VolcanicSpines,
    GlacierFins,
    EclipseCloak,
}

impl BackPart {
    pub const ALL: [BackPart; 5] = [
        BackPart::None,
        BackPart::GaleWings,
        BackPart::VolcanicSpines,
        BackPart::GlacierFins,
        BackPart::EclipseCloak,
    ];

    pub fn key(self) -> &'static str {
        match self {
            BackPart::None => "none",
            BackPart::GaleWings => "gale_wings",
            BackPart::VolcanicSpines => "volcanic_spines",
            BackPart::GlacierFins => "glacier_fins",
            BackPart::EclipseCloak => "eclipse_cloak",
        }
    }

    pub fn from_key(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "gale_wings" => BackPart::GaleWings,
            "volcanic_spines" => BackPart::VolcanicSpines,
            "glacier_fins" => BackPart::GlacierFins,
            "eclipse_cloak" => BackPart::EclipseCloak,
            _ => BackPart::None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            BackPart::None => "Bare Spine",
            BackPart::GaleWings => "Gale Wings",
            BackPart::VolcanicSpines => "Volcanic Spines",
            BackPart::GlacierFins => "Glacier Fins",
            BackPart::EclipseCloak => "Eclipse Cloak",
        }
    }

    pub fn model_id(self) -> Option<&'static str> {
        match self {
            BackPart::None => None,
            BackPart::GaleWings => Some("part_back_gale_wings"),
            BackPart::VolcanicSpines => Some("part_back_volcanic_spines"),
            BackPart::GlacierFins => Some("part_back_glacier_fins"),
            BackPart::EclipseCloak => Some("part_back_eclipse_cloak"),
        }
    }

    pub fn stat_delta(self) -> StatDelta {
        match self {
            BackPart::None => StatDelta::default(),
            BackPart::GaleWings => StatDelta { hp: 0, sp: 6, atk: 0, def: -3, spd: 6 },
            BackPart::VolcanicSpines => StatDelta { hp: 12, sp: 0, atk: 5, def: 0, spd: -3 },
            BackPart::GlacierFins => StatDelta { hp: 0, sp: 12, atk: -2, def: 4, spd: 0 },
            BackPart::EclipseCloak => StatDelta { hp: -10, sp: 14, atk: 2, def: 0, spd: 3 },
        }
    }

    pub fn affinities(self) -> &'static [(Element, Affinity)] {
        match self {
            BackPart::None => &[],
            BackPart::GaleWings => &[(Element::Wind, Affinity::Resist), (Element::Ice, Affinity::Weak)],
            BackPart::VolcanicSpines => &[(Element::Fire, Affinity::Resist), (Element::Ice, Affinity::Weak)],
            BackPart::GlacierFins => &[(Element::Ice, Affinity::Resist), (Element::Fire, Affinity::Weak)],
            BackPart::EclipseCloak => &[(Element::Shadow, Affinity::Null), (Element::Electric, Affinity::Weak)],
        }
    }

    pub fn skill(self) -> Option<Skill> {
        match self {
            BackPart::None => None,
            BackPart::GaleWings => Some(Skill {
                name: "Tempest Gale",
                element: Element::Wind,
                sp_cost: 12,
                target: SkillTarget::AllEnemies,
                kind: SkillKind::Damage { power: 26 },
                description: "Razor wing-cyclones tear all foes.",
            }),
            BackPart::VolcanicSpines => Some(Skill {
                name: "Agi Flare",
                element: Element::Fire,
                sp_cost: 6,
                target: SkillTarget::SingleEnemy,
                kind: SkillKind::Damage { power: 35 },
                description: "Superheated furnace blast on one foe.",
            }),
            BackPart::GlacierFins => Some(Skill {
                name: "Bufu Lance",
                element: Element::Ice,
                sp_cost: 6,
                target: SkillTarget::SingleEnemy,
                kind: SkillKind::Damage { power: 35 },
                description: "Impales one foe with a crystal ice spear.",
            }),
            BackPart::EclipseCloak => Some(Skill {
                name: "Eclipse Slash",
                element: Element::Shadow,
                sp_cost: 7,
                target: SkillTarget::SingleEnemy,
                kind: SkillKind::Damage { power: 36 },
                description: "Heavy crimson shadow rend on one foe.",
            }),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TailPart {
    None,
    TectonicTail,
    SeismicSpikes,
    VoltWhip,
    LeechVine,
}

impl TailPart {
    pub const ALL: [TailPart; 5] = [
        TailPart::None,
        TailPart::TectonicTail,
        TailPart::SeismicSpikes,
        TailPart::VoltWhip,
        TailPart::LeechVine,
    ];

    pub fn key(self) -> &'static str {
        match self {
            TailPart::None => "none",
            TailPart::TectonicTail => "tectonic_tail",
            TailPart::SeismicSpikes => "seismic_spikes",
            TailPart::VoltWhip => "volt_whip",
            TailPart::LeechVine => "leech_vine",
        }
    }

    pub fn from_key(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "tectonic_tail" => TailPart::TectonicTail,
            "seismic_spikes" => TailPart::SeismicSpikes,
            "volt_whip" => TailPart::VoltWhip,
            "leech_vine" => TailPart::LeechVine,
            _ => TailPart::None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            TailPart::None => "No Tail",
            TailPart::TectonicTail => "Tectonic Tail",
            TailPart::SeismicSpikes => "Seismic Spikes",
            TailPart::VoltWhip => "Volt Whip",
            TailPart::LeechVine => "Leech Vine",
        }
    }

    pub fn model_id(self) -> Option<&'static str> {
        match self {
            TailPart::None => None,
            TailPart::TectonicTail => Some("part_tail_tectonic"),
            TailPart::SeismicSpikes => Some("part_tail_seismic_spikes"),
            TailPart::VoltWhip => Some("part_tail_volt_whip"),
            TailPart::LeechVine => Some("part_tail_leech_vine"),
        }
    }

    pub fn stat_delta(self) -> StatDelta {
        match self {
            TailPart::None => StatDelta::default(),
            TailPart::TectonicTail => StatDelta { hp: 22, sp: 0, atk: 3, def: 4, spd: -4 },
            TailPart::SeismicSpikes => StatDelta { hp: 14, sp: 0, atk: 4, def: 2, spd: -3 },
            TailPart::VoltWhip => StatDelta { hp: -8, sp: 6, atk: 4, def: 0, spd: 4 },
            TailPart::LeechVine => StatDelta { hp: 10, sp: 8, atk: 0, def: -2, spd: 1 },
        }
    }

    pub fn affinities(self) -> &'static [(Element, Affinity)] {
        match self {
            TailPart::None => &[],
            TailPart::TectonicTail => &[(Element::Earth, Affinity::Resist), (Element::Wind, Affinity::Weak)],
            TailPart::SeismicSpikes => &[(Element::Earth, Affinity::Resist), (Element::Ice, Affinity::Weak)],
            TailPart::VoltWhip => &[(Element::Electric, Affinity::Resist), (Element::Earth, Affinity::Weak)],
            TailPart::LeechVine => &[(Element::Wind, Affinity::Resist), (Element::Fire, Affinity::Weak)],
        }
    }

    pub fn skill(self) -> Option<Skill> {
        match self {
            TailPart::None => None,
            TailPart::TectonicTail => Some(Skill {
                name: "Quake Slam",
                element: Element::Earth,
                sp_cost: 8,
                target: SkillTarget::SingleEnemy,
                kind: SkillKind::ArmorBreak { power: 32, turns: 3 },
                description: "Basalt tail slam. Earth dmg + Armor Break (3T).",
            }),
            TailPart::SeismicSpikes => Some(Skill {
                name: "Fault Line",
                element: Element::Earth,
                sp_cost: 12,
                target: SkillTarget::AllEnemies,
                kind: SkillKind::Damage { power: 27 },
                description: "Ruptures stone monoliths beneath all foes.",
            }),
            TailPart::VoltWhip => Some(Skill {
                name: "Zio Bolt",
                element: Element::Electric,
                sp_cost: 6,
                target: SkillTarget::SingleEnemy,
                kind: SkillKind::Damage { power: 35 },
                description: "High-voltage whip lash on one foe.",
            }),
            TailPart::LeechVine => Some(Skill {
                name: "Leech Fang",
                element: Element::Wind,
                sp_cost: 8,
                target: SkillTarget::SingleEnemy,
                kind: SkillKind::Drain { power: 32, heal_pct: 50 },
                description: "Siphons 50% of Wind damage dealt as HP.",
            }),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CrownPart {
    None,
    TitanHorns,
    StormCrest,
    GlacierDiadem,
    BoneHalo,
}

impl CrownPart {
    pub const ALL: [CrownPart; 5] = [
        CrownPart::None,
        CrownPart::TitanHorns,
        CrownPart::StormCrest,
        CrownPart::GlacierDiadem,
        CrownPart::BoneHalo,
    ];

    pub fn key(self) -> &'static str {
        match self {
            CrownPart::None => "none",
            CrownPart::TitanHorns => "titan_horns",
            CrownPart::StormCrest => "storm_crest",
            CrownPart::GlacierDiadem => "glacier_diadem",
            CrownPart::BoneHalo => "bone_halo",
        }
    }

    pub fn from_key(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "titan_horns" => CrownPart::TitanHorns,
            "storm_crest" => CrownPart::StormCrest,
            "glacier_diadem" => CrownPart::GlacierDiadem,
            "bone_halo" => CrownPart::BoneHalo,
            _ => CrownPart::None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            CrownPart::None => "No Crest",
            CrownPart::TitanHorns => "Titan Horns",
            CrownPart::StormCrest => "Storm Crest",
            CrownPart::GlacierDiadem => "Glacier Diadem",
            CrownPart::BoneHalo => "Bone Halo",
        }
    }

    pub fn model_id(self) -> Option<&'static str> {
        match self {
            CrownPart::None => None,
            CrownPart::TitanHorns => Some("part_crown_titan_horns"),
            CrownPart::StormCrest => Some("part_crown_storm_crest"),
            CrownPart::GlacierDiadem => Some("part_crown_glacier_diadem"),
            CrownPart::BoneHalo => Some("part_crown_bone_halo"),
        }
    }

    pub fn stat_delta(self) -> StatDelta {
        match self {
            CrownPart::None => StatDelta::default(),
            CrownPart::TitanHorns => StatDelta { hp: 14, sp: -4, atk: 5, def: 1, spd: 0 },
            CrownPart::StormCrest => StatDelta { hp: -6, sp: 10, atk: 0, def: -2, spd: 5 },
            CrownPart::GlacierDiadem => StatDelta { hp: 0, sp: 16, atk: -2, def: 3, spd: 0 },
            CrownPart::BoneHalo => StatDelta { hp: 10, sp: 14, atk: -3, def: 2, spd: 0 },
        }
    }

    pub fn affinities(self) -> &'static [(Element, Affinity)] {
        match self {
            CrownPart::None => &[],
            CrownPart::TitanHorns => &[(Element::Physical, Affinity::Resist)],
            CrownPart::StormCrest => &[(Element::Electric, Affinity::Resist)],
            CrownPart::GlacierDiadem => &[(Element::Ice, Affinity::Resist)],
            CrownPart::BoneHalo => &[(Element::Shadow, Affinity::Resist)],
        }
    }

    pub fn skill(self) -> Option<Skill> {
        match self {
            CrownPart::None => None,
            CrownPart::TitanHorns => Some(Skill {
                name: "Heat Up",
                element: Element::Fire,
                sp_cost: 8,
                target: SkillTarget::SelfUnit,
                kind: SkillKind::BuffAttack { turns: 3 },
                description: "Raises ATK +35% for 3 turns.",
            }),
            CrownPart::StormCrest => Some(Skill {
                name: "Storm Arc",
                element: Element::Electric,
                sp_cost: 12,
                target: SkillTarget::AllEnemies,
                kind: SkillKind::Damage { power: 25 },
                description: "Chain lightning surges across all foes.",
            }),
            CrownPart::GlacierDiadem => Some(Skill {
                name: "Blizzard",
                element: Element::Ice,
                sp_cost: 12,
                target: SkillTarget::AllEnemies,
                kind: SkillKind::Damage { power: 25 },
                description: "Glacier spikes erupt beneath every foe.",
            }),
            CrownPart::BoneHalo => Some(Skill {
                name: "Sanctuary",
                element: Element::Physical,
                sp_cost: 14,
                target: SkillTarget::AllAllies,
                kind: SkillKind::TeamHeal { amount: 45 },
                description: "Restores +45 HP to the entire 4-Vessel pact.",
            }),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WeaponPart {
    NaturalClaws,
    Greatsword,
    EclipseScythe,
    EarthMaul,
    SanctuaryStaff,
}

impl WeaponPart {
    pub const ALL: [WeaponPart; 5] = [
        WeaponPart::NaturalClaws,
        WeaponPart::Greatsword,
        WeaponPart::EclipseScythe,
        WeaponPart::EarthMaul,
        WeaponPart::SanctuaryStaff,
    ];

    pub fn key(self) -> &'static str {
        match self {
            WeaponPart::NaturalClaws => "natural",
            WeaponPart::Greatsword => "greatsword",
            WeaponPart::EclipseScythe => "scythe",
            WeaponPart::EarthMaul => "earth_maul",
            WeaponPart::SanctuaryStaff => "sanctuary_staff",
        }
    }

    pub fn from_key(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "greatsword" => WeaponPart::Greatsword,
            "scythe" => WeaponPart::EclipseScythe,
            "earth_maul" => WeaponPart::EarthMaul,
            "sanctuary_staff" => WeaponPart::SanctuaryStaff,
            _ => WeaponPart::NaturalClaws,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            WeaponPart::NaturalClaws => "Natural Claws",
            WeaponPart::Greatsword => "Obsidian Greatsword",
            WeaponPart::EclipseScythe => "Eclipse Scythe",
            WeaponPart::EarthMaul => "Tectonic Maul",
            WeaponPart::SanctuaryStaff => "Sanctuary Staff",
        }
    }

    pub fn model_id(self) -> Option<&'static str> {
        match self {
            WeaponPart::NaturalClaws => None,
            WeaponPart::Greatsword => Some("part_wpn_greatsword"),
            WeaponPart::EclipseScythe => Some("part_wpn_scythe"),
            WeaponPart::EarthMaul => Some("part_wpn_earth_maul"),
            WeaponPart::SanctuaryStaff => Some("part_wpn_sanctuary_staff"),
        }
    }

    pub fn stat_delta(self) -> StatDelta {
        match self {
            WeaponPart::NaturalClaws => StatDelta { hp: 0, sp: 0, atk: 2, def: 0, spd: 3 },
            WeaponPart::Greatsword => StatDelta { hp: 0, sp: 0, atk: 6, def: 0, spd: -3 },
            WeaponPart::EclipseScythe => StatDelta { hp: -8, sp: 10, atk: 4, def: 0, spd: 1 },
            WeaponPart::EarthMaul => StatDelta { hp: 12, sp: 0, atk: 7, def: 2, spd: -5 },
            WeaponPart::SanctuaryStaff => StatDelta { hp: 0, sp: 18, atk: -3, def: 3, spd: 0 },
        }
    }

    pub fn affinities(self) -> &'static [(Element, Affinity)] {
        match self {
            WeaponPart::EarthMaul => &[(Element::Earth, Affinity::Resist), (Element::Wind, Affinity::Weak)],
            _ => &[],
        }
    }

    /// Replaces the 0-SP primary strike (Skill Slot 1) when a forged weapon is equipped!
    pub fn primary_skill(self, frame: VesselFrame) -> Skill {
        match self {
            WeaponPart::NaturalClaws => frame.natural_skill(),
            WeaponPart::Greatsword => Skill {
                name: "Sunder Cut",
                element: Element::Physical,
                sp_cost: 0,
                target: SkillTarget::SingleEnemy,
                kind: SkillKind::ArmorBreak { power: 21, turns: 2 },
                description: "Heavy blade cleave. Breaks armor (2T), zero SP.",
            },
            WeaponPart::EclipseScythe => Skill {
                name: "Soul Reap",
                element: Element::Shadow,
                sp_cost: 0,
                target: SkillTarget::SingleEnemy,
                kind: SkillKind::SpSiphon { power: 19, sp_gain: 7 },
                description: "Reaping arc that siphons +7 SP, zero SP.",
            },
            WeaponPart::EarthMaul => Skill {
                name: "Crag Smash",
                element: Element::Earth,
                sp_cost: 0,
                target: SkillTarget::SingleEnemy,
                kind: SkillKind::Damage { power: 23 },
                description: "Seismic basalt hammer crush, zero SP.",
            },
            WeaponPart::SanctuaryStaff => Skill {
                name: "Aegis Pulse",
                element: Element::Ice,
                sp_cost: 0,
                target: SkillTarget::SingleEnemy,
                kind: SkillKind::Drain { power: 18, heal_pct: 50 },
                description: "Chilling staff strike; drains 50% as HP, zero SP.",
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VesselFinish {
    ObsidianCrimson,
    AlabasterGold,
    GlacierSteel,
    VerdantBasalt,
    MagmaChar,
}

impl VesselFinish {
    pub const ALL: [VesselFinish; 5] = [
        VesselFinish::ObsidianCrimson,
        VesselFinish::AlabasterGold,
        VesselFinish::GlacierSteel,
        VesselFinish::VerdantBasalt,
        VesselFinish::MagmaChar,
    ];

    pub fn key(self) -> &'static str {
        match self {
            VesselFinish::ObsidianCrimson => "obsidian_crimson",
            VesselFinish::AlabasterGold => "alabaster_gold",
            VesselFinish::GlacierSteel => "glacier_steel",
            VesselFinish::VerdantBasalt => "verdant_basalt",
            VesselFinish::MagmaChar => "magma_char",
        }
    }

    pub fn from_key(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "alabaster_gold" => VesselFinish::AlabasterGold,
            "glacier_steel" => VesselFinish::GlacierSteel,
            "verdant_basalt" => VesselFinish::VerdantBasalt,
            "magma_char" => VesselFinish::MagmaChar,
            _ => VesselFinish::ObsidianCrimson,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            VesselFinish::ObsidianCrimson => "Obsidian Crimson",
            VesselFinish::AlabasterGold => "Alabaster Gold",
            VesselFinish::GlacierSteel => "Glacier Steel",
            VesselFinish::VerdantBasalt => "Verdant Basalt",
            VesselFinish::MagmaChar => "Magma Char",
        }
    }

    pub fn palette(self) -> FinishPalette {
        match self {
            VesselFinish::ObsidianCrimson => FinishPalette {
                primary: [0.16, 0.17, 0.20],
                secondary: [0.80, 0.14, 0.19],
                accent: [0.92, 0.74, 0.26],
            },
            VesselFinish::AlabasterGold => FinishPalette {
                primary: [0.84, 0.80, 0.72],
                secondary: [0.22, 0.23, 0.28],
                accent: [0.95, 0.78, 0.28],
            },
            VesselFinish::GlacierSteel => FinishPalette {
                primary: [0.20, 0.28, 0.36],
                secondary: [0.28, 0.68, 0.88],
                accent: [0.88, 0.96, 1.00],
            },
            VesselFinish::VerdantBasalt => FinishPalette {
                primary: [0.24, 0.22, 0.20],
                secondary: [0.22, 0.64, 0.44],
                accent: [0.84, 0.62, 0.26],
            },
            VesselFinish::MagmaChar => FinishPalette {
                primary: [0.14, 0.12, 0.13],
                secondary: [0.90, 0.30, 0.12],
                accent: [1.00, 0.78, 0.24],
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VesselBlueprint {
    pub name: String,
    pub frame: VesselFrame,
    pub back: BackPart,
    pub tail: TailPart,
    pub crown: CrownPart,
    pub weapon: WeaponPart,
    pub finish: VesselFinish,
}

impl Default for VesselBlueprint {
    fn default() -> Self {
        Self {
            name: "Kurogane".to_string(),
            frame: VesselFrame::Knight,
            back: BackPart::GaleWings,
            tail: TailPart::TectonicTail,
            crown: CrownPart::TitanHorns,
            weapon: WeaponPart::EarthMaul,
            finish: VesselFinish::ObsidianCrimson,
        }
    }
}

impl VesselBlueprint {
    pub fn random_names() -> &'static [&'static str] {
        &[
            "Kurogane", "Ashveil", "Valkor", "Brimstone", "Riftborn", "Kagero",
            "Sunder", "Tecton", "Onyxion", "Marrow", "Galebound", "Dreadmoor",
        ]
    }

    pub fn compute_stats(&self) -> StatDelta {
        let base = self.frame.base_stats();
        let deltas = [
            self.back.stat_delta(),
            self.tail.stat_delta(),
            self.crown.stat_delta(),
            self.weapon.stat_delta(),
        ];
        let mut hp = base.hp;
        let mut sp = base.sp;
        let mut atk = base.atk;
        let mut def = base.def;
        let mut spd = base.spd;
        for d in deltas {
            hp += d.hp;
            sp += d.sp;
            atk += d.atk;
            def += d.def;
            spd += d.spd;
        }
        StatDelta {
            hp: hp.clamp(70, 220),
            sp: sp.clamp(25, 115),
            atk: atk.clamp(12, 40),
            def: def.clamp(6, 30),
            spd: spd.clamp(6, 34),
        }
    }

    pub fn compute_affinities(&self) -> HashMap<Element, Affinity> {
        let mut map: HashMap<Element, Affinity> = HashMap::new();
        // Layer Base Frame -> Crown -> Weapon -> Back -> Tail so later specialized parts
        // can override or introduce real trade-off weaknesses!
        for &(el, aff) in self.frame.base_affinities() {
            map.insert(el, aff);
        }
        for &(el, aff) in self.crown.affinities() {
            apply_affinity(&mut map, el, aff);
        }
        for &(el, aff) in self.weapon.affinities() {
            apply_affinity(&mut map, el, aff);
        }
        for &(el, aff) in self.back.affinities() {
            apply_affinity(&mut map, el, aff);
        }
        for &(el, aff) in self.tail.affinities() {
            apply_affinity(&mut map, el, aff);
        }
        map
    }

    pub fn compute_skills(&self) -> Vec<Skill> {
        let mut skills = Vec::with_capacity(4);
        skills.push(self.weapon.primary_skill(self.frame));
        if let Some(s) = self.tail.skill() {
            skills.push(s);
        }
        if let Some(s) = self.back.skill() {
            if !skills.iter().any(|k| k.name == s.name) {
                skills.push(s);
            }
        }
        if let Some(s) = self.crown.skill() {
            if !skills.iter().any(|k| k.name == s.name) {
                skills.push(s);
            }
        }
        // If user leaves parts bare, provide a solid tactical fallback so Slot 4 always has utility
        if skills.len() < 2 {
            skills.push(Skill {
                name: "Focus Surge",
                element: Element::Physical,
                sp_cost: 6,
                target: SkillTarget::SelfUnit,
                kind: SkillKind::BuffAttack { turns: 3 },
                description: "Focuses Vessel core (+35% ATK for 3T).",
            });
        }
        skills.truncate(4);
        skills
    }

    pub fn build_combatant(&self) -> Combatant {
        let stats = self.compute_stats();
        let affinities = self.compute_affinities();
        let mut discovered = HashMap::new();
        for el in Element::ALL {
            discovered.insert(el, true);
        }
        let (scale, hover_height) = self.frame.scale_and_hover();
        let pal = self.finish.palette();
        let clean_name = if self.name.trim().is_empty() {
            "Unnamed Vessel".to_string()
        } else {
            self.name.trim().to_string()
        };

        Combatant {
            name: clean_name,
            role: format!("Forged {}", self.frame.label().replace(" Chassis", "")),
            max_hp: stats.hp,
            hp: stats.hp,
            max_sp: stats.sp,
            sp: stats.sp,
            attack: stats.atk,
            defense: stats.def,
            speed: stats.spd,
            affinities,
            discovered_affinities: discovered,
            skills: self.compute_skills(),
            is_down: false,
            is_guarding: false,
            atk_buff_turns: 0,
            def_debuff_turns: 0,
            visual: ModelVisual {
                model_id: self.frame.model_id(),
                primary: [pal.secondary[0], pal.secondary[1], pal.secondary[2], 1.0],
                scale,
                hover_height,
                is_boss_tier: false,
            },
            custom_blueprint: Some(self.clone()),
        }
    }

    pub fn serialize(&self) -> String {
        format!(
            "name={}\nframe={}\nback={}\ntail={}\ncrown={}\nweapon={}\nfinish={}\n",
            self.name.replace('\n', " ").replace('\r', ""),
            self.frame.key(),
            self.back.key(),
            self.tail.key(),
            self.crown.key(),
            self.weapon.key(),
            self.finish.key(),
        )
    }

    pub fn deserialize(src: &str) -> Self {
        let mut bp = Self::default();
        for line in src.lines() {
            let line = line.trim();
            if let Some((k, v)) = line.split_once('=') {
                match k.trim() {
                    "name" => {
                        let cleaned: String = v
                            .trim()
                            .chars()
                            .filter(|c| c.is_ascii_alphanumeric() || *c == ' ' || *c == '-' || *c == '\'')
                            .take(16)
                            .collect();
                        if !cleaned.is_empty() {
                            bp.name = cleaned;
                        }
                    }
                    "frame" => bp.frame = VesselFrame::from_key(v),
                    "back" => bp.back = BackPart::from_key(v),
                    "tail" => bp.tail = TailPart::from_key(v),
                    "crown" => bp.crown = CrownPart::from_key(v),
                    "weapon" => bp.weapon = WeaponPart::from_key(v),
                    "finish" => bp.finish = VesselFinish::from_key(v),
                    _ => {}
                }
            }
        }
        bp
    }

    pub fn save_to_disk(&self, _path: impl AsRef<Path>) -> std::io::Result<()> {
        #[cfg(target_arch = "wasm32")]
        {
            Ok(())
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            std::fs::write(_path, self.serialize())
        }
    }

    pub fn load_from_disk(_path: impl AsRef<Path>) -> Self {
        #[cfg(target_arch = "wasm32")]
        {
            Self::default()
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            match std::fs::read_to_string(_path) {
                Ok(text) => Self::deserialize(&text),
                Err(_) => Self::default(),
            }
        }
    }
}

fn apply_affinity(map: &mut HashMap<Element, Affinity>, el: Element, incoming: Affinity) {
    match (map.get(&el).copied(), incoming) {
        // Resist + Weak cancel out to Neutral (real buildcraft synergy!)
        (Some(Affinity::Resist), Affinity::Weak) | (Some(Affinity::Weak), Affinity::Resist) => {
            map.remove(&el);
        }
        // Null supersedes Resist/Weak
        (_, Affinity::Null) => {
            map.insert(el, Affinity::Null);
        }
        (Some(Affinity::Null), _) => {}
        _ => {
            map.insert(el, incoming);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gale_wings_boost_speed_and_unlock_wind_with_ice_weakness() {
        let base_bp = VesselBlueprint {
            name: "Test".into(),
            frame: VesselFrame::Golem,
            back: BackPart::None,
            tail: TailPart::None,
            crown: CrownPart::None,
            weapon: WeaponPart::NaturalClaws,
            finish: VesselFinish::ObsidianCrimson,
        };
        let mut winged = base_bp.clone();
        winged.back = BackPart::GaleWings;

        let u_base = base_bp.build_combatant();
        let u_wing = winged.build_combatant();

        assert!(u_wing.speed > u_base.speed);
        assert!(u_wing.defense < u_base.defense);
        assert_eq!(u_wing.affinity_for(Element::Wind), Affinity::Resist);
        assert_eq!(u_wing.affinity_for(Element::Ice), Affinity::Weak);
        assert!(u_wing.skills.iter().any(|s| s.element == Element::Wind));
    }

    #[test]
    fn tectonic_tail_adds_earth_skill_hp_def_and_lowers_speed() {
        let base_bp = VesselBlueprint {
            name: "QuakeTest".into(),
            frame: VesselFrame::Imp,
            back: BackPart::None,
            tail: TailPart::None,
            crown: CrownPart::None,
            weapon: WeaponPart::NaturalClaws,
            finish: VesselFinish::VerdantBasalt,
        };
        let mut tailed = base_bp.clone();
        tailed.tail = TailPart::TectonicTail;

        let u_base = base_bp.build_combatant();
        let u_tail = tailed.build_combatant();

        assert!(u_tail.max_hp > u_base.max_hp);
        assert!(u_tail.defense > u_base.defense);
        assert!(u_tail.speed < u_base.speed);
        assert_eq!(u_tail.affinity_for(Element::Earth), Affinity::Resist);
        assert_eq!(u_tail.affinity_for(Element::Wind), Affinity::Weak);
        assert!(u_tail.skills.iter().any(|s| s.name == "Quake Slam" && s.element == Element::Earth));
    }

    #[test]
    fn blueprint_serialize_roundtrip_preserves_all_parts_and_name() {
        let bp = VesselBlueprint {
            name: "Ashveil-7".into(),
            frame: VesselFrame::Acolyte,
            back: BackPart::GlacierFins,
            tail: TailPart::SeismicSpikes,
            crown: CrownPart::BoneHalo,
            weapon: WeaponPart::EclipseScythe,
            finish: VesselFinish::AlabasterGold,
        };
        let text = bp.serialize();
        let parsed = VesselBlueprint::deserialize(&text);
        assert_eq!(bp, parsed);
    }
}
