//! Beni — two or more open calls reduce a deal-in payment by 2 han.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static BENI: &dyn Ability = &Beni;

struct Beni;

impl Ability for Beni {
    fn name(&self) -> &'static str {
        "베니는 너희를 베어"
    }

    fn on_deal_in(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let calls = ctx.melds.iter().filter(|m| m.is_open()).count();
        if calls >= 2 {
            vec![Effect::ReducePaymentHan(2)]
        } else {
            Vec::new()
        }
    }
}
