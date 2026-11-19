//! 실비아 — her first draw reveals the next dora indicator slot now. It applies to everyone
//! and counts twice for her (B9). The kan-dora and ura slots after it are not touched.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static SYLVIA: &dyn Ability = &Sylvia;

struct Sylvia;

impl Ability for Sylvia {
    fn name(&self) -> &'static str {
        "소녀에게 오시려고요?"
    }

    fn on_hand_start(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        if ctx.draws == 1 && !ctx.rinshan && ctx.next_indicator.is_some() {
            vec![Effect::AddSilverIndicator]
        } else {
            Vec::new()
        }
    }
}
