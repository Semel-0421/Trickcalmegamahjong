//! 시온 더 다크불릿 — each new group of four unclaimed discards earns a bullet.
//! Previously earned bullets stay after a call. Loading a draw is Task 5.

use super::super::hooks::{Ability, AbilityCtx, UseOption};

pub(super) static SION: &dyn Ability = &Sion;

struct Sion;

impl Ability for Sion {
    fn name(&self) -> &'static str {
        "종.말.의.폭.발★"
    }

    fn active_option(&self, _ctx: &AbilityCtx) -> Option<UseOption> {
        None
    }
}
