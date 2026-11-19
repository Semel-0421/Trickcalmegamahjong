//! Orr — a deal-in while she is in riichi is reduced by 2 han.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static ORR: &dyn Ability = &Orr;

struct Orr;

impl Ability for Orr {
    fn name(&self) -> &'static str {
        "휴대용 돔 전개기"
    }

    fn on_deal_in(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        if ctx.riichi[ctx.seat.0 as usize] {
            vec![Effect::ReducePaymentHan(2)]
        } else {
            Vec::new()
        }
    }
}
