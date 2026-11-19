//! 바롱 — one of my river tiles looks like another tile to every opponent (B26: one disguise
//! for all). Judgement uses the real tile. `choice` indexes `ctx.river`; the round then asks
//! which tile it should look like (`Phase::Pick`).

use super::super::hooks::{Ability, AbilityCtx, UseOption};

pub(super) static BARON: &dyn Ability = &Baron;

struct Baron;

impl Ability for Baron {
    fn name(&self) -> &'static str {
        "유령불 부르기"
    }

    fn active_option(&self, ctx: &AbilityCtx) -> Option<UseOption> {
        if ctx.river.is_empty() {
            return None;
        }
        Some(UseOption {
            targets: Vec::new(),
            choices: (0..ctx.river.len().min(255) as u8).collect(),
        })
    }
}
