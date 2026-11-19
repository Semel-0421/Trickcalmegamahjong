//! 아이시아 — winning as dealer gains +1 han.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static AISHIA: &dyn Ability = &Aishia;

struct Aishia;

impl Ability for Aishia {
    fn name(&self) -> &'static str {
        "CEO의 비밀 병기"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(_snap) = &ctx.snap else {
            return Vec::new();
        };
        if ctx.seat == ctx.dealer {
            vec![Effect::AddHan(1)]
        } else {
            Vec::new()
        }
    }
}
