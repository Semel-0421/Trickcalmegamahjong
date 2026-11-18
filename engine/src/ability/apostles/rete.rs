//! 레테 — erase one of her own river tiles, and with it the furiten that tile caused.

use super::super::hooks::{Ability, AbilityCtx, Effect, UseOption};
use crate::tile::Seat;

pub(super) static RETE: &dyn Ability = &Rete;

struct Rete;

impl Ability for Rete {
    fn name(&self) -> &'static str {
        "기습 플래시 팡"
    }

    fn active_option(&self, ctx: &AbilityCtx) -> Option<UseOption> {
        if ctx.river.is_empty() {
            return None;
        }
        Some(UseOption {
            targets: Vec::new(),
            choices: (0..ctx.river.len() as u8).collect(),
        })
    }

    fn on_use(&self, ctx: &AbilityCtx, _target: Option<Seat>, choice: Option<u8>) -> Vec<Effect> {
        let Some(index) = choice else {
            return Vec::new();
        };
        let Some(&tile) = ctx.river.get(index as usize) else {
            return Vec::new();
        };
        vec![Effect::EraseRiverTile(tile)]
    }
}
