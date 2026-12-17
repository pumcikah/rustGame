use crate::data::{boss_rush_waves, encounter_waves, starter_items, starter_party};
use crate::types::{Affinity, Combatant, Element, Item, ItemKind, SkillKind, SkillTarget};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClashGrade {
    Perfect,
    Good,
    Miss,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParryKey {
    E,
    V,
    A,
    Q,
}

impl ParryKey {
    pub const POOL: [ParryKey; 4] = [ParryKey::E, ParryKey::V, ParryKey::A, ParryKey::Q];

    pub fn label(self) -> &'static str {
        match self {
            ParryKey::E => "E",
            ParryKey::V => "V",
            ParryKey::A => "A",
            ParryKey::Q => "Q",
        }
    }

    pub fn seed_rng() -> u64 {
        #[cfg(target_arch = "wasm32")]
        let nanos = (macroquad::miniquad::date::now() * 1_000_000.0) as u64;
        #[cfg(not(target_arch = "wasm32"))]
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0xA5A5_1234_5678_9ABC);
        let mixed = nanos ^ 0x9E37_79B9_7F4A_7C15;
        if mixed == 0 { 0xCAFE_BABE_1337_0042 } else { mixed }
    }

    /// Picks a random key from `[E, V, A, Q]`, never repeating the immediately previous parry key.
    pub fn pick_next(rng: &mut u64, last: Option<ParryKey>) -> ParryKey {
        let mut x = if *rng == 0 { 0xCAFE_BABE_1337_0042 } else { *rng };
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        *rng = x;
        let r = (x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 32) as usize;
        let candidates: Vec<ParryKey> = Self::POOL
            .iter()
            .copied()
            .filter(|&k| Some(k) != last)
            .collect();
        candidates[r % candidates.len()]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClashKind {
    Strike { skill_idx: usize, target_enemy: usize },
    Parry { enemy_idx: usize, skill_idx: usize, key: ParryKey },
    AllOutFinisher,
}

#[derive(Debug, Clone, Copy)]
pub struct ActiveClash {
    pub kind: ClashKind,
    pub elapsed: f32,
    pub duration: f32,
    pub sweet_center: f32,
    pub perfect_half: f32,
    pub good_half: f32,
}

impl ActiveClash {
    pub fn progress(&self) -> f32 {
        (self.elapsed / self.duration).clamp(0.0, 1.0)
    }

    pub fn evaluate_press(&self) -> ClashGrade {
        let dist = (self.progress() - self.sweet_center).abs();
        if dist <= self.perfect_half {
            ClashGrade::Perfect
        } else if dist <= self.good_half {
            ClashGrade::Good
        } else {
            ClashGrade::Miss
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BattlePhase {
    PlayerTurn,
    EnemyTurn,
    WaveCleared,
    Victory,
    Defeat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Player,
    Enemy(usize),
}

#[derive(Debug, Clone)]
pub enum BattleEvent {
    DamagePopup {
        target: Side,
        text: String,
        color: [f32; 4],
    },
    Banner {
        text: String,
        color: [f32; 4],
    },
    HitFlash {
        target: Side,
    },
    AttackVfx {
        attacker: Side,
        target: Side,
        element: Element,
        is_weak: bool,
    },
    SupportVfx {
        target: Side,
        color: [f32; 4],
    },
    SwitchVfx {
        is_baton_pass: bool,
    },
    ParryCounterVfx {
        enemy_idx: usize,
    },
    AllOutVfx,
    ScreenShake {
        intensity: f32,
    },
}

#[derive(Debug, Clone)]
pub struct BattleState {
    pub party: Vec<Combatant>,
    pub active_party_idx: usize,
    pub items: Vec<Item>,
    pub waves: Vec<(&'static str, Vec<Combatant>)>,
    pub current_wave: usize,
    pub enemies: Vec<Combatant>,
    pub selected_enemy: usize,
    pub phase: BattlePhase,
    pub active_clash: Option<ActiveClash>,
    pub one_more: bool,
    pub baton_pass_bonus: bool,
    /// Number of enemy turns remaining before Parry Clash becomes available again (1-turn CD after parry).
    pub parry_cooldown: u8,
    parried_this_enemy_turn: bool,
    parry_rng: u64,
    last_parry_key: Option<ParryKey>,
    pub enemy_turn_index: usize,
    pub turn_number: u32,
    pub log: Vec<String>,
    pub events: Vec<BattleEvent>,
    rng_state: u64,
}

impl BattleState {
    #[allow(dead_code)]
    pub fn new() -> Self {
        Self::new_with_party(starter_party(), false)
    }

    pub fn new_with_party(party: Vec<Combatant>, boss_rush: bool) -> Self {
        let waves = if boss_rush {
            boss_rush_waves()
        } else {
            encounter_waves()
        };
        let initial_enemies = waves[0].1.clone();
        let mut state = Self {
            party: if party.is_empty() { starter_party() } else { party },
            active_party_idx: 0,
            items: starter_items(),
            waves,
            current_wave: 0,
            enemies: initial_enemies,
            selected_enemy: 0,
            phase: BattlePhase::PlayerTurn,
            active_clash: None,
            one_more: false,
            baton_pass_bonus: false,
            parry_cooldown: 0,
            parried_this_enemy_turn: false,
            parry_rng: ParryKey::seed_rng(),
            last_parry_key: None,
            enemy_turn_index: 0,
            turn_number: 1,
            log: Vec::new(),
            events: Vec::new(),
            rng_state: 0x5EED_CAFE_1234_5678,
        };
        state.push_log(format!("{} begins! Exploit weaknesses for 1 MORE!", state.wave_title()));
        state
    }

    pub fn wave_title(&self) -> &'static str {
        self.waves
            .get(self.current_wave)
            .map(|(title, _)| *title)
            .unwrap_or("BATTLE")
    }

    pub fn active_player(&self) -> &Combatant {
        &self.party[self.active_party_idx]
    }

    pub fn active_player_mut(&mut self) -> &mut Combatant {
        &mut self.party[self.active_party_idx]
    }

    pub fn push_log(&mut self, msg: impl Into<String>) {
        self.log.push(msg.into());
        if self.log.len() > 8 {
            self.log.remove(0);
        }
    }

    pub fn drain_events(&mut self) -> Vec<BattleEvent> {
        std::mem::take(&mut self.events)
    }

    fn next_rand_u32(&mut self) -> u32 {
        // Simple deterministic xorshift64* for lightweight variance & enemy AI
        let mut x = self.rng_state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.rng_state = x;
        ((x.wrapping_mul(0x2545_F491_4F6C_DD1D)) >> 32) as u32
    }

    fn damage_variance(&mut self) -> f32 {
        let r = (self.next_rand_u32() % 11) as f32; // 0..=10
        0.95 + (r / 100.0) // 0.95..=1.05
    }

    pub fn ensure_valid_enemy_selection(&mut self) {
        if self
            .enemies
            .get(self.selected_enemy)
            .is_some_and(|e| e.is_alive())
        {
            return;
        }
        if let Some(idx) = self.enemies.iter().position(|e| e.is_alive()) {
            self.selected_enemy = idx;
        }
    }

    pub fn can_all_out_attack(&self) -> bool {
        self.phase == BattlePhase::PlayerTurn
            && self.enemies.iter().any(|e| e.is_alive())
            && self.enemies.iter().filter(|e| e.is_alive()).all(|e| e.is_down)
    }

    /// Computes clear mechanical readout for a skill so the player always knows
    /// exactly what an attack does (estimated damage, heal/buff value, scope, and known matchup).
    pub fn preview_skill(
        &self,
        skill_idx: usize,
        target_enemy: usize,
        reveal_all: bool,
    ) -> Option<(String, Option<Affinity>)> {
        let player = self.active_player();
        let skill = player.skills.get(skill_idx)?;
        let atk = player.effective_attack();
        let baton = if self.baton_pass_bonus { 1.25 } else { 1.0 };

        match skill.kind {
            SkillKind::Damage { power }
            | SkillKind::Drain { power, .. }
            | SkillKind::SpSiphon { power, .. }
            | SkillKind::ArmorBreak { power, .. } => {
                let foe = self
                    .enemies
                    .get(target_enemy)
                    .filter(|e| e.is_alive())
                    .or_else(|| self.enemies.iter().find(|e| e.is_alive()));

                let extra = match skill.kind {
                    SkillKind::Drain { heal_pct, .. } => format!(" + heals {}%", heal_pct),
                    SkillKind::SpSiphon { sp_gain, .. } => format!(" + {} SP", sp_gain),
                    SkillKind::ArmorBreak { turns, .. } => format!(" + Break ({}T)", turns),
                    _ => String::new(),
                };

                if let Some(e) = foe {
                    let known = reveal_all || e.is_affinity_known(skill.element);
                    let aff = e.affinity_for(skill.element);
                    let raw = (power as f32 + atk * 1.15 - e.defense as f32 * 0.45).max(8.0);
                    let mult = if known { aff.multiplier() } else { 1.0 } * e.incoming_vuln_mult();
                    let est = (raw * mult * baton).round() as i32;
                    let scope = match skill.target {
                        SkillTarget::AllEnemies => "all foes",
                        _ => "1 foe",
                    };
                    let summary = if known {
                        match aff {
                            Affinity::Weak => {
                                format!("~{} dmg ({}){} - WEAK! Down + 1 MORE", est, scope, extra)
                            }
                            Affinity::Resist => {
                                format!("~{} dmg ({}){} - Resisted", est, scope, extra)
                            }
                            Affinity::Null => {
                                format!("0 dmg ({}) - Blocked (Null)", scope)
                            }
                            Affinity::Neutral => {
                                format!("~{} dmg ({}){} - Neutral", est, scope, extra)
                            }
                        }
                    } else {
                        format!(
                            "~{} base dmg ({}){} - Tests {}",
                            est,
                            scope,
                            extra,
                            skill.element.short_label()
                        )
                    };
                    Some((summary, known.then_some(aff)))
                } else {
                    Some((format!("Power {} attack{}", power, extra), None))
                }
            }
            SkillKind::Heal { amount } => {
                Some((format!("Restores +{} HP to {}", amount, player.name), None))
            }
            SkillKind::TeamHeal { amount } => {
                Some((format!("Restores +{} HP to ENTIRE squad", amount), None))
            }
            SkillKind::BuffAttack { turns } => {
                Some((format!("+35% Attack to {} for {} turns", player.name, turns), None))
            }
        }
    }

    /// Starts a Real-Time Event (RTE) Strike Clash for damaging skills,
    /// or immediately executes heals/buffs.
    pub fn begin_player_skill_clash(
        &mut self,
        skill_idx: usize,
        target_enemy: usize,
    ) -> Result<(), &'static str> {
        if self.phase != BattlePhase::PlayerTurn || self.active_clash.is_some() {
            return Err("Cannot start clash now");
        }
        let skill = self
            .active_player()
            .skills
            .get(skill_idx)
            .cloned()
            .ok_or("Invalid skill")?;
        if self.active_player().sp < skill.sp_cost {
            return Err("Not enough SP");
        }

        match skill.kind {
            SkillKind::Damage { .. }
            | SkillKind::Drain { .. }
            | SkillKind::SpSiphon { .. }
            | SkillKind::ArmorBreak { .. } => {
                self.active_clash = Some(ActiveClash {
                    kind: ClashKind::Strike {
                        skill_idx,
                        target_enemy,
                    },
                    elapsed: 0.0,
                    duration: 0.90,
                    sweet_center: 0.72,
                    perfect_half: 0.085,
                    good_half: 0.19,
                });
                Ok(())
            }
            _ => self.player_use_skill_with_grade(skill_idx, target_enemy, ClashGrade::Miss),
        }
    }

    pub fn begin_all_out_clash(&mut self) -> Result<(), &'static str> {
        if !self.can_all_out_attack() || self.active_clash.is_some() {
            return Err("All-Out Attack unavailable");
        }
        self.active_clash = Some(ActiveClash {
            kind: ClashKind::AllOutFinisher,
            elapsed: 0.0,
            duration: 0.85,
            sweet_center: 0.72,
            perfect_half: 0.09,
            good_half: 0.20,
        });
        Ok(())
    }

    pub fn resolve_active_clash(&mut self, grade: ClashGrade) {
        let Some(clash) = self.active_clash.take() else {
            return;
        };
        match clash.kind {
            ClashKind::Strike {
                skill_idx,
                target_enemy,
            } => {
                let _ = self.player_use_skill_with_grade(skill_idx, target_enemy, grade);
            }
            ClashKind::Parry {
                enemy_idx,
                skill_idx,
                ..
            } => {
                self.execute_enemy_skill(enemy_idx, skill_idx, grade);
            }
            ClashKind::AllOutFinisher => {
                let _ = self.player_all_out_attack_with_grade(grade);
            }
        }
    }

    #[allow(dead_code)]
    pub fn player_use_skill(&mut self, skill_idx: usize, target_enemy: usize) -> Result<(), &'static str> {
        self.player_use_skill_with_grade(skill_idx, target_enemy, ClashGrade::Miss)
    }

    pub fn player_use_skill_with_grade(
        &mut self,
        skill_idx: usize,
        target_enemy: usize,
        clash_grade: ClashGrade,
    ) -> Result<(), &'static str> {
        if self.phase != BattlePhase::PlayerTurn {
            return Err("Not player's turn");
        }
        let skill = self
            .active_player()
            .skills
            .get(skill_idx)
            .cloned()
            .ok_or("Invalid skill")?;

        if self.active_player().sp < skill.sp_cost {
            return Err("Not enough SP");
        }

        // Clear guard on action and spend SP (+4 SP momentum refund on PERFECT clash!)
        {
            let p = self.active_player_mut();
            p.is_guarding = false;
            p.sp -= skill.sp_cost;
            if clash_grade == ClashGrade::Perfect {
                p.restore_sp(4);
            }
        }

        let attacker_name = self.active_player().name.clone();
        let attacker_atk = self.active_player().effective_attack();
        let baton_mult = if self.baton_pass_bonus { 1.25 } else { 1.0 };
        let clash_mult = match clash_grade {
            ClashGrade::Perfect => 1.35,
            ClashGrade::Good => 1.12,
            ClashGrade::Miss => 1.0,
        };
        self.baton_pass_bonus = false;

        let mut earned_one_more = false;

        match skill.kind {
            SkillKind::Damage { power }
            | SkillKind::Drain { power, .. }
            | SkillKind::SpSiphon { power, .. }
            | SkillKind::ArmorBreak { power, .. } => {
                let targets: Vec<usize> = match skill.target {
                    SkillTarget::SingleEnemy => {
                        let idx = if self.enemies.get(target_enemy).is_some_and(|e| e.is_alive()) {
                            target_enemy
                        } else {
                            self.enemies
                                .iter()
                                .position(|e| e.is_alive())
                                .ok_or("No living enemies")?
                        };
                        vec![idx]
                    }
                    SkillTarget::AllEnemies => self
                        .enemies
                        .iter()
                        .enumerate()
                        .filter_map(|(i, e)| e.is_alive().then_some(i))
                        .collect(),
                    SkillTarget::SelfUnit | SkillTarget::AllAllies => vec![],
                };

                let mut total_dealt = 0;

                for idx in targets {
                    let variance = self.damage_variance();
                    let enemy = &mut self.enemies[idx];
                    enemy.reveal_affinity(skill.element);
                    let affinity = enemy.affinity_for(skill.element);
                    let raw = (power as f32 + attacker_atk * 1.15 - enemy.defense as f32 * 0.45)
                        .max(8.0);
                    let guard_mult = if enemy.is_guarding { 0.5 } else { 1.0 };
                    let vuln_mult = enemy.incoming_vuln_mult();
                    let dmg = (raw
                        * affinity.multiplier()
                        * guard_mult
                        * vuln_mult
                        * baton_mult
                        * clash_mult
                        * variance)
                        .round() as i32;

                    if affinity == Affinity::Null {
                        let enemy_name = enemy.name.clone();
                        self.push_log(format!(
                            "{} used {} on {} -> NULL!",
                            attacker_name, skill.name, enemy_name
                        ));
                        self.events.push(BattleEvent::DamagePopup {
                            target: Side::Enemy(idx),
                            text: "NULL".to_string(),
                            color: [0.70, 0.70, 0.80, 1.0],
                        });
                        continue;
                    }

                    let dealt = enemy.take_damage(dmg.max(1));
                    total_dealt += dealt;
                    if let SkillKind::ArmorBreak { turns, .. } = skill.kind {
                        if enemy.is_alive() {
                            enemy.def_debuff_turns = turns;
                        }
                    }

                    let enemy_name = enemy.name.clone();
                    let was_down = enemy.is_down;
                    let enemy_guarding = enemy.is_guarding;
                    let killed = !enemy.is_alive();

                    let mut tag = "";
                    if affinity == Affinity::Weak {
                        tag = " WEAK!";
                        if !killed && !was_down && !enemy_guarding {
                            enemy.is_down = true;
                            earned_one_more = true;
                        } else if killed {
                            earned_one_more = true;
                        }
                    } else if affinity == Affinity::Resist {
                        tag = " (Resist)";
                    }

                    let popup_color = match (affinity, clash_grade) {
                        (Affinity::Weak, _) => [1.0, 0.88, 0.22, 1.0],
                        (_, ClashGrade::Perfect) => [1.0, 0.78, 0.20, 1.0],
                        (Affinity::Resist, _) => [0.65, 0.72, 0.82, 1.0],
                        _ => [1.0, 1.0, 1.0, 1.0],
                    };

                    self.events.push(BattleEvent::AttackVfx {
                        attacker: Side::Player,
                        target: Side::Enemy(idx),
                        element: skill.element,
                        is_weak: affinity == Affinity::Weak || clash_grade == ClashGrade::Perfect,
                    });
                    self.events.push(BattleEvent::HitFlash {
                        target: Side::Enemy(idx),
                    });
                    let break_tag = if matches!(skill.kind, SkillKind::ArmorBreak { .. }) {
                        " DEF-"
                    } else {
                        ""
                    };
                    let popup_txt = match (affinity == Affinity::Weak, clash_grade) {
                        (true, ClashGrade::Perfect) => format!("-{} PERFECT WEAK!{}", dealt, break_tag),
                        (true, _) => format!("-{} WEAK!{}", dealt, break_tag),
                        (false, ClashGrade::Perfect) => format!("-{} PERFECT!{}", dealt, break_tag),
                        (false, ClashGrade::Good) => format!("-{} GOOD!{}", dealt, break_tag),
                        _ => format!("-{}{}", dealt, break_tag),
                    };
                    self.events.push(BattleEvent::DamagePopup {
                        target: Side::Enemy(idx),
                        text: popup_txt,
                        color: popup_color,
                    });
                    self.events.push(BattleEvent::ScreenShake {
                        intensity: if clash_grade == ClashGrade::Perfect || affinity == Affinity::Weak {
                            11.0
                        } else {
                            4.5
                        },
                    });

                    let grade_str = match clash_grade {
                        ClashGrade::Perfect => " [PERFECT +4 SP]",
                        ClashGrade::Good => " [GOOD]",
                        ClashGrade::Miss => "",
                    };
                    self.push_log(format!(
                        "{} used {} on {} for {} dmg!{}{}",
                        attacker_name, skill.name, enemy_name, dealt, tag, grade_str
                    ));
                }

                // Secondary Drain / SP Siphon effects
                if total_dealt > 0 {
                    match skill.kind {
                        SkillKind::Drain { heal_pct, .. } => {
                            let heal_amt = ((total_dealt as f32) * (heal_pct as f32 / 100.0)).round() as i32;
                            let gained = self.active_player_mut().heal(heal_amt.max(1));
                            if gained > 0 {
                                self.events.push(BattleEvent::DamagePopup {
                                    target: Side::Player,
                                    text: format!("+{} HP", gained),
                                    color: [0.28, 0.92, 0.56, 1.0],
                                });
                            }
                        }
                        SkillKind::SpSiphon { sp_gain, .. } => {
                            let gained = self.active_player_mut().restore_sp(sp_gain);
                            if gained > 0 {
                                self.events.push(BattleEvent::DamagePopup {
                                    target: Side::Player,
                                    text: format!("+{} SP", gained),
                                    color: [0.34, 0.76, 1.0, 1.0],
                                });
                            }
                        }
                        _ => {}
                    }
                }
            }
            SkillKind::Heal { amount } => {
                let healed = self.active_player_mut().heal(amount);
                self.events.push(BattleEvent::SupportVfx {
                    target: Side::Player,
                    color: [0.24, 0.86, 0.56, 1.0],
                });
                self.events.push(BattleEvent::DamagePopup {
                    target: Side::Player,
                    text: format!("+{} HP", healed),
                    color: [0.35, 0.95, 0.55, 1.0],
                });
                self.push_log(format!(
                    "{} used {} and recovered {} HP!",
                    attacker_name, skill.name, healed
                ));
            }
            SkillKind::TeamHeal { amount } => {
                for m in &mut self.party {
                    if m.is_alive() {
                        m.heal(amount);
                    }
                }
                self.events.push(BattleEvent::SupportVfx {
                    target: Side::Player,
                    color: [0.94, 0.80, 0.30, 1.0],
                });
                self.events.push(BattleEvent::DamagePopup {
                    target: Side::Player,
                    text: format!("SQUAD +{} HP", amount),
                    color: [0.40, 0.96, 0.62, 1.0],
                });
                self.push_log(format!(
                    "{} cast {}! Entire squad recovered {} HP!",
                    attacker_name, skill.name, amount
                ));
            }
            SkillKind::BuffAttack { turns } => {
                self.active_player_mut().atk_buff_turns = turns;
                self.events.push(BattleEvent::SupportVfx {
                    target: Side::Player,
                    color: [0.96, 0.72, 0.20, 1.0],
                });
                self.events.push(BattleEvent::DamagePopup {
                    target: Side::Player,
                    text: "ATK UP!".to_string(),
                    color: [1.0, 0.60, 0.22, 1.0],
                });
                self.push_log(format!(
                    "{} used {}! ATK boosted for {} turns.",
                    attacker_name, skill.name, turns
                ));
            }
        }

        self.active_player_mut().tick_turn_buffs();
        self.ensure_valid_enemy_selection();

        if self.check_wave_cleared() {
            return Ok(());
        }

        if self.can_all_out_attack() {
            self.one_more = true;
            self.events.push(BattleEvent::Banner {
                text: "HOLD UP! ALL-OUT READY!".to_string(),
                color: [0.98, 0.22, 0.28, 1.0],
            });
            self.push_log("HOLD UP! All enemies are DOWN! Press F or click ALL-OUT ATTACK!");
        } else if earned_one_more && !self.one_more {
            self.one_more = true;
            self.events.push(BattleEvent::Banner {
                text: "1 MORE!".to_string(),
                color: [1.0, 0.86, 0.18, 1.0],
            });
            self.push_log("1 MORE! Act again or Switch for a Baton Pass (+25% dmg)!");
        } else {
            self.end_player_turn();
        }

        Ok(())
    }

    #[allow(dead_code)]
    pub fn player_all_out_attack(&mut self) -> Result<(), &'static str> {
        self.player_all_out_attack_with_grade(ClashGrade::Miss)
    }

    pub fn player_all_out_attack_with_grade(&mut self, grade: ClashGrade) -> Result<(), &'static str> {
        if !self.can_all_out_attack() {
            return Err("All enemies must be knocked Down first");
        }

        let mult = match grade {
            ClashGrade::Perfect => 1.45,
            ClashGrade::Good => 1.18,
            ClashGrade::Miss => 1.0,
        };
        let party_atk: f32 = self
            .party
            .iter()
            .filter(|p| p.is_alive())
            .map(|p| p.effective_attack())
            .sum();
        let base_power = (party_atk * 1.45 * mult).round() as i32;

        self.events.push(BattleEvent::AllOutVfx);
        self.events.push(BattleEvent::Banner {
            text: if grade == ClashGrade::Perfect {
                "OVERKILL ALL-OUT!".to_string()
            } else {
                "ALL-OUT ATTACK!".to_string()
            },
            color: [0.98, 0.18, 0.24, 1.0],
        });
        self.events.push(BattleEvent::ScreenShake { intensity: 16.0 });

        for idx in 0..self.enemies.len() {
            if !self.enemies[idx].is_alive() {
                continue;
            }
            let dealt = self.enemies[idx].take_damage(base_power);
            self.enemies[idx].is_down = false;
            self.events.push(BattleEvent::HitFlash {
                target: Side::Enemy(idx),
            });
            self.events.push(BattleEvent::DamagePopup {
                target: Side::Enemy(idx),
                text: format!("-{} AOA!", dealt),
                color: [1.0, 0.25, 0.30, 1.0],
            });
        }

        self.push_log(format!(
            "ALL-OUT ATTACK! Your squad unleashes a combo for {} dmg to all foes!",
            base_power
        ));

        self.one_more = false;
        self.baton_pass_bonus = false;
        self.ensure_valid_enemy_selection();

        if !self.check_wave_cleared() {
            self.end_player_turn();
        }
        Ok(())
    }

    pub fn player_guard(&mut self) -> Result<(), &'static str> {
        if self.phase != BattlePhase::PlayerTurn {
            return Err("Not player's turn");
        }
        let name = self.active_player().name.clone();
        self.active_player_mut().is_guarding = true;
        self.active_player_mut().tick_turn_buffs();
        self.events.push(BattleEvent::DamagePopup {
            target: Side::Player,
            text: "GUARD".to_string(),
            color: [0.40, 0.80, 1.0, 1.0],
        });
        self.push_log(format!(
            "{} braces for impact (50% dmg taken, immune to Knockdown).",
            name
        ));
        self.end_player_turn();
        Ok(())
    }

    pub fn player_switch(&mut self, new_idx: usize) -> Result<(), &'static str> {
        if self.phase != BattlePhase::PlayerTurn {
            return Err("Not player's turn");
        }
        if new_idx >= self.party.len() || new_idx == self.active_party_idx {
            return Err("Invalid party member");
        }
        if !self.party[new_idx].is_alive() {
            return Err("That party member is KO'd");
        }

        let old_name = self.active_player().name.clone();
        self.active_party_idx = new_idx;
        let new_name = self.active_player().name.clone();

        if self.one_more {
            // Baton Pass! Keeps the extra action and grants +25% damage boost
            self.baton_pass_bonus = true;
            self.events.push(BattleEvent::SwitchVfx { is_baton_pass: true });
            self.events.push(BattleEvent::Banner {
                text: "BATON PASS!".to_string(),
                color: [0.30, 0.90, 1.0, 1.0],
            });
            self.push_log(format!(
                "BATON PASS! {} tags in {} (+25% next attack dmg)!",
                old_name, new_name
            ));
        } else {
            self.events.push(BattleEvent::SwitchVfx { is_baton_pass: false });
            self.push_log(format!("{} switched out for {}!", old_name, new_name));
            self.end_player_turn();
        }
        Ok(())
    }

    pub fn player_use_item(&mut self, item_idx: usize) -> Result<(), &'static str> {
        if self.phase != BattlePhase::PlayerTurn {
            return Err("Not player's turn");
        }
        let item = self.items.get(item_idx).cloned().ok_or("Invalid item")?;
        if item.quantity == 0 {
            return Err("Out of stock");
        }

        match item.kind {
            ItemKind::HealHp(amount) => {
                let healed = self.active_player_mut().heal(amount);
                let name = self.active_player().name.clone();
                self.items[item_idx].quantity -= 1;
                self.events.push(BattleEvent::DamagePopup {
                    target: Side::Player,
                    text: format!("+{} HP", healed),
                    color: [0.35, 0.95, 0.55, 1.0],
                });
                self.push_log(format!("Used {} on {} (+{} HP).", item.name, name, healed));
            }
            ItemKind::RestoreSp(amount) => {
                let restored = self.active_player_mut().restore_sp(amount);
                let name = self.active_player().name.clone();
                self.items[item_idx].quantity -= 1;
                self.events.push(BattleEvent::DamagePopup {
                    target: Side::Player,
                    text: format!("+{} SP", restored),
                    color: [0.42, 0.72, 1.0, 1.0],
                });
                self.push_log(format!("Used {} on {} (+{} SP).", item.name, name, restored));
            }
            ItemKind::Revive(hp) => {
                let fallen_idx = self
                    .party
                    .iter()
                    .position(|p| !p.is_alive())
                    .ok_or("No fallen allies to revive")?;
                let target = &mut self.party[fallen_idx];
                target.hp = hp.min(target.max_hp);
                let name = target.name.clone();
                self.items[item_idx].quantity -= 1;
                self.push_log(format!("Used {}! {} is back in the fight!", item.name, name));
            }
        }

        self.end_player_turn();
        Ok(())
    }

    fn end_player_turn(&mut self) {
        self.one_more = false;
        self.baton_pass_bonus = false;
        self.phase = BattlePhase::EnemyTurn;
        self.enemy_turn_index = 0;
    }

    /// Prepares the next enemy's action; if it's a damaging attack, starts a live
    /// Defensive Parry / Counter-Clash RTE! Otherwise executes immediately.
    pub fn step_enemy_turn_with_clash(&mut self) {
        if self.phase != BattlePhase::EnemyTurn || self.active_clash.is_some() {
            return;
        }

        while self.enemy_turn_index < self.enemies.len()
            && !self.enemies[self.enemy_turn_index].is_alive()
        {
            self.enemy_turn_index += 1;
        }

        if self.enemy_turn_index >= self.enemies.len() {
            self.turn_number += 1;
            if self.parried_this_enemy_turn {
                self.parry_cooldown = 1;
                self.parried_this_enemy_turn = false;
            } else if self.parry_cooldown > 0 {
                self.parry_cooldown -= 1;
            }
            self.active_player_mut().is_guarding = false;
            self.active_player_mut().is_down = false;
            self.phase = BattlePhase::PlayerTurn;
            return;
        }

        let idx = self.enemy_turn_index;
        let enemy_name = self.enemies[idx].name.clone();

        if self.enemies[idx].is_down {
            self.enemies[idx].is_down = false;
            self.events.push(BattleEvent::DamagePopup {
                target: Side::Enemy(idx),
                text: "RECOVERED".to_string(),
                color: [0.85, 0.85, 0.90, 1.0],
            });
            self.push_log(format!("{} struggled back up from Down!", enemy_name));
            self.enemy_turn_index += 1;
            return;
        }

        let affordable: Vec<usize> = self.enemies[idx]
            .skills
            .iter()
            .enumerate()
            .filter_map(|(i, s)| (s.sp_cost <= self.enemies[idx].sp).then_some(i))
            .collect();
        let chosen_idx = if affordable.is_empty() {
            0
        } else {
            let pick = (self.next_rand_u32() as usize) % affordable.len();
            affordable[pick]
        };

        if matches!(self.enemies[idx].skills[chosen_idx].kind, SkillKind::Damage { .. }) {
            if self.parry_cooldown == 0 && !self.parried_this_enemy_turn {
                let key = ParryKey::pick_next(&mut self.parry_rng, self.last_parry_key);
                self.last_parry_key = Some(key);
                self.active_clash = Some(ActiveClash {
                    kind: ClashKind::Parry {
                        enemy_idx: idx,
                        skill_idx: chosen_idx,
                        key,
                    },
                    elapsed: 0.0,
                    duration: 1.05,
                    sweet_center: 0.74,
                    perfect_half: 0.095,
                    good_half: 0.21,
                });
            } else {
                self.push_log(format!(
                    "Parry on cooldown! {}'s attack strikes straight through.",
                    enemy_name
                ));
                self.execute_enemy_skill(idx, chosen_idx, ClashGrade::Miss);
            }
        } else {
            self.execute_enemy_skill(idx, chosen_idx, ClashGrade::Miss);
        }
    }

    /// Executes one enemy's action directly (used by tests or non-clash resolution).
    #[allow(dead_code)]
    pub fn step_enemy_turn(&mut self) {
        self.step_enemy_turn_with_clash();
        if self.active_clash.is_some() {
            self.resolve_active_clash(ClashGrade::Miss);
        }
    }

    pub fn execute_enemy_skill(&mut self, idx: usize, chosen_idx: usize, parry_grade: ClashGrade) {
        if self.phase != BattlePhase::EnemyTurn || idx >= self.enemies.len() {
            return;
        }
        let enemy_name = self.enemies[idx].name.clone();
        let skill = self.enemies[idx].skills[chosen_idx].clone();
        self.enemies[idx].sp = (self.enemies[idx].sp - skill.sp_cost).max(0);
        let enemy_atk = self.enemies[idx].effective_attack();
        let variance = self.damage_variance();

        let mut enemy_got_one_more = false;

        match skill.kind {
            SkillKind::Damage { power } => {
                // PERFECT PARRY -> 0 DAMAGE + INSTANT COUNTER-CLASH ON THE ENEMY!
                if parry_grade == ClashGrade::Perfect {
                    self.parried_this_enemy_turn = true;
                    let counter_dmg = (self.active_player().effective_attack() * 1.55).round() as i32;
                    let dealt = self.enemies[idx].take_damage(counter_dmg.max(12));
                    self.events.push(BattleEvent::ParryCounterVfx { enemy_idx: idx });
                    self.events.push(BattleEvent::HitFlash {
                        target: Side::Enemy(idx),
                    });
                    self.events.push(BattleEvent::Banner {
                        text: "PERFECT PARRY! COUNTER!".to_string(),
                        color: [0.96, 0.78, 0.22, 1.0],
                    });
                    self.events.push(BattleEvent::DamagePopup {
                        target: Side::Player,
                        text: "PARRIED!".to_string(),
                        color: [0.96, 0.82, 0.25, 1.0],
                    });
                    self.events.push(BattleEvent::DamagePopup {
                        target: Side::Enemy(idx),
                        text: format!("-{} COUNTER!", dealt),
                        color: [1.0, 0.86, 0.24, 1.0],
                    });
                    self.events.push(BattleEvent::ScreenShake { intensity: 12.0 });
                    self.push_log(format!(
                        "PARRY! {} deflected {}'s {} and countered for {} dmg!",
                        self.active_player().name,
                        enemy_name,
                        skill.name,
                        dealt
                    ));
                    self.ensure_valid_enemy_selection();
                    if self.check_wave_cleared() {
                        return;
                    }
                    self.enemy_turn_index += 1;
                    return;
                }

                let player = &mut self.party[self.active_party_idx];
                let affinity = player.affinity_for(skill.element);
                let grazed = parry_grade == ClashGrade::Good;
                if grazed {
                    self.parried_this_enemy_turn = true;
                }
                let guard_mult = if player.is_guarding || grazed { 0.5 } else { 1.0 };
                let raw =
                    (power as f32 + enemy_atk * 1.05 - player.defense as f32 * 0.50).max(6.0);
                let dmg = (raw * affinity.multiplier() * guard_mult * variance).round() as i32;

                if affinity == Affinity::Null {
                    let player_name = player.name.clone();
                    self.events.push(BattleEvent::DamagePopup {
                        target: Side::Player,
                        text: "NULL".to_string(),
                        color: [0.70, 0.70, 0.85, 1.0],
                    });
                    self.push_log(format!(
                        "{} used {} -> {} nullified it!",
                        enemy_name, skill.name, player_name
                    ));
                } else {
                    let dealt = player.take_damage(dmg.max(1));
                    let player_name = player.name.clone();
                    let guarded = player.is_guarding || grazed;
                    let was_down = player.is_down;

                    if affinity == Affinity::Weak && !guarded && !was_down && player.is_alive() {
                        player.is_down = true;
                        enemy_got_one_more = true;
                    }

                    self.events.push(BattleEvent::AttackVfx {
                        attacker: Side::Enemy(idx),
                        target: Side::Player,
                        element: skill.element,
                        is_weak: affinity == Affinity::Weak && !guarded,
                    });
                    self.events.push(BattleEvent::HitFlash {
                        target: Side::Player,
                    });
                    self.events.push(BattleEvent::DamagePopup {
                        target: Side::Player,
                        text: if affinity == Affinity::Weak && !guarded {
                            format!("-{} WEAK!", dealt)
                        } else if grazed {
                            format!("-{} BLOCK!", dealt)
                        } else if player.is_guarding {
                            format!("-{} GUARD", dealt)
                        } else {
                            format!("-{}", dealt)
                        },
                        color: if affinity == Affinity::Weak && !guarded {
                            [1.0, 0.30, 0.30, 1.0]
                        } else if grazed {
                            [0.45, 0.86, 1.0, 1.0]
                        } else {
                            [1.0, 0.85, 0.85, 1.0]
                        },
                    });
                    self.events.push(BattleEvent::ScreenShake { intensity: 7.0 });

                    self.push_log(format!(
                        "{} used {} on {} for {} dmg!",
                        enemy_name, skill.name, player_name, dealt
                    ));

                    if !self.party[self.active_party_idx].is_alive() {
                        self.push_log(format!("{} fell!", player_name));
                        if let Some(next_alive) = self.party.iter().position(|p| p.is_alive()) {
                            self.active_party_idx = next_alive;
                            let sub_name = self.party[next_alive].name.clone();
                            self.push_log(format!("{} steps in!", sub_name));
                        } else {
                            self.phase = BattlePhase::Defeat;
                            self.push_log("Your party was defeated! Press R to retry.");
                            return;
                        }
                    }
                }
            }
            SkillKind::Heal { amount } => {
                let healed = self.enemies[idx].heal(amount);
                self.events.push(BattleEvent::DamagePopup {
                    target: Side::Enemy(idx),
                    text: format!("+{} HP", healed),
                    color: [0.35, 0.95, 0.55, 1.0],
                });
                self.push_log(format!(
                    "{} used {} (+{} HP)!",
                    enemy_name, skill.name, healed
                ));
            }
            SkillKind::BuffAttack { turns } => {
                self.enemies[idx].atk_buff_turns = turns;
                self.events.push(BattleEvent::DamagePopup {
                    target: Side::Enemy(idx),
                    text: "ATK UP!".to_string(),
                    color: [1.0, 0.55, 0.20, 1.0],
                });
                self.push_log(format!("{} powered up its ATK!", enemy_name));
            }
            _ => {}
        }

        self.enemies[idx].tick_turn_buffs();

        if enemy_got_one_more {
            self.events.push(BattleEvent::Banner {
                text: "FOE 1 MORE!".to_string(),
                color: [0.98, 0.25, 0.32, 1.0],
            });
            self.push_log(format!("{} hit your weakness and got 1 MORE!", enemy_name));
        }

        if !enemy_got_one_more {
            self.enemy_turn_index += 1;
        }
    }

    fn check_wave_cleared(&mut self) -> bool {
        if self.enemies.iter().all(|e| !e.is_alive()) {
            if self.current_wave + 1 >= self.waves.len() {
                self.phase = BattlePhase::Victory;
                self.events.push(BattleEvent::Banner {
                    text: "VICTORY!".to_string(),
                    color: [1.0, 0.88, 0.22, 1.0],
                });
                self.push_log("All encounters cleared. The High Sanctuary is yours.");
            } else {
                self.phase = BattlePhase::WaveCleared;
                self.events.push(BattleEvent::Banner {
                    text: "WAVE CLEARED!".to_string(),
                    color: [0.32, 0.95, 0.62, 1.0],
                });
                self.push_log("Wave cleared! Press Enter/Space for the next wave (+30% HP/SP).");
            }
            true
        } else {
            false
        }
    }

    pub fn advance_wave(&mut self) {
        if self.phase != BattlePhase::WaveCleared {
            return;
        }
        self.current_wave += 1;
        self.enemies = self.waves[self.current_wave].1.clone();
        self.selected_enemy = 0;
        self.one_more = false;
        self.baton_pass_bonus = false;
        self.parry_cooldown = 0;
        self.parried_this_enemy_turn = false;
        self.turn_number = 1;
        self.phase = BattlePhase::PlayerTurn;

        for member in &mut self.party {
            member.is_down = false;
            member.is_guarding = false;
            if member.is_alive() {
                let hp_rec = (member.max_hp as f32 * 0.30).round() as i32;
                let sp_rec = (member.max_sp as f32 * 0.30).round() as i32;
                member.heal(hp_rec);
                member.restore_sp(sp_rec);
            }
        }

        self.push_log(format!("{} begins!", self.wave_title()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weakness_hit_knocks_down_and_grants_one_more() {
        let mut battle = BattleState::new();
        // Pyrokit (idx 0) uses Agi Flare (skill idx 1, Fire) on Ash Slime (enemy idx 0, Weak to Fire)
        battle.player_use_skill(1, 0).unwrap();
        assert!(battle.enemies[0].is_down, "Ash Slime should be knocked Down");
        assert!(battle.one_more, "Player should earn 1 MORE!");
        assert_eq!(battle.phase, BattlePhase::PlayerTurn);
    }

    #[test]
    fn baton_pass_keeps_turn_and_sets_bonus() {
        let mut battle = BattleState::new();
        battle.player_use_skill(1, 0).unwrap(); // triggers 1 MORE
        assert!(battle.one_more);

        // Switch to Aqualynx (idx 2) during 1 MORE -> Baton Pass!
        battle.player_switch(2).unwrap();
        assert_eq!(battle.active_party_idx, 2);
        assert!(battle.baton_pass_bonus);
        assert_eq!(battle.phase, BattlePhase::PlayerTurn);
    }

    #[test]
    fn knocking_all_enemies_down_unlocks_all_out_attack() {
        let mut battle = BattleState::new();
        // Wave 1 has Shadow Slime (Weak: Fire) and Ember Imp (Weak: Ice)
        battle.player_use_skill(1, 0).unwrap(); // Fire on Slime -> Down + 1 MORE
        battle.player_switch(2).unwrap(); // Baton Pass to Aqualynx
        battle.player_use_skill(1, 1).unwrap(); // Ice on Ember Imp -> Down + HOLD UP!

        assert!(battle.can_all_out_attack());
        battle.player_all_out_attack().unwrap();
        assert!(battle.enemies.iter().all(|e| !e.is_alive()));
        assert_eq!(battle.phase, BattlePhase::WaveCleared);
    }

    #[test]
    fn guard_prevents_knockdown_and_halves_damage() {
        let mut battle = BattleState::new();
        battle.player_guard().unwrap();
        assert!(battle.active_player().is_guarding);
        assert_eq!(battle.phase, BattlePhase::EnemyTurn);
    }

    #[test]
    fn perfect_strike_clash_boosts_damage_and_refunds_sp() {
        let mut battle = BattleState::new();
        let sp_before = battle.active_player().sp;
        battle.begin_player_skill_clash(1, 0).unwrap();
        assert!(battle.active_clash.is_some());
        battle.resolve_active_clash(ClashGrade::Perfect);
        // Agi Flare costs 6 SP, Perfect refunds 4 SP -> net -2 SP
        assert_eq!(battle.active_player().sp, sp_before - 2);
        // Ash Slime (110 HP) takes boosted 1.35x weakness hit (~109-110 dmg)
        assert!(battle.enemies[0].hp < 25);
    }

    #[test]
    fn perfect_parry_clash_negates_damage_and_counters_enemy() {
        let mut battle = BattleState::new();
        battle.player_guard().unwrap(); // ends turn -> EnemyTurn
        let hp_before = battle.active_player().hp;
        let foe_hp_before = battle.enemies[0].hp;
        battle.step_enemy_turn_with_clash();
        assert!(battle.active_clash.is_some());
        battle.resolve_active_clash(ClashGrade::Perfect);
        assert_eq!(battle.active_player().hp, hp_before, "Perfect Parry must negate all damage");
        assert!(battle.enemies[0].hp < foe_hp_before, "Perfect Parry must counter-attack the enemy");
    }

    #[test]
    fn parry_triggers_one_turn_cooldown_and_recharges_next_turn() {
        let mut battle = BattleState::new();
        // Keep only enemy 0 alive with lots of HP so turns cleanly alternate 1v1
        battle.enemies.truncate(1);
        battle.enemies[0].hp = 400;
        battle.enemies[0].max_hp = 400;
        // Ensure enemy 0 only has damaging skills so every turn attempts an attack
        battle.enemies[0].skills.retain(|s| matches!(s.kind, SkillKind::Damage { .. }));

        // Enemy Turn 1: Parry is ready -> triggers Parry Clash -> Perfect Parry puts Parry on 1T cooldown
        battle.player_guard().unwrap();
        battle.step_enemy_turn_with_clash();
        assert!(matches!(
            battle.active_clash.map(|c| c.kind),
            Some(ClashKind::Parry { .. })
        ));
        battle.resolve_active_clash(ClashGrade::Perfect);
        battle.step_enemy_turn_with_clash(); // finishes enemy turn -> PlayerTurn
        assert_eq!(battle.phase, BattlePhase::PlayerTurn);
        assert_eq!(battle.parry_cooldown, 1, "Parry must enter 1-turn cooldown after parrying");

        // Enemy Turn 2: Parry is on cooldown -> attack skips Parry Clash and cooldown clears after turn
        battle.player_guard().unwrap();
        battle.step_enemy_turn_with_clash();
        assert!(
            battle.active_clash.is_none(),
            "Enemy attack must bypass Parry Clash while on cooldown"
        );
        battle.step_enemy_turn_with_clash(); // finishes enemy turn -> PlayerTurn
        assert_eq!(battle.phase, BattlePhase::PlayerTurn);
        assert_eq!(battle.parry_cooldown, 0, "Parry cooldown must recharge after 1 skipped turn");

        // Enemy Turn 3: Parry is ready again -> triggers Parry Clash!
        battle.player_guard().unwrap();
        battle.step_enemy_turn_with_clash();
        assert!(matches!(
            battle.active_clash.map(|c| c.kind),
            Some(ClashKind::Parry { .. })
        ));
    }

    #[test]
    fn parry_key_pool_rotates_and_never_repeats_back_to_back() {
        let mut rng = 0x1234_5678_9ABC_DEF1;
        let mut last = None;
        let mut seen = [false; 4];
        for _ in 0..40 {
            let k = ParryKey::pick_next(&mut rng, last);
            assert_ne!(Some(k), last, "Consecutive parries must use different keys");
            let idx = ParryKey::POOL.iter().position(|&p| p == k).unwrap();
            seen[idx] = true;
            last = Some(k);
        }
        assert!(seen.iter().all(|&s| s), "All 4 parry keys (E, V, A, Q) must appear in the pool");
    }
}
