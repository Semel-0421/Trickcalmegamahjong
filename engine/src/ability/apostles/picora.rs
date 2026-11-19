//! 피코라 — a menzen tanyao win gains +2 han.

use super::super::cond;
use super::super::hooks::{Ability, AbilityCtx, Effect};
use crate::yaku::Yaku;

pub(super) static PICORA: &dyn Ability = &Picora;

struct Picora;

impl Ability for Picora {
    fn name(&self) -> &'static str {
        "너도 될 수 있다 패션피플"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        if snap.menzen && cond::has_yaku(&snap.yaku, Yaku::Tanyao) {
            vec![Effect::AddHan(2)]
        } else {
            Vec::new()
        }
    }
}
