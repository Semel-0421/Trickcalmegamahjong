use super::*;

impl Round {
    pub(super) fn do_use(
        &mut self,
        seat: Seat,
        target: Option<Seat>,
        choice: Option<u8>,
    ) -> Vec<Event> {
        let i = ix(seat);
        if choice == Some(CYCLE_CHOICE)
            && target.is_none()
            && self.mods.cycle_ready[i]
            && self.apostles[i].as_deref() == Some("우로스")
        {
            self.mods.cycle_ready[i] = false;
            self.apply_effect(seat, Effect::CycleFront);
            let ability = implementation("우로스")
                .map(|a| ability_label("우로스", a))
                .unwrap_or_default();
            return vec![Event::AbilityUsed {
                seat,
                apostle: "우로스".to_owned(),
                ability,
                target: None,
            }];
        }
        if choice == Some(SWAP_CHOICE) && target.is_none() && self.mods.vivi_open[i] {
            self.mods.vivi_open[i] = false;
            self.apply_effect(seat, Effect::SwapIndicator);
            return Vec::new();
        }
        if self.mods.predict_open[i] {
            self.mods.predict_open[i] = false;
            if let Some(target) = target {
                return self.execute_ability(
                    seat,
                    "아네트".to_owned(),
                    vec![Effect::Nominate { seat: target }],
                    None,
                    false,
                );
            }
            return Vec::new();
        }
        let copy = self
            .copy_ready(seat, ActivationKind::Active)
            .map(str::to_owned);
        let copied = copy.is_some();
        let Some(name) = copy.or_else(|| self.apostles[i].clone()) else {
            return Vec::new();
        };
        let Some(ability) = self.impl_of(seat, &name, copied) else {
            return Vec::new();
        };
        if matches!(name.as_str(), "바롱" | "셰이디(역전)") {
            return self.begin_pick(seat, name, choice, copied);
        }
        let effects = ability.on_use(&self.ability_ctx(seat), target, choice);
        let effects = self.applicable_effects(seat, effects);
        self.execute_ability(seat, name, effects, target, copied)
    }

    /// 바롱 and 셰이디(역전) spend now and ask for a second choice (B22): the branch is drawn and
    /// shown first, then the target is picked. A nullified use (A9) spends and leaves the turn open.
    pub(super) fn begin_pick(
        &mut self,
        seat: Seat,
        name: String,
        choice: Option<u8>,
        copied: bool,
    ) -> Vec<Event> {
        let Phase::Turn(turn) = &self.phase else {
            return Vec::new();
        };
        let turn = turn.clone();
        let (kind, options, effects) = if name == "바롱" {
            let river = self.visible_river(seat);
            let Some(&tile) = choice.and_then(|c| river.get(usize::from(c))) else {
                return Vec::new();
            };
            let options = (0..34u8)
                .filter(|&k| TileKind(k) != tile.kind())
                .map(|k| Action::UseAbility {
                    target: None,
                    choice: Some(k),
                })
                .collect();
            (
                PickKind::Baron { tile },
                options,
                vec![Effect::PickFollowUp],
            )
        } else {
            let branches = self.shady_branches(seat);
            if branches.is_empty() {
                return Vec::new();
            }
            let roll = self.ability_rng.random_range(0..branches.len());
            let Some(branch) = branch::choose(&branches, roll) else {
                return Vec::new();
            };
            let open: Vec<Seat> = other_seats(seat)
                .into_iter()
                .filter(|s| !self.mods.immune[ix(*s)])
                .collect();
            let targets = |list: Vec<Seat>| -> Vec<Action> {
                list.into_iter()
                    .map(|s| Action::UseAbility {
                        target: Some(s),
                        choice: None,
                    })
                    .collect()
            };
            let (kind, options) = match branch {
                Branch::ShadyDora => {
                    let mut tiles: Vec<TileId> = Vec::new();
                    for tile in self.visible_river(seat) {
                        if !tiles.iter().any(|t| t.kind() == tile.kind()) {
                            tiles.push(tile);
                        }
                    }
                    let options = (0..tiles.len().min(255) as u8)
                        .map(|c| Action::UseAbility {
                            target: None,
                            choice: Some(c),
                        })
                        .collect();
                    (PickKind::ShadyDora { tiles }, options)
                }
                Branch::ShadyHide => (
                    PickKind::ShadyHide,
                    targets(open.into_iter().filter(|s| self.hideable(*s)).collect()),
                ),
                _ => (PickKind::ShadySeal, targets(open)),
            };
            (kind, options, vec![Effect::Branch(branch)])
        };
        let events = self.execute_ability(seat, name, effects, None, copied);
        if events.is_empty() {
            return events;
        }
        self.phase = Phase::Pick(Pick {
            seat,
            kind,
            options,
            resume: Resume::Turn(turn),
        });
        events
    }

    /// The second choice of a pick ability. The ability was spent when the pick opened.
    pub(super) fn do_pick(
        &mut self,
        seat: Seat,
        target: Option<Seat>,
        choice: Option<u8>,
    ) -> Vec<Event> {
        let Phase::Pick(pick) = std::mem::replace(&mut self.phase, Phase::Ended) else {
            unreachable!("a pick is only legal while one is open")
        };
        match pick.kind {
            PickKind::Baron { tile } => {
                if let Some(kind) = choice {
                    self.apply_effect(
                        seat,
                        Effect::Disguise {
                            tile,
                            kind: TileKind(kind),
                        },
                    );
                }
            }
            PickKind::ShadyDora { tiles } => {
                if let Some(tile) = choice.and_then(|c| tiles.get(usize::from(c))) {
                    self.apply_effect(seat, Effect::ExtraDoraKind(tile.kind()));
                }
            }
            PickKind::ShadyHide => {
                if let Some(target) = target {
                    self.apply_effect(seat, Effect::HideLatestDiscard { target });
                }
            }
            PickKind::ShadySeal => {
                if let Some(seat_sealed) = target {
                    self.apply_effect(
                        seat,
                        Effect::Seal {
                            seat: seat_sealed,
                            draws: 3,
                        },
                    );
                }
            }
            PickKind::Rinyua { tiles } => {
                if let Some(&tile) = choice.and_then(|c| tiles.get(usize::from(c))) {
                    self.apply_effect(
                        seat,
                        Effect::ReserveDraw {
                            draw_index: 3,
                            tile,
                        },
                    );
                }
            }
        }
        let mut events = std::mem::take(&mut self.queued);
        match pick.resume {
            Resume::Turn(turn) => self.phase = Phase::Turn(turn),
            Resume::Draw(next) => events.extend(self.start_draw(next)),
        }
        events
    }

    /// 리뉴아's riichi stands: she may now name the winning tile among the next four that
    /// becomes her ippatsu draw. Only winning tiles are offered, so nothing is asked without one.
    pub(super) fn designation_pick(&mut self, seat: Seat, next: Seat) -> Option<Pick> {
        let i = ix(seat);
        if !std::mem::take(&mut self.mods.designate_open[i]) {
            return None;
        }
        let wins = waits(&counts(&self.hands[i]), self.melds[i].len());
        let tiles: Vec<TileId> = self
            .wall
            .peek_front(4)
            .into_iter()
            .filter(|t| wins.contains(&t.kind()))
            .collect();
        if tiles.is_empty() {
            return None;
        }
        let options = (0..tiles.len() as u8)
            .map(|c| Action::UseAbility {
                target: None,
                choice: Some(c),
            })
            .collect();
        Some(Pick {
            seat,
            kind: PickKind::Rinyua { tiles },
            options,
            resume: Resume::Draw(next),
        })
    }

    pub(super) fn applicable_effects(&self, source: Seat, mut effects: Vec<Effect>) -> Vec<Effect> {
        effects.retain(|effect| {
            if matches!(
                effect,
                Effect::ProtectDiscards { .. }
                    | Effect::FreezeWaits { .. }
                    | Effect::PoisonHan
                    | Effect::OddsRandomOpponent { .. }
            ) {
                return other_seats(source)
                    .into_iter()
                    .any(|seat| !self.mods.immune[ix(seat)]);
            }
            effect_target(effect)
                .is_none_or(|target| target == source || !self.mods.immune[ix(target)])
        });
        effects
    }

    pub(super) fn execute_ability(
        &mut self,
        seat: Seat,
        name: String,
        effects: Vec<Effect>,
        target: Option<Seat>,
        copied: bool,
    ) -> Vec<Event> {
        if effects.is_empty() {
            return Vec::new();
        }
        let i = ix(seat);
        if copied {
            self.ability[i].sp = 0;
            self.mods.copy_uses[i] -= 1;
        } else {
            self.spend(seat);
        }
        for other in other_seats(seat) {
            if self.apostles[ix(other)].as_deref() == Some("마요(멋짐)") {
                self.apply_effect(
                    other,
                    Effect::GainStack {
                        cap: 5,
                        persist: false,
                    },
                );
            }
        }
        if std::mem::take(&mut self.ability[i].knot) {
            return Vec::new();
        }
        let target = target.or_else(|| effects.iter().find_map(effect_target));
        let ability = self
            .impl_of(seat, &name, copied)
            .map(|ability| ability_label(&name, ability))
            .unwrap_or_default();
        for effect in effects {
            self.apply_effect(seat, effect);
        }
        let mut events = vec![Event::AbilityUsed {
            seat,
            apostle: name,
            ability,
            target,
        }];
        events.append(&mut self.queued);
        events
    }
}
