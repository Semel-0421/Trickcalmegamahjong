//! 머피 — a deal-in to an opponent in riichi, while she is not in riichi, pays 2 han less.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static MURPHY: &dyn Ability = &Murphy;

struct Murphy;

impl Ability for Murphy {
    fn name(&self) -> &'static str {
        "긴급 출동"
    }

    fn on_deal_in(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        match ctx.winner {
            Some(winner)
                if winner != ctx.seat
                    && ctx.riichi[winner.0 as usize]
                    && !ctx.riichi[ctx.seat.0 as usize] =>
            {
                vec![Effect::ReducePaymentHan(2)]
            }
            _ => Vec::new(),
        }
    }
}
