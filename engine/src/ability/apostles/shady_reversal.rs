//! 셰이디(역전) — a random prop (B22): one of my river tiles becomes my own dora, an opponent's
//! latest discard is hidden, or an opponent is sealed for 3 draws. The round draws the branch
//! first, shows it to everyone, then asks for the target (`Phase::Pick`), so this apostle only
//! declares that it can be used. The round decides which branches are possible.

use super::super::hooks::{Ability, AbilityCtx, UseOption};

pub(super) static SHADY_REVERSAL: &dyn Ability = &ShadyReversal;

struct ShadyReversal;

impl Ability for ShadyReversal {
    fn name(&self) -> &'static str {
        "사일런트 크래쉬"
    }

    fn active_option(&self, _ctx: &AbilityCtx) -> Option<UseOption> {
        Some(UseOption {
            targets: Vec::new(),
            choices: Vec::new(),
        })
    }
}
