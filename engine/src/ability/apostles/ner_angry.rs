//! 네르(빡침) — remember who won off her (no SP). On the next round's first
//! tsumo, a ron from that seat is +2. The odds boost is Task 5 and is not armed.

use super::super::hooks::{Ability, AbilityCtx, Effect, Hook};

pub(super) static NER_ANGRY: &dyn Ability = &NerAngry;

struct NerAngry;

impl Ability for NerAngry {
    fn name(&self) -> &'static str {
        "교단의 심판"
    }

    fn accrue(&self, hook: Hook, ctx: &AbilityCtx) -> Vec<Effect> {
        if hook == Hook::DealIn
            && let Some(winner) = ctx.winner
        {
            return vec![Effect::RememberAngry { winner }];
        }
        Vec::new()
    }

    fn on_hand_start(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        match ctx.pending_angry {
            Some(seat) if seat != ctx.seat => vec![Effect::ArmAngry { from: seat }],
            _ => Vec::new(),
        }
    }
}
