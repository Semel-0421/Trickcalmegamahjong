//! 비비(신성) — declaring riichi makes her immune to effects applied from then
//! on (B20). Effects already on her stay. Her next three draws each offer
//! two wall tiles; the same use covers both.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static VIVI_HOLY: &dyn Ability = &ViviHoly;

struct ViviHoly;

impl Ability for ViviHoly {
    fn name(&self) -> &'static str {
        "모든 이를 굽어살피리"
    }

    fn on_riichi(&self, _ctx: &AbilityCtx) -> Vec<Effect> {
        vec![Effect::Immunity, Effect::WallChoiceEvery { n: 2, draws: 3 }]
    }
}
