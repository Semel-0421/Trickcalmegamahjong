//! Shanten number and tile efficiency (ukeire).

use engine::hand::Counts;
use engine::tile::TileKind;

/// Shanten of a hand: min of standard, chiitoi and kokushi (the last two only without melds).
/// Complete is -1, tenpai 0. `counts` is the closed part.
pub fn shanten(counts: &Counts, meld_count: usize) -> i8 {
    let mut best = standard(counts, meld_count);
    if meld_count == 0 {
        best = best.min(chiitoi(counts)).min(kokushi(counts));
    }
    best
}

fn chiitoi(c: &Counts) -> i8 {
    let pairs = c.iter().filter(|&&n| n >= 2).count() as i8;
    let kinds = c.iter().filter(|&&n| n >= 1).count() as i8;
    6 - pairs + (7 - kinds).max(0)
}

fn kokushi(c: &Counts) -> i8 {
    let mut kinds = 0i8;
    let mut pair = false;
    for k in (0..34u8).filter(|&k| TileKind(k).is_yaochu()) {
        let n = c[k as usize];
        kinds += (n >= 1) as i8;
        pair |= n >= 2;
    }
    13 - kinds - pair as i8
}

fn standard(counts: &Counts, meld_count: usize) -> i8 {
    let mut work = *counts;
    let mut best = 8;
    search(&mut work, 0, meld_count as i8, 0, false, &mut best);
    best
}

/// Depth-first split into sets, taatsu and a pair head; `best` is the lowest shanten seen.
fn search(c: &mut Counts, mut i: usize, sets: i8, taatsu: i8, pair: bool, best: &mut i8) {
    while i < 34 && c[i] == 0 {
        i += 1;
    }
    if i >= 34 {
        let t = taatsu.min(4 - sets);
        *best = (*best).min(8 - 2 * sets - t - pair as i8);
        return;
    }
    let suited = i < 27;
    let col = i % 9;
    if c[i] >= 3 {
        c[i] -= 3;
        search(c, i, sets + 1, taatsu, pair, best);
        c[i] += 3;
    }
    if suited && col <= 6 && c[i + 1] > 0 && c[i + 2] > 0 {
        c[i] -= 1;
        c[i + 1] -= 1;
        c[i + 2] -= 1;
        search(c, i, sets + 1, taatsu, pair, best);
        c[i] += 1;
        c[i + 1] += 1;
        c[i + 2] += 1;
    }
    if c[i] >= 2 {
        c[i] -= 2;
        if !pair {
            search(c, i, sets, taatsu, true, best);
        }
        search(c, i, sets, taatsu + 1, pair, best);
        c[i] += 2;
    }
    if suited && col <= 7 && c[i + 1] > 0 {
        c[i] -= 1;
        c[i + 1] -= 1;
        search(c, i, sets, taatsu + 1, pair, best);
        c[i] += 1;
        c[i + 1] += 1;
    }
    if suited && col <= 6 && c[i + 2] > 0 {
        c[i] -= 1;
        c[i + 2] -= 1;
        search(c, i, sets, taatsu + 1, pair, best);
        c[i] += 1;
        c[i + 2] += 1;
    }
    // leave one tile of this kind as an isolated tile
    c[i] -= 1;
    search(c, i, sets, taatsu, pair, best);
    c[i] += 1;
}

/// Kinds that lower the shanten of a `13 - 3 * meld_count` tile hand, with the copies still
/// unseen (`4 - own - visible`). Kinds with no copy left are omitted.
pub fn ukeire(counts: &Counts, meld_count: usize, visible: &Counts) -> Vec<(TileKind, u8)> {
    let base = shanten(counts, meld_count);
    let mut work = *counts;
    let mut out = Vec::new();
    for k in 0..34usize {
        let left = 4i8 - counts[k] as i8 - visible[k] as i8;
        if left <= 0 {
            continue;
        }
        work[k] += 1;
        if shanten(&work, meld_count) < base {
            out.push((TileKind(k as u8), left as u8));
        }
        work[k] -= 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine::hand::{counts_from_notation as n, waits};
    use proptest::prelude::*;

    #[test]
    fn known_shanten() {
        assert_eq!(shanten(&n("123456789m1234p"), 0), 0);
        assert_eq!(shanten(&n("123456789m123p44s"), 0), -1);
        assert_eq!(shanten(&n("19m19p19s1234567z"), 0), 0);
        assert_eq!(shanten(&n("19m19p19s123456z1m"), 0), 0);
        assert_eq!(shanten(&n("1122m3344p5566s7z"), 0), 0);
        assert_eq!(shanten(&n("147m258p369s1234z"), 0), 6);
        assert_eq!(shanten(&n("123m456p789s2z"), 1), 0);
    }

    #[test]
    fn melds_disable_chiitoi_and_kokushi() {
        // six pairs plus one tile is chiitoi-tenpai only without melds
        assert_eq!(shanten(&n("1122m3344p5566s7z"), 0), 0);
        assert!(shanten(&n("1122m3344p55s"), 1) > 0);
    }

    #[test]
    fn ukeire_counts_unseen_copies() {
        // 23m is the open ryanmen; everything else is complete.
        let hand = n("23m456p789p123s44z");
        let visible = n("111m");
        assert_eq!(
            ukeire(&hand, 0, &visible),
            vec![(TileKind(0), 1), (TileKind(3), 4)]
        );
    }

    proptest! {
        #[test]
        fn tenpai_iff_has_waits(
            meld_count in 0usize..3,
            tiles in proptest::collection::vec(prop_oneof![0u8..6, 9u8..13, 27u8..30], 13..=13),
        ) {
            let size = 13 - 3 * meld_count;
            let mut c = [0u8; 34];
            for &t in &tiles[..size] {
                c[t as usize] += 1;
            }
            prop_assume!(c.iter().all(|&x| x <= 4));
            prop_assert_eq!(shanten(&c, meld_count) == 0, !waits(&c, meld_count).is_empty());
        }
    }
}
