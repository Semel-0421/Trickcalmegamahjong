use super::*;

impl Round {
    /// `before_draw` for a reactive ability, before the tile is taken.
    pub(super) fn fire_before_draw(&mut self, seat: Seat) -> Vec<Event> {
        self.fire_effects(seat, |ability, ctx| ability.before_draw(ctx))
    }

    pub(super) fn fire_effects(
        &mut self,
        seat: Seat,
        call: impl FnOnce(&dyn crate::ability::Ability, &AbilityCtx) -> Vec<Effect>,
    ) -> Vec<Event> {
        if self.v2[ix(seat)] || !self.can_spend(seat) {
            return Vec::new();
        }
        let Some(name) = self.apostles[ix(seat)].clone() else {
            return Vec::new();
        };
        if activation_of(&name) != ActivationKind::Reactive {
            return Vec::new();
        }
        let Some(ability) = implementation(&name) else {
            return Vec::new();
        };
        let effects = call(ability, &self.ability_ctx(seat));
        let effects = self.applicable_effects(seat, effects);
        if self.queue_rank_rise(seat, &effects) {
            return Vec::new();
        }
        self.execute_ability(seat, name, effects, None, false)
    }

    /// One tick of the odds boosts that touch this draw (B7). A boost counts its source's own
    /// draws; one aimed at another seat rolls on that seat's draws while the window is open.
    pub(super) fn boost_draw(&mut self, drawer: Seat, locked: bool) -> Vec<Event> {
        for entry in &mut self.mods.odds[ix(drawer)] {
            if entry.drawer != drawer && entry.left > 0 {
                entry.left -= 1;
            }
        }
        let mut events = Vec::new();
        for source in 0..4usize {
            for e in 0..self.mods.odds[source].len() {
                let entry = self.mods.odds[source][e];
                if entry.drawer != drawer || entry.left == 0 || self.wall.remaining() == 0 {
                    continue;
                }
                if source == ix(drawer) {
                    self.mods.odds[source][e].left -= 1;
                }
                if locked || self.ability_rng.random_range(0..3u8) != 0 {
                    continue;
                }
                let wins = odds::goal_kinds(entry.goal, &self.hands[source], &self.melds[source]);
                let Some(index) = self.wall.nearest_ahead(&wins) else {
                    continue;
                };
                let Some(tile) = self.wall.swap_with_front(index) else {
                    continue;
                };
                events.push(Event::WallSwapped {
                    seat: drawer,
                    index: index as u16,
                    tile,
                });
            }
        }
        events
    }

    pub(super) fn add_odds(&mut self, source: usize, goal: OddsGoal, draws: u8, drawer: Seat) {
        match self.mods.odds[source]
            .iter_mut()
            .find(|e| e.goal == goal && e.drawer == drawer)
        {
            Some(entry) => entry.left = entry.left.max(draws),
            None => self.mods.odds[source].push(OddsEntry {
                goal,
                left: draws,
                drawer,
            }),
        }
    }

    /// Reactive hooks. Empty effects do not spend SP. Active apostles never fire here.
    pub(super) fn try_fire(&mut self, seat: Seat, hook: Hook) -> Vec<Event> {
        let mut events = self.try_fire_own(seat, hook);
        if let Some(name) = self
            .copy_ready(seat, ActivationKind::Reactive)
            .map(str::to_owned)
            && let Some(ability) = implementation(&name)
        {
            let effects = hook.call(ability, &self.ability_ctx(seat));
            let effects = self
                .applicable_effects(seat, effects)
                .into_iter()
                .filter_map(|effect| match effect {
                    Effect::RankRiseHan(han) => {
                        self.rank_rises(seat).then_some(Effect::AddHan(han))
                    }
                    effect => Some(effect),
                })
                .collect();
            events.extend(self.execute_ability(seat, name, effects, None, true));
        }
        events
    }

    /// v2 seats never fire reactively. Their passives apply at the win and the first-draw marks
    /// are set without SP; the riichi declaration may carry the active (R1).
    pub(super) fn fire_v2(&mut self, seat: Seat, hook: Hook) -> Vec<Event> {
        let i = ix(seat);
        let Some(name) = self.apostles[i].clone() else {
            return Vec::new();
        };
        let Some(ability) = v2::implementation(&name) else {
            return Vec::new();
        };
        if self.ability_blocked(seat) {
            return Vec::new();
        }
        match hook {
            Hook::HandStart | Hook::Score => {
                let effects = hook.call(ability, &self.ability_ctx(seat));
                for effect in self.applicable_effects(seat, effects) {
                    self.apply_effect(seat, effect);
                }
                Vec::new()
            }
            Hook::Discard if self.riichi_ability && self.declaring_riichi => {
                self.riichi_ability = false;
                if !self.can_spend(seat) {
                    return Vec::new();
                }
                let effects = ability.on_use(&self.ability_ctx(seat), None, None);
                let effects = self.applicable_effects(seat, effects);
                self.execute_ability(seat, name, effects, None, false)
            }
            _ => Vec::new(),
        }
    }

    pub(super) fn try_fire_own(&mut self, seat: Seat, hook: Hook) -> Vec<Event> {
        if self.v2[ix(seat)] {
            return self.fire_v2(seat, hook);
        }
        if matches!(hook, Hook::Score) && self.mods.score_arm[ix(seat)] {
            return self.fire_armed_score(seat);
        }
        if !self.can_spend(seat) {
            return Vec::new();
        }
        let Some(name) = self.apostles[ix(seat)].clone() else {
            return Vec::new();
        };
        if activation_of(&name) != ActivationKind::Reactive {
            return Vec::new();
        }
        let Some(ability) = implementation(&name) else {
            return Vec::new();
        };
        let effects = hook.call(ability, &self.ability_ctx(seat));
        let effects = self.applicable_effects(seat, effects);
        if self.queue_rank_rise(seat, &effects) {
            return Vec::new();
        }
        self.execute_ability(seat, name, effects, None, false)
    }

    pub(super) fn fire_call_hooks(
        &mut self,
        caller: Seat,
        tile: TileId,
        kind: CallKind,
        called_from: Option<Seat>,
    ) -> Vec<Event> {
        self.pending_call = Some((kind, called_from));
        let events = self.fire_call_hooks_now(caller, tile);
        self.pending_call = None;
        events
    }

    pub(super) fn fire_call_hooks_now(&mut self, caller: Seat, tile: TileId) -> Vec<Event> {
        if !self.rules.abilities {
            return Vec::new();
        }
        self.trigger = Trigger {
            tile: Some(tile),
            from: Some(caller),
            rinshan: false,
        };
        let mut events = Vec::new();
        let dealer = self.dealer.0;
        for k in 0..4u8 {
            let s = Seat((dealer + k) % 4);
            if s == caller {
                self.accrue(s, Hook::Call);
                events.extend(self.try_fire(s, Hook::Call));
            } else {
                events.extend(self.try_fire(s, Hook::OpponentCall));
            }
        }
        events
    }

    pub(super) fn win_ability_events(
        &mut self,
        winner: Seat,
        from: Option<Seat>,
        win_tile: TileId,
    ) -> Vec<Event> {
        if !self.rules.abilities {
            return Vec::new();
        }
        self.trigger = Trigger {
            tile: Some(win_tile),
            from,
            rinshan: false,
        };
        let mut events = Vec::new();
        let dealer = self.dealer.0;
        for k in 0..4u8 {
            let s = Seat((dealer + k) % 4);
            if s == winner {
                self.accrue(s, Hook::Score);
                events.extend(self.try_fire(s, Hook::Score));
            }
            if from == Some(s) {
                self.accrue(s, Hook::DealIn);
                events.extend(self.try_fire(s, Hook::DealIn));
            }
        }
        events.extend(self.hand_end_events());
        events
    }

    pub(super) fn hand_end_events(&mut self) -> Vec<Event> {
        if !self.rules.abilities {
            return Vec::new();
        }
        let mut events = Vec::new();
        let dealer = self.dealer.0;
        for k in 0..4u8 {
            events.extend(self.try_fire(Seat((dealer + k) % 4), Hook::HandEnd));
        }
        events
    }

    /// `on_win_check` is a query. Its effects are not applied here: legal-action polling
    /// must not spend SP. A later task folds a concrete legality effect into the win check.
    pub(super) fn query_win_check(&self, seat: Seat) {
        if !self.can_spend(seat) {
            return;
        }
        let Some(name) = self.apostles[ix(seat)].as_deref() else {
            return;
        };
        if self.activation(seat, name) != ActivationKind::Reactive {
            return;
        }
        let Some(ability) = implementation(name) else {
            return;
        };
        let _effects = ability.on_win_check(&self.ability_ctx(seat));
    }

    pub(super) fn use_actions(&self, seat: Seat) -> Vec<Action> {
        if !self.can_spend(seat) {
            return Vec::new();
        }
        let name = self.apostles[ix(seat)].as_deref().unwrap();
        if self.activation(seat, name) != ActivationKind::Active {
            return Vec::new();
        }
        let Some(ability) = self.impl_of(seat, name, false) else {
            return Vec::new();
        };
        if !self.round_allows(seat, name) {
            return Vec::new();
        }
        let Some(opt) = ability.active_option(&self.ability_ctx(seat)) else {
            return Vec::new();
        };
        self.effective_uses(seat, name, ability, expand_use(opt))
    }

    /// Drops uses whose effects would all be filtered away (e.g. an immune target). Such a use
    /// spends nothing and changes nothing, so offering it lets a bot repeat it forever.
    fn effective_uses(
        &self,
        seat: Seat,
        name: &str,
        ability: &dyn crate::ability::Ability,
        actions: Vec<Action>,
    ) -> Vec<Action> {
        if matches!(name, "바롱" | "셰이디(역전)") {
            return actions;
        }
        let ctx = self.ability_ctx(seat);
        actions
            .into_iter()
            .filter(|action| match action {
                Action::UseAbility { target, choice } => !self
                    .applicable_effects(seat, ability.on_use(&ctx, *target, *choice))
                    .is_empty(),
                _ => true,
            })
            .collect()
    }

    /// Conditions only the round can judge (it sees the other seats' rivers).
    pub(super) fn round_allows(&self, seat: Seat, name: &str) -> bool {
        name != "셰이디(역전)" || !self.shady_branches(seat).is_empty()
    }

    pub(super) fn visible_river(&self, seat: Seat) -> Vec<TileId> {
        let i = ix(seat);
        self.rivers[i]
            .iter()
            .filter(|r| r.called_by.is_none() && !self.mods.cleaned_rivers[i].contains(&r.tile))
            .map(|r| r.tile)
            .collect()
    }

    /// An opponent's latest discard that can still be turned face down.
    pub(super) fn hideable(&self, seat: Seat) -> bool {
        self.rivers[ix(seat)].last().is_some_and(|r| {
            r.called_by.is_none()
                && r.face_down != Some(true)
                && !self.mods.cleaned_rivers[ix(seat)].contains(&r.tile)
        })
    }

    /// Branches 셰이디(역전) can take right now. A branch without a legal follow-up is never drawn.
    pub(super) fn shady_branches(&self, seat: Seat) -> Vec<Branch> {
        let open: Vec<Seat> = other_seats(seat)
            .into_iter()
            .filter(|s| !self.mods.immune[ix(*s)])
            .collect();
        let mut out = Vec::new();
        if !self.visible_river(seat).is_empty() {
            out.push(Branch::ShadyDora);
        }
        if open.iter().any(|s| self.hideable(*s)) {
            out.push(Branch::ShadyHide);
        }
        if !open.is_empty() {
            out.push(Branch::ShadySeal);
        }
        out
    }

    pub(super) fn copy_ready(&self, seat: Seat, kind: ActivationKind) -> Option<&str> {
        let i = ix(seat);
        let name = self.mods.copy_from[i].as_deref()?;
        (self.mods.copy_uses[i] > 0
            && self.ability[i].sp >= self.rules.ability.sp_max
            && !self.ability_blocked(seat)
            && activation_of(name) == kind)
            .then_some(name)
    }

    pub(super) fn copy_actions(&self, seat: Seat) -> Vec<Action> {
        let Some(name) = self.copy_ready(seat, ActivationKind::Active) else {
            return Vec::new();
        };
        if !self.round_allows(seat, name) {
            return Vec::new();
        }
        let Some(ability) = implementation(name) else {
            return Vec::new();
        };
        ability
            .active_option(&self.ability_ctx(seat))
            .map_or_else(Vec::new, |opt| {
                self.effective_uses(seat, name, ability, expand_use(opt))
            })
    }
}
