//! Odds-up abilities (B7). One mechanism: for N of the source's own draws, with probability
//! 1/3 per boosted draw (ability RNG), the next live tile is swapped with the nearest tile
//! ahead that matches the goal. The round rolls and swaps; this module says which kinds match.

use super::cond;
use super::hooks::OddsGoal;
use crate::hand::{Meld, waits};
use crate::tile::{Seat, Suit, TileId, TileKind};

/// One stored boost. `left` counts the source's own draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct OddsEntry {
    pub goal: OddsGoal,
    pub left: u8,
    pub drawer: Seat,
}

/// Kinds the goal wants, judged on the source's current hand.
pub(crate) fn goal_kinds(goal: OddsGoal, hand: &[TileId], melds: &[Meld]) -> Vec<TileKind> {
    let counts = cond::counts_of(hand);
    match goal {
        OddsGoal::Waits => waits(&counts, melds.len()),
        OddsGoal::Pairs => (0..34u8)
            .filter(|&k| counts[k as usize] == 2)
            .map(TileKind)
            .collect(),
        OddsGoal::Continue => continuing(&counts, hand, melds),
        OddsGoal::MissingIttsu => missing_ittsu(hand, melds),
        OddsGoal::Suit(suit) => (0..34u8)
            .map(TileKind)
            .filter(|k| k.suit() == Some(suit))
            .collect(),
        OddsGoal::Honors => (27..34u8).map(TileKind).collect(),
        OddsGoal::Kind(kind) => vec![kind],
    }
}

/// Tiles that complete a body; with none, tiles that pair with or sit within two of a hand tile.
fn continuing(counts: &[u8; 34], hand: &[TileId], melds: &[Meld]) -> Vec<TileKind> {
    let base = cond::body_count(hand, melds);
    let mut out = Vec::new();
    for k in 0..34u8 {
        if counts[k as usize] >= 4 {
            continue;
        }
        let mut with = hand.to_vec();
        with.push(TileId(k * 4 + counts[k as usize]));
        if cond::body_count(&with, melds) > base {
            out.push(TileKind(k));
        }
    }
    if !out.is_empty() {
        return out;
    }
    for k in 0..34u8 {
        let kind = TileKind(k);
        let near = (0..34u8).any(|h| {
            counts[h as usize] > 0
                && (h == k
                    || (kind.suit().is_some()
                        && kind.suit() == TileKind(h).suit()
                        && h.abs_diff(k) <= 2))
        });
        if near {
            out.push(kind);
        }
    }
    out
}

fn with_melds(hand: &[TileId], melds: &[Meld]) -> [u8; 34] {
    let mut all = hand.to_vec();
    for meld in melds {
        all.extend(meld.tiles().iter().copied());
    }
    cond::counts_of(&all)
}

/// A suit with six or more distinct numbers held (melds included).
pub(crate) fn ittsu_suit(hand: &[TileId], melds: &[Meld]) -> Option<usize> {
    let counts = with_melds(hand, melds);
    let mut best: Option<(usize, usize)> = None;
    for suit in 0..3usize {
        let held = (0..9).filter(|n| counts[suit * 9 + n] > 0).count();
        if held >= 6 && best.is_none_or(|(_, h)| held > h) {
            best = Some((suit, held));
        }
    }
    best.map(|(suit, _)| suit)
}

/// Numbers 1-9 of the best suit that are not held.
fn missing_ittsu(hand: &[TileId], melds: &[Meld]) -> Vec<TileKind> {
    let counts = with_melds(hand, melds);
    match ittsu_suit(hand, melds) {
        Some(suit) => (0..9)
            .filter(|n| counts[suit * 9 + n] == 0)
            .map(|n| TileKind((suit * 9 + n) as u8))
            .collect(),
        None => Vec::new(),
    }
}

/// The suit holding nine or more tiles, melds included (우이).
pub(crate) fn heavy_suit(hand: &[TileId], melds: &[Meld]) -> Option<Suit> {
    let counts = with_melds(hand, melds);
    [Suit::Man, Suit::Pin, Suit::Sou]
        .into_iter()
        .enumerate()
        .find(|(i, _)| {
            counts[i * 9..i * 9 + 9]
                .iter()
                .map(|&c| usize::from(c))
                .sum::<usize>()
                >= 9
        })
        .map(|(_, suit)| suit)
}

/// The suit holding the most tiles, when it holds at least `min` (melds included). Ties go to
/// the lower suit.
pub(crate) fn suit_with_at_least(hand: &[TileId], melds: &[Meld], min: usize) -> Option<Suit> {
    let counts = with_melds(hand, melds);
    let mut best: Option<(usize, usize)> = None;
    for suit in 0..3usize {
        let held: usize = counts[suit * 9..suit * 9 + 9]
            .iter()
            .map(|&c| usize::from(c))
            .sum();
        if held >= min && best.is_none_or(|(_, h)| held > h) {
            best = Some((suit, held));
        }
    }
    best.map(|(suit, _)| [Suit::Man, Suit::Pin, Suit::Sou][suit])
}
