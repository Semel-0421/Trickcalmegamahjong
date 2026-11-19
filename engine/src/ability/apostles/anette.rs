//! 아네트 — on her first tsumo she names another seat (B4). She cannot name
//! herself, and a later nomination replaces the previous one and any bonus it
//! already armed. If that seat wins this round, her next win is +2. The public
//! event does not carry the name (B28).

use super::super::hooks::Ability;

pub(super) static ANETTE: &dyn Ability = &Anette;

struct Anette;

impl Ability for Anette {
    fn name(&self) -> &'static str {
        "MVP 예측"
    }
}
