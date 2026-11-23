//! One round (kyoku): deal, draw, discard, riichi, tsumo, ron, furiten (09 sections 3-5).
//! Calls and kans are added in Task 9. Settlement and game progression live elsewhere:
//! the round ends with a `Win` or `Draw` event (see `Round::outcome`).

use crate::ability::branch::{self, Branch};
use crate::ability::cond;
use crate::ability::hooks::{
    AbilityCtx, CallKind, Effect, Hook, OddsGoal, ScoreBody, ScoreSnap, SpDelta,
};
use crate::ability::meta::{self, ActivationKind};
use crate::ability::odds::{self, OddsEntry};
use crate::ability::registry::{activation_of, copyable, implementation};
use crate::ability::state::{
    AbilityMods, AbilityState, FLAG_ADD_HAN, FLAG_DEAD_WALL, FLAG_ERASE_RIVER, FLAG_EXTRA_DORA,
    FLAG_HIDE_DISCARDS, FLAG_ODDS_BOOST, FLAG_PAYMENT, FLAG_REDUCE_PAYMENT, FLAG_REPLACE_YAKU,
    FLAG_WALL_CHOICE, MarkKind, PrivateNote, VisibleEffect, WaitSuit,
};
use crate::ability::v2;
use crate::ability::{Personality, SeatApostle, UseOption};
use crate::action::{Action, ActionError};
use crate::event::{Event, PaoYaku};
use crate::fu::WinContext;
use crate::hand::{Counts, Meld, is_pure_karaten, waits};
use crate::points::base_points;
use crate::rules::{AbilityVersion, Rules, consts};
use crate::seed::{GameSeed, STREAM_ABILITY, round_rng};
use crate::settle::{PaymentMods, PersonalityCtx, settle_win_adjusted};
use crate::tile::{Seat, TileId, TileKind};
use crate::view::{AbilityPrompt, PromptKind};
use crate::wall::Wall;
use crate::win::{WinResult, evaluate};
use rand::RngExt;
use rand::seq::SliceRandom;
use rand_chacha::ChaCha20Rng;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct RiverTile {
    pub tile: TileId,
    pub tsumogiri: bool,
    pub riichi_declare: bool,
    pub called_by: Option<Seat>,
    /// `Some(true)` while the discard is face down to the other seats.
    /// Omitted from JSON when it is not, so a normal river tile stays the old shape.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", ts(optional))]
    pub face_down: Option<bool>,
}

/// Tile id written into another seat's view in place of a face-down discard.
/// Not a real tile (real ids are 0..136), so the hidden id cannot be read off the view.
pub const FACE_DOWN_TILE: TileId = TileId(255);

/// What the seat to act holds and may do.
#[derive(Clone, Debug)]
struct Turn {
    seat: Seat,
    /// The tile just drawn (also in the hand); `None` after a chi or pon.
    drawn: Option<TileId>,
    /// The drawn tile is a rinshan tile.
    rinshan: bool,
    /// Kinds that may not be discarded (kuikae).
    forbidden: Vec<TileKind>,
    /// This turn began under a seal. Offers and reactive hooks stay blocked after the
    /// counter ticks down at the start of the draw.
    sealed: bool,
}

#[derive(Clone, Copy, Debug, Default)]
struct Trigger {
    tile: Option<TileId>,
    from: Option<Seat>,
    rinshan: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Resp {
    /// Nothing to decide.
    Idle,
    Waiting,
    Pass,
    Ron,
    Pon([TileId; 2]),
    Chi([TileId; 2]),
    Daiminkan,
}

#[derive(Clone, Debug, Default)]
struct Opts {
    ron: bool,
    pon: Vec<[TileId; 2]>,
    chi: Vec<[TileId; 2]>,
    kan: bool,
}

/// Responses to a discard (or a kakan) from the three other seats.
#[derive(Clone, Debug)]
struct Pending {
    from: Seat,
    tile: TileId,
    /// A kakan awaiting chankan: only ron is possible.
    kakan: bool,
    /// `Some(is_double)` when the discard declares riichi.
    declare: Option<bool>,
    resp: [Resp; 4],
    opts: [Opts; 4],
    /// The tile would complete the seat's hand (ignoring furiten).
    ron_chance: [bool; 4],
}

#[derive(Clone, Debug)]
#[allow(clippy::large_enum_variant)] // one value per round, never in a collection
enum Phase {
    Turn(Turn),
    Pending(Pending),
    /// This seat must pick one of `tiles` (the front of the live wall) as its draw.
    WallChoice {
        seat: Seat,
        tiles: Vec<TileId>,
    },
    Intercept {
        seat: Seat,
        from: Seat,
        tile: TileId,
        choices: Vec<Action>,
    },
    /// An ability asked for a second choice (B22). Only `options` are legal for `seat`.
    Pick(Pick),
    Ended,
}

/// What a pending ability choice decides.
#[derive(Clone, Debug)]
enum PickKind {
    /// 바롱: the kind the river tile `tile` should show; `choice` is the kind number.
    Baron { tile: TileId },
    /// 셰이디(역전): one of these river tiles becomes the user's own dora.
    ShadyDora { tiles: Vec<TileId> },
    /// 셰이디(역전): the `target` of the action loses its latest discard from view.
    ShadyHide,
    /// 셰이디(역전): the `target` of the action is sealed for 3 draws.
    ShadySeal,
    /// 리뉴아: the winning tile (index into `tiles`) that becomes the ippatsu draw.
    Rinyua { tiles: Vec<TileId> },
}

/// Where play goes once the choice is made.
#[derive(Clone, Debug)]
enum Resume {
    Turn(Turn),
    Draw(Seat),
}

#[derive(Clone, Debug)]
struct Pick {
    seat: Seat,
    kind: PickKind,
    options: Vec<Action>,
    resume: Resume,
}

#[derive(Clone, Debug)]
pub struct Round {
    rules: Rules,
    wall: Wall,
    hands: [Vec<TileId>; 4],
    melds: [Vec<Meld>; 4],
    rivers: [Vec<RiverTile>; 4],
    dealer: Seat,
    /// Seat of the first dealer of the game; score tie-breaks count on from it.
    first_dealer: Seat,
    round_wind: TileKind,
    honba: u32,
    scores: [i64; 4],
    deposits: i64,
    riichi: [bool; 4],
    double_riichi: [bool; 4],
    ippatsu: [bool; 4],
    /// Extra discards that keep ippatsu. One means her next discard does not clear it.
    ippatsu_grace: [u8; 4],
    furiten_temp: [bool; 4],
    furiten_riichi: [bool; 4],
    /// Draws taken per seat (rinshan included).
    draws: [u8; 4],
    /// Any chi, pon or kan so far this round.
    any_call: bool,
    /// Kans declared this round (at most 4).
    kans: u8,
    pao: [Vec<(PaoYaku, Seat)>; 4],
    phase: Phase,
    outcome: Option<Event>,
    apostles: [Option<String>; 4],
    /// Lobby personality. Filled only when abilities are on and the seat has an apostle.
    personalities: [Option<Personality>; 4],
    ability: [AbilityState; 4],
    mods: AbilityMods,
    trigger: Trigger,
    /// Seat whose current turn is sealed, kept after the `Turn` value is dropped.
    force_block: Option<Seat>,
    /// Ability-stream RNG. Independent of the wall shuffle.
    ability_rng: ChaCha20Rng,
    /// Discards each seat has made this round, including tiles later called.
    discards: [u8; 4],
    riichi_order: Vec<Seat>,
    draws_at_riichi: [Option<u8>; 4],
    discards_at_riichi: [Option<u8>; 4],
    score_snap: Option<ScoreSnap>,
    scoring_seat: Option<Seat>,
    pending_call: Option<(CallKind, Option<Seat>)>,
    /// Win being scored, so a rank-rise check can preview the payment.
    pending_win: Option<WinResult>,
    /// The discard in progress is a riichi declaration.
    declaring_riichi: bool,
    pira_draws: [Vec<TileId>; 4],
    /// Public events an effect raised while it was applied (a new dora indicator).
    queued: Vec<Event>,
    /// Seats that play the v2 (passive/active) ability set this round.
    v2: [bool; 4],
    /// The riichi being declared also uses the active ability (v2 리뉴아, R1).
    riichi_ability: bool,
}

impl Opts {
    fn has_call(&self) -> bool {
        !self.pon.is_empty() || !self.chi.is_empty() || self.kan
    }
}

/// One tile per distinct (kind, red) in the hand, so red and plain fives are both offered.
fn representatives(hand: &[TileId], kind: TileKind) -> Vec<TileId> {
    let mut out: Vec<TileId> = Vec::new();
    for &t in hand.iter().filter(|t| t.kind() == kind) {
        if !out.iter().any(|o| o.is_red() == t.is_red()) {
            out.push(t);
        }
    }
    out
}

/// Kuikae: kinds that may not be discarded after calling `called` with a sequence whose other
/// tiles sit at offsets `a` and `b` (kind distance) from it: the called kind itself, plus the
/// suji end on the far side when the called tile is at one end of the sequence.
fn chi_forbidden(called: TileKind, a: i32, b: i32) -> Vec<TileKind> {
    let mut v = vec![called];
    let n = called.number().expect("only suited tiles are chied") as i32;
    if a > 0 && b > 0 && n + 3 <= 9 {
        v.push(TileKind((called.0 as i32 + 3) as u8));
    } else if a < 0 && b < 0 && n - 3 >= 1 {
        v.push(TileKind((called.0 as i32 - 3) as u8));
    }
    v
}

/// After taking `pair` out of `hand`, is some tile left whose kind is not forbidden?
fn has_discard_left(hand: &[TileId], pair: &[TileId; 2], forbidden: &[TileKind]) -> bool {
    hand.iter()
        .any(|t| !pair.contains(t) && !forbidden.contains(&t.kind()))
}

fn ix(s: Seat) -> usize {
    s.0 as usize
}

fn counts(tiles: &[TileId]) -> Counts {
    let mut c = [0u8; 34];
    for t in tiles {
        c[t.kind().0 as usize] += 1;
    }
    c
}

impl Round {
    /// Deal 13 tiles to each seat; the dealer then draws. Returns the round and the opening events.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        rules: Rules,
        wall: Wall,
        dealer: Seat,
        round_wind: TileKind,
        honba: u32,
        scores: [i64; 4],
        deposits: i64,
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
        scores: [i64; 4],
        deposits: i64,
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

    fn blank(
        rules: Rules,
        wall: Wall,
        dealer: Seat,
        round_wind: TileKind,
        honba: u32,
        scores: [i64; 4],
        deposits: i64,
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
    fn v2_seats(&self) -> [bool; 4] {
        std::array::from_fn(|i| {
            self.rules.abilities
                && self.rules.ability_version == AbilityVersion::V2
                && self.apostles[i].as_deref().is_some_and(v2::is_pilot)
        })
    }

    /// The implementation in force for `seat`'s own apostle (a copied ability is always v1).
    fn impl_of(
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
    fn activation(&self, seat: Seat, name: &str) -> ActivationKind {
        if self.v2[ix(seat)] {
            ActivationKind::Active
        } else {
            activation_of(name)
        }
    }

    fn personality_ctx(&self) -> PersonalityCtx {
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

    pub fn scores(&self) -> [i64; 4] {
        self.scores
    }

    /// Riichi sticks on the table (carried in plus accepted this round), in points.
    pub fn deposits(&self) -> i64 {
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

    fn seat_wind(&self, seat: Seat) -> TileKind {
        TileKind(27 + (seat.0 + 4 - self.dealer.0) % 4)
    }

    fn base_ctx(&self, seat: Seat, win_tile: TileKind, tsumo: bool) -> WinContext {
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

    fn evaluate_hand(&self, seat: Seat, closed: &[TileId], ctx: &WinContext) -> Option<WinResult> {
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
    fn tsumo_result(&self, turn: &Turn) -> Option<WinResult> {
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
        self.evaluate_hand(seat, &self.hands[i], &ctx)
    }

    /// Ron result for `seat` on `tile` (a discard, or a kakan tile when `chankan`).
    /// Furiten is not considered here.
    fn ron_result(&self, seat: Seat, tile: TileId, chankan: bool) -> Option<WinResult> {
        self.query_win_check(seat);
        let i = ix(seat);
        let mut ctx = self.base_ctx(seat, tile.kind(), false);
        ctx.chankan = chankan;
        ctx.houtei = !chankan && self.wall.remaining() == 0;
        ctx.renhou = self.draws[i] == 0 && !self.any_call;
        let mut closed = self.hands[i].clone();
        closed.push(tile);
        self.evaluate_hand(seat, &closed, &ctx)
    }

    /// Waits of a 13-tile hand (`13 - 3 x melds` concealed tiles).
    fn hand_waits(&self, seat: Seat) -> Vec<TileKind> {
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

    fn is_furiten(&self, seat: Seat) -> bool {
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

    fn furiten_blocks(&self, seat: Seat, from: Seat, tile: TileId) -> bool {
        let i = ix(seat);
        self.is_furiten(seat)
            && self.mods.furiten_bait[i] != Some(tile.kind())
            && !(self.mods.furiten_against_leader[i] && self.rank_of(from) == 1)
    }

    fn ron_blocked(&self, seat: Seat, from: Seat) -> bool {
        let source = ix(from);
        self.mods.protected_targets[source][ix(seat)]
            && self.draws[source] < self.mods.protected_until[source]
    }

    /// Formal tenpai (pure karaten excluded) for a 13-tile hand.
    fn is_tenpai_counts(&self, closed: &Counts, melds: &[Meld]) -> bool {
        let w = waits(closed, melds.len());
        !w.is_empty() && !is_pure_karaten(closed, melds, &w)
    }

    /// A chi, pon or kan happened: ippatsu is lost for everyone and the call
    /// ends tenhou/chiihou/double riichi/renhou chances.
    fn note_call(&mut self) {
        self.any_call = true;
        self.ippatsu = [false; 4];
        self.ippatsu_grace = [0; 4];
    }

    fn mark_miss(&mut self, seat: Seat) {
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

    fn turn_actions(&self, t: &Turn) -> Vec<Action> {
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
    fn bella_actions(&self, t: &Turn) -> Vec<Action> {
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
    fn riichi_ability_ready(&self, s: Seat) -> bool {
        self.v2[ix(s)] && self.apostles[ix(s)].as_deref() == Some("리뉴아") && self.can_spend(s)
    }

    /// Kans need a live tile left (no kan on the last tile) and fewer than 4 kans this round.
    fn can_kan(&self) -> bool {
        self.kans < 4 && self.wall.remaining() > 0
    }

    /// A riichi seat may ankan only the tile it just drew, and only when the waits do not change.
    fn ankan_allowed(&self, s: Seat, t: &Turn, kind: TileKind) -> bool {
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

    fn can_declare_riichi(&self, s: Seat) -> bool {
        let i = ix(s);
        !self.riichi[i]
            && !self.mods.hidden_riichi[i]
            && self.melds[i].iter().all(|m| !m.is_open())
            && self.wall.remaining() > 0
    }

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
    fn do_river_exchange(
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

    fn do_tsumo(&mut self, seat: Seat) -> Vec<Event> {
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

    fn finish_win(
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

    fn do_discard(&mut self, seat: Seat, tile: TileId, riichi: bool) -> Vec<Event> {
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

    /// Ask the other seats about the discard; resolve at once when nobody has a choice.
    fn open_pending(&mut self, from: Seat, tile: TileId, declare: Option<bool>) -> Vec<Event> {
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
            p.ron_chance[i] =
                !self.ron_blocked(s, from) && self.ron_result(s, tile, false).is_some();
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
    fn settle_pending(&mut self, p: Pending) -> Vec<Event> {
        if p.resp.contains(&Resp::Waiting) {
            self.phase = Phase::Pending(p);
            Vec::new()
        } else {
            self.resolve(p)
        }
    }

    fn answer(&mut self, seat: Seat, action: Action) -> Vec<Event> {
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

    fn resolve(&mut self, p: Pending) -> Vec<Event> {
        // Atamahane: the first ron after the discarder wins.
        for k in 1..4 {
            let s = Seat((p.from.0 + k) % 4);
            if p.resp[ix(s)] == Resp::Ron {
                let result = self
                    .ron_result(s, p.tile, p.kakan)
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

    fn try_intercept(&mut self, pending: &Pending, caller: Seat, events: &mut Vec<Event>) -> bool {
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
    fn call_options(&self, s: Seat, from: Seat, tile: TileId) -> Opts {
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
    fn claim(&mut self, seat: Seat, from: Seat, tile: TileId, resp: Resp) -> Vec<Event> {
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

    fn remove_from_hand(&mut self, i: usize, tiles: &[TileId]) {
        for t in tiles {
            let pos = self.hands[i]
                .iter()
                .position(|h| h == t)
                .expect("the tile was checked to be in hand");
            self.hands[i].remove(pos);
        }
    }

    /// Record who must pay for a yakuman this call completes (09 section 9).
    fn track_pao(&mut self, seat: Seat, from: Seat, meld: &Meld) {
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

    fn reveal_dora(&mut self) -> Event {
        self.wall.reveal_kan_dora();
        let ind = *self
            .wall
            .dora_indicators()
            .last()
            .expect("at least one indicator is revealed");
        Event::DoraRevealed(ind)
    }

    fn rinshan_draw(&mut self, seat: Seat) -> Vec<Event> {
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

    fn do_ankan(&mut self, seat: Seat, kind: TileKind) -> Vec<Event> {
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

    fn do_kakan(&mut self, seat: Seat, tile: TileId) -> Vec<Event> {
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
            p.ron_chance[j] = self.ron_result(s, tile, true).is_some();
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
    fn finish_kakan(&mut self, seat: Seat) -> Vec<Event> {
        let mut events = vec![self.reveal_dora()];
        events.extend(self.rinshan_draw(seat));
        events
    }

    fn accept_riichi(&mut self, seat: Seat, double: bool) {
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

    fn start_draw(&mut self, seat: Seat) -> Vec<Event> {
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
    fn complete_draw(&mut self, seat: Seat, tile: TileId, rinshan: bool) -> Vec<Event> {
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
    fn offer_wall_choice(&mut self, seat: Seat) -> bool {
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
    fn pull_reserved(&mut self, seat: Seat) -> bool {
        let Some(tile) = self.mods.reserved[ix(seat)].take() else {
            return false;
        };
        match self.wall.position(tile) {
            Some(0) => true,
            Some(pos) => self.wall.pull_to_front(pos).is_some(),
            None => false,
        }
    }

    fn do_wall_choice(&mut self, seat: Seat, choice: Option<u8>) -> Vec<Event> {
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
    fn end_draw(&mut self) -> Vec<Event> {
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

    // ---- abilities (no events and no state changes when Rules.abilities is false) ----

    fn on_drawn(&mut self, seat: Seat, tile: TileId, rinshan: bool) -> Vec<Event> {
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

    fn gain_sp(&mut self, seat: Seat) {
        if self.apostles[ix(seat)].is_none() {
            return;
        }
        let add = self.rules.ability.sp_per_draw;
        let max = self.rules.ability.sp_max;
        let sp = &mut self.ability[ix(seat)].sp;
        *sp = sp.saturating_add(add).min(max);
    }

    fn ability_blocked(&self, seat: Seat) -> bool {
        if !self.rules.abilities || self.apostles[ix(seat)].is_none() {
            return true;
        }
        if self.ability[ix(seat)].sealed_draws > 0 || self.force_block == Some(seat) {
            return true;
        }
        matches!(&self.phase, Phase::Turn(t) if t.seat == seat && t.sealed)
    }

    fn can_spend(&self, seat: Seat) -> bool {
        if self.ability_blocked(seat) {
            return false;
        }
        let st = &self.ability[ix(seat)];
        st.sp >= self.rules.ability.sp_max && st.uses_left != Some(0)
    }

    fn spend(&mut self, seat: Seat) {
        let st = &mut self.ability[ix(seat)];
        st.sp = 0;
        if let Some(left) = st.uses_left {
            st.uses_left = Some(left.saturating_sub(1));
        }
    }

    fn accrue(&mut self, seat: Seat, hook: Hook) {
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

    fn open_prediction(&mut self, seat: Seat) {
        if self.apostles[ix(seat)].as_deref() == Some("아네트") && self.can_spend(seat) {
            self.mods.predict_open[ix(seat)] = true;
        }
    }

    fn angry_han(&self, winner: Seat, from: Option<Seat>) -> u32 {
        if from.is_some() && self.mods.angry_from[ix(winner)] == from {
            2
        } else {
            0
        }
    }

    fn accrue_river_bullet(&mut self, seat: Seat) {
        let i = ix(seat);
        if self.v2[i] || self.apostles[i].as_deref() != Some("시온 더 다크불릿") {
            return;
        }
        let groups = (self.rivers[i]
            .iter()
            .filter(|tile| tile.called_by.is_none())
            .count()
            / 4) as u8;
        if groups > self.mods.sion_river_groups[i] {
            self.mods.sion_river_groups[i] = groups;
            self.apply_effect(
                seat,
                Effect::GainStack {
                    cap: 5,
                    persist: false,
                },
            );
        }
    }

    fn pira_dora_count(&self, i: usize) -> u8 {
        let this_round = self.pira_draws[i]
            .iter()
            .filter(|&&tile| self.tile_is_dora(tile))
            .take(4)
            .count() as u8;
        self.ability[i].dora_drawn.saturating_add(this_round).min(4)
    }

    fn body_progress(&self, seat: Seat) -> Option<(usize, u8, bool)> {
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

    fn accrue_body_progress(&mut self, seat: Seat, before: Option<(usize, u8, bool)>) {
        if let (Some((before, cap, persist)), Some((after, _, _))) =
            (before, self.body_progress(seat))
        {
            for _ in before..after {
                self.apply_effect(seat, Effect::GainStack { cap, persist });
            }
        }
    }

    fn ability_ctx(&self, seat: Seat) -> AbilityCtx {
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

    fn dora_kinds(&self) -> Vec<TileKind> {
        self.wall
            .dora_indicators()
            .iter()
            .map(|t| t.kind().dora_from_indicator())
            .collect()
    }

    fn tile_is_dora(&self, tile: TileId) -> bool {
        tile.is_red() || self.dora_kinds().contains(&tile.kind())
    }

    /// Discarded tiles that are dora under the current indicators, called tiles included.
    fn discarded_dora(&self, seat: Seat) -> u8 {
        self.rivers[ix(seat)]
            .iter()
            .filter(|tile| self.tile_is_dora(tile.tile))
            .count() as u8
    }

    /// Chi, pon, daiminkan and kakan already on the table. Ankan is not a call.
    fn open_calls(&self) -> u8 {
        self.melds.iter().flatten().filter(|m| m.is_open()).count() as u8
    }

    /// Higher score first. An equal score goes to the seat closer to the first dealer.
    fn rank_of(&self, seat: Seat) -> u8 {
        cond::ranks(self.scores, self.first_dealer)[ix(seat)]
    }

    /// Fold stored ability mods into a win that was evaluated before the score hooks.
    fn apply_score_mods(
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

    fn reveal_ghost(&mut self, seat: Seat) {
        if let Some(tile) = self.mods.ghost_discard[ix(seat)].take() {
            self.reveal_discard(seat, tile);
        }
    }

    /// A face-down discard is shown once it is the winning tile.
    fn reveal_discard(&mut self, seat: Seat, tile: TileId) {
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

    /// `before_draw` for a reactive ability, before the tile is taken.
    fn fire_before_draw(&mut self, seat: Seat) -> Vec<Event> {
        self.fire_effects(seat, |ability, ctx| ability.before_draw(ctx))
    }

    fn fire_effects(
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
    fn boost_draw(&mut self, drawer: Seat, locked: bool) -> Vec<Event> {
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

    fn add_odds(&mut self, source: usize, goal: OddsGoal, draws: u8, drawer: Seat) {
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
    fn try_fire(&mut self, seat: Seat, hook: Hook) -> Vec<Event> {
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
    fn fire_v2(&mut self, seat: Seat, hook: Hook) -> Vec<Event> {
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

    fn try_fire_own(&mut self, seat: Seat, hook: Hook) -> Vec<Event> {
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

    fn fire_call_hooks(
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

    fn fire_call_hooks_now(&mut self, caller: Seat, tile: TileId) -> Vec<Event> {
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

    fn win_ability_events(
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

    fn hand_end_events(&mut self) -> Vec<Event> {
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
    fn query_win_check(&self, seat: Seat) {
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

    fn use_actions(&self, seat: Seat) -> Vec<Action> {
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
        expand_use(opt)
    }

    /// Conditions only the round can judge (it sees the other seats' rivers).
    fn round_allows(&self, seat: Seat, name: &str) -> bool {
        name != "셰이디(역전)" || !self.shady_branches(seat).is_empty()
    }

    fn visible_river(&self, seat: Seat) -> Vec<TileId> {
        let i = ix(seat);
        self.rivers[i]
            .iter()
            .filter(|r| r.called_by.is_none() && !self.mods.cleaned_rivers[i].contains(&r.tile))
            .map(|r| r.tile)
            .collect()
    }

    /// An opponent's latest discard that can still be turned face down.
    fn hideable(&self, seat: Seat) -> bool {
        self.rivers[ix(seat)].last().is_some_and(|r| {
            r.called_by.is_none()
                && r.face_down != Some(true)
                && !self.mods.cleaned_rivers[ix(seat)].contains(&r.tile)
        })
    }

    /// Branches 셰이디(역전) can take right now. A branch without a legal follow-up is never drawn.
    fn shady_branches(&self, seat: Seat) -> Vec<Branch> {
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

    fn copy_ready(&self, seat: Seat, kind: ActivationKind) -> Option<&str> {
        let i = ix(seat);
        let name = self.mods.copy_from[i].as_deref()?;
        (self.mods.copy_uses[i] > 0
            && self.ability[i].sp >= self.rules.ability.sp_max
            && !self.ability_blocked(seat)
            && activation_of(name) == kind)
            .then_some(name)
    }

    fn copy_actions(&self, seat: Seat) -> Vec<Action> {
        let Some(name) = self.copy_ready(seat, ActivationKind::Active) else {
            return Vec::new();
        };
        if !self.round_allows(seat, name) {
            return Vec::new();
        }
        implementation(name)
            .and_then(|ability| ability.active_option(&self.ability_ctx(seat)))
            .map_or_else(Vec::new, expand_use)
    }

    fn do_use(&mut self, seat: Seat, target: Option<Seat>, choice: Option<u8>) -> Vec<Event> {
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
    fn begin_pick(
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
    fn do_pick(&mut self, seat: Seat, target: Option<Seat>, choice: Option<u8>) -> Vec<Event> {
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
    fn designation_pick(&mut self, seat: Seat, next: Seat) -> Option<Pick> {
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

    fn applicable_effects(&self, source: Seat, mut effects: Vec<Effect>) -> Vec<Effect> {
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

    fn execute_ability(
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

    fn apply_effect(&mut self, source: Seat, effect: Effect) {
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

    fn apply_spotlight(&mut self, seat: Seat) {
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

    fn apply_fortune(&mut self, seat: Seat) {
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

    fn random_exposed_opponent(&mut self, seat: Seat) -> Option<Seat> {
        let eligible: Vec<_> = other_seats(seat)
            .into_iter()
            .filter(|&other| !self.mods.immune[ix(other)])
            .collect();
        if eligible.is_empty() {
            return None;
        }
        Some(eligible[self.ability_rng.random_range(0..eligible.len())])
    }

    fn apply_poison(&mut self, seat: Seat) {
        let Some(pick) = self.random_exposed_opponent(seat) else {
            return;
        };
        let t = ix(pick);
        self.mods.extra_han[t] = self.mods.extra_han[t].saturating_add(1);
        self.ability[ix(seat)].round_flags |= FLAG_PAYMENT;
    }

    fn kotsu_bless_han(&self, winner: Seat, result: &WinResult) -> u32 {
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

    fn payment_mods(&self, winner: Seat) -> PaymentMods {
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
    fn queue_rank_rise(&mut self, seat: Seat, effects: &[Effect]) -> bool {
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

    fn confirm_rank_rise(&mut self, events: &mut Vec<Event>) {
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

    fn rank_rises(&self, seat: Seat) -> bool {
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

    fn win_tiles(&self, seat: Seat, from: Option<Seat>) -> Vec<TileId> {
        let mut hand = self.hands[ix(seat)].clone();
        if from.is_some()
            && let Some(tile) = self.trigger.tile
        {
            hand.push(tile);
        }
        hand.sort();
        hand
    }

    fn remember_payment(&mut self, ev: &Event) {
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
    fn fire_armed_score(&mut self, seat: Seat) -> Vec<Event> {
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

    fn make_snap(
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
    fn unseen_waits(&self, seat: Seat, drawn: TileId) -> u8 {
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
    fn test_arm(&mut self, names: [Option<&str>; 4], sp: u8) {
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
    fn test_odds(&self, seat: Seat) -> u8 {
        self.mods.odds[ix(seat)]
            .iter()
            .map(|e| e.left)
            .max()
            .unwrap_or(0)
    }

    #[cfg(test)]
    fn test_boost(&mut self, seat: Seat, draws: u8) {
        self.mods.odds[ix(seat)] = vec![OddsEntry {
            goal: OddsGoal::Waits,
            left: draws,
            drawer: seat,
        }];
    }

    #[cfg(test)]
    fn reseed_ability(&mut self, seed: GameSeed, round_index: u32) {
        self.ability_rng = round_rng(&seed, STREAM_ABILITY, round_index);
    }

    #[cfg(test)]
    fn dead_tiles(&self) -> usize {
        self.wall.dead_len()
    }
}

/// `UseAbility` choice that cycles the wall front for 우로스. It costs nothing.
pub const CYCLE_CHOICE: u8 = 0;

/// `UseAbility` choice that swaps 비비's dora indicator with the hidden slot. It costs nothing.
pub const SWAP_CHOICE: u8 = 1;

fn can_use_after_claim(name: &str) -> bool {
    matches!(name, "디아나(왕년)" | "우로스" | "셀리네")
}

fn effect_target(effect: &Effect) -> Option<Seat> {
    match effect {
        Effect::Seal { seat, .. }
        | Effect::ForbidCalls { seat, .. }
        | Effect::GainHoney { seat } => Some(*seat),
        Effect::Odds { drawer, .. } => *drawer,
        Effect::AddHan(_)
        | Effect::ReplaceYakuHan(_, _)
        | Effect::ReducePaymentHan(_)
        | Effect::ExtraDoraKind(_)
        | Effect::EraseRiverTile(_)
        | Effect::HideDiscards
        | Effect::WallChoice(_)
        | Effect::MoveTileToDeadWall(_)
        | Effect::OddsRandomOpponent { .. }
        | Effect::ReserveDraw { .. }
        | Effect::LoadDraw(_)
        | Effect::CycleFront
        | Effect::ExchangeNextWithDead(_)
        | Effect::ScorePond
        | Effect::SwapIndicator
        | Effect::AddSilverIndicator
        | Effect::WallChoiceEvery { .. }
        | Effect::ArmScore { .. }
        | Effect::KotsuBless
        | Effect::HalvePayment
        | Effect::StorePayment
        | Effect::SpreadRon
        | Effect::ExtendIppatsu
        | Effect::RankRiseHan(_)
        | Effect::Spotlight
        | Effect::Fortune
        | Effect::PoisonHan
        | Effect::PickFollowUp
        | Effect::Branch(_)
        | Effect::Disguise { .. }
        | Effect::ShuffleRivers
        | Effect::PeekWaits { .. }
        | Effect::RevealDoraCount { .. }
        | Effect::OfferSwap
        | Effect::OfferDesignation => None,
        Effect::HideLatestDiscard { target } => Some(*target),
        Effect::ReduceWinnerHan { seat, .. }
        | Effect::DisableDora { seat }
        | Effect::ExtraPayerHan { seat, .. } => Some(*seat),
        Effect::RiverExchange { from, .. }
        | Effect::FixedTransfer { from, .. }
        | Effect::TransferSp { from }
        | Effect::CopyAbility { from } => Some(*from),
        Effect::ChangeSp { seat, .. } | Effect::NullifyNext { seat } => Some(*seat),
        Effect::Immunity
        | Effect::ClearDebuffs
        | Effect::RiichiWithoutDeposit
        | Effect::HiddenRiichi
        | Effect::AllowChiFromAny
        | Effect::FuritenAgainstLeader
        | Effect::FuritenBait(_)
        | Effect::TreatPonAsConcealed(_)
        | Effect::GhostDiscard(_)
        | Effect::CleanRiver
        | Effect::FreezeWaits { .. }
        | Effect::ProtectDiscards { .. }
        | Effect::ForbidCallsUntilTurn
        | Effect::DianaExchange(_)
        | Effect::DianaSwap(_)
        | Effect::MoveBackToDead(_)
        | Effect::NoEffect
        | Effect::ImmunityFor { .. }
        | Effect::InterceptCall
        | Effect::GainStack { .. }
        | Effect::ScoreStacks
        | Effect::GainMedal
        | Effect::ScoreMedals
        | Effect::GainDoraDrawn(_)
        | Effect::ScoreDoraDrawn
        | Effect::RememberAngry { .. }
        | Effect::ArmAngry { .. }
        | Effect::Nominate { .. } => None,
    }
}

fn other_seats(seat: Seat) -> [Seat; 3] {
    let mut out = [Seat(0); 3];
    let mut n = 0;
    for s in 0..4u8 {
        if s != seat.0 {
            out[n] = Seat(s);
            n += 1;
        }
    }
    out
}

fn ability_label(apostle: &str, ability: &dyn crate::ability::Ability) -> String {
    meta::by_name(apostle)
        .map(|m| m.name.clone())
        .unwrap_or_else(|| ability.name().to_string())
}

fn expand_use(opt: UseOption) -> Vec<Action> {
    let targets: Vec<Option<Seat>> = if opt.targets.is_empty() {
        vec![None]
    } else {
        opt.targets.into_iter().map(Some).collect()
    };
    let choices: Vec<Option<u8>> = if opt.choices.is_empty() {
        vec![None]
    } else {
        opt.choices.into_iter().map(Some).collect()
    };
    let mut out = Vec::new();
    for target in targets {
        for choice in &choices {
            out.push(Action::UseAbility {
                target,
                choice: *choice,
            });
        }
    }
    out
}

#[cfg(test)]
mod tests;
