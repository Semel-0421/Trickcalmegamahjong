//! 마요(멋짐) — one boast per other ability use, max 5, cleared at round end.
//! Any win adds that many han, at most 3 (balance 2026-11-30).

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static MAYO_COOL: &dyn Ability = &MayoCool;

struct MayoCool;

impl Ability for MayoCool {
    fn name(&self) -> &'static str {
        "비장의 수단임."
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        if ctx.snap.is_some() && ctx.stacks > 0 {
            vec![Effect::AddHan(u32::from(ctx.stacks.min(3)))]
        } else {
            Vec::new()
        }
    }
}
