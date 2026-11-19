//! 레비(졸업) — the first menzen win of the game is +2, if she has not won yet.
//! The win is recorded even when this does not fire.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static REBI_GRAD: &dyn Ability = &RebiGrad;

struct RebiGrad;

impl Ability for RebiGrad {
    fn name(&self) -> &'static str {
        "열정 넘치는 신입"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let menzen = ctx.snap.as_ref().is_some_and(|snap| snap.menzen);
        if ctx.own_wins == 0 && menzen {
            vec![Effect::AddHan(2)]
        } else {
            Vec::new()
        }
    }
}
