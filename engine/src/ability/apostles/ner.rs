//! 네르 — the first tsumo blesses kotsu-family wins for the rest of the hand.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static NER: &dyn Ability = &Ner;

struct Ner;

impl Ability for Ner {
    fn name(&self) -> &'static str {
        "엘드르의 축복"
    }

    fn on_hand_start(&self, _ctx: &AbilityCtx) -> Vec<Effect> {
        vec![Effect::KotsuBless]
    }
}
