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
    super::super::cond::closed_shuntsu(counts)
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
