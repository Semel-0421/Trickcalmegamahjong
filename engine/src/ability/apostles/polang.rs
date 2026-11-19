//! 폴랑 — ittsu wins gain +2 han.

use super::super::cond;
use super::super::hooks::{Ability, AbilityCtx, Effect};
use crate::yaku::Yaku;

pub(super) static POLANG: &dyn Ability = &Polang;

struct Polang;

impl Ability for Polang {
    fn name(&self) -> &'static str {
        "로얄 스트레이트"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        if cond::has_yaku(&snap.yaku, Yaku::Ittsu) {
            vec![Effect::AddHan(2)]
        } else {
            Vec::new()
        }
    }
}
