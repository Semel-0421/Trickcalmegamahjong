//! 코페 — coffee stacks add han on a one-suit win and reset each round.

use super::super::cond;
use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static KOPE: &dyn Ability = &Kope;

struct Kope;

impl Ability for Kope {
    fn name(&self) -> &'static str {
        "정성 가득 마무리"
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
