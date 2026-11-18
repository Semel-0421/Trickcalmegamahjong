//! 칸나 — a riichi she declares is scored as 4 han, including a double riichi.

use super::super::hooks::{Ability, AbilityCtx, Effect};
use crate::yaku::Yaku;

pub(super) static KANNA: &dyn Ability = &Kanna;

struct Kanna;

impl Ability for Kanna {
    fn name(&self) -> &'static str {
        "양자폭탄"
    }

    fn on_riichi(&self, _ctx: &AbilityCtx) -> Vec<Effect> {
        vec![
            Effect::ReplaceYakuHan(Yaku::Riichi, 4),
            Effect::ReplaceYakuHan(Yaku::DoubleRiichi, 4),
        ]
    }
}
