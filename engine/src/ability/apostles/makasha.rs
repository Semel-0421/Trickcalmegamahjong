//! 마카샤 — six of her own draws after the opening draw, still menzen, gains +2 han.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static MAKASHA: &dyn Ability = &Makasha;

struct Makasha;

impl Ability for Makasha {
    fn name(&self) -> &'static str {
        "마녀의 움직이는 집"
    }

    fn on_hand_start(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        if ctx.draws != 1 || ctx.rinshan {
            return Vec::new();
        }
        vec![Effect::ArmScore { mark: None }]
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        // A2: the opening draw is not counted, so six later draws means draws >= 7.
        if ctx.draws >= 7 && snap.menzen {
            vec![Effect::AddHan(2)]
        } else {
            Vec::new()
        }
    }
}
