//! 하이디 — tsumo when exactly one other wait tile is unseen gains +3 han.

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
        if snap.tsumo && snap.unseen_waits == 1 {
            vec![Effect::AddHan(3)]
        } else {
            Vec::new()
        }
    }
}
