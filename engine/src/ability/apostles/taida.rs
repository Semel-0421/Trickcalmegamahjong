//! 타이다 — a win with 12 or fewer live tiles left gains +2 han.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static TAIDA: &dyn Ability = &Taida;

struct Taida;

impl Ability for Taida {
    fn name(&self) -> &'static str {
        "교주의 천벌 - 타이다"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(_snap) = &ctx.snap else {
            return Vec::new();
        };
        if ctx.wall_remaining <= 12 {
            vec![Effect::AddHan(2)]
        } else {
            Vec::new()
        }
    }
}
