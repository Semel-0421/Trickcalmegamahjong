//! 클로에 — completed-body stacks persist. The wall odds effect is Task 5.

use super::super::hooks::{Ability, AbilityCtx, UseOption};

pub(super) static CHLOE: &dyn Ability = &Chloe;

struct Chloe;

impl Ability for Chloe {
    fn name(&self) -> &'static str {
        "쁘띠 세바스티안"
    }

    fn active_option(&self, _ctx: &AbilityCtx) -> Option<UseOption> {
        None
    }
}
