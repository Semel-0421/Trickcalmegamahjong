//! Bigwood — a deal-in with 8+ tiles of the same suit is reduced by 1 han.

use super::super::cond;
use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static BIGWOOD: &dyn Ability = &Bigwood;

struct Bigwood;

impl Ability for Bigwood {
    fn name(&self) -> &'static str {
        "나를~ 바라 봐라~"
    }

    fn on_deal_in(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        if cond::max_suit_count(&ctx.hand, &ctx.melds) >= 8 {
            vec![Effect::ReducePaymentHan(1)]
        } else {
            Vec::new()
        }
    }
}
