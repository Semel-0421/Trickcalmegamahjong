//! Rone — a deal-in from a hand that was not tenpai is reduced by 2 han.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static RONE: &dyn Ability = &Rone;

struct Rone;

impl Ability for Rone {
    fn name(&self) -> &'static str {
        "항복! 항복이에오⋯"
    }

    fn on_deal_in(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        if ctx.tenpai {
            Vec::new()
        } else {
            vec![Effect::ReducePaymentHan(2)]
        }
    }
}
