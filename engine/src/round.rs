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
    scores: [i128; 4],
    deposits: i128,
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

mod ability_hooks;
mod ability_state;
mod ability_use;
mod calls;
mod effects;
mod eval;
mod flow;
mod helpers;
mod settle;
mod setup;
mod snapshot;

use helpers::*;

/// `UseAbility` choice that cycles the wall front for 우로스. It costs nothing.
pub const CYCLE_CHOICE: u8 = 0;

/// `UseAbility` choice that swaps 비비's dora indicator with the hidden slot. It costs nothing.
pub const SWAP_CHOICE: u8 = 1;

#[cfg(test)]
mod tests;
