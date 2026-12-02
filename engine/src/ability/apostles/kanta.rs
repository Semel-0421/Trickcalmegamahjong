//! 칸타 — sanshoku doujun or ittsu wins gain +3 han.

use super::super::cond;
use super::super::hooks::{Ability, AbilityCtx, Effect};
use crate::yaku::Yaku;

pub(super) static KANTA: &dyn Ability = &Kanta;

struct Kanta;

impl Ability for Kanta {
    fn name(&self) -> &'static str {
        "탑스핀 크래쉬"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        if cond::has_yaku(&snap.yaku, Yaku::SanshokuDoujun)
            || cond::has_yaku(&snap.yaku, Yaku::Ittsu)
        {
            vec![Effect::AddHan(3)]
        } else {
            Vec::new()
        }
    }
}
