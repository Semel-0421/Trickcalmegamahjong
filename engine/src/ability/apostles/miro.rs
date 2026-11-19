//! 미로 — dealing in from a one-suit tenpai pays half.

use super::super::cond;
use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static MIRO: &dyn Ability = &Miro;

struct Miro;

impl Ability for Miro {
    fn name(&self) -> &'static str {
        "수많은 시선"
    }

    fn on_deal_in(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        if ctx.tenpai && cond::one_suit(&ctx.hand, &ctx.melds) {
            vec![Effect::HalvePayment]
        } else {
            Vec::new()
        }
    }
}
