//! 레비 — a menzen win within her first nine draws gains +2 han (balance 2026-12-01).

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static REBI: &dyn Ability = &Rebi;

struct Rebi;

impl Ability for Rebi {
    fn name(&self) -> &'static str {
        "레비드 더 레드"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        if snap.menzen && ctx.draws <= 9 {
            vec![Effect::AddHan(2)]
        } else {
            Vec::new()
        }
    }
}
