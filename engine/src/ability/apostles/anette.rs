//! 아네트 — on an early draw (<= 6) she names another seat (B4). She cannot name
//! herself, and a later nomination replaces the previous one and any bonus it
//! already armed. If that seat wins this round, her next win is +2. The public
//! event does not carry the name on draw 1 (B28).

use super::super::hooks::{Ability, AbilityCtx, Effect, UseOption};
use crate::tile::Seat;

pub(super) static ANETTE: &dyn Ability = &Anette;

struct Anette;

impl Ability for Anette {
    fn name(&self) -> &'static str {
        "MVP 예측"
    }

    fn active_option(&self, ctx: &AbilityCtx) -> Option<UseOption> {
        if !matches!(ctx.draws, 2..=6) {
            return None;
        }
        let targets = (0..4u8).filter(|&s| s != ctx.seat.0).map(Seat).collect();
        Some(UseOption {
            targets,
            choices: Vec::new(),
        })
    }

    fn on_use(&self, ctx: &AbilityCtx, target: Option<Seat>, _choice: Option<u8>) -> Vec<Effect> {
        match target {
            Some(seat) if seat != ctx.seat => vec![Effect::Nominate { seat }],
            _ => Vec::new(),
        }
    }
}
