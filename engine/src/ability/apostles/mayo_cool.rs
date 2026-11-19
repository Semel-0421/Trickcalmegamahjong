//! 마요(멋짐) — one boast per other ability use, max 5, cleared at round end.
//! A body-family win adds that many han and spends the stack.

use super::super::cond;
use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static MAYO_COOL: &dyn Ability = &MayoCool;

struct MayoCool;

impl Ability for MayoCool {
    fn name(&self) -> &'static str {
        "비장의 수단임."
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let body = ctx
            .snap
            .as_ref()
            .is_some_and(|snap| cond::has_body_yaku(&snap.yaku));
        if body && ctx.stacks > 0 {
            vec![Effect::ScoreStacks]
        } else {
            Vec::new()
        }
    }
}
