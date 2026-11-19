//! 리코타 — +2 when a body-family yaku wins and the dearest payer outscores her.

use super::super::cond;
use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static RICOTTA: &dyn Ability = &Ricotta;

struct Ricotta;

impl Ability for Ricotta {
    fn name(&self) -> &'static str {
        "준비만전"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        let other = if snap.tsumo {
            snap.best_payer_score
        } else {
            snap.payer_score
        };
        let mine = ctx.scores[ctx.seat.0 as usize];
        if cond::has_body_yaku(&snap.yaku) && other > mine {
            vec![Effect::AddHan(2)]
        } else {
            Vec::new()
        }
    }
}
