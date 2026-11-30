//! 티그(영웅) — a call from an opponent (one is enough since balance 2026-12-01) makes that opponent likelier to draw
//! her winning tile for three of her draws. A ron from that opponent gains +2 han, +4 when
//! the payer holds 5,000,000 points or fewer.

use super::super::hooks::{Ability, AbilityCtx, CallKind, Effect, OddsGoal};

pub(super) static TIG_HERO: &dyn Ability = &TigHero;

struct TigHero;

impl Ability for TigHero {
    fn name(&self) -> &'static str {
        "맹호류 결착"
    }

    fn on_call(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(from) = ctx.called_from else {
            return Vec::new();
        };
        if !ctx.call.is_some_and(CallKind::claims_discard) || ctx.calls_from[from.0 as usize] < 1 {
            return Vec::new();
        }
        vec![
            Effect::Odds {
                goal: OddsGoal::Waits,
                draws: 3,
                drawer: Some(from),
            },
            Effect::ArmScore { mark: Some(from) },
        ]
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        if snap.tsumo || snap.payer.is_none() || ctx.mark != snap.payer {
            return Vec::new();
        }
        vec![Effect::AddHan(if snap.payer_score <= 5_000_000 {
            4
        } else {
            2
        })]
    }
}
