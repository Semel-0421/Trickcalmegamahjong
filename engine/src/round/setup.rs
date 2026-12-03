use super::*;

impl Round {
    /// Deal 13 tiles to each seat; the dealer then draws. Returns the round and the opening events.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        rules: Rules,
        wall: Wall,
        dealer: Seat,
        round_wind: TileKind,
        honba: u32,
        scores: [i128; 4],
        deposits: i128,
        apostles: &[Option<SeatApostle>; 4],
        ability: [AbilityState; 4],
        seed: &GameSeed,
        round_index: u32,
    ) -> (Round, Vec<Event>) {
        Self::new_from(
            rules,
            wall,
            dealer,
            Seat(0),
            round_wind,
            honba,
            scores,
            deposits,
            apostles,
            ability,
            seed,
            round_index,
        )
    }

    /// Like [`Round::new`], with the game's first dealer for score tie-breaks.
    #[allow(clippy::too_many_arguments)]
    pub fn new_from(
        rules: Rules,
        wall: Wall,
        dealer: Seat,
        first_dealer: Seat,
        round_wind: TileKind,
        honba: u32,
        scores: [i128; 4],
        deposits: i128,
        apostles: &[Option<SeatApostle>; 4],
        mut ability: [AbilityState; 4],
        seed: &GameSeed,
        round_index: u32,
    ) -> (Round, Vec<Event>) {
        let (apostle_names, personalities) = if rules.abilities {
            for st in &mut ability {
                st.round_flags = 0;
            }
            (
                std::array::from_fn(|i| apostles[i].as_ref().map(|a| a.apostle.clone())),
                std::array::from_fn(|i| apostles[i].as_ref().map(|a| a.personality)),
            )
        } else {
            ability = [AbilityState::default(); 4];
            (std::array::from_fn(|_| None), std::array::from_fn(|_| None))
        };
        let mut r = Round::blank(rules, wall, dealer, round_wind, honba, scores, deposits);
        r.first_dealer = first_dealer;
        r.ability_rng = round_rng(seed, STREAM_ABILITY, round_index);
        r.apostles = apostle_names;
        r.personalities = personalities;
        r.ability = ability;
        r.v2 = r.v2_seats();
        for _ in 0..13 {
            for i in 0..4 {
                let t = r.wall.draw().expect("a fresh wall holds the opening deal");
                r.hands[i].push(t);
            }
        }
        for h in &mut r.hands {
            h.sort();
        }
        let mut events = vec![Event::Dealt {
            dealer,
            hands: r.hands.clone(),
            dora_indicator: r.wall.dora_indicators()[0],
        }];
        events.extend(r.start_draw(dealer));
        (r, events)
    }

    pub(super) fn blank(
        rules: Rules,
        wall: Wall,
        dealer: Seat,
        round_wind: TileKind,
        honba: u32,
        scores: [i128; 4],
        deposits: i128,
    ) -> Round {
        Round {
            rules,
            wall,
            hands: Default::default(),
            melds: Default::default(),
            rivers: Default::default(),
            dealer,
            first_dealer: Seat(0),
            round_wind,
            honba,
            scores,
            deposits,
            riichi: [false; 4],
            double_riichi: [false; 4],
            ippatsu: [false; 4],
            ippatsu_grace: [0; 4],
            furiten_temp: [false; 4],
            furiten_riichi: [false; 4],
            draws: [0; 4],
            any_call: false,
            kans: 0,
            pao: Default::default(),
            phase: Phase::Ended,
            outcome: None,
            apostles: std::array::from_fn(|_| None),
            personalities: std::array::from_fn(|_| None),
            ability: [AbilityState::default(); 4],
            mods: AbilityMods::default(),
            trigger: Trigger::default(),
            force_block: None,
            ability_rng: round_rng(&GameSeed::from(0), STREAM_ABILITY, 0),
            discards: [0; 4],
            riichi_order: Vec::new(),
            draws_at_riichi: [None; 4],
            discards_at_riichi: [None; 4],
            score_snap: None,
            scoring_seat: None,
            pending_call: None,
            pending_win: None,
            declaring_riichi: false,
            pira_draws: std::array::from_fn(|_| Vec::new()),
            queued: Vec::new(),
            v2: [false; 4],
            riichi_ability: false,
        }
    }

    /// Which seats play v2: a pilot apostle while the rules select `V2`.
    pub(super) fn v2_seats(&self) -> [bool; 4] {
        std::array::from_fn(|i| {
            self.rules.abilities
                && self.rules.ability_version == AbilityVersion::V2
                && self.apostles[i].as_deref().is_some_and(v2::is_pilot)
        })
    }

    /// The implementation in force for `seat`'s own apostle (a copied ability is always v1).
    pub(super) fn impl_of(
        &self,
        seat: Seat,
        name: &str,
        copied: bool,
    ) -> Option<&'static dyn crate::ability::Ability> {
        if self.v2[ix(seat)] && !copied {
            v2::implementation(name)
        } else {
            implementation(name)
        }
    }

    /// Activation style of `seat`'s own apostle: every v2 apostle is a button (passives are
    /// checked at the win, not fired).
    pub(super) fn activation(&self, seat: Seat, name: &str) -> ActivationKind {
        if self.v2[ix(seat)] {
            ActivationKind::Active
        } else {
            activation_of(name)
        }
    }

    pub(super) fn personality_ctx(&self) -> PersonalityCtx {
        PersonalityCtx {
            abilities: self.rules.abilities,
            seats: self.personalities,
        }
    }

    /// SP, uses, seals and game history for the next round.
    /// Round flags, a nomination, and a stack that is not marked persistent all clear (A6).
    pub(crate) fn carried_ability(&self) -> [AbilityState; 4] {
        let mut ability = self.ability;
        for (i, st) in ability.iter_mut().enumerate() {
            st.dora_drawn = self.pira_dora_count(i);
            st.round_flags = 0;
            st.prediction = None;
            if !st.stacks_persist {
                st.stacks = 0;
            }
        }
        ability
    }

    pub(crate) fn ability_sp(&self) -> [u8; 4] {
        std::array::from_fn(|i| self.ability[i].sp)
    }

    pub(crate) fn ability_uses(&self) -> [Option<u8>; 4] {
        std::array::from_fn(|i| self.ability[i].uses_left)
    }

    /// Seals still in force. A turn that started sealed still counts as one draw.
    pub(crate) fn visible_effects(&self) -> Vec<VisibleEffect> {
        let mut out = Vec::new();
        for i in 0..4 {
            let mut draws = self.ability[i].sealed_draws;
            if let Phase::Turn(t) = &self.phase
                && t.seat == Seat(i as u8)
                && t.sealed
            {
                draws = draws.saturating_add(1);
            }
            if draws > 0 {
                out.push(VisibleEffect::Sealed {
                    seat: Seat(i as u8),
                    draws,
                });
            }
        }
        for i in 0..4 {
            let kind = match self.apostles[i].as_deref() {
                Some("란") => MarkKind::Wolf,
                Some("스패럿") => MarkKind::Pirate,
                _ => continue,
            };
            if let Some(target) = self.mods.mark[i] {
                out.push(VisibleEffect::Mark {
                    owner: Seat(i as u8),
                    target,
                    kind,
                });
            }
        }
        for &(owner, target, count) in &self.mods.dora_counts {
            out.push(VisibleEffect::DoraCount {
                owner,
                target,
                count,
            });
        }
        out
    }

    /// Facts only `seat` may read: its own notes, its prediction and a hidden riichi (B28).
    pub(crate) fn private_notes_for(&self, seat: Seat) -> Vec<PrivateNote> {
        let i = ix(seat);
        let mut out: Vec<PrivateNote> = self
            .mods
            .notes
            .iter()
            .filter(|(owner, _)| *owner == seat)
            .map(|(_, note)| note.clone())
            .collect();
        if let Some(target) = self.ability[i].prediction {
            out.push(PrivateNote::Prediction { seat: target });
        }
        if self.mods.hidden_riichi[i] {
            out.push(PrivateNote::HiddenRiichi);
        }
        out
    }

    /// The choice `seat` has to make right now, when the plain action bar cannot show it.
    pub(crate) fn prompt_for(&self, seat: Seat) -> Option<AbilityPrompt> {
        let i = ix(seat);
        let prompt = |kind, tiles| Some(AbilityPrompt { kind, tiles });
        match &self.phase {
            Phase::WallChoice { seat: s, tiles } if *s == seat => {
                prompt(PromptKind::WallChoice, tiles.clone())
            }
            Phase::Pick(p) if p.seat == seat => match &p.kind {
                PickKind::Baron { tile } => prompt(PromptKind::BaronDisguise, vec![*tile]),
                PickKind::ShadyDora { tiles } => prompt(PromptKind::ShadyDora, tiles.clone()),
                PickKind::ShadyHide => prompt(PromptKind::ShadyHide, Vec::new()),
                PickKind::ShadySeal => prompt(PromptKind::ShadySeal, Vec::new()),
                PickKind::Rinyua { tiles } => prompt(PromptKind::RinyuaDesignate, tiles.clone()),
            },
            Phase::Turn(t) if t.seat == seat => {
                if self
                    .legal_actions(seat)
                    .iter()
                    .any(|a| matches!(a, Action::RiverExchange { .. }))
                {
                    prompt(PromptKind::RiverExchange, Vec::new())
                } else if self
                    .legal_actions(seat)
                    .iter()
                    .any(|a| matches!(a, Action::RiichiAbility(_)))
                {
                    prompt(PromptKind::RiichiAbility, Vec::new())
                } else if self.mods.vivi_open[i] {
                    let tiles = self
                        .wall
                        .dora_indicators()
                        .first()
                        .copied()
                        .into_iter()
                        .chain(self.wall.next_indicator())
                        .collect();
                    prompt(PromptKind::ViviSwap, tiles)
                } else if self.mods.cycle_ready[i] {
                    prompt(PromptKind::Cycle, Vec::new())
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    pub fn scores(&self) -> [i128; 4] {
        self.scores
    }

    /// Riichi sticks on the table (carried in plus accepted this round), in points.
    pub fn deposits(&self) -> i128 {
        self.deposits
    }

    pub fn honba(&self) -> u32 {
        self.honba
    }

    pub fn dealer(&self) -> Seat {
        self.dealer
    }

    pub fn round_wind(&self) -> TileKind {
        self.round_wind
    }

    pub fn hand(&self, seat: Seat) -> &[TileId] {
        &self.hands[ix(seat)]
    }

    pub fn melds(&self, seat: Seat) -> &[Meld] {
        &self.melds[ix(seat)]
    }

    pub fn river(&self, seat: Seat) -> &[RiverTile] {
        &self.rivers[ix(seat)]
    }

    pub fn in_riichi(&self, seat: Seat) -> bool {
        self.riichi[ix(seat)]
    }

    pub fn dora_indicators(&self) -> &[TileId] {
        self.wall.dora_indicators()
    }

    pub fn wall_remaining(&self) -> usize {
        self.wall.remaining()
    }

    /// The `Win` or `Draw` event once the round is over.
    pub fn outcome(&self) -> Option<&Event> {
        self.outcome.as_ref()
    }

    pub fn is_over(&self) -> bool {
        self.outcome.is_some()
    }

    /// The seat whose turn it is (holds a drawn or called tile), if any.
    pub fn turn_seat(&self) -> Option<Seat> {
        match &self.phase {
            Phase::Turn(t) => Some(t.seat),
            Phase::WallChoice { seat, .. } | Phase::Intercept { seat, .. } => Some(*seat),
            Phase::Pick(p) => Some(p.seat),
            _ => None,
        }
    }

    /// The tile the seat just drew (also in its hand), while it is that seat's turn.
    pub fn drawn(&self, seat: Seat) -> Option<TileId> {
        match &self.phase {
            Phase::Turn(t) if t.seat == seat => t.drawn,
            Phase::Pick(Pick {
                seat: s,
                resume: Resume::Turn(t),
                ..
            }) if *s == seat => t.drawn,
            _ => None,
        }
    }

    // ---- evaluation helpers ----
}
