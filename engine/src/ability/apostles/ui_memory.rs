//! 우이(기억) — a draw in the hand’s dominant suit earns a clover leaf.
//! The dead-wall exchange and scoring from pond stages are Task 5.

use super::super::hooks::{Ability, AbilityCtx, Effect, Hook};

pub(super) static UI_MEMORY: &dyn Ability = &UiMemory;

struct UiMemory;

impl Ability for UiMemory {
    fn name(&self) -> &'static str {
        "이젠 피하지 않아"
    }

    fn accrue(&self, hook: Hook, ctx: &AbilityCtx) -> Vec<Effect> {
        if hook == Hook::Draw
            && let Some(suit) = ctx.tile.and_then(|tile| tile.kind().suit())
            && dominant_suit(ctx) == Some(suit as usize)
        {
            vec![Effect::GainStack {
                cap: 3,
                persist: false,
            }]
        } else {
            Vec::new()
        }
    }
}

fn dominant_suit(ctx: &AbilityCtx) -> Option<usize> {
    let mut counts = [0u8; 3];
    for tile in ctx
        .hand
        .iter()
        .chain(ctx.melds.iter().flat_map(|meld| meld.tiles()))
    {
        if let Some(suit) = tile.kind().suit() {
            counts[suit as usize] += 1;
        }
    }
    let best = *counts.iter().max()?;
    counts
        .iter()
        .position(|&count| count == best)
        .filter(|_| best > 0 && counts.iter().filter(|&&count| count == best).count() == 1)
}
