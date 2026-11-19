//! Per-seat ability resources. SP and remaining uses carry across rounds.
//! `round_flags` and seal counters are read by the round when it applies effects.

use super::meta::{self, Limit};
use super::registry::configured_uses;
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
    pub stored: i64,
    /// The next win by this seat collects `stored` from that win's payers.
    pub collect_stored: bool,
}

impl AbilityState {
    /// Starting resources for an apostle. Unknown names get no numeric cap.
    pub fn from_apostle(name: Option<&str>) -> Self {
        let uses_left = name.and_then(uses_of);
        Self {
            sp: 0,
            uses_left,
            sealed_draws: 0,
            round_flags: 0,
            stored: 0,
            collect_stored: false,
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
    pub odds_left: [u8; 4],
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
    pub fixed: [i64; 4],
    pub spread_ron: [bool; 4],
    pub store_payment: [bool; 4],
    /// Confirmed rank-rise han. Pending requests are not spent until confirmed.
    pub rank_rise: [u32; 4],
    pub rank_rise_pending: [u32; 4],
}

/// A public effect every seat may see.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum VisibleEffect {
    Sealed { seat: Seat, draws: u8 },
}
