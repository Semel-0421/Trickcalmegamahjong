//! Events a round emits. Views (Task 12) hide other seats' concealed tiles.

use crate::ability::branch::Branch;
use crate::hand::Meld;
use crate::settle::{PaymentMods, PersonalityCtx, settle_draw, settle_win_adjusted};
use crate::tile::{Seat, TileId, TileKind};
use crate::win::WinResult;
use serde::{Deserialize, Serialize};

/// A yakuman that can make one seat pay for another (09 section 9).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub enum PaoYaku {
    Daisangen,
    Daisuushii,
    Suukantsu,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub enum Event {
    /// The first-dealer dice, once per game before the first deal.
    DiceRolled {
        rolls: [[u8; 2]; 2],
        roller: Seat,
        dealer: Seat,
        break_at: Seat,
    },
    /// The dealer's wall-break dice of a later hand (the first hand uses `DiceRolled`).
    WallBreakRolled {
        roll: [u8; 2],
        dealer: Seat,
        break_at: Seat,
    },
    Dealt {
        dealer: Seat,
        hands: [Vec<TileId>; 4],
        dora_indicator: TileId,
    },
    /// Hidden from the other seats in views (they get `DrewHidden`).
    Drew {
        seat: Seat,
        tile: TileId,
    },
    /// Another seat's draw as seen in a filtered log (`Game::events_for`).
    DrewHidden {
        seat: Seat,
    },
    Discarded {
        seat: Seat,
        tile: TileId,
        tsumogiri: bool,
        riichi: bool,
        /// `Some(true)` when this discard is face down for other seats.
        /// Absent on an ordinary discard so older logs still deserialize.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "typescript", ts(optional))]
        face_down: Option<bool>,
    },
    /// A live-wall swap made by an ability. Kept in the server log only;
    /// `Game::events_for` drops it, so no player is told which tiles moved.
    WallSwapped {
        seat: Seat,
        /// Index in the live wall the winning tile was taken from (0 is the next draw).
        index: u16,
        tile: TileId,
    },
    /// 바롱 disguised one of her river tiles. Another seat's filtered log carries the disguise
    /// id (`TileId::disguised_as`) in `tile`, never the real tile, and every earlier
    /// `Discarded` of that tile is rewritten to the same id (`Game::events_for`).
    Disguised {
        seat: Seat,
        tile: TileId,
        kind: TileKind,
    },
    Called {
        seat: Seat,
        meld: Meld,
    },
    DoraRevealed(TileId),
    RiichiAccepted {
        seat: Seat,
    },
    /// The round ends with one winner (atamahane: the first claimant after the discarder).
    Win {
        winner: Seat,
        /// `None` for tsumo, else the discarder (or the kakan player on chankan).
        from: Option<Seat>,
        win_tile: TileId,
        /// The winner's concealed tiles including the winning tile.
        hand: Vec<TileId>,
        melds: Vec<Meld>,
        result: WinResult,
        /// Revealed only when the winner is in riichi.
        ura_indicators: Vec<TileId>,
        dealer: Seat,
        honba: u32,
        /// Every riichi stick on the table (carried in plus this round), taken by the winner.
        #[serde(deserialize_with = "crate::points::deserialize_points")]
        deposits: i128,
        /// Liabilities incurred by the winner's calls; settlement checks the matching yakuman.
        pao: Vec<(PaoYaku, Seat)>,
        /// Settled transfers, including deposits taken from the table.
        #[serde(deserialize_with = "crate::points::deserialize_scores")]
        deltas: [i128; 4],
        #[serde(deserialize_with = "crate::points::deserialize_scores")]
        scores_after: [i128; 4],
    },
    /// An ability fired. Public, including for seats that cannot see the hand.
    AbilityUsed {
        seat: Seat,
        apostle: String,
        ability: String,
        target: Option<Seat>,
    },
    /// A random ability drew its branch (B22). Public, before any target is chosen.
    BranchDrawn {
        seat: Seat,
        branch: Branch,
    },
    /// 벨라 traded a river tile (public: the river is open). `index` is the position in
    /// `from`'s river that now holds `placed`.
    RiverExchanged {
        seat: Seat,
        from: Seat,
        index: u8,
        taken: TileId,
        placed: TileId,
    },
    /// Exhaustive draw. Tenpai hands are revealed (other seats' vectors are empty).
    Draw {
        tenpai: [bool; 4],
        hands: [Vec<TileId>; 4],
        #[serde(deserialize_with = "crate::points::deserialize_scores")]
        deltas: [i128; 4],
        #[serde(deserialize_with = "crate::points::deserialize_scores")]
        scores_after: [i128; 4],
    },
}

impl Event {
    pub(crate) fn settle(&mut self, scores: [i128; 4]) {
        self.settle_with(scores, PersonalityCtx::off());
    }

    pub(crate) fn settle_with(&mut self, scores: [i128; 4], personalities: PersonalityCtx) {
        let (delta, deltas, scores_after) = match self {
            Self::Win {
                winner,
                from,
                dealer,
                result,
                deposits,
                pao,
                deltas,
                scores_after,
                ..
            } => (
                settle_win_adjusted(
                    *winner,
                    *from,
                    *dealer,
                    result,
                    *deposits,
                    pao,
                    personalities,
                    &PaymentMods::default(),
                )
                .delta,
                deltas,
                scores_after,
            ),
            Self::Draw {
                tenpai,
                deltas,
                scores_after,
                ..
            } => (settle_draw(*tenpai).delta, deltas, scores_after),
            _ => unreachable!("only round outcomes are settled"),
        };
        *deltas = delta;
        *scores_after = std::array::from_fn(|i| scores[i].saturating_add(delta[i]));
    }

    pub(crate) fn settle_adjusted(
        &mut self,
        scores: [i128; 4],
        personalities: PersonalityCtx,
        pay: &PaymentMods,
    ) {
        let (delta, deltas, scores_after) = match self {
            Self::Win {
                winner,
                from,
                dealer,
                result,
                deposits,
                pao,
                deltas,
                scores_after,
                ..
            } => (
                settle_win_adjusted(
                    *winner,
                    *from,
                    *dealer,
                    result,
                    *deposits,
                    pao,
                    personalities,
                    pay,
                )
                .delta,
                deltas,
                scores_after,
            ),
            Self::Draw { .. } => {
                self.settle_with(scores, personalities);
                return;
            }
            _ => unreachable!("only round outcomes are settled"),
        };
        *deltas = delta;
        *scores_after = std::array::from_fn(|i| scores[i].saturating_add(delta[i]));
    }
}
