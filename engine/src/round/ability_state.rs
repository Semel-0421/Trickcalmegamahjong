use super::*;

impl Round {
    // ---- abilities (no events and no state changes when Rules.abilities is false) ----

    pub(super) fn on_drawn(&mut self, seat: Seat, tile: TileId, rinshan: bool) -> Vec<Event> {
        if !self.rules.abilities {
            return Vec::new();
        }
        let i = ix(seat);
        self.gain_sp(seat);
        self.trigger = Trigger {
            tile: Some(tile),
            from: None,
            rinshan,
        };
        self.accrue(seat, Hook::Draw);
        let sealed_now = self.ability[i].sealed_draws > 0;
        if sealed_now {
            self.ability[i].sealed_draws -= 1;
        }
        if let Phase::Turn(t) = &mut self.phase
            && t.seat == seat
        {
            t.sealed = sealed_now;
        }
        if self.draws[i] == 1 && !rinshan && sealed_now {
            self.ability[i].pending_angry = None;
        }
        if sealed_now {
            return Vec::new();
        }
        let mut events = Vec::new();
        if self.draws[i] == 1 && !rinshan {
            events.extend(self.try_fire(seat, Hook::HandStart));
            if self.mods.angry_from[i].is_none() {
                self.ability[i].pending_angry = None;
            }
            self.open_prediction(seat);
        }
        events.extend(self.try_fire(seat, Hook::Draw));
        events
    }

    pub(super) fn gain_sp(&mut self, seat: Seat) {
        if self.apostles[ix(seat)].is_none() {
            return;
        }
        let add = self.rules.ability.sp_per_draw;
        let max = self.rules.ability.sp_max;
        let sp = &mut self.ability[ix(seat)].sp;
        *sp = sp.saturating_add(add).min(max);
    }

    pub(super) fn ability_blocked(&self, seat: Seat) -> bool {
        if !self.rules.abilities || self.apostles[ix(seat)].is_none() {
            return true;
        }
        if self.ability[ix(seat)].sealed_draws > 0 || self.force_block == Some(seat) {
            return true;
        }
        matches!(&self.phase, Phase::Turn(t) if t.seat == seat && t.sealed)
    }

    pub(super) fn can_spend(&self, seat: Seat) -> bool {
        if self.ability_blocked(seat) {
            return false;
        }
        let st = &self.ability[ix(seat)];
        st.sp >= self.rules.ability.sp_max && st.uses_left != Some(0)
    }

    pub(super) fn spend(&mut self, seat: Seat) {
        let st = &mut self.ability[ix(seat)];
        st.sp = 0;
        if let Some(left) = st.uses_left {
            st.uses_left = Some(left.saturating_sub(1));
        }
    }

    pub(super) fn accrue(&mut self, seat: Seat, hook: Hook) {
        let Some(ability) = self.apostles[ix(seat)]
            .as_deref()
            .and_then(|name| self.impl_of(seat, name, false))
        else {
            return;
        };
        let effects = ability.accrue(hook, &self.ability_ctx(seat));
        let stacks_before = self.ability[ix(seat)].stacks;
        for effect in effects.into_iter().filter(Effect::is_accrual) {
            self.apply_effect(seat, effect);
        }
        if hook == Hook::Call
            && !self.v2[ix(seat)]
            && self.apostles[ix(seat)].as_deref() == Some("우로스")
            && self.ability[ix(seat)].stacks > stacks_before
        {
            self.mods.cycle_ready[ix(seat)] = true;
        }
    }

    pub(super) fn open_prediction(&mut self, seat: Seat) {
        if self.apostles[ix(seat)].as_deref() == Some("아네트") && self.can_spend(seat) {
            self.mods.predict_open[ix(seat)] = true;
        }
    }

    pub(super) fn angry_han(&self, winner: Seat, from: Option<Seat>) -> u32 {
        if from.is_some() && self.mods.angry_from[ix(winner)] == from {
            2
        } else {
            0
        }
    }

    pub(super) fn accrue_river_bullet(&mut self, seat: Seat) {
        let i = ix(seat);
        if self.v2[i] || self.apostles[i].as_deref() != Some("시온 더 다크불릿") {
            return;
        }
        let groups = (self.rivers[i]
            .iter()
            .filter(|tile| tile.called_by.is_none())
            .count()
            / 6) as u8;
        if groups > self.mods.sion_river_groups[i] {
            self.mods.sion_river_groups[i] = groups;
            self.apply_effect(
                seat,
                Effect::GainStack {
                    cap: 3,
                    persist: false,
                },
            );
        }
    }

    pub(super) fn pira_dora_count(&self, i: usize) -> u8 {
        let this_round = self.pira_draws[i]
            .iter()
            .filter(|&&tile| self.tile_is_dora(tile))
            .take(4)
            .count() as u8;
        self.ability[i].dora_drawn.saturating_add(this_round).min(4)
    }

    pub(super) fn body_progress(&self, seat: Seat) -> Option<(usize, u8, bool)> {
        let i = ix(seat);
        if self.v2[i] {
            return None;
        }
        let hand = &self.hands[i];
        let melds = &self.melds[i];
        match self.apostles[i].as_deref()? {
            "클로에" => Some((cond::body_count(hand, melds), u8::MAX, true)),
            "코페" => Some((cond::kotsu_total(hand, melds), 2, false)),
            "쥬비" => Some((cond::shuntsu_total(hand, melds), 3, false)),
            _ => None,
        }
    }

    pub(super) fn accrue_body_progress(&mut self, seat: Seat, before: Option<(usize, u8, bool)>) {
        if let (Some((before, cap, persist)), Some((after, _, _))) =
            (before, self.body_progress(seat))
        {
            for _ in before..after {
                self.apply_effect(seat, Effect::GainStack { cap, persist });
            }
        }
    }

    pub(super) fn ability_ctx(&self, seat: Seat) -> AbilityCtx {
        let i = ix(seat);
        let st = &self.ability[i];
        AbilityCtx {
            seat,
            dealer: self.dealer,
            hand: self.hands[i].clone(),
            melds: self.melds[i].clone(),
            draws: self.draws[i],
            rinshan: self.trigger.rinshan,
            tile: self.trigger.tile,
            from: self.trigger.from,
            sp: st.sp,
            uses_left: st.uses_left,
            sealed_draws: st.sealed_draws,
            round_flags: st.round_flags,
            wall_remaining: self.wall.remaining(),
            calls: self.open_calls(),
            rank: self.rank_of(seat),
            river: self.rivers[i]
                .iter()
                .filter(|r| r.called_by.is_none() && !self.mods.cleaned_rivers[i].contains(&r.tile))
                .map(|r| r.tile)
                .collect(),
            live_back: self.wall.live_back(),
            scores: self.scores,
            first_dealer: self.first_dealer,
            riichi: std::array::from_fn(|k| self.riichi[k] || self.double_riichi[k]),
            open_of: std::array::from_fn(|k| {
                self.melds[k].iter().filter(|m| m.is_open()).count() as u8
            }),
            dora_kinds: self.dora_kinds(),
            dora_discarded: self.discarded_dora(seat),
            draws_since_riichi: self.draws_at_riichi[i].map(|at| self.draws[i].saturating_sub(at)),
            discards_after_riichi: self.discards_at_riichi[i]
                .map(|at| self.discards[i].saturating_sub(at)),
            riichi_count: self
                .riichi
                .iter()
                .zip(self.double_riichi.iter())
                .filter(|(r, d)| **r || **d)
                .count() as u8,
            first_riichi: self.riichi_order.first().copied(),
            mark: self.mods.mark[i],
            tenpai: self.is_tenpai_counts(&counts(&self.hands[i]), &self.melds[i]),
            call: self.pending_call.map(|(kind, _)| kind),
            called_from: self.pending_call.and_then(|(_, from)| from),
            snap: if self.scoring_seat == Some(seat) {
                self.score_snap.clone()
            } else {
                None
            },
            winner: self.scoring_seat,
            declaring_riichi: self.declaring_riichi,
            hidden_riichi: self.mods.hidden_riichi[i],
            stacks: st.stacks,
            medals: st.medals,
            dora_drawn: self.pira_dora_count(i),
            own_wins: st.own_wins,
            pending_angry: st.pending_angry,
            han_down: self.mods.winner_reduce[i],
            sp_of: self.ability_sp(),
            immune: self.mods.immune,
            honey: self.mods.honey,
            apostles: self.apostles.clone(),
            wall_front: self.wall.peek_front(4),
            dead_rinshan: self.wall.rinshan_tiles(),
            next_indicator: self.wall.next_indicator(),
            pond: self.mods.pond[i],
            calls_from: std::array::from_fn(|from| {
                self.melds[i]
                    .iter()
                    .filter(|m| m.called_from() == Some(Seat(from as u8)))
                    .count() as u8
            }),
            indicators: self.wall.dora_indicators().to_vec(),
            fetched: self.mods.fetched[i],
            silver_kinds: self
                .mods
                .silver
                .iter()
                .filter(|(_, owner)| *owner == seat)
                .filter_map(|(slot, _)| self.wall.dora_indicators().get(*slot))
                .map(|t| t.kind().dora_from_indicator())
                .collect(),
            river_total: (0..4)
                .map(|k| {
                    self.rivers[k]
                        .iter()
                        .filter(|r| {
                            r.called_by.is_none() && !self.mods.cleaned_rivers[k].contains(&r.tile)
                        })
                        .count()
                })
                .sum(),
        }
    }

    pub(super) fn dora_kinds(&self) -> Vec<TileKind> {
        self.wall
            .dora_indicators()
            .iter()
            .map(|t| t.kind().dora_from_indicator())
            .collect()
    }

    pub(super) fn tile_is_dora(&self, tile: TileId) -> bool {
        tile.is_red() || self.dora_kinds().contains(&tile.kind())
    }

    /// Discarded tiles that are dora under the current indicators, called tiles included.
    pub(super) fn discarded_dora(&self, seat: Seat) -> u8 {
        self.rivers[ix(seat)]
            .iter()
            .filter(|tile| self.tile_is_dora(tile.tile))
            .count() as u8
    }

    /// Chi, pon, daiminkan and kakan already on the table. Ankan is not a call.
    pub(super) fn open_calls(&self) -> u8 {
        self.melds.iter().flatten().filter(|m| m.is_open()).count() as u8
    }

    /// Higher score first. An equal score goes to the seat closer to the first dealer.
    pub(super) fn rank_of(&self, seat: Seat) -> u8 {
        cond::ranks(self.scores, self.first_dealer)[ix(seat)]
    }

    /// Fold stored ability mods into a win that was evaluated before the score hooks.
    pub(super) fn apply_score_mods(
        &self,
        winner: Seat,
        from: Option<Seat>,
        result: &mut WinResult,
        closed: &[TileId],
    ) {
        let i = ix(winner);
        for (yaku, han) in &mut result.yaku {
            if let Some(&(_, replaced)) =
                self.mods.yaku_han[i].iter().rev().find(|(y, _)| y == yaku)
            {
                *han = replaced;
            }
        }
        if self.mods.disable_dora[i] {
            result.dora = 0;
            result.red = 0;
            result.ura = 0;
        }
        let mut tiles = closed.to_vec();
        for meld in &self.melds[i] {
            tiles.extend(meld.tiles().iter().copied());
        }
        let extra: u32 = if self.mods.disable_dora[i] {
            0
        } else {
            self.mods.extra_dora[i]
                .iter()
                .map(|kind| tiles.iter().filter(|t| t.kind() == *kind).count() as u32)
                .sum()
        };
        let silver: u32 = if self.mods.disable_dora[i] {
            0
        } else {
            self.mods
                .silver
                .iter()
                .filter(|(_, owner)| *owner == winner)
                .filter_map(|(slot, _)| self.wall.dora_indicators().get(*slot))
                .map(|t| t.kind().dora_from_indicator())
                .map(|kind| tiles.iter().filter(|t| t.kind() == kind).count() as u32)
                .sum()
        };
        result.dora = result.dora.saturating_add(extra).saturating_add(silver);
        let yaku_total: u32 = result.yaku.iter().map(|(_, han)| *han).sum();
        let bless = self.kotsu_bless_han(winner, result);
        let gross = yaku_total
            .saturating_add(result.dora)
            .saturating_add(result.red)
            .saturating_add(result.ura)
            .saturating_add(self.mods.bonus_han[i])
            .saturating_add(bless)
            .saturating_add(self.mods.rank_rise[i])
            .saturating_add(self.angry_han(winner, from))
            .saturating_add(u32::from(self.ability[i].prediction_bonus))
            .saturating_add(result.honba_han);
        let reduce = from
            .map(|seat| self.mods.reduce_han[ix(seat)])
            .unwrap_or(0)
            .saturating_add(self.mods.winner_reduce[i]);
        let han = gross.saturating_sub(reduce);
        result.han = han;
        result.base = base_points(result.fu, han);
    }

    pub(super) fn is_yakuman(result: &WinResult) -> bool {
        result.yaku.iter().any(|&(_, h)| h >= 13)
    }

    pub(super) fn pre_win_zero_han(
        &self,
        seat: Seat,
        from: Option<Seat>,
        result: &WinResult,
        closed: &[TileId],
    ) -> bool {
        if Self::is_yakuman(result) {
            return false;
        }
        let mut preview = result.clone();
        self.apply_score_mods(seat, from, &mut preview, closed);
        preview.han == 0
    }

    pub(super) fn reveal_ghost(&mut self, seat: Seat) {
        if let Some(tile) = self.mods.ghost_discard[ix(seat)].take() {
            self.reveal_discard(seat, tile);
        }
    }

    /// A face-down discard is shown once it is the winning tile.
    pub(super) fn reveal_discard(&mut self, seat: Seat, tile: TileId) {
        if let Some(river) = self.rivers[ix(seat)]
            .iter_mut()
            .rev()
            .find(|r| r.tile == tile && r.called_by.is_none())
        {
            river.face_down = None;
        }
    }

    /// River as `viewer` may see it. Another seat's face-down discard is replaced, a cleared
    /// tile is gone for the other seats but not its owner (스피키(메이드)), 바롱's disguise shows another kind to the other
    /// seats, and a 셰이디 shuffle reorders the river and drops the tsumogiri hints (B27).
    pub(crate) fn river_for(&self, viewer: Seat, owner: Seat) -> Vec<RiverTile> {
        let o = ix(owner);
        let mut shown: Vec<(TileId, RiverTile)> = self.rivers[o]
            .iter()
            .filter(|r| {
                r.called_by.is_some()
                    || viewer == owner
                    || !self.mods.cleaned_rivers[o].contains(&r.tile)
            })
            .map(|r| {
                let hidden = r.face_down == Some(true) && viewer != owner && r.called_by.is_none();
                let disguise = self.mods.disguise[o]
                    .iter()
                    .find(|(tile, _)| *tile == r.tile)
                    .filter(|_| viewer != owner && r.called_by.is_none());
                let tile = if hidden {
                    FACE_DOWN_TILE
                } else if let Some((_, kind)) = disguise {
                    TileId::disguised_as(*kind)
                } else {
                    r.tile
                };
                (
                    r.tile,
                    RiverTile {
                        tile,
                        tsumogiri: r.tsumogiri,
                        riichi_declare: r.riichi_declare,
                        called_by: r.called_by,
                        face_down: r.face_down.filter(|_| hidden || viewer == owner),
                    },
                )
            })
            .collect();
        if let Some(order) = &self.mods.river_order[o] {
            let mut ordered: Vec<(usize, (TileId, RiverTile))> = Vec::new();
            let mut rest = Vec::new();
            for entry in shown {
                match order.iter().position(|t| *t == entry.0) {
                    Some(rank) => ordered.push((rank, entry)),
                    None => rest.push(entry),
                }
            }
            ordered.sort_by_key(|(rank, _)| *rank);
            shown = ordered
                .into_iter()
                .map(|(_, (id, mut r))| {
                    r.tsumogiri = false;
                    (id, r)
                })
                .chain(rest)
                .collect();
        }
        shown.into_iter().map(|(_, r)| r).collect()
    }

    /// Tiles offered as this seat's next draw. Empty for everyone else.
    pub(crate) fn wall_choice_for(&self, seat: Seat) -> Option<Vec<TileId>> {
        match &self.phase {
            Phase::WallChoice { seat: s, tiles } if *s == seat => Some(tiles.clone()),
            _ => None,
        }
    }
}
