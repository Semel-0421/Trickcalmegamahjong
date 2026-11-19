//! Alette — every deal-in payment is reduced by 2 han.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static ALETTE: &dyn Ability = &Alette;

struct Alette;

impl Ability for Alette {
    fn name(&self) -> &'static str {
        "교주의 보호"
    }

    fn on_deal_in(&self, _ctx: &AbilityCtx) -> Vec<Effect> {
        vec![Effect::ReducePaymentHan(2)]
    }
}
