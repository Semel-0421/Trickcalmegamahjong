//! 림 — a ron gains +1 han per copy of the win tile already in the rivers, up to 3.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static LIM: &dyn Ability = &Lim;

struct Lim;

impl Ability for Lim {
    fn name(&self) -> &'static str {
        "그림 하베스트"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        let n = u32::from(snap.prior_win_copies);
        if !snap.tsumo && n > 0 {
            vec![Effect::AddHan(n.min(3))]
        } else {
            Vec::new()
        }
    }
}
