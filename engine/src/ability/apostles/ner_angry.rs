//! 네르(빡침) — remember who won off her (no SP). On the next round's first
//! tsumo, a ron from that seat is +2. The same use boosts her next five draws toward her pairs.

use super::super::hooks::{Ability, AbilityCtx, Effect, Hook, OddsGoal};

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
            Some(seat) if seat != ctx.seat => vec![
                Effect::ArmAngry { from: seat },
                Effect::Odds {
                    goal: OddsGoal::Pairs,
                    draws: 5,
                    drawer: None,
                },
            ],
            _ => Vec::new(),
        }
    }
}
