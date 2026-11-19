//! 카렌 — a deal-in while she is last pays half.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static KAREN: &dyn Ability = &Karen;

struct Karen;

impl Ability for Karen {
    fn name(&self) -> &'static str {
        "교주의 축복 - 카렌"
    }

    fn on_deal_in(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        if ctx.rank == 4 {
            vec![Effect::HalvePayment]
        } else {
            Vec::new()
        }
    }
}
