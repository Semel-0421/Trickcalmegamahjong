//! 유미미 — after calling, a ron from toimen gains +2 han.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static YUMIMI: &dyn Ability = &Yumimi;

struct Yumimi;

impl Ability for Yumimi {
    fn name(&self) -> &'static str {
        "교주의 천벌 - 유미미"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        let called = ctx.melds.iter().any(|m| m.is_open());
        let toimen = snap.payer.is_some_and(|p| ctx.seat.relative(p) == 2);
        if !snap.tsumo && called && toimen {
            vec![Effect::AddHan(2)]
        } else {
            Vec::new()
        }
    }
}
