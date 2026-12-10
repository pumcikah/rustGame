use std::collections::HashMap;

use crate::custom_vessel::VesselBlueprint;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Element {
    Physical,
    Fire,
    Ice,
    Electric,
    Wind,
    Shadow,
    Earth,
}

impl Element {
    pub const ALL: [Element; 7] = [
        Element::Physical,
        Element::Fire,
        Element::Ice,
        Element::Electric,
        Element::Wind,
        Element::Shadow,
        Element::Earth,
    ];

    pub fn short_label(self) -> &'static str {
        match self {
            Element::Physical => "PHYS",
            Element::Fire => "FIRE",
            Element::Ice => "ICE",
            Element::Electric => "ELEC",
            Element::Wind => "WIND",
            Element::Shadow => "SHDW",
            Element::Earth => "ERTH",
        }
    }

    /// Harmonious mineral/editorial elemental accents (strictly zero violet/lavender)
    pub fn color_rgba(self) -> [f32; 4] {
        match self {
            Element::Physical => [0.85, 0.80, 0.72, 1.0],
            Element::Fire => [0.90, 0.28, 0.16, 1.0],
            Element::Ice => [0.26, 0.68, 0.92, 1.0],
            Element::Electric => [0.92, 0.72, 0.18, 1.0],
            Element::Wind => [0.20, 0.70, 0.48, 1.0],
            Element::Shadow => [0.78, 0.15, 0.22, 1.0],
            Element::Earth => [0.78, 0.54, 0.26, 1.0],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Affinity {
    Weak,
    Neutral,
    Resist,
    Null,
}

impl Affinity {
    pub fn multiplier(self) -> f32 {
        match self {
            Affinity::Weak => 1.5,
            Affinity::Neutral => 1.0,
            Affinity::Resist => 0.5,
            Affinity::Null => 0.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkillTarget {
    SingleEnemy,
    AllEnemies,
    SelfUnit,
    AllAllies,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkillKind {
    Damage { power: i32 },
    Drain { power: i32, heal_pct: u8 },
    SpSiphon { power: i32, sp_gain: i32 },
    ArmorBreak { power: i32, turns: u8 },
    Heal { amount: i32 },
    TeamHeal { amount: i32 },
    BuffAttack { turns: u8 },
}

#[derive(Debug, Clone)]
pub struct Skill {
    pub name: &'static str,
    pub element: Element,
    pub sp_cost: i32,
    pub target: SkillTarget,
    pub kind: SkillKind,
    #[allow(dead_code)]
    pub description: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemKind {
    HealHp(i32),
    RestoreSp(i32),
    Revive(i32),
}

#[derive(Debug, Clone)]
pub struct Item {
    pub name: &'static str,
    pub kind: ItemKind,
    pub quantity: u32,
    pub description: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct ModelVisual {
    pub model_id: &'static str,
    pub primary: [f32; 4],
    pub scale: f32,
    pub hover_height: f32,
    pub is_boss_tier: bool,
}

#[derive(Debug, Clone)]
pub struct Combatant {
    pub name: String,
    pub role: String,
    pub max_hp: i32,
    pub hp: i32,
    pub max_sp: i32,
    pub sp: i32,
    pub attack: i32,
    pub defense: i32,
    pub speed: i32,
    pub affinities: HashMap<Element, Affinity>,
    pub discovered_affinities: HashMap<Element, bool>,
    pub skills: Vec<Skill>,
    pub is_down: bool,
    pub is_guarding: bool,
    pub atk_buff_turns: u8,
    pub def_debuff_turns: u8,
    pub visual: ModelVisual,
    pub custom_blueprint: Option<VesselBlueprint>,
}

impl Combatant {
    pub fn is_alive(&self) -> bool {
        self.hp > 0
    }

    pub fn affinity_for(&self, element: Element) -> Affinity {
        self.affinities
            .get(&element)
            .copied()
            .unwrap_or(Affinity::Neutral)
    }

    pub fn reveal_affinity(&mut self, element: Element) {
        self.discovered_affinities.insert(element, true);
    }

    pub fn is_affinity_known(&self, element: Element) -> bool {
        self.discovered_affinities
            .get(&element)
            .copied()
            .unwrap_or(false)
    }

    pub fn effective_attack(&self) -> f32 {
        let base = self.attack as f32;
        if self.atk_buff_turns > 0 {
            base * 1.35
        } else {
            base
        }
    }

    pub fn incoming_vuln_mult(&self) -> f32 {
        if self.def_debuff_turns > 0 {
            1.35
        } else {
            1.0
        }
    }

    pub fn take_damage(&mut self, amount: i32) -> i32 {
        let dealt = amount.max(0).min(self.hp);
        self.hp -= dealt;
        if self.hp == 0 {
            self.is_down = false;
            self.is_guarding = false;
            self.atk_buff_turns = 0;
            self.def_debuff_turns = 0;
        }
        dealt
    }

    pub fn heal(&mut self, amount: i32) -> i32 {
        if !self.is_alive() {
            return 0;
        }
        let before = self.hp;
        self.hp = (self.hp + amount.max(0)).min(self.max_hp);
        self.hp - before
    }

    pub fn restore_sp(&mut self, amount: i32) -> i32 {
        let before = self.sp;
        self.sp = (self.sp + amount.max(0)).min(self.max_sp);
        self.sp - before
    }

    pub fn tick_turn_buffs(&mut self) {
        if self.atk_buff_turns > 0 {
            self.atk_buff_turns -= 1;
        }
        if self.def_debuff_turns > 0 {
            self.def_debuff_turns -= 1;
        }
    }
}
