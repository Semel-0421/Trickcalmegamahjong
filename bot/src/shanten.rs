//! Shanten number and tile efficiency (ukeire).

use engine::hand::Counts;
use engine::tile::TileKind;
use std::cell::RefCell;
use std::collections::HashMap;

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

/// Per segment (one suit or the honors): for each pair flag and set count, the most taatsu.
type Seg = [[i8; 5]; 2];

thread_local! {
    static SEG_CACHE: RefCell<HashMap<(bool, u32), Seg>> = RefCell::new(HashMap::new());
}

/// Standard-hand shanten: split the hand into suits and honors, look up (and cache) each
/// segment's best set/taatsu/pair combinations and combine them.
fn standard(counts: &Counts, meld_count: usize) -> i8 {
    let mut dp: Seg = [[-1; 5]; 2];
    dp[0][meld_count.min(4)] = 0;
    for (range, suited) in [(0..9, true), (9..18, true), (18..27, true), (27..34, false)] {
        let seg = segment(&counts[range], suited);
        let mut next: Seg = [[-1; 5]; 2];
        for p1 in 0..2 {
            for s1 in 0..5 {
                let t1 = dp[p1][s1];
                if t1 < 0 {
                    continue;
                }
                for p2 in 0..2 - p1 {
                    for s2 in 0..5 {
                        let t2 = seg[p2][s2];
                        if t2 < 0 {
                            continue;
                        }
                        let cell = &mut next[p1 + p2][(s1 + s2).min(4)];
                        *cell = (*cell).max(t1 + t2);
                    }
                }
            }
        }
        dp = next;
    }
    let mut best = 8;
    for (p, row) in dp.iter().enumerate() {
        for (s, &t) in row.iter().enumerate() {
            if t >= 0 {
                best = best.min(8 - 2 * s as i8 - t.min(4 - s as i8) - p as i8);
            }
        }
    }
    best
}

fn segment(c: &[u8], suited: bool) -> Seg {
    let key = c.iter().fold(0u32, |k, &n| k * 8 + n.min(7) as u32);
    if let Some(seg) = SEG_CACHE.with(|m| m.borrow().get(&(suited, key)).copied()) {
        return seg;
    }
    let mut work = [0u8; 9];
    work[..c.len()].copy_from_slice(c);
    let mut out: Seg = [[-1; 5]; 2];
    seg_search(&mut work, c.len(), 0, 0, 0, false, suited, &mut out);
    SEG_CACHE.with(|m| m.borrow_mut().insert((suited, key), out));
    out
}

#[allow(clippy::too_many_arguments)]
fn seg_search(
    c: &mut [u8; 9],
    len: usize,
    mut i: usize,
    sets: usize,
    taatsu: i8,
    pair: bool,
    suited: bool,
    out: &mut Seg,
) {
    while i < len && c[i] == 0 {
        i += 1;
    }
    if i >= len {
        let cell = &mut out[pair as usize][sets.min(4)];
        *cell = (*cell).max(taatsu);
        return;
    }
    if c[i] >= 3 {
        c[i] -= 3;
        seg_search(c, len, i, sets + 1, taatsu, pair, suited, out);
        c[i] += 3;
    }
    if suited && i + 2 < len && c[i + 1] > 0 && c[i + 2] > 0 {
        c[i] -= 1;
        c[i + 1] -= 1;
        c[i + 2] -= 1;
        seg_search(c, len, i, sets + 1, taatsu, pair, suited, out);
        c[i] += 1;
        c[i + 1] += 1;
        c[i + 2] += 1;
    }
    if c[i] >= 2 {
        c[i] -= 2;
        if !pair {
            seg_search(c, len, i, sets, taatsu, true, suited, out);
        }
        seg_search(c, len, i, sets, taatsu + 1, pair, suited, out);
        c[i] += 2;
    }
    if suited && i + 1 < len && c[i + 1] > 0 {
        c[i] -= 1;
        c[i + 1] -= 1;
        seg_search(c, len, i, sets, taatsu + 1, pair, suited, out);
        c[i] += 1;
        c[i + 1] += 1;
    }
    if suited && i + 2 < len && c[i + 2] > 0 {
        c[i] -= 1;
        c[i + 2] -= 1;
        seg_search(c, len, i, sets, taatsu + 1, pair, suited, out);
        c[i] += 1;
        c[i + 2] += 1;
    }
    c[i] -= 1;
    seg_search(c, len, i, sets, taatsu, pair, suited, out);
    c[i] += 1;
}

/// Reference implementation over the whole hand, used to check the cached version.
#[cfg(test)]
fn standard_slow(counts: &Counts, meld_count: usize) -> i8 {
    let mut work = *counts;
    let mut best = 8;
    search(&mut work, 0, meld_count as i8, 0, false, &mut best);
    best
}

/// Depth-first split into sets, taatsu and a pair head; `best` is the lowest shanten seen.
#[cfg(test)]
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

/// The kind is held, or is a suited tile within two steps of a held one.
fn near(c: &Counts, k: usize) -> bool {
    if c[k] > 0 {
        return true;
    }
    if k >= 27 {
        return false;
    }
    let col = k % 9;
    let lo = k - col.min(2);
    let hi = k + (8 - col).min(2);
    (lo..=hi).any(|j| c[j] > 0)
}

/// Kinds that lower the shanten of a `13 - 3 * meld_count` tile hand, with the copies still
/// unseen (`4 - own - visible`). Kinds with no copy left are omitted.
pub fn ukeire(counts: &Counts, meld_count: usize, visible: &Counts) -> Vec<(TileKind, u8)> {
    let base = shanten(counts, meld_count);
    let mut work = *counts;
    let mut out = Vec::new();
    // A tile with no held neighbour cannot improve a standard hand; chiitoi and kokushi
    // are the exceptions, so keep every kind when either could be the best reading.
    let all = meld_count == 0
        && (kokushi(counts) <= base || counts.iter().filter(|&&n| n > 0).count() < 7);
    for k in 0..34usize {
        let left = 4i8 - counts[k] as i8 - visible[k] as i8;
        if left <= 0 || !(all || near(counts, k)) {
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
        fn cached_matches_reference(
            meld_count in 0usize..3,
            tiles in proptest::collection::vec(0u8..34, 14..=14),
        ) {
            let size = 14 - 3 * meld_count;
            let mut c = [0u8; 34];
            for &t in &tiles[..size] {
                c[t as usize] += 1;
            }
            prop_assume!(c.iter().all(|&x| x <= 4));
            prop_assert_eq!(standard(&c, meld_count), standard_slow(&c, meld_count));
        }

        #[test]
        fn cached_matches_reference_dense(
            meld_count in 0usize..3,
            tiles in proptest::collection::vec(prop_oneof![0u8..6, 9u8..13, 27u8..30], 14..=14),
        ) {
            let size = 14 - 3 * meld_count;
            let mut c = [0u8; 34];
            for &t in &tiles[..size] {
                c[t as usize] += 1;
            }
            prop_assume!(c.iter().all(|&x| x <= 4));
            prop_assert_eq!(standard(&c, meld_count), standard_slow(&c, meld_count));
        }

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
