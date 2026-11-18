//! Trickcal original yaku (01 section 3).

use super::{Analysis, Yaku};
use crate::hand::Shape;

pub(super) fn detect(an: &Analysis, out: &mut Vec<Yaku>) {
    if let Shape::Chiitoi { pairs } = an.shape {
        let mut nums: Vec<u8> = pairs.iter().filter_map(|k| k.number()).collect();
        nums.sort_unstable();
        if nums == [1, 2, 3, 4, 5, 6, 7] {
            out.push(Yaku::SevenSisters);
        }
    }
    let Some(pair) = an.pair() else { return };
    if an.groups.len() != 4 {
        return;
    }
    let shuntsu: Vec<u8> = an.shuntsu().map(|g| g.kind.0).collect();
    let koutsu: Vec<u8> = an.koutsu().map(|g| g.kind.0).collect();
    // sou 123 456 789 + hatsu koutsu + sou pair
    if (18..27).contains(&pair.0)
        && koutsu == [32]
        && [18u8, 21, 24].iter().all(|l| shuntsu.contains(l))
    {
        out.push(Yaku::WorldTreeEldr);
    }
    // four pin koutsu + pin pair
    if koutsu.len() == 4 && (9..18).contains(&pair.0) && koutsu.iter().all(|k| (9..18).contains(k))
    {
        out.push(Yaku::Bolttagu);
    }
    // one koutsu each of honor, man, pin, sou + honor pair
    if koutsu.len() == 4 && pair.is_honor() {
        let count = |lo: u8, hi: u8| koutsu.iter().filter(|&&k| (lo..hi).contains(&k)).count();
        if count(27, 34) == 1 && count(0, 9) == 1 && count(9, 18) == 1 && count(18, 27) == 1 {
            out.push(Yaku::CultLeaderAdvent);
        }
    }
}
