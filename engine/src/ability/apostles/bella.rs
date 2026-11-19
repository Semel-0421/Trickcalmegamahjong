//! 벨라 — on her own turn she trades one hand tile for a river tile of an opponent. The hand
//! tile takes the river tile's place (an opponent's discard for the river and furiten only: no
//! ron, no call) and ends her turn in place of a discard. The river tile is her next draw.
//! The trade names an opponent, a river tile and a hand tile, so it is not a `UseAbility`.
//! The round offers `Action::RiverExchange` and applies `Effect::RiverExchange` (rule decision
//! "M7 Task 5 후속 규칙" in 05_결정기록).

use super::super::hooks::Ability;

pub(super) static BELLA: &dyn Ability = &Bella;

struct Bella;

impl Ability for Bella {
    fn name(&self) -> &'static str {
        "앳된 존재의 증명"
    }
}
