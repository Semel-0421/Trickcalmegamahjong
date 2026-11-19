//! 밍스 — a ron after three or more calls gains +2 han.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static MINGS: &dyn Ability = &Mings;

struct Mings;

impl Ability for Mings {
    fn name(&self) -> &'static str {
        "교주의 천벌 - 밍스"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        let calls = ctx.melds.iter().filter(|m| m.is_open()).count();
        if !snap.tsumo && calls >= 3 {
            vec![Effect::AddHan(2)]
        } else {
            Vec::new()
        }
    }
}
