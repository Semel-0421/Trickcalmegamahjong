//! 실피르 — 3rd or 4th place gains +1 han per indicator dora and red five.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static SYLPH: &dyn Ability = &Sylph;

struct Sylph;

impl Ability for Sylph {
    fn name(&self) -> &'static str {
        "킹갓zi존실피르 어택"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        let n = snap.dora + snap.red;
        if ctx.rank >= 3 && n > 0 {
            vec![Effect::AddHan(n)]
        } else {
            Vec::new()
        }
    }
}
