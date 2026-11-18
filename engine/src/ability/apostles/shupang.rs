//! 슈팡 — on deal-in, two or more sequences in the closed hand reduce the payment by 2 han.

use super::super::hooks::{Ability, AbilityCtx, Effect};
use crate::tile::TileId;

pub(super) static SHUPANG: &dyn Ability = &Shupang;

struct Shupang;

impl Ability for Shupang {
    fn name(&self) -> &'static str {
        "슈팡 배송"
    }

    fn on_deal_in(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        if shuntsu_count(&counts_of(&ctx.hand)) >= 2 {
            vec![Effect::ReducePaymentHan(2)]
        } else {
            Vec::new()
        }
    }
}

fn counts_of(tiles: &[TileId]) -> [u8; 34] {
    let mut counts = [0u8; 34];
    for tile in tiles {
        counts[tile.kind().0 as usize] += 1;
    }
    counts
}

/// Most sequences that can be taken from the closed tiles. Tiles that can be read as
/// either triplets or sequences (111222333) count as sequences, because the condition
/// is "if sequences are present".
pub(super) fn shuntsu_count(counts: &[u8; 34]) -> usize {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hand::counts_from_notation;

    #[test]
    fn shuntsu_count_examples() {
        assert_eq!(shuntsu_count(&counts_from_notation("123m456m")), 2);
        assert_eq!(shuntsu_count(&counts_from_notation("147m258p369s")), 0);
        assert_eq!(shuntsu_count(&counts_from_notation("123123m")), 2);
        assert_eq!(shuntsu_count(&counts_from_notation("111222333m")), 3);
        assert_eq!(shuntsu_count(&counts_from_notation("123m")), 1);
    }
}
