//! Amelia — a ron gains +1 han; chankan is scored as 4 han instead (balance 2026-11-30).

use super::super::hooks::{Ability, AbilityCtx, Effect};
use crate::yaku::Yaku;

pub(super) static AMELIA: &dyn Ability = &Amelia;

struct Amelia;

impl Ability for Amelia {
    fn name(&self) -> &'static str {
        "초전도 레이저 캐논"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        if snap.yaku.iter().any(|(y, _)| *y == Yaku::Chankan) {
            vec![Effect::ReplaceYakuHan(Yaku::Chankan, 4)]
        } else if !snap.tsumo {
            vec![Effect::AddHan(1)]
        } else {
            Vec::new()
        }
    }
}
