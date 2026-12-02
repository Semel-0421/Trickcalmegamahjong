use super::*;

impl Round {
    pub(super) fn apply_spotlight(&mut self, seat: Seat) {
        let i = ix(seat);
        let roll = self.ability_rng.random_range(0..3u8);
        let branch = [
            Branch::SpotlightRed,
            Branch::SpotlightGreen,
            Branch::SpotlightBlue,
        ][usize::from(roll)];
        self.queued.push(Event::BranchDrawn { seat, branch });
        match roll {
            0 => {
                self.mods.reduce_han[i] = self.mods.reduce_han[i].saturating_add(2);
                self.ability[i].round_flags |= FLAG_REDUCE_PAYMENT;
            }
            1 => {
                self.mods.bonus_han[i] = self.mods.bonus_han[i].saturating_add(2);
                self.ability[i].round_flags |= FLAG_ADD_HAN;
            }
            _ => self.ippatsu_grace[i] = self.ippatsu_grace[i].max(1),
        }
    }

    pub(super) fn apply_fortune(&mut self, seat: Seat) {
        let i = ix(seat);
        let roll = self.ability_rng.random_range(0..3u8);
        let branch = [
            Branch::FortuneUmbrella,
            Branch::FortuneEmbers,
            Branch::FortuneScratch,
        ][usize::from(roll)];
        self.queued.push(Event::BranchDrawn { seat, branch });
        match roll {
            0 => {
                self.mods.reduce_han[i] = self.mods.reduce_han[i].saturating_add(1);
                self.ability[i].round_flags |= FLAG_REDUCE_PAYMENT;
            }
            1 => {
                self.mods.bonus_han[i] = self.mods.bonus_han[i].saturating_add(1);
                self.ability[i].round_flags |= FLAG_ADD_HAN;
            }
            _ => {
                let Some(pick) = self.random_exposed_opponent(seat) else {
                    return;
                };
                let t = ix(pick);
                self.mods.extra_ron_han[t] = self.mods.extra_ron_han[t].saturating_add(1);
                self.ability[i].round_flags |= FLAG_PAYMENT;
            }
        }
    }

    pub(super) fn random_exposed_opponent(&mut self, seat: Seat) -> Option<Seat> {
        let eligible: Vec<_> = other_seats(seat)
            .into_iter()
            .filter(|&other| !self.mods.immune[ix(other)])
            .collect();
        if eligible.is_empty() {
            return None;
        }
        Some(eligible[self.ability_rng.random_range(0..eligible.len())])
    }

    pub(super) fn apply_poison(&mut self, seat: Seat) {
        let Some(pick) = self.random_exposed_opponent(seat) else {
            return;
        };
        let t = ix(pick);
        self.mods.extra_han[t] = self.mods.extra_han[t].saturating_add(1);
        self.ability[ix(seat)].round_flags |= FLAG_PAYMENT;
    }

    pub(super) fn kotsu_bless_han(&self, winner: Seat, result: &WinResult) -> u32 {
        let Some(source) = self.mods.kotsu_bless else {
            return 0;
        };
        if (winner != source && self.mods.kotsu_skip[ix(winner)])
            || !cond::has_kotsu_yaku(&result.yaku)
        {
            return 0;
        }
        if winner == source { 2 } else { 1 }
    }

    pub(super) fn payment_mods(&self, winner: Seat) -> PaymentMods {
        let st = self.ability[ix(winner)];
        PaymentMods {
            halve: self.mods.halve,
            extra_han: self.mods.extra_han,
            extra_ron_han: self.mods.extra_ron_han,
            fixed: self.mods.fixed,
            stored: if st.collect_stored { st.stored } else { 0 },
            spread_ron: self.mods.spread_ron[ix(winner)],
            spread_ron_skip: self.mods.immune,
        }
    }

    /// Rank-rise han is spent only after the preview shows the rank actually rises (A8).
    pub(super) fn queue_rank_rise(&mut self, seat: Seat, effects: &[Effect]) -> bool {
        if effects.is_empty() || effects.iter().any(|e| !matches!(e, Effect::RankRiseHan(_))) {
            return false;
        }
        for effect in effects {
            let Effect::RankRiseHan(n) = effect else {
                continue;
            };
            let pending = &mut self.mods.rank_rise_pending[ix(seat)];
            *pending = pending.saturating_add(*n);
        }
        true
    }

    pub(super) fn confirm_rank_rise(&mut self, events: &mut Vec<Event>) {
        let Some(winner) = self.scoring_seat else {
            return;
        };
        let i = ix(winner);
        let n = self.mods.rank_rise_pending[i];
        self.mods.rank_rise_pending[i] = 0;
        if n == 0 || !self.rank_rises(winner) {
            return;
        }
        let name = self.apostles[i].clone().unwrap_or_default();
        events.extend(self.execute_ability(
            winner,
            name,
            vec![Effect::RankRiseHan(n)],
            None,
            false,
        ));
        self.mods.rank_rise[i] = std::mem::take(&mut self.mods.rank_rise_pending[i]);
    }

    pub(super) fn rank_rises(&self, seat: Seat) -> bool {
        let Some(result) = &self.pending_win else {
            return false;
        };
        if self.scoring_seat != Some(seat) {
            return false;
        }
        if self.melds[ix(seat)].iter().any(|m| m.is_open()) {
            return false;
        }
        let mut preview = result.clone();
        let tiles = self.win_tiles(seat, self.trigger.from);
        self.apply_score_mods(seat, self.trigger.from, &mut preview, &tiles);
        if !Self::is_yakuman(&preview) && preview.han == 0 {
            return false;
        }
        let delta = settle_win_adjusted(
            seat,
            self.trigger.from,
            self.dealer,
            &preview,
            self.deposits,
            &self.pao[ix(seat)],
            self.personality_ctx(),
            &self.payment_mods(seat),
        )
        .delta;
        let mut after = self.scores;
        for i in 0..4 {
            after[i] = after[i].saturating_add(delta[i]);
        }
        cond::ranks(after, self.first_dealer)[ix(seat)]
            < cond::ranks(self.scores, self.first_dealer)[ix(seat)]
    }

    pub(super) fn win_tiles(&self, seat: Seat, from: Option<Seat>) -> Vec<TileId> {
        let mut hand = self.hands[ix(seat)].clone();
        if from.is_some()
            && let Some(tile) = self.trigger.tile
        {
            hand.push(tile);
        }
        hand.sort();
        hand
    }

    pub(super) fn remember_payment(&mut self, ev: &Event) {
        let Event::Win {
            deltas,
            from,
            winner,
            ..
        } = ev
        else {
            return;
        };
        if self.ability[ix(*winner)].collect_stored && self.ability[ix(*winner)].stored > 0 {
            self.ability[ix(*winner)].stored = 0;
            self.ability[ix(*winner)].collect_stored = false;
        }
        let Some(from) = *from else {
            return;
        };
        if !self.mods.store_payment[ix(from)] {
            return;
        }
        let paid = -deltas[ix(from)];
        if paid > 0 {
            let st = &mut self.ability[ix(from)];
            st.stored = st.stored.saturating_add(paid);
            st.collect_stored = true;
        }
    }

    /// A score follow-up for an ability that already spent when it armed. No second spend.
    pub(super) fn fire_armed_score(&mut self, seat: Seat) -> Vec<Event> {
        let i = ix(seat);
        self.mods.score_arm[i] = false;
        if self.ability_blocked(seat) {
            return Vec::new();
        }
        let Some(name) = self.apostles[i].clone() else {
            return Vec::new();
        };
        let Some(ability) = implementation(&name) else {
            return Vec::new();
        };
        let effects = ability.on_score(&self.ability_ctx(seat));
        if effects.is_empty() {
            return Vec::new();
        }
        let target = effects.iter().find_map(effect_target);
        let ability_name = ability_label(&name, ability);
        let events = vec![Event::AbilityUsed {
            seat,
            apostle: name,
            ability: ability_name,
            target,
        }];
        for effect in effects {
            self.apply_effect(seat, effect);
        }
        events
    }
}
