//! Bana — one or more open melds reduce a deal-in payment by 2 han.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static BANA: &dyn Ability = &Bana;

struct Bana;

impl Ability for Bana {
    fn name(&self) -> &'static str {
        "모루 탕탕이"
    }

    fn on_deal_in(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let calls = ctx.melds.iter().filter(|m| m.is_open()).count();
        if calls >= 1 {
            vec![Effect::ReducePaymentHan(2)]
        } else {
            Vec::new()
        }
    }
}
