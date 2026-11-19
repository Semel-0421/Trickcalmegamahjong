//! 마에스트로 2호 — a wait of three or more kinds gains +2 han.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static MAESTRO: &dyn Ability = &Maestro;

struct Maestro;

impl Ability for Maestro {
    fn name(&self) -> &'static str {
        "사운더스 쇼크 웨이브"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        if snap.waits >= 3 {
            vec![Effect::AddHan(2)]
        } else {
            Vec::new()
        }
    }
}
