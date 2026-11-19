//! Gabia — a one-suit deal-in (honors allowed) is reduced by 3 han.

use super::super::cond;
use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static GABIA: &dyn Ability = &Gabia;

struct Gabia;

impl Ability for Gabia {
    fn name(&self) -> &'static str {
        "지켜⋯줄⋯게⋯"
    }

    fn on_deal_in(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        if cond::one_suit(&ctx.hand, &ctx.melds) {
            vec![Effect::ReducePaymentHan(3)]
        } else {
            Vec::new()
        }
    }
}
