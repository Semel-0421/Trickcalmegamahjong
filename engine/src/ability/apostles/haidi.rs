//! 하이디 — tsumo with at most two wait tiles unseen gains +2 han (balance 2026-11-30).

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static HAIDI: &dyn Ability = &Haidi;

struct Haidi;

impl Ability for Haidi {
    fn name(&self) -> &'static str {
        "현장 중계 중!"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        if snap.tsumo && (1..=2).contains(&snap.unseen_waits) {
            vec![Effect::AddHan(2)]
        } else {
            Vec::new()
        }
    }
}
