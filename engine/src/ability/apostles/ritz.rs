//! 리츠 — a ron from the leader gains +1 han per indicator dora and red five.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static RITZ: &dyn Ability = &Ritz;

struct Ritz;

impl Ability for Ritz {
    fn name(&self) -> &'static str {
        "벼리기"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        let n = snap.dora + snap.red;
        if !snap.tsumo && snap.payer_rank == 1 && n > 0 {
            vec![Effect::AddHan(n)]
        } else {
            Vec::new()
        }
    }
}
