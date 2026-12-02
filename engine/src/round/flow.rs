use super::*;

impl Round {
    pub fn apply(&mut self, seat: Seat, action: Action) -> Result<Vec<Event>, ActionError> {
        let action = match action {
            Action::Chi(mut p) => {
                p.sort();
                Action::Chi(p)
            }
            Action::Pon(mut p) => {
                p.sort();
                Action::Pon(p)
            }
            a => a,
        };
        if !self.legal_actions(seat).contains(&action) {
            let can_act = match &self.phase {
                Phase::Turn(t) => t.seat == seat,
                Phase::Pending(p) => p.resp[ix(seat)] == Resp::Waiting,
                Phase::WallChoice { seat: s, .. } | Phase::Intercept { seat: s, .. } => *s == seat,
                Phase::Pick(p) => p.seat == seat,
                Phase::Ended => false,
            };
            return Err(if can_act {
                ActionError::Illegal
            } else {
                ActionError::NotYourTurn
            });
        }
        if !matches!(action, Action::UseAbility { .. }) {
            self.mods.predict_open[ix(seat)] = false;
            self.mods.cycle_ready[ix(seat)] = false;
            self.mods.vivi_open[ix(seat)] = false;
        }
        match action {
            Action::Discard(t) => Ok(self.do_discard(seat, t, false)),
            Action::Riichi(t) => Ok(self.do_discard(seat, t, true)),
            Action::RiichiAbility(t) => {
                self.riichi_ability = true;
                let events = self.do_discard(seat, t, true);
                self.riichi_ability = false;
                Ok(events)
            }
            Action::Tsumo => Ok(self.do_tsumo(seat)),
            Action::Ron | Action::Pass | Action::Pon(_) | Action::Chi(_) | Action::Daiminkan => {
                Ok(self.answer(seat, action))
            }
            Action::RiverExchange { from, take, give } => {
                Ok(self.do_river_exchange(seat, from, take, give))
            }
            Action::Ankan(k) => Ok(self.do_ankan(seat, k)),
            Action::Kakan(t) => Ok(self.do_kakan(seat, t)),
            Action::UseAbility { target, choice } => {
                if matches!(self.phase, Phase::WallChoice { .. }) {
                    Ok(self.do_wall_choice(seat, choice))
                } else if matches!(self.phase, Phase::Pick(_)) {
                    Ok(self.do_pick(seat, target, choice))
                } else {
                    Ok(self.do_use(seat, target, choice))
                }
            }
        }
    }

    /// 벨라's trade replaces her discard: no pending phase (nobody may ron or call the placed
    /// tile) and the next seat draws. A nullified use (A9) spends and leaves her turn open.
    pub(super) fn do_river_exchange(
        &mut self,
        seat: Seat,
        from: Seat,
        take: TileId,
        give: TileId,
    ) -> Vec<Event> {
        let mut events = self.execute_ability(
            seat,
            "벨라".to_owned(),
            vec![Effect::RiverExchange { from, take, give }],
            Some(from),
            false,
        );
        if events.is_empty() {
            return events;
        }
        let i = ix(seat);
        self.phase = Phase::Ended;
        if self.ippatsu[i] && self.ippatsu_grace[i] > 0 {
            self.ippatsu_grace[i] -= 1;
        } else {
            self.ippatsu[i] = false;
        }
        self.furiten_temp[i] = false;
        events.extend(self.start_draw(seat.next()));
        events
    }

    pub(super) fn do_tsumo(&mut self, seat: Seat) -> Vec<Event> {
        let Phase::Turn(turn) = std::mem::replace(&mut self.phase, Phase::Ended) else {
            unreachable!("tsumo is only legal on a turn")
        };
        let sealed = turn.sealed;
        if sealed {
            self.force_block = Some(seat);
        }
        let result = self
            .tsumo_result(&turn)
            .expect("tsumo was checked as legal");
        let tile = turn.drawn.expect("tsumo has a drawn tile");
        let events = self.finish_win(seat, None, tile, result);
        self.force_block = None;
        events
    }

    pub(super) fn finish_win(
        &mut self,
        winner: Seat,
        from: Option<Seat>,
        win_tile: TileId,
        result: WinResult,
    ) -> Vec<Event> {
        self.pending_win = Some(result.clone());
        self.score_snap = Some(self.make_snap(winner, from, win_tile, &result));
        self.scoring_seat = Some(winner);
        let mut events = self.win_ability_events(winner, from, win_tile);
        self.confirm_rank_rise(&mut events);
        self.pending_win = None;
        self.score_snap = None;
        self.scoring_seat = None;
        if let Some(from) = from {
            self.reveal_discard(from, win_tile);
        }
        let i = ix(winner);
        let mut hand = self.hands[i].clone();
        if from.is_some() {
            hand.push(win_tile);
        }
        hand.sort();
        let mut result = result;
        // Score order 01 §2: replaced yaku, dora (ability kinds stack), ability bonus,
        // honba, then the deal-in seat's payment reduction, then points.
        self.apply_score_mods(winner, from, &mut result, &hand);
        if !Self::is_yakuman(&result) && result.han == 0 {
            return self.zero_han_draw(winner, events);
        }
        let in_riichi = self.riichi[i] || self.double_riichi[i];
        let mut ev = Event::Win {
            deltas: [0; 4],
            scores_after: [0; 4],
            winner,
            from,
            win_tile,
            hand,
            melds: self.melds[i].clone(),
            result,
            ura_indicators: if in_riichi {
                self.wall.ura_indicators()
            } else {
                Vec::new()
            },
            dealer: self.dealer,
            honba: self.honba,
            deposits: self.deposits,
            pao: self.pao[i].clone(),
        };
        ev.settle_adjusted(
            self.scores,
            self.personality_ctx(),
            &self.payment_mods(winner),
        );
        self.remember_payment(&ev);
        self.ability[i].prediction_bonus = 0;
        self.ability[i].own_wins = self.ability[i].own_wins.saturating_add(1);
        for st in &mut self.ability {
            if st.prediction == Some(winner) {
                st.prediction_bonus = 2;
            }
        }
        self.phase = Phase::Ended;
        self.outcome = Some(ev.clone());
        events.push(ev);
        events
    }

    /// Reactive han reductions left a non-yakuman win at 0 han: settle as a draw without
    /// score transfer, keeping the dealer iff the declarer was the dealer.
    fn zero_han_draw(&mut self, winner: Seat, mut events: Vec<Event>) -> Vec<Event> {
        let mut tenpai = [false; 4];
        let mut hands: [Vec<TileId>; 4] = Default::default();
        let i = ix(winner);
        tenpai[i] = true;
        hands[i] = self.hands[i].clone();
        let ev = Event::Draw {
            tenpai,
            hands,
            deltas: [0; 4],
            scores_after: self.scores,
        };
        self.phase = Phase::Ended;
        self.outcome = Some(ev.clone());
        events.push(ev);
        events
    }

    pub(super) fn do_discard(&mut self, seat: Seat, tile: TileId, riichi: bool) -> Vec<Event> {
        let Phase::Turn(turn) = std::mem::replace(&mut self.phase, Phase::Ended) else {
            unreachable!("a discard is only legal on a turn")
        };
        let i = ix(seat);
        let pos = self.hands[i]
            .iter()
            .position(|&t| t == tile)
            .expect("the tile was checked to be in hand");
        self.hands[i].remove(pos);
        let tsumogiri = turn.drawn == Some(tile);
        if self.ippatsu[i] && self.ippatsu_grace[i] > 0 {
            self.ippatsu_grace[i] -= 1;
        } else {
            self.ippatsu[i] = false;
        }
        self.furiten_temp[i] = false;
        let declare = riichi.then(|| self.rivers[i].is_empty() && !self.any_call);
        self.mods.cleaned_rivers[i].retain(|&id| id != tile);
        let face_down = (tsumogiri && self.riichi[i] && self.mods.hide_discards[i]).then_some(true);
        self.rivers[i].push(RiverTile {
            tile,
            tsumogiri,
            riichi_declare: riichi,
            called_by: None,
            face_down,
        });
        self.discards[i] += 1;
        self.accrue_river_bullet(seat);
        let mut effects = Vec::new();
        if turn.sealed {
            self.force_block = Some(seat);
        } else {
            self.trigger = Trigger {
                tile: Some(tile),
                from: None,
                rinshan: false,
            };
            self.declaring_riichi = riichi;
            effects.extend(self.try_fire(seat, Hook::Discard));
            self.declaring_riichi = false;
        }
        let face_down = self.rivers[i].last().and_then(|river| river.face_down);
        let mut events = vec![Event::Discarded {
            seat,
            tile,
            tsumogiri,
            riichi,
            face_down,
        }];
        events.extend(effects);
        events.extend(self.open_pending(seat, tile, declare));
        self.force_block = None;
        events
    }

    pub(super) fn accept_riichi(&mut self, seat: Seat, double: bool) {
        let i = ix(seat);
        self.riichi[i] = true;
        self.double_riichi[i] = double;
        self.ippatsu[i] = true;
        self.riichi_order.push(seat);
        self.draws_at_riichi[i] = Some(self.draws[i]);
        self.discards_at_riichi[i] = Some(self.discards[i]);
        self.scores[i] -= consts::RIICHI_DEPOSIT;
        self.deposits += consts::RIICHI_DEPOSIT;
    }

    pub(super) fn start_draw(&mut self, seat: Seat) -> Vec<Event> {
        self.mods.rinyua_targets[ix(seat)] = [false; 4];
        self.reveal_ghost(seat);
        let locked = self.pull_reserved(seat);
        if self.offer_wall_choice(seat) {
            return Vec::new();
        }
        let mut events = self.fire_before_draw(seat);
        events.extend(self.boost_draw(seat, locked));
        let Some(tile) = self.wall.draw() else {
            events.extend(self.end_draw());
            return events;
        };
        events.extend(self.complete_draw(seat, tile, false));
        events
    }

    /// Push a known tile into the hand and open the turn. Shared by a normal draw and a wall pick.
    pub(super) fn complete_draw(&mut self, seat: Seat, tile: TileId, rinshan: bool) -> Vec<Event> {
        let bodies_before = self.body_progress(seat);
        let i = ix(seat);
        self.hands[i].push(tile);
        self.hands[i].sort();
        self.draws[i] += 1;
        if self.mods.immune_until[i].is_some_and(|until| self.draws[i] > until) {
            self.mods.immune[i] = false;
            self.mods.immune_until[i] = None;
        }
        self.phase = Phase::Turn(Turn {
            seat,
            drawn: Some(tile),
            rinshan,
            forbidden: Vec::new(),
            sealed: false,
        });
        let mut events = vec![Event::Drew { seat, tile }];
        self.accrue_body_progress(seat, bodies_before);
        events.extend(self.on_drawn(seat, tile, rinshan));
        events
    }

    /// The first draw after a wall-choice effect: show the front tiles and wait for a pick.
    /// Returns true when the seat is now choosing instead of drawing.
    pub(super) fn offer_wall_choice(&mut self, seat: Seat) -> bool {
        let i = ix(seat);
        let one_shot = self.mods.wall_choice[i].filter(|n| *n > 0);
        let (n, repeating) = match one_shot {
            Some(n) => (n, false),
            None => {
                let (n, left) = self.mods.choice_every[i];
                if n == 0 || left == 0 {
                    return false;
                }
                (n, true)
            }
        };
        let tiles = self.wall.peek_front(n as usize);
        if tiles.is_empty() {
            return false;
        }
        if repeating {
            self.mods.choice_every[i].1 -= 1;
        } else {
            self.mods.wall_choice[i] = None;
        }
        self.phase = Phase::WallChoice { seat, tiles };
        true
    }

    /// A reserved tile (설정된 쯔모) becomes the front of the wall for its owner. Returns true
    /// when it did, so odds rolls leave the front alone.
    pub(super) fn pull_reserved(&mut self, seat: Seat) -> bool {
        let Some(tile) = self.mods.reserved[ix(seat)].take() else {
            return false;
        };
        match self.wall.position(tile) {
            Some(0) => true,
            Some(pos) => self.wall.pull_to_front(pos).is_some(),
            None => false,
        }
    }

    pub(super) fn do_wall_choice(&mut self, seat: Seat, choice: Option<u8>) -> Vec<Event> {
        let Phase::WallChoice { tiles, .. } = std::mem::replace(&mut self.phase, Phase::Ended)
        else {
            unreachable!("a wall pick is only legal while choosing")
        };
        let index = choice.map(|c| c as usize).unwrap_or(0);
        let index = index.min(tiles.len().saturating_sub(1));
        let tile = self
            .wall
            .take_at(index)
            .expect("the chosen index is inside the live wall");
        self.complete_draw(seat, tile, false)
    }

    /// Exhaustive draw after the last tile.
    pub(super) fn end_draw(&mut self) -> Vec<Event> {
        let mut tenpai = [false; 4];
        let mut hands: [Vec<TileId>; 4] = Default::default();
        for i in 0..4 {
            tenpai[i] = self.is_tenpai_counts(&counts(&self.hands[i]), &self.melds[i]);
            if tenpai[i] {
                hands[i] = self.hands[i].clone();
            }
        }
        let mut ev = Event::Draw {
            tenpai,
            hands,
            deltas: [0; 4],
            scores_after: [0; 4],
        };
        ev.settle(self.scores);
        self.phase = Phase::Ended;
        self.outcome = Some(ev.clone());
        let mut events = self.hand_end_events();
        events.push(ev);
        events
    }
}
