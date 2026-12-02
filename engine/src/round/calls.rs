use super::*;

impl Round {
    /// Ask the other seats about the discard; resolve at once when nobody has a choice.
    pub(super) fn open_pending(
        &mut self,
        from: Seat,
        tile: TileId,
        declare: Option<bool>,
    ) -> Vec<Event> {
        let mut p = Pending {
            from,
            tile,
            kakan: false,
            declare,
            resp: [Resp::Idle; 4],
            opts: Default::default(),
            ron_chance: [false; 4],
        };
        if self.mods.ghost_discard[ix(from)] == Some(tile) {
            return self.resolve(p);
        }
        for k in 1..4 {
            let s = Seat((from.0 + k) % 4);
            let i = ix(s);
            p.ron_chance[i] = !self.ron_blocked(s, from)
                && self.ron_result_from(s, Some(from), tile, false).is_some();
            let ron_legal = p.ron_chance[i] && !self.furiten_blocks(s, from, tile);
            p.opts[i] = self.call_options(s, from, tile);
            p.opts[i].ron = ron_legal;
            if ron_legal || p.opts[i].has_call() {
                p.resp[i] = Resp::Waiting;
            }
        }
        self.settle_pending(p)
    }

    /// Store the pending state, or resolve it when every seat has answered.
    pub(super) fn settle_pending(&mut self, p: Pending) -> Vec<Event> {
        if p.resp.contains(&Resp::Waiting) {
            self.phase = Phase::Pending(p);
            Vec::new()
        } else {
            self.resolve(p)
        }
    }

    pub(super) fn answer(&mut self, seat: Seat, action: Action) -> Vec<Event> {
        let response = match action {
            Action::Ron => Resp::Ron,
            Action::Pon(pair) => Resp::Pon(pair),
            Action::Chi(pair) => Resp::Chi(pair),
            Action::Daiminkan => Resp::Daiminkan,
            _ => Resp::Pass,
        };
        let phase = std::mem::replace(&mut self.phase, Phase::Ended);
        let mut p = match phase {
            Phase::Intercept { from, tile, .. } => return self.claim(seat, from, tile, response),
            Phase::Pending(p) => p,
            _ => unreachable!("answers are only legal while pending"),
        };
        p.resp[ix(seat)] = response;
        self.settle_pending(p)
    }

    pub(super) fn resolve(&mut self, p: Pending) -> Vec<Event> {
        // Atamahane: the first ron after the discarder wins.
        for k in 1..4 {
            let s = Seat((p.from.0 + k) % 4);
            if p.resp[ix(s)] == Resp::Ron {
                let result = self
                    .ron_result_from(s, Some(p.from), p.tile, p.kakan)
                    .expect("ron was checked as legal");
                return self.finish_win(s, Some(p.from), p.tile, result);
            }
        }
        for k in 1..4 {
            let s = Seat((p.from.0 + k) % 4);
            if p.ron_chance[ix(s)] {
                self.mark_miss(s);
            }
        }
        if p.kakan {
            return self.finish_kakan(p.from);
        }
        let mut events = Vec::new();
        if let Some(double) = p.declare {
            self.accept_riichi(p.from, double);
            events.push(Event::RiichiAccepted { seat: p.from });
            let tile = self.rivers[ix(p.from)].last().map(|r| r.tile);
            self.trigger = Trigger {
                tile,
                from: None,
                rinshan: false,
            };
            events.extend(self.try_fire(p.from, Hook::Riichi));
        }
        // Pon and daiminkan outrank chi; at most one seat can hold the pair or triplet.
        let claim = (1..4)
            .map(|k| Seat((p.from.0 + k) % 4))
            .find(|&s| matches!(p.resp[ix(s)], Resp::Pon(_) | Resp::Daiminkan))
            .or_else(|| {
                (1..4)
                    .map(|k| Seat((p.from.0 + k) % 4))
                    .find(|&s| matches!(p.resp[ix(s)], Resp::Chi(_)))
            });
        match claim {
            Some(s) => {
                if !self.try_intercept(&p, s, &mut events) {
                    events.extend(self.claim(s, p.from, p.tile, p.resp[ix(s)]));
                }
            }
            None => {
                let next = p.from.next();
                match self.designation_pick(p.from, next) {
                    Some(pick) => self.phase = Phase::Pick(pick),
                    None => events.extend(self.start_draw(next)),
                }
            }
        }
        events
    }

    pub(super) fn try_intercept(
        &mut self,
        pending: &Pending,
        caller: Seat,
        events: &mut Vec<Event>,
    ) -> bool {
        if self.mods.immune[ix(caller)] {
            return false;
        }
        // A pon-capable Gwyn outranks a chi-only one, as in a normal call. Ties go to the seat
        // nearest after the discarder (the sort is stable over this turn order).
        let mut order: Vec<Seat> = (1..4u8)
            .map(|k| Seat((pending.from.0 + k) % 4))
            .filter(|&s| s != caller)
            .collect();
        order.sort_by_key(|&s| {
            self.call_options(s, pending.from, pending.tile)
                .pon
                .is_empty()
        });
        for seat in order {
            let own = self.apostles[ix(seat)].as_deref() == Some("그윈") && self.can_spend(seat);
            let copied = self.copy_ready(seat, ActivationKind::Reactive) == Some("그윈");
            if !own && !copied {
                continue;
            }
            let options = self.call_options(seat, pending.from, pending.tile);
            let choices: Vec<_> = options
                .pon
                .into_iter()
                .map(Action::Pon)
                .chain(options.chi.into_iter().map(Action::Chi))
                .collect();
            if choices.is_empty() {
                continue;
            }
            let used = self.execute_ability(
                seat,
                "그윈".to_owned(),
                vec![Effect::InterceptCall],
                Some(caller),
                !own,
            );
            if used.is_empty() {
                continue;
            }
            events.extend(used);
            if choices.len() == 1 {
                let response = match choices[0] {
                    Action::Pon(pair) => Resp::Pon(pair),
                    Action::Chi(pair) => Resp::Chi(pair),
                    _ => unreachable!("interception only offers pon and chi"),
                };
                events.extend(self.claim(seat, pending.from, pending.tile, response));
            } else {
                self.phase = Phase::Intercept {
                    seat,
                    from: pending.from,
                    tile: pending.tile,
                    choices,
                };
            }
            return true;
        }
        false
    }

    // ---- calls and kans ----

    /// Pon, daiminkan and chi choices for `s` on `tile` discarded by `from`.
    /// Nothing is offered to a riichi seat, or on the last tile (only ron then).
    pub(super) fn call_options(&self, s: Seat, from: Seat, tile: TileId) -> Opts {
        let mut o = Opts::default();
        let i = ix(s);
        if self.riichi[i]
            || self.mods.hidden_riichi[i]
            || self.wall.remaining() == 0
            || self.mods.diana_call_lock[i]
            || self.mods.honey[i] >= 3
            || self.mods.rinyua_targets.iter().any(|targets| targets[i])
            || self.draws[i] < self.mods.call_ban_until_draw[i]
            || (0..4).any(|source| self.ron_blocked(s, Seat(source)))
        {
            return o;
        }
        let hand = &self.hands[ix(s)];
        let k = tile.kind();
        let same: Vec<TileId> = hand.iter().copied().filter(|t| t.kind() == k).collect();
        if same.len() >= 2 {
            let mut seen: Vec<(bool, bool)> = Vec::new();
            for a in 0..same.len() {
                for b in a + 1..same.len() {
                    let sig = (same[a].is_red(), same[b].is_red());
                    let pair = [same[a], same[b]];
                    if !seen.contains(&sig) && has_discard_left(hand, &pair, &[k]) {
                        seen.push(sig);
                        o.pon.push(pair);
                    }
                }
            }
        }
        o.kan = same.len() >= 3 && self.kans < 4;
        if (s == from.next() || self.mods.chi_from_any[i]) && k.suit().is_some() {
            let n = k.number().expect("a suited tile has a number") as i32;
            for (a, b) in [(-2, -1), (-1, 1), (1, 2)] {
                if n + a < 1 || n + b > 9 {
                    continue;
                }
                let ka = TileKind((k.0 as i32 + a) as u8);
                let kb = TileKind((k.0 as i32 + b) as u8);
                let forbidden = chi_forbidden(k, a, b);
                for ta in representatives(hand, ka) {
                    for tb in representatives(hand, kb) {
                        let pair = [ta, tb];
                        if has_discard_left(hand, &pair, &forbidden) {
                            o.chi.push(pair);
                        }
                    }
                }
            }
        }
        o
    }

    /// Execute a pon, daiminkan or chi on the last discard of `from`.
    pub(super) fn claim(&mut self, seat: Seat, from: Seat, tile: TileId, resp: Resp) -> Vec<Event> {
        self.mods.rinyua_targets[ix(seat)] = [false; 4];
        self.reveal_ghost(seat);
        let bodies_before = self.body_progress(seat);
        let i = ix(seat);
        {
            let river = self.rivers[ix(from)]
                .last_mut()
                .expect("the claimed discard is in the river");
            river.called_by = Some(seat);
            river.face_down = None;
        }
        self.note_call();
        let k = tile.kind();
        let (meld, forbidden) = match resp {
            Resp::Pon([a, b]) => {
                self.remove_from_hand(i, &[a, b]);
                let mut tiles = [a, b, tile];
                tiles.sort();
                (
                    Meld::Pon {
                        tiles,
                        called: tile,
                        from,
                    },
                    vec![k],
                )
            }
            Resp::Chi([a, b]) => {
                self.remove_from_hand(i, &[a, b]);
                let mut tiles = [a, b, tile];
                tiles.sort();
                let (lo, hi) = (a.kind().0.min(b.kind().0), a.kind().0.max(b.kind().0));
                let forbidden = chi_forbidden(k, lo as i32 - k.0 as i32, hi as i32 - k.0 as i32);
                (
                    Meld::Chi {
                        tiles,
                        called: tile,
                        from,
                    },
                    forbidden,
                )
            }
            Resp::Daiminkan => {
                let three: Vec<TileId> = self.hands[i]
                    .iter()
                    .copied()
                    .filter(|t| t.kind() == k)
                    .take(3)
                    .collect();
                self.remove_from_hand(i, &three);
                let mut tiles = [three[0], three[1], three[2], tile];
                tiles.sort();
                self.kans += 1;
                (
                    Meld::Daiminkan {
                        tiles,
                        called: tile,
                        from,
                    },
                    Vec::new(),
                )
            }
            _ => unreachable!("only a pon, chi or daiminkan is claimed"),
        };
        self.melds[i].push(meld);
        self.track_pao(seat, from, &meld);
        let kind = match meld {
            Meld::Chi { .. } => CallKind::Chi,
            Meld::Pon { .. } => CallKind::Pon,
            Meld::Daiminkan { .. } => CallKind::Daiminkan,
            Meld::Ankan { .. } | Meld::Kakan { .. } => {
                unreachable!("claim builds chi, pon or daiminkan")
            }
        };
        let mut events = vec![Event::Called { seat, meld }];
        self.accrue_body_progress(seat, bodies_before);
        events.extend(self.fire_call_hooks(seat, tile, kind, Some(from)));
        if matches!(meld, Meld::Daiminkan { .. }) {
            events.push(self.reveal_dora());
            events.extend(self.rinshan_draw(seat));
        } else {
            self.phase = Phase::Turn(Turn {
                seat,
                drawn: None,
                rinshan: false,
                forbidden,
                sealed: self.ability[i].sealed_draws > 0,
            });
        }
        events
    }

    pub(super) fn remove_from_hand(&mut self, i: usize, tiles: &[TileId]) {
        for t in tiles {
            let pos = self.hands[i]
                .iter()
                .position(|h| h == t)
                .expect("the tile was checked to be in hand");
            self.hands[i].remove(pos);
        }
    }

    /// Record who must pay for a yakuman this call completes (09 section 9).
    pub(super) fn track_pao(&mut self, seat: Seat, from: Seat, meld: &Meld) {
        let i = ix(seat);
        let k = meld.kind().0;
        let groups = |range: std::ops::RangeInclusive<u8>| {
            self.melds[i]
                .iter()
                .filter(|m| !matches!(m, Meld::Chi { .. }) && range.contains(&m.kind().0))
                .count()
        };
        let mut found = None;
        if matches!(k, 31..=33) && groups(31..=33) == 3 {
            found = Some(PaoYaku::Daisangen);
        }
        if matches!(k, 27..=30) && groups(27..=30) == 4 {
            found = Some(PaoYaku::Daisuushii);
        }
        if matches!(meld, Meld::Daiminkan { .. })
            && self.melds[i].iter().filter(|m| m.is_kan()).count() == 4
        {
            found = Some(PaoYaku::Suukantsu);
        }
        if let Some(y) = found {
            self.pao[i].push((y, from));
        }
    }

    pub(super) fn reveal_dora(&mut self) -> Event {
        self.wall.reveal_kan_dora();
        let ind = *self
            .wall
            .dora_indicators()
            .last()
            .expect("at least one indicator is revealed");
        Event::DoraRevealed(ind)
    }

    pub(super) fn rinshan_draw(&mut self, seat: Seat) -> Vec<Event> {
        let tile = self.wall.draw_rinshan();
        let i = ix(seat);
        self.hands[i].push(tile);
        self.hands[i].sort();
        self.draws[i] += 1;
        self.phase = Phase::Turn(Turn {
            seat,
            drawn: Some(tile),
            rinshan: true,
            forbidden: Vec::new(),
            sealed: false,
        });
        let mut events = vec![Event::Drew { seat, tile }];
        events.extend(self.on_drawn(seat, tile, true));
        events
    }

    pub(super) fn do_ankan(&mut self, seat: Seat, kind: TileKind) -> Vec<Event> {
        let bodies_before = self.body_progress(seat);
        let i = ix(seat);
        let four: Vec<TileId> = self.hands[i]
            .iter()
            .copied()
            .filter(|t| t.kind() == kind)
            .collect();
        self.remove_from_hand(i, &four);
        let meld = Meld::Ankan {
            tiles: [four[0], four[1], four[2], four[3]],
        };
        self.melds[i].push(meld);
        self.kans += 1;
        self.note_call();
        let sealed = matches!(&self.phase, Phase::Turn(t) if t.seat == seat && t.sealed);
        if sealed {
            self.force_block = Some(seat);
        }
        let mut events = vec![Event::Called { seat, meld }];
        self.accrue_body_progress(seat, bodies_before);
        events.extend(self.fire_call_hooks(seat, four[0], CallKind::Ankan, None));
        self.force_block = None;
        events.push(self.reveal_dora());
        events.extend(self.rinshan_draw(seat));
        events
    }

    pub(super) fn do_kakan(&mut self, seat: Seat, tile: TileId) -> Vec<Event> {
        let bodies_before = self.body_progress(seat);
        let i = ix(seat);
        self.remove_from_hand(i, &[tile]);
        let idx = self.melds[i]
            .iter()
            .position(|m| matches!(m, Meld::Pon { .. }) && m.kind() == tile.kind())
            .expect("kakan was checked against a pon");
        let Meld::Pon {
            tiles,
            called,
            from,
        } = self.melds[i][idx]
        else {
            unreachable!("the meld was matched as a pon")
        };
        let mut all = [tiles[0], tiles[1], tiles[2], tile];
        all.sort();
        let meld = Meld::Kakan {
            tiles: all,
            called,
            from,
        };
        self.melds[i][idx] = meld;
        self.kans += 1;
        self.note_call();
        let sealed = matches!(&self.phase, Phase::Turn(t) if t.seat == seat && t.sealed);
        if sealed {
            self.force_block = Some(seat);
        }
        // Other seats may rob the kan (ron only).
        let mut p = Pending {
            from: seat,
            tile,
            kakan: true,
            declare: None,
            resp: [Resp::Idle; 4],
            opts: Default::default(),
            ron_chance: [false; 4],
        };
        for k in 1..4 {
            let s = Seat((seat.0 + k) % 4);
            let j = ix(s);
            p.ron_chance[j] = self.ron_result_from(s, Some(seat), tile, true).is_some();
            if p.ron_chance[j] && !self.furiten_blocks(s, seat, tile) {
                p.opts[j].ron = true;
                p.resp[j] = Resp::Waiting;
            }
        }
        let mut events = vec![Event::Called { seat, meld }];
        self.accrue_body_progress(seat, bodies_before);
        events.extend(self.fire_call_hooks(seat, tile, CallKind::Kakan, Some(from)));
        events.extend(self.settle_pending(p));
        self.force_block = None;
        events
    }

    /// Nobody robbed the kakan: reveal the dora and draw the rinshan tile.
    pub(super) fn finish_kakan(&mut self, seat: Seat) -> Vec<Event> {
        let mut events = vec![self.reveal_dora()];
        events.extend(self.rinshan_draw(seat));
        events
    }
}
