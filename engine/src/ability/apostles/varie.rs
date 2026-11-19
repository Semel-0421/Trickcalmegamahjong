//! 바리에 — a menzen win that raises her rank gains 1 han. Judged before that han.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static VARIE: &dyn Ability = &Varie;

struct Varie;

impl Ability for Varie {
    fn name(&self) -> &'static str {
        "당일 반납해주세요오"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let menzen = ctx.snap.as_ref().is_some_and(|snap| snap.menzen);
        if menzen {
            vec![Effect::RankRiseHan(1)]
        } else {
            Vec::new()
        }
    }
}
