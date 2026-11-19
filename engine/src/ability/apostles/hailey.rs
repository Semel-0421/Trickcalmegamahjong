//! 헤일리 — menzen tsumo without riichi scores menzen tsumo as 4 han.

use super::super::cond;
use super::super::hooks::{Ability, AbilityCtx, Effect};
use crate::yaku::Yaku;

pub(super) static HAILEY: &dyn Ability = &Hailey;

struct Hailey;

impl Ability for Hailey {
    fn name(&self) -> &'static str {
        "플랜 B"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        let riichi = ctx.riichi[ctx.seat.0 as usize];
        if snap.tsumo && snap.menzen && !riichi && cond::has_yaku(&snap.yaku, Yaku::MenzenTsumo) {
            vec![Effect::ReplaceYakuHan(Yaku::MenzenTsumo, 4)]
        } else {
            Vec::new()
        }
    }
}
