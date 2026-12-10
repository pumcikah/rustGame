use std::collections::HashMap;

use crate::types::{
    Affinity, Combatant, Element, Item, ItemKind, ModelVisual, Skill, SkillKind, SkillTarget,
};

fn affinity_map(entries: &[(Element, Affinity)]) -> HashMap<Element, Affinity> {
    let mut map = HashMap::new();
    for &(el, aff) in entries {
        map.insert(el, aff);
    }
    map
}

fn known_all() -> HashMap<Element, bool> {
    let mut map = HashMap::new();
    for el in Element::ALL {
        map.insert(el, true);
    }
    map
}

/// Full 6-fighter playable roster available in the Team Coordination screen!
pub fn all_playable_fighters() -> Vec<Combatant> {
    vec![
        Combatant {
            name: "Pyrokit".to_string(),
            role: "Fire Striker".to_string(),
            max_hp: 120,
            hp: 120,
            max_sp: 45,
            sp: 45,
            attack: 22,
            defense: 14,
            speed: 16,
            affinities: affinity_map(&[
                (Element::Fire, Affinity::Resist),
                (Element::Ice, Affinity::Weak),
            ]),
            discovered_affinities: known_all(),
            skills: vec![
                Skill {
                    name: "Rend",
                    element: Element::Physical,
                    sp_cost: 0,
                    target: SkillTarget::SingleEnemy,
                    kind: SkillKind::Damage { power: 20 },
                    description: "Physical strike on one foe.",
                },
                Skill {
                    name: "Agi Flare",
                    element: Element::Fire,
                    sp_cost: 6,
                    target: SkillTarget::SingleEnemy,
                    kind: SkillKind::Damage { power: 34 },
                    description: "Focused fire blast on one foe.",
                },
                Skill {
                    name: "Ember Wave",
                    element: Element::Fire,
                    sp_cost: 12,
                    target: SkillTarget::AllEnemies,
                    kind: SkillKind::Damage { power: 25 },
                    description: "Scorches every active enemy.",
                },
                Skill {
                    name: "Heat Up",
                    element: Element::Fire,
                    sp_cost: 8,
                    target: SkillTarget::SelfUnit,
                    kind: SkillKind::BuffAttack { turns: 3 },
                    description: "Raises attack 35% for 3 turns.",
                },
            ],
            is_down: false,
            is_guarding: false,
            atk_buff_turns: 0,
            def_debuff_turns: 0,
            visual: ModelVisual {
                model_id: "pyrokit",
                primary: [0.84, 0.16, 0.20, 1.0],
                scale: 1.05,
                hover_height: 0.0,
                is_boss_tier: false,
            },
            custom_blueprint: None,
        },
        Combatant {
            name: "Voltgeist".to_string(),
            role: "Storm Phantom".to_string(),
            max_hp: 105,
            hp: 105,
            max_sp: 55,
            sp: 55,
            attack: 20,
            defense: 12,
            speed: 22,
            affinities: affinity_map(&[
                (Element::Electric, Affinity::Resist),
                (Element::Wind, Affinity::Resist),
                (Element::Shadow, Affinity::Weak),
            ]),
            discovered_affinities: known_all(),
            skills: vec![
                Skill {
                    name: "Jolt",
                    element: Element::Electric,
                    sp_cost: 0,
                    target: SkillTarget::SingleEnemy,
                    kind: SkillKind::Damage { power: 18 },
                    description: "Quick electric strike, zero SP.",
                },
                Skill {
                    name: "Zio Bolt",
                    element: Element::Electric,
                    sp_cost: 6,
                    target: SkillTarget::SingleEnemy,
                    kind: SkillKind::Damage { power: 34 },
                    description: "High-voltage bolt at one foe.",
                },
                Skill {
                    name: "Storm Arc",
                    element: Element::Electric,
                    sp_cost: 12,
                    target: SkillTarget::AllEnemies,
                    kind: SkillKind::Damage { power: 25 },
                    description: "Chain lightning across all foes.",
                },
                Skill {
                    name: "Gale Cut",
                    element: Element::Wind,
                    sp_cost: 7,
                    target: SkillTarget::SingleEnemy,
                    kind: SkillKind::Damage { power: 35 },
                    description: "Razor wind slash on one foe.",
                },
            ],
            is_down: false,
            is_guarding: false,
            atk_buff_turns: 0,
            def_debuff_turns: 0,
            visual: ModelVisual {
                model_id: "voltgeist",
                primary: [0.88, 0.68, 0.16, 1.0],
                scale: 1.0,
                hover_height: 0.25,
                is_boss_tier: false,
            },
            custom_blueprint: None,
        },
        Combatant {
            name: "Aqualynx".to_string(),
            role: "Glacier Guardian".to_string(),
            max_hp: 115,
            hp: 115,
            max_sp: 60,
            sp: 60,
            attack: 19,
            defense: 16,
            speed: 18,
            affinities: affinity_map(&[
                (Element::Ice, Affinity::Resist),
                (Element::Electric, Affinity::Weak),
            ]),
            discovered_affinities: known_all(),
            skills: vec![
                Skill {
                    name: "Frost Claw",
                    element: Element::Ice,
                    sp_cost: 0,
                    target: SkillTarget::SingleEnemy,
                    kind: SkillKind::Damage { power: 18 },
                    description: "Chilling strike, zero SP.",
                },
                Skill {
                    name: "Bufu Lance",
                    element: Element::Ice,
                    sp_cost: 6,
                    target: SkillTarget::SingleEnemy,
                    kind: SkillKind::Damage { power: 34 },
                    description: "Piercing ice spear on one foe.",
                },
                Skill {
                    name: "Blizzard",
                    element: Element::Ice,
                    sp_cost: 12,
                    target: SkillTarget::AllEnemies,
                    kind: SkillKind::Damage { power: 25 },
                    description: "Glacier spikes hit every foe.",
                },
                Skill {
                    name: "Dia Mist",
                    element: Element::Ice,
                    sp_cost: 9,
                    target: SkillTarget::SelfUnit,
                    kind: SkillKind::Heal { amount: 60 },
                    description: "Restores 60 HP to active ally.",
                },
            ],
            is_down: false,
            is_guarding: false,
            atk_buff_turns: 0,
            def_debuff_turns: 0,
            visual: ModelVisual {
                model_id: "aqualynx",
                primary: [0.24, 0.64, 0.88, 1.0],
                scale: 1.05,
                hover_height: 0.0,
                is_boss_tier: false,
            },
            custom_blueprint: None,
        },
        Combatant {
            name: "Solblade".to_string(),
            role: "Radiant Paladin".to_string(),
            max_hp: 140,
            hp: 140,
            max_sp: 50,
            sp: 50,
            attack: 23,
            defense: 19,
            speed: 14,
            affinities: affinity_map(&[
                (Element::Physical, Affinity::Resist),
                (Element::Fire, Affinity::Resist),
                (Element::Shadow, Affinity::Weak),
            ]),
            discovered_affinities: known_all(),
            skills: vec![
                Skill {
                    name: "Twin Saber",
                    element: Element::Physical,
                    sp_cost: 0,
                    target: SkillTarget::SingleEnemy,
                    kind: SkillKind::Damage { power: 22 },
                    description: "Heavy twin-blade cleave, free.",
                },
                Skill {
                    name: "Sunder Edge",
                    element: Element::Physical,
                    sp_cost: 8,
                    target: SkillTarget::SingleEnemy,
                    kind: SkillKind::ArmorBreak { power: 28, turns: 3 },
                    description: "Shreds armor (+35% dmg taken, 3T).",
                },
                Skill {
                    name: "Solar Flare",
                    element: Element::Fire,
                    sp_cost: 9,
                    target: SkillTarget::SingleEnemy,
                    kind: SkillKind::Damage { power: 38 },
                    description: "Blazing radiant blade strike.",
                },
                Skill {
                    name: "Sanctuary",
                    element: Element::Physical,
                    sp_cost: 14,
                    target: SkillTarget::AllAllies,
                    kind: SkillKind::TeamHeal { amount: 45 },
                    description: "Heals entire squad for +45 HP.",
                },
            ],
            is_down: false,
            is_guarding: false,
            atk_buff_turns: 0,
            def_debuff_turns: 0,
            visual: ModelVisual {
                model_id: "solblade",
                primary: [0.90, 0.78, 0.42, 1.0],
                scale: 1.0,
                hover_height: 0.0,
                is_boss_tier: false,
            },
            custom_blueprint: None,
        },
        Combatant {
            name: "Mossfang".to_string(),
            role: "Verdant Stalker".to_string(),
            max_hp: 118,
            hp: 118,
            max_sp: 48,
            sp: 48,
            attack: 24,
            defense: 13,
            speed: 23,
            affinities: affinity_map(&[
                (Element::Wind, Affinity::Resist),
                (Element::Electric, Affinity::Resist),
                (Element::Fire, Affinity::Weak),
            ]),
            discovered_affinities: known_all(),
            skills: vec![
                Skill {
                    name: "Bramble Bite",
                    element: Element::Physical,
                    sp_cost: 0,
                    target: SkillTarget::SingleEnemy,
                    kind: SkillKind::Damage { power: 21 },
                    description: "Swift fanged lunge, zero SP.",
                },
                Skill {
                    name: "Leech Fang",
                    element: Element::Wind,
                    sp_cost: 8,
                    target: SkillTarget::SingleEnemy,
                    kind: SkillKind::Drain { power: 32, heal_pct: 50 },
                    description: "Wind bite; heals self 50% of dmg.",
                },
                Skill {
                    name: "Tempest Gale",
                    element: Element::Wind,
                    sp_cost: 12,
                    target: SkillTarget::AllEnemies,
                    kind: SkillKind::Damage { power: 26 },
                    description: "Razor cyclones tear all foes.",
                },
                Skill {
                    name: "Feral Howl",
                    element: Element::Wind,
                    sp_cost: 8,
                    target: SkillTarget::SelfUnit,
                    kind: SkillKind::BuffAttack { turns: 3 },
                    description: "Boosts attack 35% for 3 turns.",
                },
            ],
            is_down: false,
            is_guarding: false,
            atk_buff_turns: 0,
            def_debuff_turns: 0,
            visual: ModelVisual {
                model_id: "mossfang",
                primary: [0.22, 0.70, 0.48, 1.0],
                scale: 1.02,
                hover_height: 0.0,
                is_boss_tier: false,
            },
            custom_blueprint: None,
        },
        Combatant {
            name: "Umbrax".to_string(),
            role: "Eclipse Reaper".to_string(),
            max_hp: 110,
            hp: 110,
            max_sp: 68,
            sp: 68,
            attack: 23,
            defense: 13,
            speed: 19,
            affinities: affinity_map(&[
                (Element::Shadow, Affinity::Null),
                (Element::Ice, Affinity::Resist),
                (Element::Electric, Affinity::Weak),
            ]),
            discovered_affinities: known_all(),
            skills: vec![
                Skill {
                    name: "Soul Reap",
                    element: Element::Shadow,
                    sp_cost: 0,
                    target: SkillTarget::SingleEnemy,
                    kind: SkillKind::SpSiphon { power: 19, sp_gain: 7 },
                    description: "Scythe slice that restores +7 SP.",
                },
                Skill {
                    name: "Eclipse Scythe",
                    element: Element::Shadow,
                    sp_cost: 7,
                    target: SkillTarget::SingleEnemy,
                    kind: SkillKind::Damage { power: 36 },
                    description: "Heavy crimson shadow cleave.",
                },
                Skill {
                    name: "Ruin Gaze",
                    element: Element::Shadow,
                    sp_cost: 12,
                    target: SkillTarget::AllEnemies,
                    kind: SkillKind::ArmorBreak { power: 22, turns: 3 },
                    description: "Hits all foes & breaks armor (3T).",
                },
                Skill {
                    name: "Glacier Reap",
                    element: Element::Ice,
                    sp_cost: 8,
                    target: SkillTarget::SingleEnemy,
                    kind: SkillKind::Damage { power: 35 },
                    description: "Freezing scythe execution.",
                },
            ],
            is_down: false,
            is_guarding: false,
            atk_buff_turns: 0,
            def_debuff_turns: 0,
            visual: ModelVisual {
                model_id: "umbrax",
                primary: [0.80, 0.14, 0.22, 1.0],
                scale: 1.02,
                hover_height: 0.22,
                is_boss_tier: false,
            },
            custom_blueprint: None,
        },
    ]
}

pub fn starter_party() -> Vec<Combatant> {
    let all = all_playable_fighters();
    vec![
        all[0].clone(),
        all[1].clone(),
        all[2].clone(),
        crate::custom_vessel::VesselBlueprint::default().build_combatant(),
    ]
}

pub fn starter_items() -> Vec<Item> {
    vec![
        Item {
            name: "Medicine",
            kind: ItemKind::HealHp(65),
            quantity: 3,
            description: "Restores 65 HP to active ally.",
        },
        Item {
            name: "Spirit Dew",
            kind: ItemKind::RestoreSp(25),
            quantity: 2,
            description: "Restores 25 SP to active ally.",
        },
        Item {
            name: "Revival Balm",
            kind: ItemKind::Revive(60),
            quantity: 1,
            description: "Revives a fallen ally with 60 HP.",
        },
    ]
}

pub fn encounter_waves() -> Vec<(&'static str, Vec<Combatant>)> {
    vec![
        (
            "Encounter I / Outer Shrine Steps",
            vec![ash_slime(), ember_imp()],
        ),
        (
            "Encounter II / Obsidian Cloister",
            vec![frost_wisp(), iron_golem(), gale_harpy()],
        ),
        (
            "Encounter III / Furnace Terrace (Mini-Boss)",
            vec![cinder_titan(), frost_wisp()],
        ),
        (
            "Encounter IV / High Sanctuary Altar (Final Boss)",
            vec![dread_knight(), abyss_acolyte()],
        ),
    ]
}

pub fn boss_rush_waves() -> Vec<(&'static str, Vec<Combatant>)> {
    vec![
        (
            "Boss Rush I / Iron Vanguard",
            vec![iron_golem(), gale_harpy(), ember_imp()],
        ),
        (
            "Boss Rush II / Furnace Warden",
            vec![cinder_titan(), abyss_acolyte()],
        ),
        (
            "Boss Rush III / Eclipse Overlords",
            vec![dread_knight(), cinder_titan()],
        ),
    ]
}

fn ash_slime() -> Combatant {
    Combatant {
        name: "Ash Slime".to_string(),
        role: "Obsidian ooze".to_string(),
        max_hp: 110,
        hp: 110,
        max_sp: 20,
        sp: 20,
        attack: 14,
        defense: 10,
        speed: 10,
        affinities: affinity_map(&[
            (Element::Fire, Affinity::Weak),
            (Element::Shadow, Affinity::Resist),
            (Element::Earth, Affinity::Resist),
        ]),
        discovered_affinities: HashMap::new(),
        skills: vec![
            Skill {
                name: "Cinder Slam",
                element: Element::Physical,
                sp_cost: 0,
                target: SkillTarget::SingleEnemy,
                kind: SkillKind::Damage { power: 18 },
                description: "Heavy ash impact.",
            },
            Skill {
                name: "Soot Spit",
                element: Element::Shadow,
                sp_cost: 4,
                target: SkillTarget::SingleEnemy,
                kind: SkillKind::Damage { power: 24 },
                description: "Corrosive shadow burst.",
            },
        ],
        is_down: false,
        is_guarding: false,
        atk_buff_turns: 0,
        def_debuff_turns: 0,
        visual: ModelVisual {
            model_id: "ash_slime",
            primary: [0.32, 0.34, 0.38, 1.0],
            scale: 1.05,
            hover_height: 0.0,
            is_boss_tier: false,
        },
        custom_blueprint: None,
    }
}

fn ember_imp() -> Combatant {
    Combatant {
        name: "Ember Imp".to_string(),
        role: "Cinder fiend".to_string(),
        max_hp: 105,
        hp: 105,
        max_sp: 25,
        sp: 25,
        attack: 16,
        defense: 9,
        speed: 14,
        affinities: affinity_map(&[
            (Element::Ice, Affinity::Weak),
            (Element::Earth, Affinity::Weak),
            (Element::Fire, Affinity::Resist),
        ]),
        discovered_affinities: HashMap::new(),
        skills: vec![
            Skill {
                name: "Claw",
                element: Element::Physical,
                sp_cost: 0,
                target: SkillTarget::SingleEnemy,
                kind: SkillKind::Damage { power: 16 },
                description: "Quick scratch.",
            },
            Skill {
                name: "Cinder Pop",
                element: Element::Fire,
                sp_cost: 5,
                target: SkillTarget::SingleEnemy,
                kind: SkillKind::Damage { power: 26 },
                description: "Fiery burst.",
            },
        ],
        is_down: false,
        is_guarding: false,
        atk_buff_turns: 0,
        def_debuff_turns: 0,
        visual: ModelVisual {
            model_id: "ember_imp",
            primary: [0.80, 0.18, 0.14, 1.0],
            scale: 1.0,
            hover_height: 0.0,
            is_boss_tier: false,
        },
        custom_blueprint: None,
    }
}

fn frost_wisp() -> Combatant {
    Combatant {
        name: "Frost Wisp".to_string(),
        role: "Shrine lantern".to_string(),
        max_hp: 115,
        hp: 115,
        max_sp: 35,
        sp: 35,
        attack: 17,
        defense: 11,
        speed: 15,
        affinities: affinity_map(&[
            (Element::Fire, Affinity::Weak),
            (Element::Earth, Affinity::Weak),
            (Element::Ice, Affinity::Null),
        ]),
        discovered_affinities: HashMap::new(),
        skills: vec![
            Skill {
                name: "Chill Touch",
                element: Element::Ice,
                sp_cost: 0,
                target: SkillTarget::SingleEnemy,
                kind: SkillKind::Damage { power: 19 },
                description: "Freezing graze.",
            },
            Skill {
                name: "Ice Shard",
                element: Element::Ice,
                sp_cost: 6,
                target: SkillTarget::SingleEnemy,
                kind: SkillKind::Damage { power: 28 },
                description: "Launches sharp frost.",
            },
        ],
        is_down: false,
        is_guarding: false,
        atk_buff_turns: 0,
        def_debuff_turns: 0,
        visual: ModelVisual {
            model_id: "frost_wisp",
            primary: [0.24, 0.64, 0.88, 1.0],
            scale: 1.0,
            hover_height: 0.35,
            is_boss_tier: false,
        },
        custom_blueprint: None,
    }
}

fn iron_golem() -> Combatant {
    Combatant {
        name: "Iron Golem".to_string(),
        role: "Heavy sentinel".to_string(),
        max_hp: 150,
        hp: 150,
        max_sp: 20,
        sp: 20,
        attack: 19,
        defense: 18,
        speed: 8,
        affinities: affinity_map(&[
            (Element::Electric, Affinity::Weak),
            (Element::Physical, Affinity::Resist),
            (Element::Earth, Affinity::Resist),
        ]),
        discovered_affinities: HashMap::new(),
        skills: vec![
            Skill {
                name: "Heavy Slam",
                element: Element::Physical,
                sp_cost: 0,
                target: SkillTarget::SingleEnemy,
                kind: SkillKind::Damage { power: 25 },
                description: "Crushing blow.",
            },
            Skill {
                name: "Power Charge",
                element: Element::Physical,
                sp_cost: 5,
                target: SkillTarget::SelfUnit,
                kind: SkillKind::BuffAttack { turns: 2 },
                description: "Raises ATK for 2 turns.",
            },
        ],
        is_down: false,
        is_guarding: false,
        atk_buff_turns: 0,
        def_debuff_turns: 0,
        visual: ModelVisual {
            model_id: "iron_golem",
            primary: [0.50, 0.54, 0.60, 1.0],
            scale: 1.12,
            hover_height: 0.0,
            is_boss_tier: true,
        },
        custom_blueprint: None,
    }
}

fn gale_harpy() -> Combatant {
    Combatant {
        name: "Gale Harpy".to_string(),
        role: "Sky hunter".to_string(),
        max_hp: 115,
        hp: 115,
        max_sp: 30,
        sp: 30,
        attack: 18,
        defense: 11,
        speed: 20,
        affinities: affinity_map(&[
            (Element::Ice, Affinity::Weak),
            (Element::Electric, Affinity::Weak),
            (Element::Wind, Affinity::Resist),
            (Element::Earth, Affinity::Null),
        ]),
        discovered_affinities: HashMap::new(),
        skills: vec![
            Skill {
                name: "Talon Dive",
                element: Element::Physical,
                sp_cost: 0,
                target: SkillTarget::SingleEnemy,
                kind: SkillKind::Damage { power: 20 },
                description: "Fast aerial strike.",
            },
            Skill {
                name: "Wind Slash",
                element: Element::Wind,
                sp_cost: 6,
                target: SkillTarget::SingleEnemy,
                kind: SkillKind::Damage { power: 27 },
                description: "Slicing gale.",
            },
        ],
        is_down: false,
        is_guarding: false,
        atk_buff_turns: 0,
        def_debuff_turns: 0,
        visual: ModelVisual {
            model_id: "gale_harpy",
            primary: [0.20, 0.66, 0.46, 1.0],
            scale: 1.0,
            hover_height: 0.45,
            is_boss_tier: false,
        },
        custom_blueprint: None,
    }
}

fn cinder_titan() -> Combatant {
    Combatant {
        name: "Cinder Titan".to_string(),
        role: "Furnace colossus".to_string(),
        max_hp: 235,
        hp: 235,
        max_sp: 45,
        sp: 45,
        attack: 22,
        defense: 17,
        speed: 11,
        affinities: affinity_map(&[
            (Element::Ice, Affinity::Weak),
            (Element::Wind, Affinity::Weak),
            (Element::Fire, Affinity::Null),
            (Element::Physical, Affinity::Resist),
            (Element::Earth, Affinity::Resist),
        ]),
        discovered_affinities: HashMap::new(),
        skills: vec![
            Skill {
                name: "Magma Fist",
                element: Element::Fire,
                sp_cost: 0,
                target: SkillTarget::SingleEnemy,
                kind: SkillKind::Damage { power: 25 },
                description: "Blazing colossus slam.",
            },
            Skill {
                name: "Caldera Burst",
                element: Element::Fire,
                sp_cost: 7,
                target: SkillTarget::SingleEnemy,
                kind: SkillKind::Damage { power: 34 },
                description: "Erupting furnace blast.",
            },
            Skill {
                name: "Stoke Core",
                element: Element::Fire,
                sp_cost: 6,
                target: SkillTarget::SelfUnit,
                kind: SkillKind::BuffAttack { turns: 2 },
                description: "Overcharges ATK for 2 turns.",
            },
        ],
        is_down: false,
        is_guarding: false,
        atk_buff_turns: 0,
        def_debuff_turns: 0,
        visual: ModelVisual {
            model_id: "cinder_titan",
            primary: [0.92, 0.36, 0.12, 1.0],
            scale: 1.14,
            hover_height: 0.0,
            is_boss_tier: true,
        },
        custom_blueprint: None,
    }
}

fn dread_knight() -> Combatant {
    Combatant {
        name: "Dread Knight".to_string(),
        role: "Sanctuary warden".to_string(),
        max_hp: 270,
        hp: 270,
        max_sp: 50,
        sp: 50,
        attack: 23,
        defense: 16,
        speed: 15,
        affinities: affinity_map(&[
            (Element::Electric, Affinity::Weak),
            (Element::Wind, Affinity::Weak),
            (Element::Physical, Affinity::Resist),
            (Element::Shadow, Affinity::Null),
        ]),
        discovered_affinities: HashMap::new(),
        skills: vec![
            Skill {
                name: "Cursed Blade",
                element: Element::Physical,
                sp_cost: 0,
                target: SkillTarget::SingleEnemy,
                kind: SkillKind::Damage { power: 24 },
                description: "Heavy dark-forged cleave.",
            },
            Skill {
                name: "Abyssal Pulse",
                element: Element::Shadow,
                sp_cost: 8,
                target: SkillTarget::SingleEnemy,
                kind: SkillKind::Damage { power: 34 },
                description: "Crushing shadow wave.",
            },
            Skill {
                name: "Frost Edge",
                element: Element::Ice,
                sp_cost: 7,
                target: SkillTarget::SingleEnemy,
                kind: SkillKind::Damage { power: 30 },
                description: "Chilling blade strike.",
            },
        ],
        is_down: false,
        is_guarding: false,
        atk_buff_turns: 0,
        def_debuff_turns: 0,
        visual: ModelVisual {
            model_id: "dread_knight",
            primary: [0.78, 0.09, 0.14, 1.0],
            scale: 1.18,
            hover_height: 0.0,
            is_boss_tier: true,
        },
        custom_blueprint: None,
    }
}

fn abyss_acolyte() -> Combatant {
    Combatant {
        name: "Abyss Acolyte".to_string(),
        role: "Shrine cultist".to_string(),
        max_hp: 145,
        hp: 145,
        max_sp: 45,
        sp: 45,
        attack: 19,
        defense: 12,
        speed: 17,
        affinities: affinity_map(&[
            (Element::Fire, Affinity::Weak),
            (Element::Shadow, Affinity::Weak),
            (Element::Earth, Affinity::Weak),
            (Element::Electric, Affinity::Resist),
        ]),
        discovered_affinities: HashMap::new(),
        skills: vec![
            Skill {
                name: "Spark Hex",
                element: Element::Electric,
                sp_cost: 6,
                target: SkillTarget::SingleEnemy,
                kind: SkillKind::Damage { power: 28 },
                description: "Crackling curse.",
            },
            Skill {
                name: "Rite of Mend",
                element: Element::Shadow,
                sp_cost: 8,
                target: SkillTarget::SelfUnit,
                kind: SkillKind::Heal { amount: 40 },
                description: "Heals self for 40 HP.",
            },
        ],
        is_down: false,
        is_guarding: false,
        atk_buff_turns: 0,
        def_debuff_turns: 0,
        visual: ModelVisual {
            model_id: "abyss_acolyte",
            primary: [0.72, 0.24, 0.20, 1.0],
            scale: 1.02,
            hover_height: 0.20,
            is_boss_tier: false,
        },
        custom_blueprint: None,
    }
}
