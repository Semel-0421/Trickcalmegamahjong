//! Shared ability conditions (M7 A1, A2, A10, A11, A12).

use crate::hand::{self, Meld};
use crate::tile::{Seat, Suit, TileId, TileKind};
use crate::yaku::Yaku;

/// Position of `seat` counting on from the first dealer (0 = the first dealer itself).
fn from_first_dealer(seat: usize, first_dealer: Seat) -> usize {
    (seat + 4 - usize::from(first_dealer.0)) % 4
}

/// Ranks 1..=4. A tied score goes to the seat closer to the first dealer (counting on from
/// `first_dealer`), the same rule as the final ranking.
pub fn ranks(scores: [i128; 4], first_dealer: Seat) -> [u8; 4] {
    let mut order = [0usize, 1, 2, 3];
    order.sort_by_key(|&i| {
        (
            std::cmp::Reverse(scores[i]),
            from_first_dealer(i, first_dealer),
        )
    });
    let mut out = [0u8; 4];
    for (rank, seat) in order.iter().enumerate() {
        out[*seat] = rank as u8 + 1;
    }
    out
}

/// Seat in first place under [`ranks`].
pub fn leader(scores: [i128; 4], first_dealer: Seat) -> Seat {
    let order = ranks(scores, first_dealer);
    Seat(order.iter().position(|&r| r == 1).unwrap_or(0) as u8)
}

/// Highest-scoring payer other than `winner`. A tie goes to the seat closer to the first dealer.
pub fn best_payer(scores: [i128; 4], winner: Seat, first_dealer: Seat) -> (Seat, i128) {
    let mut best: Option<(usize, i128)> = None;
    for (i, &score) in scores.iter().enumerate() {
        if i == winner.0 as usize {
            continue;
        }
        let take = match best {
            None => true,
            Some((bi, bs)) => {
                score > bs
                    || (score == bs
                        && from_first_dealer(i, first_dealer) < from_first_dealer(bi, first_dealer))
            }
        };
        if take {
            best = Some((i, score));
        }
    }
    let (i, score) = best.unwrap_or((0, 0));
    (Seat(i as u8), score)
}

/// Own draws after the activation draw. The activation draw itself is not counted (A2).
pub fn own_draws_since(now: u8, at_activation: u8) -> u8 {
    now.saturating_sub(at_activation)
}

/// A10: 핑후·이페코·량페코·삼색동순·일기통관·삼색동각·대대화·삼암각·삼깡쯔·찬타·준찬타.
pub fn is_body_yaku(yaku: Yaku) -> bool {
    matches!(
        yaku,
        Yaku::Pinfu
            | Yaku::Iipeikou
            | Yaku::Ryanpeikou
            | Yaku::SanshokuDoujun
            | Yaku::Ittsu
            | Yaku::SanshokuDoukou
            | Yaku::Toitoi
            | Yaku::Sanankou
            | Yaku::Sankantsu
            | Yaku::Chanta
            | Yaku::Junchan
    )
}

pub fn has_body_yaku(yaku: &[(Yaku, u32)]) -> bool {
    yaku.iter().any(|(y, _)| is_body_yaku(*y))
}

/// Kotsu yaku inside the A10 list: 삼색동각·대대화·삼암각·삼깡쯔.
/// Chanta, junchan and the sequence yaku are not included. Yakuman are not included.
pub fn is_kotsu_yaku(yaku: Yaku) -> bool {
    matches!(
        yaku,
        Yaku::SanshokuDoukou | Yaku::Toitoi | Yaku::Sanankou | Yaku::Sankantsu
    )
}

pub fn has_kotsu_yaku(yaku: &[(Yaku, u32)]) -> bool {
    yaku.iter().any(|(y, _)| is_kotsu_yaku(*y))
}

/// Yaku whose han drops when the hand is open (쿠이사가리).
pub fn closed_han(yaku: Yaku) -> Option<u32> {
    match yaku {
        Yaku::SanshokuDoujun | Yaku::Ittsu | Yaku::Chanta => Some(2),
        Yaku::Honitsu | Yaku::Junchan => Some(3),
        Yaku::Chinitsu => Some(6),
        Yaku::CultLeaderAdvent => Some(6),
        _ => None,
    }
}

pub fn counts_of(tiles: &[TileId]) -> [u8; 34] {
    let mut counts = [0u8; 34];
    for tile in tiles {
        counts[tile.kind().0 as usize] += 1;
    }
    counts
}

/// Most sequences in the closed tiles. A tile that can be a sequence is counted as one (A11).
pub fn closed_shuntsu(counts: &[u8; 34]) -> usize {
    let mut total = 0;
    for suit in 0..3 {
        total += max_runs(&counts[suit * 9..suit * 9 + 9]);
    }
    total
}

fn max_runs(suit: &[u8]) -> usize {
    fn rec(c: &mut [u8; 9], i: usize) -> usize {
        if i >= 7 {
            return 0;
        }
        let cap = c[i].min(c[i + 1]).min(c[i + 2]);
        let mut best = 0;
        for k in 0..=cap {
            c[i] -= k;
            c[i + 1] -= k;
            c[i + 2] -= k;
            best = best.max(k as usize + rec(c, i + 1));
            c[i] += k;
            c[i + 1] += k;
            c[i + 2] += k;
        }
        best
    }
    let mut c = [0u8; 9];
    c.copy_from_slice(suit);
    rec(&mut c, 0)
}

/// Complete bodies (sequences, triplets, quads), open melds included (A11).
pub fn body_count(hand: &[TileId], melds: &[Meld]) -> usize {
    melds.len() + closed_bodies(&counts_of(hand))
}

fn closed_bodies(counts: &[u8; 34]) -> usize {
    fn rec(c: &mut [u8; 34], i: usize) -> usize {
        let Some(i) = (i..34).find(|&i| c[i] > 0) else {
            return 0;
        };
        let mut best = 0;
        if c[i] >= 3 {
            c[i] -= 3;
            best = best.max(1 + rec(c, i));
            c[i] += 3;
        }
        if i < 27 && i % 9 <= 6 && c[i + 1] > 0 && c[i + 2] > 0 {
            c[i] -= 1;
            c[i + 1] -= 1;
            c[i + 2] -= 1;
            best = best.max(1 + rec(c, i));
            c[i] += 1;
            c[i + 1] += 1;
            c[i + 2] += 1;
        }
        let n = c[i];
        c[i] = 0;
        best = best.max(rec(c, i + 1));
        c[i] = n;
        best
    }
    let mut c = *counts;
    rec(&mut c, 0)
}

/// Triplets and quads in the closed hand plus open pons and kans (A11).
pub fn kotsu_total(hand: &[TileId], melds: &[Meld]) -> usize {
    let closed = counts_of(hand).iter().filter(|&&c| c >= 3).count();
    let open = melds
        .iter()
        .filter(|m| {
            matches!(
                m,
                Meld::Pon { .. } | Meld::Daiminkan { .. } | Meld::Kakan { .. } | Meld::Ankan { .. }
            )
        })
        .count();
    closed + open
}

/// Sequences in the closed hand plus open chis (A11).
pub fn shuntsu_total(hand: &[TileId], melds: &[Meld]) -> usize {
    closed_shuntsu(&counts_of(hand))
        + melds
            .iter()
            .filter(|m| matches!(m, Meld::Chi { .. }))
            .count()
}

/// Indicator dora plus red fives. Ura and ability dora are not included (A12).
pub fn hand_dora(tiles: &[TileId], dora: &[TileKind]) -> u32 {
    let indicator = tiles.iter().filter(|t| dora.contains(&t.kind())).count() as u32;
    let red = tiles.iter().filter(|t| t.is_red()).count() as u32;
    indicator + red
}

/// One suited suit, honors allowed. Honors alone are not one suit.
pub fn one_suit(hand: &[TileId], melds: &[Meld]) -> bool {
    let mut tiles: Vec<TileId> = hand.to_vec();
    for meld in melds {
        tiles.extend(meld.tiles().iter().copied());
    }
    only_suit(&tiles).is_some()
}

/// Tiles of the most common suit in the hand and melds (honors not counted).
pub fn max_suit_count(hand: &[TileId], melds: &[Meld]) -> usize {
    let mut n = [0usize; 3];
    let all = hand
        .iter()
        .copied()
        .chain(melds.iter().flat_map(|m| m.tiles().to_vec()));
    for tile in all {
        if let Some(suit) = tile.kind().suit() {
            n[suit as usize] += 1;
        }
    }
    n.into_iter().max().unwrap_or(0)
}

/// The single suited suit among these tiles, if there is exactly one.
pub fn only_suit(tiles: &[TileId]) -> Option<Suit> {
    let mut suit = None;
    for tile in tiles {
        if let Some(next) = tile.kind().suit() {
            match suit {
                None => suit = Some(next),
                Some(prev) if prev != next => return None,
                _ => {}
            }
        }
    }
    suit
}

pub fn has_yaku(yaku: &[(Yaku, u32)], want: Yaku) -> bool {
    yaku.iter().any(|(y, _)| *y == want)
}

/// `wait` is a suji of `discarded` (same suit, three away).
pub fn is_suji(wait: TileKind, discarded: TileKind) -> bool {
    let (Some(ws), Some(ds)) = (wait.suit(), discarded.suit()) else {
        return false;
    };
    if ws != ds {
        return false;
    }
    let w = wait.number().unwrap_or(0);
    let d = discarded.number().unwrap_or(0);
    w + 3 == d || d + 3 == w
}

/// Menzen, and the closed hand is tenpai or one discard from tenpai.
/// A 14-tile turn is tenpai when some discard leaves a tenpai hand.
pub fn menzen_can_discard_tenpai(hand: &[TileId], melds: &[Meld]) -> bool {
    if melds.iter().any(|m| m.is_open()) {
        return false;
    }
    can_discard_tenpai(hand, melds)
}

/// Same, open hands allowed: tenpai now (13 tiles) or after some discard (14 tiles).
pub fn can_discard_tenpai(hand: &[TileId], melds: &[Meld]) -> bool {
    let closed = 13usize.saturating_sub(melds.len() * 3);
    if hand.len() == closed {
        return tenpai_counts(&counts_of(hand), melds);
    }
    if hand.len() != closed + 1 {
        return false;
    }
    let mut counts = counts_of(hand);
    for kind in 0..34 {
        if counts[kind] == 0 {
            continue;
        }
        counts[kind] -= 1;
        if tenpai_counts(&counts, melds) {
            return true;
        }
        counts[kind] += 1;
    }
    false
}

fn tenpai_counts(counts: &[u8; 34], melds: &[Meld]) -> bool {
    let waits = hand::waits(counts, melds.len());
    !waits.is_empty() && !hand::is_pure_karaten(counts, melds, &waits)
}

/// 2, 4 or 8 pin, or a wind. Dragons are not winds.
pub fn inkl_kind(kind: TileKind) -> bool {
    if (27..31).contains(&kind.0) {
        return true;
    }
    kind.suit() == Some(Suit::Pin) && matches!(kind.number(), Some(2 | 4 | 8))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hand::counts_from_notation;
    use crate::tile::TileId;

    fn ids(notation: &str) -> Vec<TileId> {
        let c = counts_from_notation(notation);
        let mut out = Vec::new();
        for (k, &n) in c.iter().enumerate() {
            for i in 0..n {
                out.push(TileId(k as u8 * 4 + 1 + i));
            }
        }
        out
    }

    #[test]
    fn rank_tie_goes_to_the_lower_seat() {
        // Equal pairs: seat 0 beats seat 1, seat 2 beats seat 3.
        assert_eq!(ranks([10, 10, 5, 5], Seat(0)), [1, 2, 3, 4]);
        assert_eq!(ranks([5, 5, 10, 10], Seat(0)), [3, 4, 1, 2]);
        assert_eq!(leader([5, 9, 9, 1], Seat(0)), Seat(1));
        assert_eq!(leader([7, 7, 7, 7], Seat(0)), Seat(0));
    }

    #[test]
    fn ties_count_on_from_the_first_dealer() {
        // First dealer seat 2: order 2, 3, 0, 1.
        assert_eq!(ranks([10, 10, 5, 5], Seat(2)), [1, 2, 3, 4]);
        assert_eq!(ranks([7, 7, 7, 7], Seat(2)), [3, 4, 1, 2]);
        assert_eq!(leader([7, 7, 7, 7], Seat(2)), Seat(2));
        assert_eq!(leader([5, 9, 1, 9], Seat(2)), Seat(3));
        // Seat 3 comes before seat 1 when counting from seat 2.
        assert_eq!(best_payer([1, 5, 3, 5], Seat(0), Seat(2)), (Seat(3), 5));
        assert_eq!(best_payer([9, 4, 4, 4], Seat(0), Seat(2)), (Seat(2), 4));
    }

    #[test]
    fn best_payer_tie_goes_to_the_lower_seat() {
        assert_eq!(best_payer([1, 5, 5, 3], Seat(0), Seat(0)), (Seat(1), 5));
        assert_eq!(best_payer([9, 4, 4, 4], Seat(0), Seat(0)), (Seat(1), 4));
    }

    #[test]
    fn own_draw_count_skips_the_activation_draw() {
        assert_eq!(own_draws_since(3, 3), 0);
        assert_eq!(own_draws_since(6, 3), 3);
        assert_eq!(own_draws_since(1, 1), 0);
    }

    #[test]
    fn body_yaku_family_is_the_a10_list() {
        for y in [
            Yaku::Pinfu,
            Yaku::Iipeikou,
            Yaku::Ryanpeikou,
            Yaku::SanshokuDoujun,
            Yaku::Ittsu,
            Yaku::SanshokuDoukou,
            Yaku::Toitoi,
            Yaku::Sanankou,
            Yaku::Sankantsu,
            Yaku::Chanta,
            Yaku::Junchan,
        ] {
            assert!(is_body_yaku(y), "{y:?}");
        }
        for y in [
            Yaku::Tanyao,
            Yaku::Haku,
            Yaku::Riichi,
            Yaku::Honitsu,
            Yaku::Chinitsu,
        ] {
            assert!(!is_body_yaku(y), "{y:?}");
        }
    }

    #[test]
    fn bodies_count_open_melds_and_closed_sets() {
        let chi = Meld::Chi {
            tiles: [TileId(36), TileId(41), TileId(45)],
            called: TileId(41),
            from: Seat(0),
        };
        assert_eq!(body_count(&ids("147m258p369s1234z"), &[]), 0);
        assert_eq!(body_count(&ids("123m456m147p258s3z"), &[]), 2);
        assert_eq!(body_count(&ids("147m258p369s1z"), &[chi]), 1);
        assert_eq!(shuntsu_total(&ids("123m"), &[chi]), 2);
        assert_eq!(closed_shuntsu(&counts_from_notation("111222333m")), 3);
    }

    #[test]
    fn hand_dora_counts_indicators_and_reds_only() {
        let tiles = vec![TileId(0), TileId(16), TileId(4)];
        // kind 0 and kind 1. Tile 16 is the red five of man (kind 4).
        assert!(TileId(16).is_red());
        let dora = [TileKind(0)];
        // kind 0 once, red once. The red five is not kind 0.
        assert_eq!(hand_dora(&tiles, &dora), 2);
        assert_eq!(hand_dora(&tiles, &[]), 1);
    }
}
