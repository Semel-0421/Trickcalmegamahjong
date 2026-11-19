//! 아사나 — a menzen ron without riichi gains +2 han.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static ASANA: &dyn Ability = &Asana;

struct Asana;

impl Ability for Asana {
    fn name(&self) -> &'static str {
        "명상 시간"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        if !snap.tsumo && snap.menzen && !ctx.riichi[ctx.seat.0 as usize] {
            vec![Effect::AddHan(2)]
        } else {
            Vec::new()
        }
    }
}
