//! 시저 — while the closed hand is one suit, take half of one opponent's SP.
//! Honors may sit with that suit. The same closed-hand reading as 라이카.

use super::super::hooks::{Ability, AbilityCtx, Effect, UseOption};
use crate::tile::{Seat, TileId};

pub(super) static CAESAR: &dyn Ability = &Caesar;

struct Caesar;

impl Ability for Caesar {
    fn name(&self) -> &'static str {
        "가지치기"
    }

    fn active_option(&self, ctx: &AbilityCtx) -> Option<UseOption> {
        if !closed_one_suit(&ctx.hand) {
            return None;
        }
        let targets: Vec<Seat> = (0..4)
            .filter(|i| *i != ctx.seat.0 as usize && ctx.sp_of[*i] >= 2 && !ctx.immune[*i])
            .map(|i| Seat(i as u8))
            .collect();
        if targets.is_empty() {
            return None;
        }
        Some(UseOption {
            targets,
            choices: Vec::new(),
        })
    }

    fn on_use(&self, ctx: &AbilityCtx, target: Option<Seat>, _choice: Option<u8>) -> Vec<Effect> {
        match target {
            Some(seat) if seat != ctx.seat && ctx.sp_of[seat.0 as usize] >= 2 => {
                vec![Effect::TransferSp { from: seat }]
            }
            _ => Vec::new(),
        }
    }
}

fn closed_one_suit(hand: &[TileId]) -> bool {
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
