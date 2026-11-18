//! The coefficients that set how strong and how careful the bot plays.

/// Decision coefficients. The server (M3) uses `standard()`.
#[derive(Clone, Debug, PartialEq)]
pub struct BotProfile {
    /// Fold when the hand value estimate (0..~1.5) is below `fold_threshold * threat`.
    pub fold_threshold: f32,
    /// Pon own yakuhai (dragons, round wind, seat wind).
    pub call_yakuhai: bool,
    /// Declare riichi only when the remaining winning tiles number at least this many.
    pub riichi_min_waits: u8,
    /// Play defensively against riichi and open hands.
    pub defend: bool,
}

impl BotProfile {
    pub fn standard() -> BotProfile {
        BotProfile {
            fold_threshold: 0.7,
            call_yakuhai: true,
            riichi_min_waits: 2,
            // Folding lost to the weak profile in the 4,000-hanchan sweep
            // (docs/reports/m2-sim.ko.md): aotenjou rewards tempo over safety.
            defend: false,
        }
    }

    pub fn weak() -> BotProfile {
        BotProfile {
            fold_threshold: 0.7,
            call_yakuhai: true,
            riichi_min_waits: 0,
            defend: false,
        }
    }
}
