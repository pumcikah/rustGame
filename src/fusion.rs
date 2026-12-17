use std::path::{Path, PathBuf};

use crate::types::Element;

/// Number of premade base Vessels (indices 0..9 in `canonical_vessel_catalog()`).
pub const PREMADE_COUNT: usize = 9;
/// First canonical index for fused Nature-Combo Vessels (indices 9..17).
pub const FUSION_BASE_IDX: usize = 9;
pub const FUSION_COUNT: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FusionRecipe {
    pub combo_name: &'static str,
    pub formula_label: &'static str,
    pub result_idx: usize,
    pub flavor: &'static str,
}

/// Primary elemental nature of each premade Vessel (indices 0..9).
pub fn premade_nature(idx: usize) -> Element {
    match idx {
        0 => Element::Fire,     // Pyrokit
        1 => Element::Electric, // Voltgeist
        2 => Element::Ice,      // Aqualynx
        3 => Element::Fire,     // Solblade (Radiant Flame)
        4 => Element::Wind,     // Mossfang
        5 => Element::Shadow,   // Umbrax
        6 => Element::Earth,    // Craghorn
        7 => Element::Wind,     // Zephyra
        8 => Element::Ice,      // Cryovex
        _ => Element::Physical,
    }
}

pub fn is_fused_idx(idx: usize) -> bool {
    idx >= FUSION_BASE_IDX && idx < FUSION_BASE_IDX + FUSION_COUNT
}

/// Returns the Nature-Combo Fusion recipe when combining two different premade Vessels.
/// Requires two DIFFERENT elemental natures (e.g. Earth + Fire = Lava -> Magmarok).
pub fn preview_fusion(a: usize, b: usize) -> Option<FusionRecipe> {
    if a == b || a >= PREMADE_COUNT || b >= PREMADE_COUNT {
        return None;
    }
    let ea = premade_nature(a);
    let eb = premade_nature(b);
    if ea == eb {
        return None;
    }

    let has = |x: Element, y: Element| (ea == x && eb == y) || (ea == y && eb == x);

    if has(Element::Earth, Element::Fire) {
        Some(FusionRecipe {
            combo_name: "LAVA",
            formula_label: "EARTH + FIRE = LAVA",
            result_idx: FUSION_BASE_IDX, // 9: Magmarok
            flavor: "Molten volcanic colossus. Nulls Fire, cracks DEF, erupts Caldera Burst.",
        })
    } else if has(Element::Ice, Element::Wind) {
        Some(FusionRecipe {
            combo_name: "BLIZZARD",
            formula_label: "ICE + WIND = BLIZZARD",
            result_idx: FUSION_BASE_IDX + 1, // 10: Glacialis
            flavor: "Diamond-winged frost seraph. Nulls Ice, drains HP, heals full pact.",
        })
    } else if has(Element::Electric, Element::Fire) {
        Some(FusionRecipe {
            combo_name: "PLASMA",
            formula_label: "ELEC + FIRE = PLASMA",
            result_idx: FUSION_BASE_IDX + 2, // 11: Plasmavex
            flavor: "Superheated lightning archon. Nulls Electric, siphons SP, high SPD.",
        })
    } else if has(Element::Earth, Element::Wind) {
        Some(FusionRecipe {
            combo_name: "SANDSTORM",
            formula_label: "EARTH + WIND = SANDSTORM",
            result_idx: FUSION_BASE_IDX + 3, // 12: Dunewraith
            flavor: "Desert jackal pharaoh. Nulls Wind, breaks armor, sweeps desert gales.",
        })
    } else if has(Element::Shadow, Element::Fire) {
        Some(FusionRecipe {
            combo_name: "HELLFIRE",
            formula_label: "SHADOW + FIRE = HELLFIRE",
            result_idx: FUSION_BASE_IDX + 4, // 13: Ashreaper
            flavor: "Flaming-antler eclipse lord. Nulls Shadow, drains HP & incinerates all.",
        })
    } else if has(Element::Electric, Element::Ice) {
        Some(FusionRecipe {
            combo_name: "SUPERCONDUCTOR",
            formula_label: "ELEC + ICE = SUPERCONDUCTOR",
            result_idx: FUSION_BASE_IDX + 5, // 14: Cryostat
            flavor: "Magnetic rail-valkyrie. Nulls Ice, siphons +9 SP, shatters armor.",
        })
    } else if ea == Element::Shadow || eb == Element::Shadow {
        Some(FusionRecipe {
            combo_name: "OBSIDIAN",
            formula_label: "SHADOW + NATURE = OBSIDIAN",
            result_idx: FUSION_BASE_IDX + 6, // 15: Umbralith
            flavor: "Void-glass monolith knight. Massive HP/DEF, Nulls Shadow, team bastion.",
        })
    } else {
        // Fire+Ice, Fire+Wind, Earth+Ice, Earth+Electric, Electric+Wind -> Steam / Thermal!
        Some(FusionRecipe {
            combo_name: "STEAM",
            formula_label: "THERMAL + NATURE = STEAM",
            result_idx: FUSION_BASE_IDX + 7, // 16: Vaporion
            flavor: "Alchemical boiler wraith. Resists Fire & Ice, thermal armor-break & heal.",
        })
    }
}

/// Persistent state of permanently sacrificed premade Vessels & unlocked Nature-Combo Fusions.
/// Saved beside `Ashveil.exe` in `roster_fusion.cfg`, and fully restorable via `reset()`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RosterFusionState {
    pub sacrificed: Vec<usize>,
    pub unlocked_fusions: Vec<usize>,
}

impl RosterFusionState {
    pub fn is_sacrificed(&self, idx: usize) -> bool {
        self.sacrificed.contains(&idx)
    }

    pub fn is_unlocked_fusion(&self, idx: usize) -> bool {
        self.unlocked_fusions.contains(&idx)
    }

    /// All currently usable roster indices (surviving premades + unlocked fusions).
    pub fn available_indices(&self) -> Vec<usize> {
        let mut out = Vec::new();
        for i in 0..PREMADE_COUNT {
            if !self.is_sacrificed(i) {
                out.push(i);
            }
        }
        for &f in &self.unlocked_fusions {
            if is_fused_idx(f) && !out.contains(&f) {
                out.push(f);
            }
        }
        out
    }

    pub fn can_fuse(&self, a: usize, b: usize) -> Result<FusionRecipe, &'static str> {
        if a >= PREMADE_COUNT || b >= PREMADE_COUNT {
            return Err("Only premade Vessels can be sacrificed in fusion.");
        }
        if a == b {
            return Err("Pick two different premade Vessels.");
        }
        if self.is_sacrificed(a) || self.is_sacrificed(b) {
            return Err("One of those Vessels has already been sacrificed.");
        }
        if self.available_indices().len() <= 3 {
            return Err("Must keep at least 3 Vessels for Slots 1-3 (use Reset Roster).");
        }
        let recipe = preview_fusion(a, b)
            .ok_or("Pick two Vessels with DIFFERENT elemental natures!")?;
        if self.is_unlocked_fusion(recipe.result_idx) {
            return Err("You have already forged this Nature Combo!");
        }
        Ok(recipe)
    }

    /// Permanently sacrifices premade Vessels `a` and `b` to unlock their Nature-Combo Fusion!
    pub fn execute_fusion(&mut self, a: usize, b: usize) -> Result<FusionRecipe, &'static str> {
        let recipe = self.can_fuse(a, b)?;
        self.sacrificed.push(a);
        self.sacrificed.push(b);
        self.sacrificed.sort_unstable();
        self.sacrificed.dedup();
        self.unlocked_fusions.push(recipe.result_idx);
        self.unlocked_fusions.sort_unstable();
        self.unlocked_fusions.dedup();
        Ok(recipe)
    }

    /// Wipes all fusions and restores all 9 premade Vessels!
    pub fn reset(&mut self) {
        self.sacrificed.clear();
        self.unlocked_fusions.clear();
    }

    #[allow(dead_code)]
    pub fn serialize(&self) -> String {
        let sac = self
            .sacrificed
            .iter()
            .map(|i| i.to_string())
            .collect::<Vec<_>>()
            .join(",");
        let unl = self
            .unlocked_fusions
            .iter()
            .map(|i| i.to_string())
            .collect::<Vec<_>>()
            .join(",");
        format!("sacrificed={}\nunlocked={}\n", sac, unl)
    }

    #[allow(dead_code)]
    pub fn deserialize(text: &str) -> Self {
        let mut s = Self::default();
        for line in text.lines() {
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let parse_list = |raw: &str| -> Vec<usize> {
                raw.split(',')
                    .filter_map(|p| p.trim().parse::<usize>().ok())
                    .collect()
            };
            match k.trim() {
                "sacrificed" => {
                    s.sacrificed = parse_list(v)
                        .into_iter()
                        .filter(|&i| i < PREMADE_COUNT)
                        .collect();
                    s.sacrificed.sort_unstable();
                    s.sacrificed.dedup();
                }
                "unlocked" => {
                    s.unlocked_fusions = parse_list(v)
                        .into_iter()
                        .filter(|&i| is_fused_idx(i))
                        .collect();
                    s.unlocked_fusions.sort_unstable();
                    s.unlocked_fusions.dedup();
                }
                _ => {}
            }
        }
        // Safety guard: if corrupt save left fewer than 3 roster Vessels, reset cleanly.
        if s.available_indices().len() < 3 {
            s.reset();
        }
        s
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
}

pub fn fusion_save_path() -> PathBuf {
    #[cfg(not(target_arch = "wasm32"))]
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            return dir.join("roster_fusion.cfg");
        }
    }
    PathBuf::from("roster_fusion.cfg")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn earth_plus_fire_fuses_into_lava_magmarok_and_sacrifices_both_parents() {
        let mut state = RosterFusionState::default();
        assert_eq!(state.available_indices().len(), PREMADE_COUNT);

        // Craghorn (6, Earth) + Pyrokit (0, Fire) -> Magmarok (9, Lava)
        let recipe = state.execute_fusion(6, 0).unwrap();
        assert_eq!(recipe.combo_name, "LAVA");
        assert_eq!(recipe.result_idx, FUSION_BASE_IDX);
        assert!(state.is_sacrificed(6), "Craghorn must be permanently sacrificed");
        assert!(state.is_sacrificed(0), "Pyrokit must be permanently sacrificed");
        assert!(state.is_unlocked_fusion(9), "Magmarok must be unlocked");
        assert_eq!(state.available_indices().len(), PREMADE_COUNT - 1);
        assert!(!state.available_indices().contains(&0));
        assert!(!state.available_indices().contains(&6));
        assert!(state.available_indices().contains(&9));

        // Cannot re-fuse a sacrificed Vessel
        assert!(state.execute_fusion(0, 2).is_err());

        // Reset restores all 9 premade Vessels and clears fusions!
        state.reset();
        assert_eq!(state.available_indices().len(), PREMADE_COUNT);
        assert!(state.unlocked_fusions.is_empty());
        assert!(state.sacrificed.is_empty());
    }

    #[test]
    fn same_element_cannot_fuse_and_persistence_roundtrips() {
        let mut state = RosterFusionState::default();
        // Pyrokit (0, Fire) + Solblade (3, Fire) -> same nature rejected
        assert!(state.can_fuse(0, 3).is_err());

        // Fuse Ice + Wind -> Blizzard (Glacialis)
        let r1 = state.execute_fusion(2, 7).unwrap();
        assert_eq!(r1.combo_name, "BLIZZARD");
        // Fuse Shadow + Fire -> Hellfire (Ashreaper)
        let r2 = state.execute_fusion(5, 0).unwrap();
        assert_eq!(r2.combo_name, "HELLFIRE");

        let serialized = state.serialize();
        let restored = RosterFusionState::deserialize(&serialized);
        assert_eq!(restored, state);
    }
}
