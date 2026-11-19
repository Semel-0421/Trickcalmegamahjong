//! 피라 — recorded dora tsumos, max 4, kept for the game. A win adds that many
//! han and clears the record. Only red fives are recorded. Indicator dora is
//! not: 11 §3 asks whether her dora is fixed when the tile is drawn, and the
//! confirmed answers do not say. 네티's recount rule is about discards.

use super::super::hooks::{Ability, AbilityCtx, Effect, Hook};

pub(super) static PIRA: &dyn Ability = &Pira;

struct Pira;

impl Ability for Pira {
    fn name(&self) -> &'static str {
        "피버☆타임이다!"
    }

    fn accrue(&self, hook: Hook, ctx: &AbilityCtx) -> Vec<Effect> {
        if hook == Hook::Draw
            && let Some(tile) = ctx.tile
        {
            vec![Effect::GainDoraDrawn(tile)]
        } else {
            Vec::new()
        }
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        if ctx.dora_drawn > 0 {
            vec![Effect::ScoreDoraDrawn]
        } else {
            Vec::new()
        }
    }
}
