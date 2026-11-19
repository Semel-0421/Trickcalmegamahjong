//! Dudu — a deal-in with a dora tile in hand is reduced by 1 han.

use super::super::cond;
use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static DUDU: &dyn Ability = &Dudu;

struct Dudu;

impl Ability for Dudu {
    fn name(&self) -> &'static str {
        "놀아두!!"
    }

    fn on_deal_in(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let mut tiles = ctx.hand.clone();
        for meld in &ctx.melds {
            tiles.extend(meld.tiles().iter().copied());
        }
        if cond::hand_dora(&tiles, &ctx.dora_kinds) > 0 {
            vec![Effect::ReducePaymentHan(1)]
        } else {
            Vec::new()
        }
    }
}
