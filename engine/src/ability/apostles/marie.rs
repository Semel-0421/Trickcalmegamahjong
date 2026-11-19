//! 마리 — each of her kans this round adds +1 han to her wins.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static MARIE: &dyn Ability = &Marie;

struct Marie;

impl Ability for Marie {
    fn name(&self) -> &'static str {
        "발파 합니다!"
    }

    fn on_call(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        if ctx.call.is_some_and(super::super::hooks::CallKind::is_kan) {
            vec![Effect::AddHan(1)]
        } else {
            Vec::new()
        }
    }
}
