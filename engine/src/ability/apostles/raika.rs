//! 라이카 — while her closed hand is one suit, seal one opponent for 3 of their draws.

use super::super::hooks::{Ability, AbilityCtx, Effect, UseOption};
use crate::tile::{Seat, TileId};

pub(super) static RAIKA: &dyn Ability = &Raika;

struct Raika;

impl Ability for Raika {
    fn name(&self) -> &'static str {
        "원격 충전!!"
    }

    fn active_option(&self, ctx: &AbilityCtx) -> Option<UseOption> {
        if !one_suit(&ctx.hand) {
            return None;
        }
        let targets = (0..4).map(Seat).filter(|seat| *seat != ctx.seat).collect();
        Some(UseOption {
            targets,
            choices: Vec::new(),
        })
    }

    fn on_use(&self, ctx: &AbilityCtx, target: Option<Seat>, _choice: Option<u8>) -> Vec<Effect> {
        match target {
            Some(seat) if seat != ctx.seat => vec![Effect::Seal { seat, draws: 3 }],
            _ => Vec::new(),
        }
    }
}

/// Closed tiles are one suit. Honors may sit with that suit. Two suits, or honors only, do not.
fn one_suit(hand: &[TileId]) -> bool {
    let mut suit = None;
    for tile in hand {
        if let Some(next) = tile.kind().suit() {
            match suit {
                None => suit = Some(next),
                Some(prev) if prev != next => return false,
                _ => {}
            }
        }
    }
    suit.is_some()
}
