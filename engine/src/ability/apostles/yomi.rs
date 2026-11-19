//! 요미 — after riichi, tsumogiri discards are face down, and the next draw is one of three tiles.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static YOMI: &dyn Ability = &Yomi;

struct Yomi;

impl Ability for Yomi {
    fn name(&self) -> &'static str {
        "보름달(가칭)"
    }

    fn on_riichi(&self, _ctx: &AbilityCtx) -> Vec<Effect> {
        vec![Effect::HideDiscards, Effect::WallChoice(3)]
    }
}
