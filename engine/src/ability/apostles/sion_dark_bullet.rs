//! 시온 더 다크불릿 — each new group of four unclaimed discards earns a bullet.
//! Previously earned bullets stay after a call. Spending one loads a river tile of hers as
//! her next draw and erases it from the river (B5, B8). The pushed tiles slide back one place.

use super::super::hooks::{Ability, AbilityCtx, Effect, UseOption};
use crate::tile::Seat;

pub(super) static SION: &dyn Ability = &Sion;

struct Sion;

impl Ability for Sion {
    fn name(&self) -> &'static str {
        "종.말.의.폭.발★"
    }

    /// `choice` indexes `ctx.river`, the discards still in her river.
    fn active_option(&self, ctx: &AbilityCtx) -> Option<UseOption> {
        if ctx.stacks < 1 || ctx.river.is_empty() || ctx.wall_remaining == 0 {
            return None;
        }
        Some(UseOption {
            targets: Vec::new(),
            choices: (0..ctx.river.len().min(255) as u8).collect(),
        })
    }

    fn on_use(&self, ctx: &AbilityCtx, _target: Option<Seat>, choice: Option<u8>) -> Vec<Effect> {
        match choice.and_then(|c| ctx.river.get(usize::from(c))) {
            Some(&tile) => vec![Effect::LoadDraw(tile)],
            None => Vec::new(),
        }
    }
}
