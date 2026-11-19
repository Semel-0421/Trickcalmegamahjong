//! 페스타 — riichi rolls one light: deal-in −2, win +2, or a longer ippatsu.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static FESTA: &dyn Ability = &Festa;

struct Festa;

impl Ability for Festa {
    fn name(&self) -> &'static str {
        "스포트라이트!"
    }

    fn on_riichi(&self, _ctx: &AbilityCtx) -> Vec<Effect> {
        vec![Effect::Spotlight]
    }
}
