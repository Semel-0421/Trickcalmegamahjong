//! Bigwood — a one-suit deal-in (honors allowed) is reduced by 1 han.

use super::super::cond;
use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static BIGWOOD: &dyn Ability = &Bigwood;

struct Bigwood;

impl Ability for Bigwood {
    fn name(&self) -> &'static str {
        "나를~ 바라 봐라~"
    }

    fn on_deal_in(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        if cond::one_suit(&ctx.hand, &ctx.melds) {
            vec![Effect::ReducePaymentHan(1)]
        } else {
            Vec::new()
        }
    }
}
