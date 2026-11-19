//! 쥬비 — bee stacks add han on a one-suit win and reset each round.

use super::super::cond;
use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static JUBI: &dyn Ability = &Jubi;

struct Jubi;

impl Ability for Jubi {
    fn name(&self) -> &'static str {
        "행복했쮸비"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        if ctx.stacks > 0 && winning_one_suit(ctx) {
            vec![Effect::ScoreStacks]
        } else {
            Vec::new()
        }
    }
}

fn winning_one_suit(ctx: &AbilityCtx) -> bool {
    let mut tiles = ctx.hand.clone();
    if let Some(tile) = ctx.tile {
        tiles.push(tile);
    }
    cond::one_suit(&tiles, &ctx.melds)
}
