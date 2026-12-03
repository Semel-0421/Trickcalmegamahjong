//! Per-seat ability resources. SP and remaining uses carry across rounds.
//! `round_flags` and seal counters are read by the round when it applies effects.

use super::meta::{self, Limit};
use super::registry::configured_uses;
use super::v2;
use crate::rules::AbilityVersion;
use crate::tile::{Seat, TileId, TileKind};
use crate::yaku::Yaku;
use serde::{Deserialize, Serialize};

/// Set when an effect asks for face-down discards (view filter is later).
pub const FLAG_HIDE_DISCARDS: u32 = 1 << 0;
/// Set when an effect asks the player to pick a wall tile.
pub const FLAG_WALL_CHOICE: u32 = 1 << 1;
/// Set when an odds boost is stored for later draws.
pub const FLAG_ODDS_BOOST: u32 = 1 << 2;
/// Set when an extra dora kind was granted this round.
pub const FLAG_EXTRA_DORA: u32 = 1 << 3;
/// Set when bonus han was stored for scoring.
pub const FLAG_ADD_HAN: u32 = 1 << 4;
/// Set when a yaku's han was replaced.
pub const FLAG_REPLACE_YAKU: u32 = 1 << 5;
/// Set when a deal-in payment reduction was stored.
pub const FLAG_REDUCE_PAYMENT: u32 = 1 << 6;
/// Set when a river tile was erased.
pub const FLAG_ERASE_RIVER: u32 = 1 << 7;
/// Set when a tile was queued for the dead wall.
pub const FLAG_DEAD_WALL: u32 = 1 << 8;
/// Set when a payment adjustment was stored.
pub const FLAG_PAYMENT: u32 = 1 << 9;

/// SP, use limit, seal and per-round flags for one seat.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AbilityState {
    pub sp: u8,
    /// `None` when the ability has no numeric per-game cap (stack text, or no apostle).
    pub uses_left: Option<u8>,
    /// Own draws still sealed, not counting a turn that already started under the seal.
    pub sealed_draws: u8,
    pub round_flags: u32,
    /// Points remembered by 이드(재활). Carries across rounds. 0 when unset.
    pub stored: i128,
    /// The next win by this seat collects `stored` from that win's payers.
    pub collect_stored: bool,
    /// Stack resource (leaves, bullets, coffee, boasts, …). 0 when unset.
    pub stacks: u8,
    /// When false, `stacks` is cleared at the end of the round (A6).
    pub stacks_persist: bool,
    /// 헤일리(멀쩡) medals. Persist. Cap 4.
    pub medals: u8,
    /// 피라 recorded dora draws. Persist. Cap 4.
    pub dora_drawn: u8,
    /// Wins by this seat this game. 레비(졸업) reads it.
    pub own_wins: u8,
    /// Seat who won off this seat. Consumed on the next round's first tsumo.
    pub pending_angry: Option<Seat>,
    /// 아네트's nomination for this round. Cleared at the round boundary.
    pub prediction: Option<Seat>,
    /// Han waiting on this seat's next win. Persists. 0 or 2.
    pub prediction_bonus: u8,
    /// 스키아: the next ability use is nullified. Stays until that use.
    pub knot: bool,
}

impl AbilityState {
    /// Starting resources for an apostle. Unknown names get no numeric cap.
    pub fn from_apostle(name: Option<&str>) -> Self {
        Self::for_version(name, AbilityVersion::V1)
    }

    /// Same, with the use limit of the ability set in force (pilot apostles differ in v2).
    pub fn for_version(name: Option<&str>, version: AbilityVersion) -> Self {
        let uses_left = match name {
            Some(n) if version == AbilityVersion::V2 && v2::is_pilot(n) => v2::uses_of(n),
            Some(n) => uses_of(n),
            None => None,
        };
        Self {
            uses_left,
            ..Self::default()
        }
    }
}

fn uses_of(name: &str) -> Option<u8> {
    if let Some(uses) = configured_uses(name) {
        return uses;
    }
    match meta::by_name(name).map(|m| &m.limit) {
        Some(Limit::PerGame(n)) => Some(*n),
        _ => None,
    }
}

/// Payloads of effects the round has stored. Score application is a later task;
/// seals and river erasure are applied directly to the table.
#[derive(Clone, Debug, Default)]
#[allow(dead_code)]
pub(crate) struct AbilityMods {
    pub bonus_han: [u32; 4],
    pub reduce_han: [u32; 4],
    pub extra_dora: [Vec<TileKind>; 4],
    pub yaku_han: [Vec<(Yaku, u32)>; 4],
    /// Odds boosts per source seat (B7).
    pub odds: [Vec<super::odds::OddsEntry>; 4],
    /// Tile held back as this seat's next draw.
    pub reserved: [Option<TileId>; 4],
    /// 우이(기억) pond stage.
    pub pond: [u8; 4],
    /// 우로스: the stage just rose, so the free cycle is on offer until the next action.
    pub cycle_ready: [bool; 4],
    /// Slot and owner of every silver dora indicator (실비아), one per use.
    pub silver: Vec<(usize, Seat)>,
    /// (tiles offered, own draws left) for repeating wall choices.
    pub choice_every: [(u8, u8); 4],
    /// Score follow-up armed by `Effect::ArmScore`. The mark stays after the follow-up.
    pub score_arm: [bool; 4],
    pub mark: [Option<Seat>; 4],
    pub wall_choice: [Option<u8>; 4],
    pub hide_discards: [bool; 4],
    pub dead_wall: Vec<(Seat, TileId)>,
    /// Han removed from this seat's own wins this round.
    pub winner_reduce: [u32; 4],
    pub disable_dora: [bool; 4],
    /// Seat whose first tsumo blessed kotsu-family wins.
    pub kotsu_bless: Option<Seat>,
    pub halve: [bool; 4],
    /// Extra han this payer owes on any share of the win being settled.
    pub extra_han: [u32; 4],
    /// Extra han this payer owes only when they are the discarder.
    pub extra_ron_han: [u32; 4],
    pub fixed: [i128; 4],
    pub spread_ron: [bool; 4],
    pub store_payment: [bool; 4],
    /// Confirmed rank-rise han. Pending requests are not spent until confirmed.
    pub rank_rise: [u32; 4],
    pub rank_rise_pending: [u32; 4],
    /// Seats a kotsu blessing does not touch. Set when the bless is applied.
    pub kotsu_skip: [bool; 4],
    /// New effects do not land on this seat (비비(신성), while riichi).
    pub immune: [bool; 4],
    /// Hidden riichi. Not the public riichi flag: no ippatsu and no ura.
    pub hidden_riichi: [bool; 4],
    /// 아네트 must nominate before any other action this turn.
    pub predict_open: [bool; 4],
    /// 네르(빡침): a ron from this seat is +2 after the ability fired.
    pub angry_from: [Option<Seat>; 4],
    /// Apostle copied by 슈로 for this round, and the copy's own remaining use.
    pub copy_from: [Option<String>; 4],
    pub copy_uses: [u8; 4],
    pub sion_river_groups: [u8; 4],
    /// Exclusive draw deadlines, indexed by target.
    pub call_ban_until_draw: [u8; 4],
    pub chi_from_any: [bool; 4],
    pub diana_call_lock: [bool; 4],
    pub furiten_against_leader: [bool; 4],
    pub furiten_bait: [Option<TileKind>; 4],
    pub concealed_pons: [u64; 4],
    pub ghost_discard: [Option<TileId>; 4],
    pub cleaned_rivers: [Vec<TileId>; 4],
    pub frozen_waits: [Vec<TileKind>; 4],
    pub freeze_until: [u8; 4],
    pub freeze_targets: [[bool; 4]; 4],
    pub protected_until: [u8; 4],
    pub protected_targets: [[bool; 4]; 4],
    pub rinyua_targets: [[bool; 4]; 4],
    pub honey: [u8; 4],
    /// 셰이디: display order of each river at the time of the shuffle (tile ids).
    pub river_order: [Option<Vec<TileId>>; 4],
    /// 바롱: river tiles of this owner other seats see as another kind.
    pub disguise: [Vec<(TileId, TileKind)>; 4],
    /// 비비: the free indicator swap is on offer for this turn.
    pub vivi_open: [bool; 4],
    /// 리뉴아: choose the ippatsu draw once the riichi discard is accepted.
    pub designate_open: [bool; 4],
    /// 오팔: (user, target, dora count) shown to everyone.
    pub dora_counts: Vec<(Seat, Seat, u8)>,
    /// Facts only one seat may read (리스티, 비비).
    pub notes: Vec<(Seat, PrivateNote)>,
    /// v2: tile this seat fetched as its next draw (시온 loaded it, 벨라 traded for it).
    pub fetched: [Option<TileId>; 4],
    /// v2 시온: tiles erased from the river display. They still count for furiten (R5).
    pub erased: [Vec<TileId>; 4],
    /// v2 비비(신성): immunity ends once this many own draws are taken.
    pub immune_until: [Option<u8>; 4],
}

/// A public effect every seat may see.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum VisibleEffect {
    Sealed {
        seat: Seat,
        draws: u8,
    },
    /// 란, 스패럿 (B28): `owner` marked `target`.
    Mark {
        owner: Seat,
        target: Seat,
        kind: MarkKind,
    },
    /// 오팔 (B23): `target` held `count` dora when `owner` looked.
    DoraCount {
        owner: Seat,
        target: Seat,
        count: u8,
    },
}

/// Which animal a public mark is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum MarkKind {
    /// 란: wolf mark.
    Wolf,
    /// 스패럿: pirate brand.
    Pirate,
}

/// Suit group of a waiting tile (리스티).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum WaitSuit {
    Man,
    Pin,
    Sou,
    Honor,
}

/// Information only the owning seat may see (B28 and the information abilities).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PrivateNote {
    /// 비비: the dead-wall slot next to the shown dora indicator.
    NextIndicator { tile: TileId },
    /// 리스티: the suit groups `seat` waits on. Empty when that seat is not tenpai.
    WaitSuits { seat: Seat, suits: Vec<WaitSuit> },
    /// 아네트: the seat she named.
    Prediction { seat: Seat },
    /// 롤렛: her riichi is hidden but in force.
    HiddenRiichi,
}
