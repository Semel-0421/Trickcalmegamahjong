//! 비비(신성) — declaring riichi makes her immune to effects applied from then
//! on (B20). Effects already on her stay. The 3-draw wall choice is Task 5 and
//! belongs on this same `on_riichi`, so the one use covers both.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static VIVI_HOLY: &dyn Ability = &ViviHoly;

struct ViviHoly;

impl Ability for ViviHoly {
    fn name(&self) -> &'static str {
        "모든 이를 굽어살피리"
    }

    fn on_riichi(&self, _ctx: &AbilityCtx) -> Vec<Effect> {
        vec![Effect::Immunity]
    }
}
