//! 앨리스 — the first tsumo rolls a fortune: deal-in −1, win +1, or one opponent pays extra.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static ALICE: &dyn Ability = &Alice;

struct Alice;

impl Ability for Alice {
    fn name(&self) -> &'static str {
        "액땜"
    }

    fn on_hand_start(&self, _ctx: &AbilityCtx) -> Vec<Effect> {
        vec![Effect::Fortune]
    }
}
