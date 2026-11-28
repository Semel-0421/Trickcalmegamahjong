use super::*;

impl Round {
    pub(super) fn make_snap(
        &self,
        winner: Seat,
        from: Option<Seat>,
        win_tile: TileId,
        result: &WinResult,
    ) -> ScoreSnap {
        let i = ix(winner);
        let mut tiles = self.hands[i].clone();
        if from.is_some() {
            tiles.push(win_tile);
        }
        for meld in &self.melds[i] {
            tiles.extend(meld.tiles().iter().copied());
        }
        let dora_kinds = self.dora_kinds();
        let payer_score = from.map(|s| self.scores[ix(s)]).unwrap_or(0);
        let payer_open = from
            .map(|s| self.melds[ix(s)].iter().any(|m| m.is_open()))
            .unwrap_or(false);
        let payer_riichi = from
            .map(|s| self.riichi[ix(s)] || self.double_riichi[ix(s)])
            .unwrap_or(false);
        let declare_tile = from.is_some_and(|s| {
            self.rivers[ix(s)]
                .iter()
                .any(|r| r.tile == win_tile && r.riichi_declare && r.called_by.is_none())
        });
        let winner_pos = self.riichi_order.iter().position(|s| *s == winner);
        let payer_pos = from.and_then(|s| self.riichi_order.iter().position(|x| *x == s));
        let chase = match (winner_pos, payer_pos) {
            (Some(w), Some(p)) => p > w,
            _ => false,
        };
        let calls_from_payer = from
            .map(|s| {
                self.melds[i]
                    .iter()
                    .filter(|m| m.called_from() == Some(s))
                    .count() as u8
            })
            .unwrap_or(0);
        let mut copies = 0u8;
        for river in &self.rivers {
            for tile in river {
                if tile.called_by.is_none() && tile.tile.kind() == win_tile.kind() {
                    copies += 1;
                }
            }
        }
        if from.is_some() {
            copies = copies.saturating_sub(1);
        }
        let mut closed = self.hands[i].clone();
        if from.is_none()
            && let Some(pos) = closed.iter().position(|t| *t == win_tile)
        {
            closed.remove(pos);
        }
        let (_, best_payer_score) = cond::best_payer(self.scores, winner, self.first_dealer);
        let hand_dora = cond::hand_dora(&tiles, &dora_kinds);
        ScoreSnap {
            yaku: result.yaku.clone(),
            menzen: self.melds[i].iter().all(|m| !m.is_open()),
            tsumo: from.is_none(),
            wait: result.wait,
            waits: waits(&counts(&closed), self.melds[i].len()).len() as u8,
            dora: result.dora,
            red: result.red,
            ura: result.ura,
            kotsu: result.kotsu,
            shuntsu: result.shuntsu,
            bodies: result
                .bodies
                .iter()
                .copied()
                .map(|(kind, shuntsu, kan)| ScoreBody { kind, shuntsu, kan })
                .collect(),
            tiles,
            unseen_waits: if from.is_none() {
                self.unseen_waits(winner, win_tile)
            } else {
                0
            },
            first_round: self.discards[ix(self.dealer)] < 2,
            payer: from,
            payer_score,
            payer_rank: from.map(|s| self.rank_of(s)).unwrap_or(0),
            payer_open,
            payer_riichi,
            declare_tile,
            chase,
            best_payer_score,
            calls_from_payer,
            prior_win_copies: copies,
            hand_dora,
        }
    }

    /// Wait-kind tiles she cannot see, excluding the tile just drawn (B11).
    pub(super) fn unseen_waits(&self, seat: Seat, drawn: TileId) -> u8 {
        let i = ix(seat);
        let mut closed = self.hands[i].clone();
        if let Some(pos) = closed.iter().position(|t| *t == drawn) {
            closed.remove(pos);
        }
        let kinds = waits(&counts(&closed), self.melds[i].len());
        let mut unseen = 0u8;
        for kind in kinds {
            let exclude = u8::from(drawn.kind() == kind);
            let mut seen = closed.iter().filter(|t| t.kind() == kind).count() as u8;
            for meld in &self.melds[i] {
                seen += meld.tiles().iter().filter(|t| t.kind() == kind).count() as u8;
            }
            for river in &self.rivers {
                for tile in river {
                    if tile.called_by.is_none() && tile.tile.kind() == kind {
                        seen += 1;
                    }
                }
            }
            for (si, melds) in self.melds.iter().enumerate() {
                if si == i {
                    continue;
                }
                for meld in melds {
                    if meld.is_open() {
                        seen += meld.tiles().iter().filter(|t| t.kind() == kind).count() as u8;
                    }
                }
            }
            for indicator in self.wall.dora_indicators() {
                if indicator.kind() == kind {
                    seen += 1;
                }
            }
            let universe = 4u8.saturating_sub(exclude);
            unseen = unseen.saturating_add(universe.saturating_sub(seen));
        }
        unseen
    }

    #[cfg(test)]
    pub(super) fn test_arm(&mut self, names: [Option<&str>; 4], sp: u8) {
        self.rules.abilities = true;
        for (i, name) in names.iter().enumerate() {
            if let Some(name) = *name {
                self.apostles[i] = Some(name.to_string());
                self.ability[i] = AbilityState::for_version(Some(name), self.rules.ability_version);
                self.ability[i].sp = sp;
            }
        }
        self.v2 = self.v2_seats();
    }

    #[cfg(test)]
    pub(super) fn test_odds(&self, seat: Seat) -> u8 {
        self.mods.odds[ix(seat)]
            .iter()
            .map(|e| e.left)
            .max()
            .unwrap_or(0)
    }

    #[cfg(test)]
    pub(super) fn test_boost(&mut self, seat: Seat, draws: u8) {
        self.mods.odds[ix(seat)] = vec![OddsEntry {
            goal: OddsGoal::Waits,
            left: draws,
            drawer: seat,
        }];
    }

    #[cfg(test)]
    pub(super) fn reseed_ability(&mut self, seed: GameSeed, round_index: u32) {
        self.ability_rng = round_rng(&seed, STREAM_ABILITY, round_index);
    }

    #[cfg(test)]
    pub(super) fn dead_tiles(&self) -> usize {
        self.wall.dead_len()
    }
}
