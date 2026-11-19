//! 블랑셰 — chinitsu wins gain +3 han.

use super::super::cond;
use super::super::hooks::{Ability, AbilityCtx, Effect};
use crate::yaku::Yaku;

pub(super) static BLANCHE: &dyn Ability = &Blanche;

struct Blanche;

impl Ability for Blanche {
    fn name(&self) -> &'static str {
        "파랑새 정원"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        if cond::has_yaku(&snap.yaku, Yaku::Chinitsu) {
            vec![Effect::AddHan(3)]
        } else {
            Vec::new()
        }
    }
}
