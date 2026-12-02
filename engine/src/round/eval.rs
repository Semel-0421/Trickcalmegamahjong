use super::*;

impl Round {
    pub(super) fn seat_wind(&self, seat: Seat) -> TileKind {
        TileKind(27 + (seat.0 + 4 - self.dealer.0) % 4)
    }

    pub(super) fn base_ctx(&self, seat: Seat, win_tile: TileKind, tsumo: bool) -> WinContext {
        let i = ix(seat);
        let menzen = self.melds[i].iter().all(|m| !m.is_open());
        let mut ctx = WinContext::new(
            self.seat_wind(seat),
            self.round_wind,
            win_tile,
            tsumo,
            menzen,
        );
        let hidden = self.mods.hidden_riichi[i];
        ctx.riichi = self.riichi[i] || hidden;
        ctx.double_riichi = self.double_riichi[i];
        ctx.ippatsu = self.ippatsu[i] && !hidden;
        ctx.concealed_pons = self.mods.concealed_pons[i];
        ctx
    }

    pub(super) fn evaluate_hand(
        &self,
        seat: Seat,
        closed: &[TileId],
        ctx: &WinContext,
    ) -> Option<WinResult> {
        let dora: Vec<TileKind> = self
            .wall
            .dora_indicators()
            .iter()
            .map(|t| t.kind().dora_from_indicator())
            .collect();
        let hidden_only = self.mods.hidden_riichi[ix(seat)]
            && !self.riichi[ix(seat)]
            && !self.double_riichi[ix(seat)];
        let ura: Vec<TileKind> = if hidden_only {
            Vec::new()
        } else {
            self.wall
                .ura_indicators()
                .iter()
                .map(|t| t.kind().dora_from_indicator())
                .collect()
        };
        evaluate(
            &counts(closed),
            closed,
            &self.melds[ix(seat)],
            ctx,
            &dora,
            &ura,
            self.honba,
            &self.rules,
        )
    }

    /// Tsumo result for the seat to act (its drawn tile completes the hand).
    pub(super) fn tsumo_result(&self, turn: &Turn) -> Option<WinResult> {
        self.query_win_check(turn.seat);
        let drawn = turn.drawn?;
        let seat = turn.seat;
        let i = ix(seat);
        let mut ctx = self.base_ctx(seat, drawn.kind(), true);
        ctx.rinshan = turn.rinshan;
        ctx.haitei = !turn.rinshan && self.wall.remaining() == 0;
        let first = self.draws[i] == 1 && self.rivers[i].is_empty() && !self.any_call;
        ctx.tenhou = first && seat == self.dealer;
        ctx.chiihou = first && seat != self.dealer;
        let result = self.evaluate_hand(seat, &self.hands[i], &ctx)?;
        if self.pre_win_zero_han(seat, None, &result, &self.hands[i]) {
            return None;
        }
        Some(result)
    }

    /// Ron result for `seat` on `tile` (a discard, or a kakan tile when `chankan`).
    /// Furiten is not considered here.
    #[cfg(test)]
    pub(super) fn ron_result(&self, seat: Seat, tile: TileId, chankan: bool) -> Option<WinResult> {
        self.ron_result_from(seat, None, tile, chankan)
    }

    /// Like [`Round::ron_result`], also accounting for pre-existing payment reductions on `from`.
    pub(super) fn ron_result_from(
        &self,
        seat: Seat,
        from: Option<Seat>,
        tile: TileId,
        chankan: bool,
    ) -> Option<WinResult> {
        self.query_win_check(seat);
        let i = ix(seat);
        let mut ctx = self.base_ctx(seat, tile.kind(), false);
        ctx.chankan = chankan;
        ctx.houtei = !chankan && self.wall.remaining() == 0;
        ctx.renhou = self.draws[i] == 0 && !self.any_call;
        let mut closed = self.hands[i].clone();
        closed.push(tile);
        let result = self.evaluate_hand(seat, &closed, &ctx)?;
        if self.pre_win_zero_han(seat, from, &result, &closed) {
            return None;
        }
        Some(result)
    }

    /// Waits of a 13-tile hand (`13 - 3 x melds` concealed tiles).
    pub(super) fn hand_waits(&self, seat: Seat) -> Vec<TileKind> {
        let mut closed = counts(&self.hands[ix(seat)]);
        // On her own turn the hand also holds the drawn tile; the waits are of the 13 before it.
        if let Phase::Turn(t) = &self.phase
            && t.seat == seat
            && self.hands[ix(seat)].len() % 3 == 2
            && let Some(drawn) = t.drawn
        {
            closed[drawn.kind().0 as usize] -= 1;
        }
        waits(&closed, self.melds[ix(seat)].len())
    }

    pub(super) fn is_furiten(&self, seat: Seat) -> bool {
        let i = ix(seat);
        if self.furiten_temp[i] || self.furiten_riichi[i] {
            return true;
        }
        let w = self.hand_waits(seat);
        self.rivers[i]
            .iter()
            .any(|r| w.contains(&r.tile.kind()) && !self.mods.cleaned_rivers[i].contains(&r.tile))
            || self.mods.erased[i].iter().any(|t| w.contains(&t.kind()))
    }

    pub(super) fn furiten_blocks(&self, seat: Seat, from: Seat, tile: TileId) -> bool {
        let i = ix(seat);
        self.is_furiten(seat)
            && self.mods.furiten_bait[i] != Some(tile.kind())
            && !(self.mods.furiten_against_leader[i] && self.rank_of(from) == 1)
    }

    pub(super) fn ron_blocked(&self, seat: Seat, from: Seat) -> bool {
        let source = ix(from);
        self.mods.protected_targets[source][ix(seat)]
            && self.draws[source] < self.mods.protected_until[source]
    }

    /// Formal tenpai (pure karaten excluded) for a 13-tile hand.
    pub(super) fn is_tenpai_counts(&self, closed: &Counts, melds: &[Meld]) -> bool {
        let w = waits(closed, melds.len());
        !w.is_empty() && !is_pure_karaten(closed, melds, &w)
    }

    /// A chi, pon or kan happened: ippatsu is lost for everyone and the call
    /// ends tenhou/chiihou/double riichi/renhou chances.
    pub(super) fn note_call(&mut self) {
        self.any_call = true;
        self.ippatsu = [false; 4];
        self.ippatsu_grace = [0; 4];
    }

    pub(super) fn mark_miss(&mut self, seat: Seat) {
        if self.riichi[ix(seat)] || self.mods.hidden_riichi[ix(seat)] {
            self.furiten_riichi[ix(seat)] = true;
        } else {
            self.furiten_temp[ix(seat)] = true;
        }
    }

    // ---- actions ----

    pub fn legal_actions(&self, seat: Seat) -> Vec<Action> {
        match &self.phase {
            Phase::WallChoice { seat: s, tiles } if *s == seat => (0..tiles.len() as u8)
                .map(|i| Action::UseAbility {
                    target: None,
                    choice: Some(i),
                })
                .collect(),
            Phase::Turn(t) if t.seat == seat => self.turn_actions(t),
            Phase::Pick(p) if p.seat == seat => p.options.clone(),
            Phase::Intercept {
                seat: caller,
                choices,
                ..
            } if *caller == seat => choices.clone(),
            Phase::Pending(p) if p.resp[ix(seat)] == Resp::Waiting => {
                let o = &p.opts[ix(seat)];
                let mut v = Vec::new();
                if o.ron {
                    v.push(Action::Ron);
                }
                v.extend(o.pon.iter().map(|&pair| Action::Pon(pair)));
                if o.kan {
                    v.push(Action::Daiminkan);
                }
                v.extend(o.chi.iter().map(|&pair| Action::Chi(pair)));
                v.push(Action::Pass);
                v
            }
            _ => Vec::new(),
        }
    }

    pub(super) fn turn_actions(&self, t: &Turn) -> Vec<Action> {
        let s = t.seat;
        let i = ix(s);
        if let Some(drawn) = t.drawn
            && (0..4).any(|source| {
                self.mods.freeze_targets[source][i]
                    && self.draws[source] < self.mods.freeze_until[source]
                    && self.mods.frozen_waits[source].contains(&drawn.kind())
            })
        {
            let mut only = vec![Action::Discard(drawn)];
            // R6: a v2 freeze still lets her win by tsumo on the frozen tile.
            let v1_freeze = (0..4).any(|source| {
                self.mods.freeze_targets[source][i]
                    && self.draws[source] < self.mods.freeze_until[source]
                    && self.mods.frozen_waits[source].contains(&drawn.kind())
                    && !self.v2[source]
            });
            if !v1_freeze && self.tsumo_result(t).is_some() {
                only.push(Action::Tsumo);
            }
            return only;
        }
        let mut v = Vec::new();
        for &tile in &self.hands[i] {
            if (self.riichi[i] || self.mods.hidden_riichi[i]) && Some(tile) != t.drawn {
                continue;
            }
            if t.forbidden.contains(&tile.kind()) {
                continue;
            }
            v.push(Action::Discard(tile));
        }
        if t.drawn.is_none() {
            if self.apostles[i].as_deref().is_some_and(can_use_after_claim) {
                v.extend(self.use_actions(s));
            }
            if self.mods.copy_from[i]
                .as_deref()
                .is_some_and(can_use_after_claim)
            {
                v.extend(self.copy_actions(s));
            }
            if self.mods.cycle_ready[i] && self.wall.remaining() >= 2 {
                v.push(Action::UseAbility {
                    target: None,
                    choice: Some(CYCLE_CHOICE),
                });
            }
            return v;
        }
        if self.tsumo_result(t).is_some() {
            v.push(Action::Tsumo);
        }
        if self.can_declare_riichi(s) {
            for &tile in &self.hands[i] {
                let mut c = counts(&self.hands[i]);
                c[tile.kind().0 as usize] -= 1;
                if self.is_tenpai_counts(&c, &self.melds[i]) {
                    v.push(Action::Riichi(tile));
                    if self.riichi_ability_ready(s) {
                        v.push(Action::RiichiAbility(tile));
                    }
                }
            }
        }
        if self.can_kan() {
            let c = counts(&self.hands[i]);
            for k in 0..34u8 {
                if c[k as usize] == 4 && self.ankan_allowed(s, t, TileKind(k)) {
                    v.push(Action::Ankan(TileKind(k)));
                }
            }
            if !self.riichi[i] && !self.mods.hidden_riichi[i] {
                for &tile in &self.hands[i] {
                    let pon = self.melds[i]
                        .iter()
                        .any(|m| matches!(m, Meld::Pon { .. }) && m.kind() == tile.kind());
                    if pon {
                        v.push(Action::Kakan(tile));
                    }
                }
            }
        }
        v.extend(self.use_actions(s));
        v.extend(self.bella_actions(t));
        v.extend(self.copy_actions(s));
        if self.mods.predict_open[i] {
            v.extend(other_seats(s).map(|target| Action::UseAbility {
                target: Some(target),
                choice: None,
            }));
        }
        if self.mods.vivi_open[i] {
            v.push(Action::UseAbility {
                target: None,
                choice: Some(SWAP_CHOICE),
            });
        }
        v
    }

    /// 벨라 may trade a hand tile for an opponent's river tile once her gauge is full and the
    /// opponents' rivers hold 6 tiles together. A riichi hand may only give the drawn tile.
    /// Face-down and cleared tiles cannot be taken, and four live tiles must remain so the
    /// taken tile can sit behind the other three draws.
    pub(super) fn bella_actions(&self, t: &Turn) -> Vec<Action> {
        let s = t.seat;
        let i = ix(s);
        let Some(drawn) = t.drawn else {
            return Vec::new();
        };
        if self.apostles[i].as_deref() != Some("벨라")
            || !self.can_spend(s)
            || self.wall.remaining() < 4
        {
            return Vec::new();
        }
        let remains = |o: Seat| -> Vec<&RiverTile> {
            self.rivers[ix(o)]
                .iter()
                .filter(|r| {
                    r.called_by.is_none() && !self.mods.cleaned_rivers[ix(o)].contains(&r.tile)
                })
                .collect()
        };
        let total: usize = other_seats(s).into_iter().map(|o| remains(o).len()).sum();
        if total < 6 {
            return Vec::new();
        }
        let mut gives: Vec<TileId> = Vec::new();
        if self.riichi[i] || self.mods.hidden_riichi[i] {
            gives.push(drawn);
        } else {
            for &tile in &self.hands[i] {
                if !gives
                    .iter()
                    .any(|g| g.kind() == tile.kind() && g.is_red() == tile.is_red())
                {
                    gives.push(tile);
                }
            }
        }
        let mut out = Vec::new();
        for from in other_seats(s) {
            if self.mods.immune[ix(from)] {
                continue;
            }
            for river in remains(from)
                .into_iter()
                .filter(|r| r.face_down != Some(true))
            {
                for &give in &gives {
                    out.push(Action::RiverExchange {
                        from,
                        take: river.tile,
                        give,
                    });
                }
            }
        }
        out
    }

    /// R1: v2 리뉴아 may use her active together with the riichi declaration.
    pub(super) fn riichi_ability_ready(&self, s: Seat) -> bool {
        self.v2[ix(s)] && self.apostles[ix(s)].as_deref() == Some("리뉴아") && self.can_spend(s)
    }

    /// Kans need a live tile left (no kan on the last tile) and fewer than 4 kans this round.
    pub(super) fn can_kan(&self) -> bool {
        self.kans < 4 && self.wall.remaining() > 0
    }

    /// A riichi seat may ankan only the tile it just drew, and only when the waits do not change.
    pub(super) fn ankan_allowed(&self, s: Seat, t: &Turn, kind: TileKind) -> bool {
        let i = ix(s);
        if !self.riichi[i] && !self.mods.hidden_riichi[i] {
            return true;
        }
        let Some(drawn) = t.drawn else {
            return false;
        };
        if drawn.kind() != kind {
            return false;
        }
        let mut before = counts(&self.hands[i]);
        before[kind.0 as usize] -= 1;
        let mut after = before;
        after[kind.0 as usize] -= 3;
        let w_before = waits(&before, self.melds[i].len());
        let w_after = waits(&after, self.melds[i].len() + 1);
        !w_before.is_empty() && w_before == w_after
    }

    pub(super) fn can_declare_riichi(&self, s: Seat) -> bool {
        let i = ix(s);
        !self.riichi[i]
            && !self.mods.hidden_riichi[i]
            && self.melds[i].iter().all(|m| !m.is_open())
            && self.wall.remaining() > 0
    }
}
