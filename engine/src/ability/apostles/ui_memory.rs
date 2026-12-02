//! 우이(기억) — a draw in the hand’s dominant suit earns a clover leaf.
//! Spending a leaf swaps her next draw (live position 3) for a rinshan tile of that suit and
//! raises the pond; a honitsu or chinitsu win adds the pond stage as han.

use super::super::hooks::{Ability, AbilityCtx, Effect, Hook, UseOption};
use crate::tile::{Seat, Suit};
use crate::yaku::Yaku;

pub(super) static UI_MEMORY: &dyn Ability = &UiMemory;

struct UiMemory;

impl Ability for UiMemory {
    fn name(&self) -> &'static str {
        "이젠 피하지 않아"
    }

    fn active_option(&self, ctx: &AbilityCtx) -> Option<UseOption> {
        let suit = dominant_suit(ctx)?;
        let draw = ctx.wall_front.get(3)?;
        let has_dead = ctx
            .dead_rinshan
            .iter()
            .any(|t| t.kind().suit().map(|s| s as usize) == Some(suit));
        (ctx.stacks >= 1
            && ctx.pond < 2
            && draw.kind().suit().map(|s| s as usize) != Some(suit)
            && has_dead)
            .then_some(UseOption {
                targets: Vec::new(),
                choices: Vec::new(),
            })
    }

    fn on_use(&self, ctx: &AbilityCtx, _target: Option<Seat>, _choice: Option<u8>) -> Vec<Effect> {
        match dominant_suit(ctx) {
            Some(suit) => vec![Effect::ExchangeNextWithDead(
                [Suit::Man, Suit::Pin, Suit::Sou][suit],
            )],
            None => Vec::new(),
        }
    }

    fn accrue(&self, hook: Hook, ctx: &AbilityCtx) -> Vec<Effect> {
        if hook == Hook::Score
            && ctx.pond > 0
            && ctx.snap.as_ref().is_some_and(|snap| {
                snap.yaku
                    .iter()
                    .any(|(y, _)| matches!(y, Yaku::Honitsu | Yaku::Chinitsu))
            })
        {
            return vec![Effect::ScorePond];
        }
        if hook == Hook::Draw
            && ctx.stacks == 0
            && ctx.pond < 2
            && let Some(suit) = ctx.tile.and_then(|tile| tile.kind().suit())
            && dominant_suit(ctx) == Some(suit as usize)
        {
            vec![Effect::GainStack {
                cap: 1,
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
