//! 파트라 — +2 when a ron comes from a riichi seat (+3 with a body-family yaku).

use super::super::cond;
use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static PATRA: &dyn Ability = &Patra;

struct Patra;

impl Ability for Patra {
    fn name(&self) -> &'static str {
        "교주의 천벌 - 파트라"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        if !snap.tsumo && snap.payer_riichi {
            let han = if cond::has_body_yaku(&snap.yaku) {
                3
            } else {
                2
            };
            vec![Effect::AddHan(han)]
        } else {
            Vec::new()
        }
    }
}
