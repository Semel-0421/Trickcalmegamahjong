//! 레이지 — a ron that is not ryanmen gains +2 han.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static RAGE: &dyn Ability = &Rage;

struct Rage;

impl Ability for Rage {
    fn name(&self) -> &'static str {
        "교주의 천벌 - 레이지"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        if !snap.tsumo && snap.wait.is_some_and(|w| w != crate::fu::WaitKind::Ryanmen) {
            vec![Effect::AddHan(2)]
        } else {
            Vec::new()
        }
    }
}
