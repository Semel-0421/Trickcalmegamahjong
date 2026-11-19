//! 아르코 — an itsu ron against half the start score or less gains +2 han.

use super::super::cond;
use super::super::hooks::{Ability, AbilityCtx, Effect};
use crate::yaku::Yaku;

pub(super) static ARCO: &dyn Ability = &Arco;

struct Arco;

impl Ability for Arco {
    fn name(&self) -> &'static str {
        "퍼플 쇼츠"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        let itsu =
            cond::has_yaku(&snap.yaku, Yaku::Honitsu) || cond::has_yaku(&snap.yaku, Yaku::Chinitsu);
        let poor = snap.payer_score <= crate::rules::consts::START_SCORE / 2;
        if !snap.tsumo && itsu && poor {
            vec![Effect::AddHan(2)]
        } else {
            Vec::new()
        }
    }
}
