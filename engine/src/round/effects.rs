use super::*;

impl Round {
    pub(super) fn apply_effect(&mut self, source: Seat, effect: Effect) {
        let i = ix(source);
        match effect {
            Effect::AddHan(n) => {
                self.mods.bonus_han[i] = self.mods.bonus_han[i].saturating_add(n);
                self.ability[i].round_flags |= FLAG_ADD_HAN;
            }
            Effect::ReplaceYakuHan(yaku, han) => {
                self.mods.yaku_han[i].push((yaku, han));
                self.ability[i].round_flags |= FLAG_REPLACE_YAKU;
            }
            Effect::ReducePaymentHan(n) => {
                self.mods.reduce_han[i] = self.mods.reduce_han[i].saturating_add(n);
                self.ability[i].round_flags |= FLAG_REDUCE_PAYMENT;
            }
            Effect::ExtraDoraKind(kind) => {
                self.mods.extra_dora[i].push(kind);
                self.ability[i].round_flags |= FLAG_EXTRA_DORA;
            }
            Effect::Seal { seat, draws } => {
                let t = ix(seat);
                self.ability[t].sealed_draws = self.ability[t].sealed_draws.max(draws);
            }
            Effect::EraseRiverTile(id) => {
                if let Some(pos) = self.rivers[i].iter().rposition(|r| r.tile == id) {
                    self.rivers[i].remove(pos);
                }
                self.ability[i].round_flags |= FLAG_ERASE_RIVER;
            }
            Effect::HideDiscards => {
                self.mods.hide_discards[i] = true;
                self.ability[i].round_flags |= FLAG_HIDE_DISCARDS;
            }
            Effect::WallChoice(n) => {
                self.mods.wall_choice[i] = Some(n);
                self.ability[i].round_flags |= FLAG_WALL_CHOICE;
            }
            Effect::MoveTileToDeadWall(id) => {
                self.wall.move_to_dead(id);
                self.mods.dead_wall.push((source, id));
                self.ability[i].round_flags |= FLAG_DEAD_WALL;
            }
            Effect::MoveBackToDead(count) => {
                for _ in 0..count {
                    let Some(id) = self.wall.live_back() else {
                        break;
                    };
                    self.wall.move_to_dead(id);
                    self.mods.dead_wall.push((source, id));
                }
                self.ability[i].round_flags |= FLAG_DEAD_WALL;
            }
            Effect::NoEffect => {}
            Effect::Odds {
                goal,
                draws,
                drawer,
            } => {
                self.add_odds(i, goal, draws, drawer.unwrap_or(source));
                self.ability[i].round_flags |= FLAG_ODDS_BOOST;
            }
            Effect::OddsRandomOpponent { goal, draws } => {
                let open: Vec<Seat> = other_seats(source)
                    .into_iter()
                    .filter(|seat| !self.mods.immune[ix(*seat)])
                    .collect();
                if !open.is_empty() {
                    let pick = open[self.ability_rng.random_range(0..open.len())];
                    self.add_odds(i, goal, draws, pick);
                }
                self.ability[i].round_flags |= FLAG_ODDS_BOOST;
            }
            Effect::ReserveDraw { draw_index, tile } => {
                self.wall.reserve_draw(usize::from(draw_index), tile);
                self.mods.reserved[i] = Some(tile);
                self.ability[i].round_flags |= FLAG_WALL_CHOICE;
            }
            Effect::RiverExchange { from, take, give } => {
                let hand_pos = self.hands[i].iter().position(|&t| t == give);
                let river_pos = self.rivers[ix(from)]
                    .iter()
                    .position(|r| r.tile == take && r.called_by.is_none());
                if let (Some(hand_pos), Some(river_pos)) = (hand_pos, river_pos) {
                    self.hands[i].remove(hand_pos);
                    if let Some(order) = &mut self.mods.river_order[ix(from)] {
                        for id in order.iter_mut().filter(|id| **id == take) {
                            *id = give;
                        }
                    }
                    let old = self.rivers[ix(from)][river_pos];
                    self.rivers[ix(from)][river_pos] = RiverTile {
                        tile: give,
                        tsumogiri: false,
                        riichi_declare: old.riichi_declare,
                        called_by: None,
                        face_down: None,
                    };
                    self.wall.insert_at(3, take);
                    self.mods.reserved[i] = Some(take);
                    self.mods.fetched[i] = Some(take);
                    self.queued.push(Event::RiverExchanged {
                        seat: source,
                        from,
                        index: river_pos.min(255) as u8,
                        taken: take,
                        placed: give,
                    });
                    self.ability[i].round_flags |= FLAG_WALL_CHOICE;
                }
            }
            Effect::PickFollowUp => {}
            Effect::Branch(branch) => {
                self.queued.push(Event::BranchDrawn {
                    seat: source,
                    branch,
                });
            }
            Effect::Disguise { tile, kind } => {
                self.mods.disguise[i].retain(|(t, _)| *t != tile);
                self.mods.disguise[i].push((tile, kind));
                self.queued.push(Event::Disguised {
                    seat: source,
                    tile,
                    kind,
                });
            }
            Effect::ShuffleRivers => {
                for owner in 0..4 {
                    let mut ids: Vec<TileId> = self.rivers[owner].iter().map(|r| r.tile).collect();
                    ids.shuffle(&mut self.ability_rng);
                    self.mods.river_order[owner] = Some(ids);
                }
            }
            Effect::PeekWaits { target } => {
                let closed = counts(&self.hands[ix(target)]);
                let kinds = if self.is_tenpai_counts(&closed, &self.melds[ix(target)]) {
                    self.hand_waits(target)
                } else {
                    Vec::new()
                };
                let mut suits = Vec::new();
                for kind in kinds {
                    let suit = match kind.0 {
                        0..=8 => WaitSuit::Man,
                        9..=17 => WaitSuit::Pin,
                        18..=26 => WaitSuit::Sou,
                        _ => WaitSuit::Honor,
                    };
                    if !suits.contains(&suit) {
                        suits.push(suit);
                    }
                }
                self.mods.notes.retain(|(owner, note)| {
                    !(*owner == source
                        && matches!(note, PrivateNote::WaitSuits { seat, .. } if *seat == target))
                });
                self.mods.notes.push((
                    source,
                    PrivateNote::WaitSuits {
                        seat: target,
                        suits,
                    },
                ));
            }
            Effect::RevealDoraCount { target } => {
                let mut tiles = self.hands[ix(target)].clone();
                for meld in &self.melds[ix(target)] {
                    tiles.extend(meld.tiles().iter().copied());
                }
                let count = cond::hand_dora(&tiles, &self.dora_kinds()).min(255) as u8;
                self.mods
                    .dora_counts
                    .retain(|(owner, t, _)| !(*owner == source && *t == target));
                self.mods.dora_counts.push((source, target, count));
            }
            Effect::OfferSwap => {
                self.mods.vivi_open[i] = true;
                if let Some(tile) = self.wall.next_indicator() {
                    self.mods.notes.retain(|(owner, note)| {
                        !(*owner == source && matches!(note, PrivateNote::NextIndicator { .. }))
                    });
                    self.mods
                        .notes
                        .push((source, PrivateNote::NextIndicator { tile }));
                }
            }
            Effect::OfferDesignation => self.mods.designate_open[i] = true,
            Effect::HideLatestDiscard { target } => {
                if let Some(river) = self.rivers[ix(target)].last_mut()
                    && river.called_by.is_none()
                {
                    river.face_down = Some(true);
                }
            }
            Effect::LoadDraw(tile) => {
                if let Some(pos) = self.rivers[i]
                    .iter()
                    .rposition(|r| r.tile == tile && r.called_by.is_none())
                {
                    self.rivers[i].remove(pos);
                    self.mods.fetched[i] = Some(tile);
                    if self.v2[i] {
                        self.mods.erased[i].push(tile);
                    }
                    self.wall.insert_at(3, tile);
                    self.mods.reserved[i] = Some(tile);
                    self.ability[i].stacks = self.ability[i].stacks.saturating_sub(1);
                    self.ability[i].round_flags |= FLAG_WALL_CHOICE;
                }
            }
            Effect::CycleFront => {
                self.wall.cycle_front();
            }
            Effect::ExchangeNextWithDead(suit) => {
                if let Some(tile) = self.wall.swap_live_with_dead_suit(3, suit) {
                    self.mods.reserved[i] = Some(tile);
                    self.ability[i].stacks = self.ability[i].stacks.saturating_sub(1);
                    self.mods.pond[i] = self.mods.pond[i].saturating_add(1);
                    self.ability[i].round_flags |= FLAG_DEAD_WALL;
                }
            }
            Effect::ScorePond => {
                let pond = std::mem::take(&mut self.mods.pond[i]);
                self.apply_effect(source, Effect::AddHan(u32::from(pond)));
            }
            Effect::SwapIndicator => {
                self.wall.swap_indicator_with_next(0);
                self.ability[i].round_flags |= FLAG_DEAD_WALL;
            }
            Effect::AddSilverIndicator => {
                if let Some(slot) = self.wall.reveal_extra_indicator() {
                    self.mods.silver.push((slot, source));
                    let tile = self.wall.dora_indicators()[slot];
                    self.queued.push(Event::DoraRevealed(tile));
                    self.ability[i].round_flags |= FLAG_DEAD_WALL;
                }
            }
            Effect::WallChoiceEvery { n, draws } => {
                self.mods.choice_every[i] = (n, draws);
                self.ability[i].round_flags |= FLAG_WALL_CHOICE;
            }
            Effect::ArmScore { mark } => {
                self.mods.score_arm[i] = true;
                self.mods.mark[i] = mark;
            }
            Effect::ReduceWinnerHan { seat, han } => {
                let t = ix(seat);
                self.mods.winner_reduce[t] = self.mods.winner_reduce[t].saturating_add(han);
                self.ability[i].round_flags |= FLAG_PAYMENT;
            }
            Effect::DisableDora { seat } => {
                self.mods.disable_dora[ix(seat)] = true;
                self.ability[i].round_flags |= FLAG_PAYMENT;
            }
            Effect::KotsuBless => {
                self.mods.kotsu_bless = Some(source);
                self.mods.kotsu_skip = self.mods.immune;
                self.ability[i].round_flags |= FLAG_ADD_HAN;
            }
            Effect::HalvePayment => {
                self.mods.halve[i] = true;
                self.ability[i].round_flags |= FLAG_PAYMENT;
            }
            Effect::ExtraPayerHan { seat, han } => {
                let t = ix(seat);
                self.mods.extra_han[t] = self.mods.extra_han[t].saturating_add(han);
                self.ability[i].round_flags |= FLAG_PAYMENT;
            }
            Effect::FixedTransfer { from, points } => {
                if from != source && points > 0 {
                    let t = ix(from);
                    self.mods.fixed[t] = self.mods.fixed[t].saturating_add(points);
                }
                self.ability[i].round_flags |= FLAG_PAYMENT;
            }
            Effect::StorePayment => {
                self.mods.store_payment[i] = true;
                self.ability[i].round_flags |= FLAG_PAYMENT;
            }
            Effect::SpreadRon => {
                self.mods.spread_ron[i] = true;
                self.ability[i].round_flags |= FLAG_PAYMENT;
            }
            Effect::ExtendIppatsu => {
                self.ippatsu_grace[i] = self.ippatsu_grace[i].max(1);
            }
            Effect::RankRiseHan(n) => {
                self.mods.rank_rise_pending[i] = self.mods.rank_rise_pending[i].saturating_add(n);
            }
            Effect::Spotlight => self.apply_spotlight(source),
            Effect::Fortune => self.apply_fortune(source),
            Effect::PoisonHan => self.apply_poison(source),
            Effect::ChangeSp { seat, delta } => {
                let sp = &mut self.ability[ix(seat)].sp;
                *sp = match delta {
                    SpDelta::Half => *sp / 2,
                    SpDelta::Add(delta) => (i16::from(*sp) + delta)
                        .clamp(0, i16::from(self.rules.ability.sp_max))
                        as u8,
                };
            }
            Effect::TransferSp { from } => {
                let amount = self.ability[ix(from)].sp / 2;
                self.ability[ix(from)].sp -= amount;
                self.ability[i].sp = self.ability[i]
                    .sp
                    .saturating_add(amount)
                    .min(self.rules.ability.sp_max);
            }
            Effect::NullifyNext { seat } => self.ability[ix(seat)].knot = true,
            Effect::Immunity => self.mods.immune[i] = true,
            Effect::ClearDebuffs => {
                self.ability[i].sealed_draws = 0;
                self.mods.winner_reduce[i] = 0;
                self.mods.call_ban_until_draw[i] = 0;
                self.mods.honey[i] = 0;
                for source in 0..4 {
                    self.mods.protected_targets[source][i] = false;
                    self.mods.rinyua_targets[source][i] = false;
                    self.mods.freeze_targets[source][i] = false;
                }
            }
            Effect::CopyAbility { from } => {
                self.mods.copy_from[i] = self.apostles[ix(from)]
                    .clone()
                    .filter(|name| copyable(name));
                self.mods.copy_uses[i] = u8::from(self.mods.copy_from[i].is_some());
            }
            Effect::RiichiWithoutDeposit => {
                self.scores[i] += consts::RIICHI_DEPOSIT;
                self.deposits -= consts::RIICHI_DEPOSIT;
            }
            Effect::HiddenRiichi => self.mods.hidden_riichi[i] = true,
            Effect::ForbidCalls { seat, draws } => {
                let target = ix(seat);
                let until = self.draws[target].saturating_add(draws);
                self.mods.call_ban_until_draw[target] =
                    self.mods.call_ban_until_draw[target].max(until);
            }
            Effect::AllowChiFromAny => self.mods.chi_from_any[i] = true,
            Effect::FuritenAgainstLeader => self.mods.furiten_against_leader[i] = true,
            Effect::FuritenBait(kind) => self.mods.furiten_bait[i] = Some(kind),
            Effect::TreatPonAsConcealed(kind) => self.mods.concealed_pons[i] |= 1_u64 << kind.0,
            Effect::GhostDiscard(tile) => {
                self.mods.ghost_discard[i] = Some(tile);
                if let Some(river) = self.rivers[i].last_mut().filter(|river| river.tile == tile) {
                    river.face_down = Some(true);
                }
            }
            Effect::CleanRiver => {
                self.mods.cleaned_rivers[i].extend(
                    self.rivers[i]
                        .iter()
                        .filter(|river| river.called_by.is_none())
                        .map(|river| river.tile),
                );
            }
            Effect::FreezeWaits { draws } => {
                self.mods.frozen_waits[i] = self.hand_waits(source);
                self.mods.freeze_until[i] = self.draws[i].saturating_add(draws);
                self.mods.freeze_targets[i] =
                    std::array::from_fn(|target| target != i && !self.mods.immune[target]);
            }
            Effect::ForbidCallsUntilTurn => {
                self.mods.rinyua_targets[i] =
                    std::array::from_fn(|target| target != i && !self.mods.immune[target]);
            }
            Effect::GainHoney { seat } => {
                self.mods.honey[ix(seat)] = self.mods.honey[ix(seat)].saturating_add(1);
            }
            Effect::DianaExchange(cracks) => {
                self.wall.exchange_front_with_rinshan(usize::from(cracks));
                self.ability[i].stacks = 0;
                self.mods.bonus_han[i] += u32::from(cracks);
                self.mods.diana_call_lock[i] = true;
                self.ability[i].round_flags |= FLAG_ADD_HAN | FLAG_DEAD_WALL;
            }
            Effect::DianaSwap(count) => {
                self.wall.exchange_front_with_rinshan(usize::from(count));
                self.mods.diana_call_lock[i] = true;
                self.ability[i].round_flags |= FLAG_DEAD_WALL;
            }
            Effect::ImmunityFor { draws } => {
                self.mods.immune[i] = true;
                self.mods.immune_until[i] = Some(self.draws[i].saturating_add(draws));
            }
            Effect::InterceptCall => {}
            Effect::ProtectDiscards { draws } => {
                self.mods.protected_until[i] = self.draws[i].saturating_add(draws);
                self.mods.protected_targets[i] =
                    std::array::from_fn(|target| target != i && !self.mods.immune[target]);
            }
            Effect::GainStack { cap, persist } => {
                self.ability[i].stacks = self.ability[i].stacks.saturating_add(1).min(cap);
                self.ability[i].stacks_persist = persist;
            }
            Effect::ScoreStacks => {
                let stacks = std::mem::take(&mut self.ability[i].stacks);
                self.apply_effect(source, Effect::AddHan(u32::from(stacks)));
            }
            Effect::GainMedal => {
                self.ability[i].medals = self.ability[i].medals.saturating_add(1).min(4)
            }
            Effect::ScoreMedals => {
                let medals = std::mem::take(&mut self.ability[i].medals);
                self.apply_effect(source, Effect::AddHan(u32::from(medals)));
            }
            Effect::GainDoraDrawn(tile) => self.pira_draws[i].push(tile),
            Effect::ScoreDoraDrawn => {
                let drawn = self.pira_dora_count(i);
                self.ability[i].dora_drawn = 0;
                self.pira_draws[i].clear();
                self.apply_effect(source, Effect::AddHan(u32::from(drawn)));
            }
            Effect::RememberAngry { winner } => self.ability[i].pending_angry = Some(winner),
            Effect::ArmAngry { from } => {
                self.mods.angry_from[i] = Some(from);
                self.ability[i].pending_angry = None;
            }
            Effect::Nominate { seat } => self.ability[i].prediction = Some(seat),
        }
    }
}
