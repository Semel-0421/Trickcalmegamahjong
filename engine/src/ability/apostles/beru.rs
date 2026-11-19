//! 베루 — a ron with 12 or more tiles still in her river gains +2 han.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static BERU: &dyn Ability = &Beru;

struct Beru;

impl Ability for Beru {
    fn name(&self) -> &'static str {
        "교주의 천벌 - 베루"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        if !snap.tsumo && ctx.river.len() >= 12 {
            vec![Effect::AddHan(2)]
        } else {
            Vec::new()
        }
    }
}
