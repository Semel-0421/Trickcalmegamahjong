//! 이드(재활) — the deal-in payment is collected, in ratio, on her next win.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static IDE_REHAB: &dyn Ability = &IdeRehab;

struct IdeRehab;

impl Ability for IdeRehab {
    fn name(&self) -> &'static str {
        "이젠 스스로 마주하겠어"
    }

    fn on_deal_in(&self, _ctx: &AbilityCtx) -> Vec<Effect> {
        vec![Effect::StorePayment]
    }
}
