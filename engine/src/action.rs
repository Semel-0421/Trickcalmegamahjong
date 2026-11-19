//! Player actions and the error returned for a refused one.

use crate::tile::{Seat, TileId, TileKind};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub enum Action {
    /// Discard a tile from the hand.
    Discard(TileId),
    /// Declare riichi and discard the given tile.
    Riichi(TileId),
    /// Declare riichi and use the seat's active ability in the same action (v2 리뉴아, R1).
    RiichiAbility(TileId),
    Tsumo,
    Ron,
    /// Decline every call (ron, pon, daiminkan, chi) on the last discard or kakan.
    Pass,
    /// The two hand tiles that make the sequence with the discard.
    Chi([TileId; 2]),
    /// The two hand tiles that make the triplet with the discard.
    Pon([TileId; 2]),
    Daiminkan,
    Ankan(TileKind),
    /// Upgrade a pon with the given hand tile.
    Kakan(TileId),
    /// Spend a full SP gauge on the seat's active ability.
    UseAbility {
        target: Option<Seat>,
        choice: Option<u8>,
    },
    /// 벨라: place the hand tile `give` into `from`'s river where `take` lay, and keep `take`
    /// as the next draw. Takes the place of a discard and ends the turn.
    RiverExchange {
        from: Seat,
        take: TileId,
        give: TileId,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionError {
    /// The seat has nothing to decide right now.
    NotYourTurn,
    /// The seat may act, but not with this action.
    Illegal,
}
