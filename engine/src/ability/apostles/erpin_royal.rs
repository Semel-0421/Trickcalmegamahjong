//! 에르핀(왕도) — with six or more kinds of one suit, her next three draws lean toward the
//! numbers ittsu still lacks, and an ittsu win gains +2 han.

use super::super::hooks::{Ability, AbilityCtx, Effect, OddsGoal};
use super::super::odds;
use crate::yaku::Yaku;

pub(super) static ERPIN_ROYAL: &dyn Ability = &ErpinRoyal;

struct ErpinRoyal;

fn armed(ctx: &AbilityCtx) -> Vec<Effect> {
    if odds::goal_kinds(OddsGoal::MissingIttsu, &ctx.hand, &ctx.melds).is_empty() {
        return Vec::new();
    }
    vec![
        Effect::Odds {
            goal: OddsGoal::MissingIttsu,
            draws: 3,
            drawer: None,
        },
        Effect::ArmScore { mark: None },
    ]
}

impl Ability for ErpinRoyal {
    fn name(&self) -> &'static str {
        "에르피엔 펀치"
    }

    fn on_draw(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        armed(ctx)
    }

    fn on_call(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        armed(ctx)
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let ittsu = ctx
            .snap
            .as_ref()
            .is_some_and(|snap| snap.yaku.iter().any(|(yaku, _)| *yaku == Yaku::Ittsu));
        if ittsu {
            vec![Effect::AddHan(2)]
        } else {
            Vec::new()
        }
    }
}
