//! 에슈르 — +2 han for two triplets, +3 for three or more.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static ESHUR: &dyn Ability = &Eshur;

struct Eshur;

impl Ability for Eshur {
    fn name(&self) -> &'static str {
        "빵테오"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        let han = match snap.kotsu {
            2 => 2,
            3.. => 3,
            _ => 0,
        };
        if han == 0 {
            Vec::new()
        } else {
            vec![Effect::AddHan(han)]
        }
    }
}
