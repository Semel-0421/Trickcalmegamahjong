//! 마요 — a tsumo with three or more sequences makes one random payer pay an extra han.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static MAYO: &dyn Ability = &Mayo;

struct Mayo;

impl Ability for Mayo {
    fn name(&self) -> &'static str {
        "그 수집품 내꺼임."
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let ready = ctx
            .snap
            .as_ref()
            .is_some_and(|snap| snap.tsumo && snap.shuntsu >= 3);
        if ready {
            vec![Effect::PoisonHan]
        } else {
            Vec::new()
        }
    }
}
