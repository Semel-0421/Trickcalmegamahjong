//! 코미 — the third open call of the round grants +2 han on her wins this round.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static KOMI: &dyn Ability = &Komi;

struct Komi;

impl Ability for Komi {
    fn name(&self) -> &'static str {
        "엘프산 특제 사료"
    }

    fn on_call(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        if ctx.calls == 3 {
            vec![Effect::AddHan(2)]
        } else {
            Vec::new()
        }
    }
}
