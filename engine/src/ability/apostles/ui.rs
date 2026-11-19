//! 우이 — holding nine or more tiles of one suit boosts her next three draws toward that suit
//! and one random opponent's toward honors.

use super::super::hooks::{Ability, AbilityCtx, Effect, OddsGoal};
use super::super::odds;

pub(super) static UI: &dyn Ability = &Ui;

struct Ui;

fn armed(ctx: &AbilityCtx) -> Vec<Effect> {
    let Some(suit) = odds::heavy_suit(&ctx.hand, &ctx.melds) else {
        return Vec::new();
    };
    vec![
        Effect::Odds {
            goal: OddsGoal::Suit(suit),
            draws: 3,
            drawer: None,
        },
        Effect::OddsRandomOpponent {
            goal: OddsGoal::Honors,
            draws: 3,
        },
    ]
}

impl Ability for Ui {
    fn name(&self) -> &'static str {
        "말하는대로!"
    }

    fn on_draw(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        armed(ctx)
    }

    fn on_call(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        armed(ctx)
    }
}
