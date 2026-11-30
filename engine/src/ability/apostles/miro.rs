//! 미로 — dealing in from tenpai pays half (one-suit condition dropped, balance 2026-11-30).

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static MIRO: &dyn Ability = &Miro;

struct Miro;

impl Ability for Miro {
    fn name(&self) -> &'static str {
        "수많은 시선"
    }

    fn on_deal_in(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        if ctx.tenpai {
            vec![Effect::HalvePayment]
        } else {
            Vec::new()
        }
    }
}
