//! Gabia — a deal-in with 8+ tiles of one suit is reduced by 2 han (balance 2026-11-30).

use super::super::cond;
use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static GABIA: &dyn Ability = &Gabia;

struct Gabia;

impl Ability for Gabia {
    fn name(&self) -> &'static str {
        "지켜⋯줄⋯게⋯"
    }

    fn on_deal_in(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        if cond::max_suit_count(&ctx.hand, &ctx.melds) >= 8 {
            vec![Effect::ReducePaymentHan(2)]
        } else {
            Vec::new()
        }
    }
}
