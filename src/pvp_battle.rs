use crate::battle::{ActiveClash, ClashGrade, ClashKind, ParryKey};
use crate::types::{Affinity, Combatant, Element, SkillKind, SkillTarget};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PvpSide {
    Me,
    Opponent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PvpPhase {
    /// Local player picks a skill, switch, or guard.
    MyTurn,
    /// Local player is timing their offensive Strike Clash before sending the attack!
    MyStrikeClash { skill_idx: usize },
    /// Local player sent their attack and is waiting for Opponent's Parry Clash result!
    WaitingOppParry {
        skill_idx: usize,
        strike_grade: ClashGrade,
    },
    /// Opponent is choosing their move on their machine.
    OppTurn,
    /// Opponent attacked us — Local player gets a live Parry Clash window right now!
    MyParryClash {
        skill_idx: usize,
        strike_grade: ClashGrade,
    },
    Victory,
    Defeat,
}

#[derive(Debug, Clone)]
pub enum PvpEvent {
    AttackVfx {
        attacker: PvpSide,
        target: PvpSide,
        element: Element,
        is_weak: bool,
    },
    ParryCounterVfx {
        defender: PvpSide,
        attacker: PvpSide,
    },
    SupportVfx {
        target: PvpSide,
        color: [f32; 4],
    },
    SwitchVfx {
        side: PvpSide,
        is_baton_pass: bool,
    },
    HitFlash {
        target: PvpSide,
    },
    DamagePopup {
        target: PvpSide,
        text: String,
        color: [f32; 4],
    },
    Banner {
        text: String,
        color: [f32; 4],
    },
    ScreenShake {
        intensity: f32,
    },
}

/// Deterministic 4-Vessel vs 4-Vessel Local PvP Duel State.
/// Both Host and Client run identical combat math from their own perspective (`my_party` vs `opp_party`),
/// ensuring zero desync across skills, weaknesses, 1 MORE!, Baton Pass, Strike Clashes & Parry Counters.
pub struct PvpBattleState {
    #[allow(dead_code)]
    pub my_name: String,
    pub opp_name: String,
    pub my_party: Vec<Combatant>,
    pub opp_party: Vec<Combatant>,
    pub my_active: usize,
    pub opp_active: usize,
    pub my_one_more: bool,
    pub opp_one_more: bool,
    pub my_baton_bonus: bool,
    pub opp_baton_bonus: bool,
    /// 1-turn Parry Cooldown mirrored deterministically for both fighters.
    pub my_parry_cd: u8,
    pub opp_parry_cd: u8,
    parry_rng: u64,
    last_parry_key: Option<ParryKey>,
    pub turn_number: u32,
    pub phase: PvpPhase,
    pub active_clash: Option<ActiveClash>,
    pub events: Vec<PvpEvent>,
    pub log: Vec<String>,
}

impl PvpBattleState {
    pub fn new(
        my_name: String,
        opp_name: String,
        my_party: Vec<Combatant>,
        opp_party: Vec<Combatant>,
        i_go_first: bool,
    ) -> Self {
        let mut s = Self {
            my_name,
            opp_name,
            my_party,
            opp_party,
            my_active: 0,
            opp_active: 0,
            my_one_more: false,
            opp_one_more: false,
            my_baton_bonus: false,
            opp_baton_bonus: false,
            my_parry_cd: 0,
            opp_parry_cd: 0,
            parry_rng: ParryKey::seed_rng(),
            last_parry_key: None,
            turn_number: 1,
            phase: if i_go_first {
                PvpPhase::MyTurn
            } else {
                PvpPhase::OppTurn
            },
            active_clash: None,
            events: Vec::new(),
            log: Vec::new(),
        };
        s.events.push(PvpEvent::Banner {
            text: if i_go_first {
                "DUEL START! YOUR TURN!".to_string()
            } else {
                "DUEL START! OPPONENT FIRST!".to_string()
            },
            color: [0.95, 0.78, 0.25, 1.0],
        });
        s
    }

    pub fn me(&self) -> &Combatant {
        &self.my_party[self.my_active]
    }

    pub fn opp(&self) -> &Combatant {
        &self.opp_party[self.opp_active]
    }

    pub fn drain_events(&mut self) -> Vec<PvpEvent> {
        std::mem::take(&mut self.events)
    }

    fn push_log(&mut self, msg: String) {
        self.log.push(msg);
        if self.log.len() > 24 {
            self.log.remove(0);
        }
    }

    pub fn is_offensive_skill(&self, side: PvpSide, skill_idx: usize) -> bool {
        let unit = match side {
            PvpSide::Me => self.me(),
            PvpSide::Opponent => self.opp(),
        };
        unit.skills.get(skill_idx).is_some_and(|sk| {
            matches!(
                sk.kind,
                SkillKind::Damage { .. }
                    | SkillKind::Drain { .. }
                    | SkillKind::SpSiphon { .. }
                    | SkillKind::ArmorBreak { .. }
            )
        })
    }

    /// Starts our local Strike Clash for an offensive skill (or resolves support skill immediately).
    /// Returns `Some(None)` if a Strike Clash started, or `Some(Some(ClashGrade::Miss))` for non-offensive instant cast.
    pub fn begin_my_skill(&mut self, skill_idx: usize) -> Result<Option<ClashGrade>, String> {
        if self.phase != PvpPhase::MyTurn {
            return Err("Not your turn.".into());
        }
        let skill = self
            .me()
            .skills
            .get(skill_idx)
            .cloned()
            .ok_or_else(|| "Invalid skill.".to_string())?;
        if self.me().sp < skill.sp_cost {
            return Err("Not enough SP.".into());
        }

        if self.is_offensive_skill(PvpSide::Me, skill_idx) {
            self.phase = PvpPhase::MyStrikeClash { skill_idx };
            self.active_clash = Some(ActiveClash {
                kind: ClashKind::Strike {
                    skill_idx,
                    target_enemy: 0,
                },
                elapsed: 0.0,
                duration: 0.88,
                sweet_center: 0.68,
                perfect_half: 0.085,
                good_half: 0.20,
            });
            Ok(None)
        } else {
            // Support/Heal/Buff executes cleanly without a parry window!
            self.resolve_skill(PvpSide::Me, skill_idx, ClashGrade::Miss, ClashGrade::Miss);
            Ok(Some(ClashGrade::Miss))
        }
    }

    /// Called when local player finishes their Strike Clash ring timing.
    /// Returns `(skill_idx, strike_grade)` to send over TCP so Opponent can attempt a Parry Clash
    /// (or resolves immediately if Opponent's Parry is on 1-turn cooldown!).
    pub fn finish_my_strike_clash(&mut self, grade: ClashGrade) -> Option<(usize, ClashGrade)> {
        self.active_clash = None;
        if let PvpPhase::MyStrikeClash { skill_idx } = self.phase {
            if self.opp_parry_cd > 0 {
                self.opp_parry_cd -= 1;
                self.resolve_skill(PvpSide::Me, skill_idx, grade, ClashGrade::Miss);
                return Some((skill_idx, grade));
            }
            self.phase = PvpPhase::WaitingOppParry {
                skill_idx,
                strike_grade: grade,
            };
            let label = match grade {
                ClashGrade::Perfect => "PERFECT STRIKE! (+35%)",
                ClashGrade::Good => "GOOD STRIKE! (+15%)",
                ClashGrade::Miss => "STRIKE SENT",
            };
            self.events.push(PvpEvent::Banner {
                text: label.to_string(),
                color: [0.95, 0.78, 0.25, 1.0],
            });
            Some((skill_idx, grade))
        } else {
            None
        }
    }

    /// Called when Opponent sends `UseSkill(skill_idx, strike_grade)` over TCP.
    /// If offensive and Parry is off cooldown, opens a live Parry Clash with a random key from `[E, V, A, Q]`.
    /// Otherwise resolves immediately without sending a `ParryResult`.
    pub fn on_opponent_skill(&mut self, skill_idx: usize, strike_grade: ClashGrade) -> bool {
        if self.is_offensive_skill(PvpSide::Opponent, skill_idx) {
            if self.my_parry_cd > 0 {
                self.my_parry_cd -= 1;
                self.push_log("Parry on cooldown! Opponent's strike lands unparried.".into());
                self.resolve_skill(PvpSide::Opponent, skill_idx, strike_grade, ClashGrade::Miss);
                return false;
            }
            let key = ParryKey::pick_next(&mut self.parry_rng, self.last_parry_key);
            self.last_parry_key = Some(key);
            self.phase = PvpPhase::MyParryClash {
                skill_idx,
                strike_grade,
            };
            self.active_clash = Some(ActiveClash {
                kind: ClashKind::Parry {
                    enemy_idx: 0,
                    skill_idx,
                    key,
                },
                elapsed: 0.0,
                duration: 1.05,
                sweet_center: 0.74,
                perfect_half: 0.095,
                good_half: 0.21,
            });
            true
        } else {
            self.resolve_skill(PvpSide::Opponent, skill_idx, strike_grade, ClashGrade::Miss);
            false
        }
    }

    /// Called when local player finishes their live Parry Clash against Opponent's incoming attack!
    pub fn finish_my_parry_clash(&mut self, parry_grade: ClashGrade) -> Option<ClashGrade> {
        self.active_clash = None;
        if let PvpPhase::MyParryClash {
            skill_idx,
            strike_grade,
        } = self.phase
        {
            self.resolve_skill(PvpSide::Opponent, skill_idx, strike_grade, parry_grade);
            Some(parry_grade)
        } else {
            None
        }
    }

    /// Called when Opponent sends back their `ParryResult(parry_grade)` for our attack!
    pub fn on_opponent_parry(&mut self, parry_grade: ClashGrade) {
        if let PvpPhase::WaitingOppParry {
            skill_idx,
            strike_grade,
        } = self.phase
        {
            self.resolve_skill(PvpSide::Me, skill_idx, strike_grade, parry_grade);
        }
    }

    pub fn apply_guard(&mut self, side: PvpSide) -> Result<(), String> {
        match side {
            PvpSide::Me => {
                if self.phase != PvpPhase::MyTurn {
                    return Err("Not your turn.".into());
                }
                self.my_party[self.my_active].is_guarding = true;
                self.my_party[self.my_active].is_down = false;
                self.my_one_more = false;
                self.my_baton_bonus = false;
                self.my_party[self.my_active].tick_turn_buffs();
                let name = self.me().name.clone();
                self.events.push(PvpEvent::SupportVfx {
                    target: PvpSide::Me,
                    color: [0.32, 0.76, 0.98, 1.0],
                });
                self.events.push(PvpEvent::DamagePopup {
                    target: PvpSide::Me,
                    text: "GUARD".into(),
                    color: [0.40, 0.82, 1.0, 1.0],
                });
                self.push_log(format!("{} braces in Guard!", name));
                self.opp_parry_cd = self.opp_parry_cd.saturating_sub(1);
                self.phase = PvpPhase::OppTurn;
                self.opp_party[self.opp_active].is_guarding = false;
                self.opp_party[self.opp_active].is_down = false;
            }
            PvpSide::Opponent => {
                self.opp_party[self.opp_active].is_guarding = true;
                self.opp_party[self.opp_active].is_down = false;
                self.opp_one_more = false;
                self.opp_baton_bonus = false;
                self.opp_party[self.opp_active].tick_turn_buffs();
                let name = self.opp().name.clone();
                self.events.push(PvpEvent::SupportVfx {
                    target: PvpSide::Opponent,
                    color: [0.32, 0.76, 0.98, 1.0],
                });
                self.events.push(PvpEvent::DamagePopup {
                    target: PvpSide::Opponent,
                    text: "GUARD".into(),
                    color: [0.40, 0.82, 1.0, 1.0],
                });
                self.push_log(format!("{} braces in Guard!", name));
                self.my_parry_cd = self.my_parry_cd.saturating_sub(1);
                self.phase = PvpPhase::MyTurn;
                self.turn_number += 1;
                self.my_party[self.my_active].is_guarding = false;
                self.my_party[self.my_active].is_down = false;
            }
        }
        Ok(())
    }

    pub fn apply_switch(&mut self, side: PvpSide, party_idx: usize) -> Result<(), String> {
        let (party, active, one_more, baton) = match side {
            PvpSide::Me => {
                if self.phase != PvpPhase::MyTurn {
                    return Err("Not your turn.".into());
                }
                (
                    &mut self.my_party,
                    &mut self.my_active,
                    &mut self.my_one_more,
                    &mut self.my_baton_bonus,
                )
            }
            PvpSide::Opponent => (
                &mut self.opp_party,
                &mut self.opp_active,
                &mut self.opp_one_more,
                &mut self.opp_baton_bonus,
            ),
        };

        if party_idx >= party.len() || party_idx == *active || !party[party_idx].is_alive() {
            return Err("Cannot switch to that Vessel.".into());
        }

        let is_baton = *one_more;
        *active = party_idx;
        let new_name = party[*active].name.clone();

        if is_baton {
            *one_more = false;
            *baton = true;
            self.events.push(PvpEvent::SwitchVfx {
                side,
                is_baton_pass: true,
            });
            self.events.push(PvpEvent::Banner {
                text: format!("BATON PASS -> {}!", new_name.to_uppercase()),
                color: [0.95, 0.78, 0.25, 1.0],
            });
            self.push_log(format!("Baton Pass to {} (+25% next strike)!", new_name));
            // Keeps active player's turn!
        } else {
            *baton = false;
            self.events.push(PvpEvent::SwitchVfx {
                side,
                is_baton_pass: false,
            });
            self.push_log(format!("Switched active Vessel to {}.", new_name));
            match side {
                PvpSide::Me => {
                    self.opp_parry_cd = self.opp_parry_cd.saturating_sub(1);
                    self.phase = PvpPhase::OppTurn;
                    self.opp_party[self.opp_active].is_guarding = false;
                    self.opp_party[self.opp_active].is_down = false;
                }
                PvpSide::Opponent => {
                    self.my_parry_cd = self.my_parry_cd.saturating_sub(1);
                    self.phase = PvpPhase::MyTurn;
                    self.turn_number += 1;
                    self.my_party[self.my_active].is_guarding = false;
                    self.my_party[self.my_active].is_down = false;
                }
            }
        }
        Ok(())
    }

    /// Core deterministic resolution shared identically by Host & Client!
    fn resolve_skill(
        &mut self,
        attacker_side: PvpSide,
        skill_idx: usize,
        strike_grade: ClashGrade,
        parry_grade: ClashGrade,
    ) {
        let defender_side = match attacker_side {
            PvpSide::Me => PvpSide::Opponent,
            PvpSide::Opponent => PvpSide::Me,
        };

        let (atk_unit, atk_baton) = match attacker_side {
            PvpSide::Me => (&mut self.my_party[self.my_active], self.my_baton_bonus),
            PvpSide::Opponent => (&mut self.opp_party[self.opp_active], self.opp_baton_bonus),
        };
        let Some(skill) = atk_unit.skills.get(skill_idx).cloned() else {
            return;
        };
        atk_unit.sp = (atk_unit.sp - skill.sp_cost).max(0);
        if strike_grade == ClashGrade::Perfect {
            atk_unit.restore_sp(4);
        }
        let atk_name = atk_unit.name.clone();
        let eff_atk = atk_unit.effective_attack();

        // Clear one_more/baton bonus for attacker before computing new 1 MORE!
        match attacker_side {
            PvpSide::Me => {
                self.my_one_more = false;
                self.my_baton_bonus = false;
            }
            PvpSide::Opponent => {
                self.opp_one_more = false;
                self.opp_baton_bonus = false;
            }
        }

        let mut earned_one_more = false;

        match skill.kind {
            SkillKind::Damage { power }
            | SkillKind::Drain { power, .. }
            | SkillKind::SpSiphon { power, .. }
            | SkillKind::ArmorBreak { power, .. } => {
                // Any successful Parry (Perfect or Good) puts the defender's Parry on a 1-turn cooldown!
                if matches!(parry_grade, ClashGrade::Perfect | ClashGrade::Good) {
                    match defender_side {
                        PvpSide::Me => self.my_parry_cd = 1,
                        PvpSide::Opponent => self.opp_parry_cd = 1,
                    }
                }
                // Defender Perfect Parry = 0 DMG + Instant Counter-Strike!
                if parry_grade == ClashGrade::Perfect {
                    let counter_atk = match defender_side {
                        PvpSide::Me => self.me().effective_attack(),
                        PvpSide::Opponent => self.opp().effective_attack(),
                    };
                    let counter_dmg = (counter_atk * 1.15).round() as i32;
                    let dealt_back = match attacker_side {
                        PvpSide::Me => self.my_party[self.my_active].take_damage(counter_dmg),
                        PvpSide::Opponent => self.opp_party[self.opp_active].take_damage(counter_dmg),
                    };
                    self.events.push(PvpEvent::ParryCounterVfx {
                        defender: defender_side,
                        attacker: attacker_side,
                    });
                    self.events.push(PvpEvent::HitFlash {
                        target: attacker_side,
                    });
                    self.events.push(PvpEvent::DamagePopup {
                        target: defender_side,
                        text: "PARRIED! 0".into(),
                        color: [1.0, 0.92, 0.34, 1.0],
                    });
                    self.events.push(PvpEvent::DamagePopup {
                        target: attacker_side,
                        text: format!("-{} COUNTER!", dealt_back),
                        color: [1.0, 0.84, 0.24, 1.0],
                    });
                    self.events.push(PvpEvent::Banner {
                        text: "PERFECT PARRY COUNTER!".into(),
                        color: [1.0, 0.86, 0.28, 1.0],
                    });
                    self.events.push(PvpEvent::ScreenShake { intensity: 11.0 });
                    self.push_log(format!(
                        "{}'s {} was PERFECT PARRIED! Counter dealt {} dmg!",
                        atk_name, skill.name, dealt_back
                    ));
                } else {
                    let def_unit = match defender_side {
                        PvpSide::Me => &mut self.my_party[self.my_active],
                        PvpSide::Opponent => &mut self.opp_party[self.opp_active],
                    };
                    def_unit.reveal_affinity(skill.element);
                    let affinity = def_unit.affinity_for(skill.element);

                    if affinity == Affinity::Null {
                        self.events.push(PvpEvent::AttackVfx {
                            attacker: attacker_side,
                            target: defender_side,
                            element: skill.element,
                            is_weak: false,
                        });
                        self.events.push(PvpEvent::DamagePopup {
                            target: defender_side,
                            text: "NULL".into(),
                            color: [0.70, 0.72, 0.80, 1.0],
                        });
                    } else {
                        let strike_mult = match strike_grade {
                            ClashGrade::Perfect => 1.35,
                            ClashGrade::Good => 1.15,
                            ClashGrade::Miss => 1.0,
                        };
                        let parry_mult = match parry_grade {
                            ClashGrade::Good => 0.55,
                            _ => 1.0,
                        };
                        let baton_mult = if atk_baton { 1.25 } else { 1.0 };
                        let guard_mult = if def_unit.is_guarding { 0.5 } else { 1.0 };
                        let vuln_mult = def_unit.incoming_vuln_mult();

                        // Balanced PvP damage formula (deterministic, rewards weaknesses & clashes!)
                        let raw = ((power as f32) + eff_atk * 1.15 - (def_unit.defense as f32) * 0.55)
                            .max(8.0);
                        let dmg = (raw
                            * affinity.multiplier()
                            * strike_mult
                            * parry_mult
                            * baton_mult
                            * guard_mult
                            * vuln_mult)
                            .round() as i32;

                        let dealt = def_unit.take_damage(dmg.max(1));
                        if let SkillKind::ArmorBreak { turns, .. } = skill.kind {
                            if def_unit.is_alive() {
                                def_unit.def_debuff_turns = turns;
                            }
                        }

                        let was_down = def_unit.is_down;
                        let was_guard = def_unit.is_guarding;
                        let killed = !def_unit.is_alive();
                        if affinity == Affinity::Weak && !was_guard {
                            if !killed && !was_down {
                                def_unit.is_down = true;
                                earned_one_more = true;
                            } else if killed {
                                earned_one_more = true;
                            }
                        }

                        let def_name = def_unit.name.clone();
                        let popup_txt = match (affinity == Affinity::Weak, parry_grade == ClashGrade::Good) {
                            (true, true) => format!("-{} WEAK (GRAZED)", dealt),
                            (true, false) => format!("-{} WEAK!", dealt),
                            (false, true) => format!("-{} GRAZED", dealt),
                            (false, false) => format!("-{}", dealt),
                        };
                        let popup_col = if affinity == Affinity::Weak {
                            [1.0, 0.88, 0.22, 1.0]
                        } else if parry_grade == ClashGrade::Good {
                            [0.42, 0.80, 1.0, 1.0]
                        } else {
                            [1.0, 1.0, 1.0, 1.0]
                        };

                        self.events.push(PvpEvent::AttackVfx {
                            attacker: attacker_side,
                            target: defender_side,
                            element: skill.element,
                            is_weak: affinity == Affinity::Weak || strike_grade == ClashGrade::Perfect,
                        });
                        self.events.push(PvpEvent::HitFlash {
                            target: defender_side,
                        });
                        self.events.push(PvpEvent::DamagePopup {
                            target: defender_side,
                            text: popup_txt,
                            color: popup_col,
                        });
                        self.events.push(PvpEvent::ScreenShake {
                            intensity: if affinity == Affinity::Weak || strike_grade == ClashGrade::Perfect {
                                10.0
                            } else {
                                4.5
                            },
                        });
                        self.push_log(format!(
                            "{} hit {} with {} for {} dmg!",
                            atk_name, def_name, skill.name, dealt
                        ));

                        // Drain / SP Siphon
                        if dealt > 0 {
                            match skill.kind {
                                SkillKind::Drain { heal_pct, .. } => {
                                    let amt = ((dealt as f32) * (heal_pct as f32 / 100.0)).round() as i32;
                                    let gained = match attacker_side {
                                        PvpSide::Me => self.my_party[self.my_active].heal(amt.max(1)),
                                        PvpSide::Opponent => self.opp_party[self.opp_active].heal(amt.max(1)),
                                    };
                                    if gained > 0 {
                                        self.events.push(PvpEvent::DamagePopup {
                                            target: attacker_side,
                                            text: format!("+{} HP", gained),
                                            color: [0.28, 0.92, 0.56, 1.0],
                                        });
                                    }
                                }
                                SkillKind::SpSiphon { sp_gain, .. } => {
                                    let gained = match attacker_side {
                                        PvpSide::Me => self.my_party[self.my_active].restore_sp(sp_gain),
                                        PvpSide::Opponent => self.opp_party[self.opp_active].restore_sp(sp_gain),
                                    };
                                    if gained > 0 {
                                        self.events.push(PvpEvent::DamagePopup {
                                            target: attacker_side,
                                            text: format!("+{} SP", gained),
                                            color: [0.34, 0.76, 1.0, 1.0],
                                        });
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                }
            }
            SkillKind::Heal { amount } => {
                match defender_side {
                    PvpSide::Me => self.my_parry_cd = self.my_parry_cd.saturating_sub(1),
                    PvpSide::Opponent => self.opp_parry_cd = self.opp_parry_cd.saturating_sub(1),
                }
                let healed = match attacker_side {
                    PvpSide::Me => self.my_party[self.my_active].heal(amount),
                    PvpSide::Opponent => self.opp_party[self.opp_active].heal(amount),
                };
                self.events.push(PvpEvent::SupportVfx {
                    target: attacker_side,
                    color: [0.24, 0.86, 0.56, 1.0],
                });
                self.events.push(PvpEvent::DamagePopup {
                    target: attacker_side,
                    text: format!("+{} HP", healed),
                    color: [0.35, 0.95, 0.55, 1.0],
                });
            }
            SkillKind::TeamHeal { amount } => {
                match defender_side {
                    PvpSide::Me => self.my_parry_cd = self.my_parry_cd.saturating_sub(1),
                    PvpSide::Opponent => self.opp_parry_cd = self.opp_parry_cd.saturating_sub(1),
                }
                let party = match attacker_side {
                    PvpSide::Me => &mut self.my_party,
                    PvpSide::Opponent => &mut self.opp_party,
                };
                for m in party.iter_mut() {
                    if m.is_alive() {
                        m.heal(amount);
                    }
                }
                self.events.push(PvpEvent::SupportVfx {
                    target: attacker_side,
                    color: [0.94, 0.80, 0.30, 1.0],
                });
                self.events.push(PvpEvent::DamagePopup {
                    target: attacker_side,
                    text: format!("PACT +{} HP", amount),
                    color: [0.40, 0.96, 0.62, 1.0],
                });
            }
            SkillKind::BuffAttack { turns } => {
                match defender_side {
                    PvpSide::Me => self.my_parry_cd = self.my_parry_cd.saturating_sub(1),
                    PvpSide::Opponent => self.opp_parry_cd = self.opp_parry_cd.saturating_sub(1),
                }
                match attacker_side {
                    PvpSide::Me => self.my_party[self.my_active].atk_buff_turns = turns,
                    PvpSide::Opponent => self.opp_party[self.opp_active].atk_buff_turns = turns,
                }
                self.events.push(PvpEvent::SupportVfx {
                    target: attacker_side,
                    color: [0.96, 0.72, 0.20, 1.0],
                });
                self.events.push(PvpEvent::DamagePopup {
                    target: attacker_side,
                    text: "ATK UP!".into(),
                    color: [1.0, 0.60, 0.22, 1.0],
                });
            }
        }

        // Tick buffs on attacker
        match attacker_side {
            PvpSide::Me => self.my_party[self.my_active].tick_turn_buffs(),
            PvpSide::Opponent => self.opp_party[self.opp_active].tick_turn_buffs(),
        }

        // Handle KO auto-relay for both sides (counter-strike can KO attacker too!)
        if self.check_ko_and_victory() {
            return;
        }

        // Grant 1 MORE! or pass turn cleanly
        if earned_one_more {
            match attacker_side {
                PvpSide::Me => {
                    self.my_one_more = true;
                    self.phase = PvpPhase::MyTurn;
                }
                PvpSide::Opponent => {
                    self.opp_one_more = true;
                    self.phase = PvpPhase::OppTurn;
                }
            }
            self.events.push(PvpEvent::Banner {
                text: "1 MORE!".into(),
                color: [1.0, 0.86, 0.20, 1.0],
            });
        } else {
            match attacker_side {
                PvpSide::Me => {
                    self.phase = PvpPhase::OppTurn;
                    self.opp_party[self.opp_active].is_guarding = false;
                    self.opp_party[self.opp_active].is_down = false;
                }
                PvpSide::Opponent => {
                    self.phase = PvpPhase::MyTurn;
                    self.turn_number += 1;
                    self.my_party[self.my_active].is_guarding = false;
                    self.my_party[self.my_active].is_down = false;
                }
            }
        }
    }

    fn check_ko_and_victory(&mut self) -> bool {
        if !self.opp_party[self.opp_active].is_alive() {
            if let Some(next) = self.opp_party.iter().position(|u| u.is_alive()) {
                self.opp_active = next;
                self.events.push(PvpEvent::SwitchVfx {
                    side: PvpSide::Opponent,
                    is_baton_pass: false,
                });
            } else {
                self.phase = PvpPhase::Victory;
                self.events.push(PvpEvent::Banner {
                    text: "COLOSSEUM VICTORY!".into(),
                    color: [1.0, 0.88, 0.22, 1.0],
                });
                return true;
            }
        }

        if !self.my_party[self.my_active].is_alive() {
            if let Some(next) = self.my_party.iter().position(|u| u.is_alive()) {
                self.my_active = next;
                self.events.push(PvpEvent::SwitchVfx {
                    side: PvpSide::Me,
                    is_baton_pass: false,
                });
            } else {
                self.phase = PvpPhase::Defeat;
                self.events.push(PvpEvent::Banner {
                    text: "DEFEATED IN THE COLOSSEUM".into(),
                    color: [0.95, 0.20, 0.25, 1.0],
                });
                return true;
            }
        }

        false
    }

    pub fn preview_skill(&self, skill_idx: usize) -> Option<(String, Option<Affinity>)> {
        let sk = self.me().skills.get(skill_idx)?;
        let opp = self.opp();
        let aff = if matches!(sk.target, SkillTarget::SingleEnemy | SkillTarget::AllEnemies) {
            Some(opp.affinity_for(sk.element))
        } else {
            None
        };
        let summary = match sk.kind {
            SkillKind::Damage { power } => format!("~{} power {} strike vs {}", power, sk.element.short_label(), opp.name),
            SkillKind::ArmorBreak { .. } => format!("{} + Armor Break (-35% DEF 3T)", sk.element.short_label()),
            SkillKind::Drain { heal_pct, .. } => format!("{} + Drain {}% HP", sk.element.short_label(), heal_pct),
            SkillKind::SpSiphon { sp_gain, .. } => format!("{} + Siphon {} SP", sk.element.short_label(), sp_gain),
            SkillKind::Heal { amount } => format!("Restores +{} HP to active Vessel", amount),
            SkillKind::TeamHeal { amount } => format!("Restores +{} HP to all 4 Vessels", amount),
            SkillKind::BuffAttack { turns } => format!("Raises ATK +35% for {} turns", turns),
        };
        Some((summary, aff))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::starter_party;

    #[test]
    fn host_and_client_stay_100_percent_in_sync_across_attacks_and_parry_counter() {
        let p_host = starter_party();
        let p_client = starter_party();

        let mut host = PvpBattleState::new(
            "Host".into(),
            "Client".into(),
            p_host.clone(),
            p_client.clone(),
            true,
        );
        let mut client = PvpBattleState::new(
            "Client".into(),
            "Host".into(),
            p_client,
            p_host,
            false,
        );

        // Turn 1: Host uses Agi Flare (skill 1, Fire) with Perfect Strike; Client gets Good Parry
        assert!(host.begin_my_skill(1).unwrap().is_none());
        let (sk, sg) = host.finish_my_strike_clash(ClashGrade::Perfect).unwrap();
        assert!(client.on_opponent_skill(sk, sg));
        let pg = client.finish_my_parry_clash(ClashGrade::Good).unwrap();
        host.on_opponent_parry(pg);

        assert_eq!(host.me().hp, client.opp().hp);
        assert_eq!(host.opp().hp, client.me().hp);
        assert_eq!(host.me().sp, client.opp().sp);
        assert_eq!(host.phase, PvpPhase::OppTurn);
        assert_eq!(client.phase, PvpPhase::MyTurn);

        // Turn 2: Client uses Agi Flare (skill 1) -> Host gets PERFECT PARRY COUNTER!
        assert!(client.begin_my_skill(1).unwrap().is_none());
        let (sk2, sg2) = client.finish_my_strike_clash(ClashGrade::Good).unwrap();
        assert!(host.on_opponent_skill(sk2, sg2));
        let pg2 = host.finish_my_parry_clash(ClashGrade::Perfect).unwrap();
        client.on_opponent_parry(pg2);

        assert_eq!(host.me().hp, client.opp().hp, "Host HP must equal Client's view of Opp HP");
        assert_eq!(host.opp().hp, client.me().hp, "Client HP must equal Host's view of Opp HP");
        assert!(client.me().hp < client.me().max_hp, "Perfect Parry Counter must damage attacker");
        assert_eq!(host.phase, PvpPhase::MyTurn);
        assert_eq!(client.phase, PvpPhase::OppTurn);
    }

    #[test]
    fn pvp_parry_cooldown_stays_in_sync_across_host_and_client() {
        let p_host = starter_party();
        let p_client = starter_party();

        let mut host = PvpBattleState::new(
            "Host".into(),
            "Client".into(),
            p_host.clone(),
            p_client.clone(),
            true,
        );
        let mut client = PvpBattleState::new(
            "Client".into(),
            "Host".into(),
            p_client,
            p_host,
            false,
        );

        // Turn 1: Host attacks Client -> Client gets Perfect Parry -> Client parry goes on 1T CD!
        assert!(host.begin_my_skill(0).unwrap().is_none());
        let (sk, sg) = host.finish_my_strike_clash(ClashGrade::Good).unwrap();
        assert!(client.on_opponent_skill(sk, sg));
        let pg = client.finish_my_parry_clash(ClashGrade::Perfect).unwrap();
        host.on_opponent_parry(pg);
        assert_eq!(client.my_parry_cd, 1);
        assert_eq!(host.opp_parry_cd, 1);

        // Turn 2: Client attacks Host -> Host misses parry (no CD on Host)
        assert!(client.begin_my_skill(0).unwrap().is_none());
        let (sk2, sg2) = client.finish_my_strike_clash(ClashGrade::Miss).unwrap();
        assert!(host.on_opponent_skill(sk2, sg2));
        let pg2 = host.finish_my_parry_clash(ClashGrade::Miss).unwrap();
        client.on_opponent_parry(pg2);
        assert_eq!(host.my_parry_cd, 0);
        assert_eq!(client.my_parry_cd, 1);

        // Turn 3: Host attacks Client again -> Client's parry is on CD, so BOTH skip WaitingOppParry / MyParryClash!
        assert!(host.begin_my_skill(0).unwrap().is_none());
        let (sk3, sg3) = host.finish_my_strike_clash(ClashGrade::Good).unwrap();
        assert_eq!(host.phase, PvpPhase::OppTurn, "Host must resolve immediately when Opp parry is on CD");
        assert!(!client.on_opponent_skill(sk3, sg3), "Client must skip Parry Clash while on CD");
        assert_eq!(client.phase, PvpPhase::MyTurn);
        assert_eq!(client.my_parry_cd, 0, "Client parry CD must reset after 1 skipped attack");
        assert_eq!(host.opp_parry_cd, 0, "Host view of Opp parry CD must reset in lockstep");
        assert_eq!(host.me().hp, client.opp().hp);
        assert_eq!(host.opp().hp, client.me().hp);
    }
}
