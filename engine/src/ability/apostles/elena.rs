//! 엘레나 — a kan makes rinshan kaihou worth 4 han.

use super::super::hooks::{Ability, AbilityCtx, Effect};
use crate::yaku::Yaku;

pub(super) static ELENA: &dyn Ability = &Elena;

struct Elena;

impl Ability for Elena {
    fn name(&self) -> &'static str {
        "코드네임 D - CAT"
    }

    fn on_call(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        if ctx.call.is_some_and(super::super::hooks::CallKind::is_kan) {
            vec![Effect::ReplaceYakuHan(Yaku::Rinshan, 4)]
        } else {
            Vec::new()
        }
    }
}
