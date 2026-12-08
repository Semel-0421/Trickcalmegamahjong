//! The coefficients that set how strong and how careful the bot plays.

/// Human-inspired play-style archetypes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayStyle {
    Speed,
    Balanced,
    Defense,
    Value,
}

/// Decision coefficients. `standard()` and `weak()` remain backward-compatible;
/// `human_for_seat(seat)` selects one of the four human archetypes.
#[derive(Clone, Debug, PartialEq)]
pub struct BotProfile {
    /// Archetype label driving tactical push/fold and hand-building heuristics.
    pub style: PlayStyle,
    /// Fold when the hand value estimate (0..~1.5) is below `fold_threshold * threat`.
    pub fold_threshold: f32,
    /// Pon own yakuhai (dragons, round wind, seat wind).
    pub call_yakuhai: bool,
    /// Open tanyao pon/chi.
    pub call_tanyao: bool,
    /// Commit to single suit + honors when `>= honitsu_min_tiles` tiles match one suit + honors.
    pub chase_honitsu: bool,
    /// Minimum matching tiles (one suit + honors) required to commit to honitsu.
    pub honitsu_min_tiles: u8,
    /// Declare riichi only when the remaining winning tiles number at least this many.
    pub riichi_min_waits: u8,
    /// Play defensively against riichi and open hands.
    pub defend: bool,
    /// Stay damaten in All Last while in 1st place (when hand has a non-riichi yaku).
    pub damaten_all_last_lead: bool,
    /// Stay damaten when `dora + red >= threshold` (when hand has a non-riichi yaku).
    pub damaten_high_dora: u8,
    /// Stay damaten on bad waits `<= N` or against opponent riichi (when hand has a non-riichi yaku).
    pub damaten_bad_wait_max: u8,
}

impl BotProfile {
    pub fn standard() -> BotProfile {
        BotProfile {
            style: PlayStyle::Balanced,
            fold_threshold: 0.7,
            call_yakuhai: true,
            call_tanyao: false,
            chase_honitsu: false,
            honitsu_min_tiles: 14,
            riichi_min_waits: 2,
            // Folding lost to the weak profile in the 4,000-hanchan sweep
            // (docs/reports/m2-sim.ko.md): aotenjou rewards tempo over safety.
            defend: false,
            damaten_all_last_lead: false,
            damaten_high_dora: 99,
            damaten_bad_wait_max: 0,
        }
    }

    pub fn weak() -> BotProfile {
        BotProfile {
            style: PlayStyle::Balanced,
            fold_threshold: 0.7,
            call_yakuhai: true,
            call_tanyao: false,
            chase_honitsu: false,
            honitsu_min_tiles: 14,
            riichi_min_waits: 0,
            defend: false,
            damaten_all_last_lead: false,
            damaten_high_dora: 99,
            damaten_bad_wait_max: 0,
        }
    }

    /// 속공형 / 후로파: aggressive open tanyao/yakuhai calls, low fold threshold.
    pub fn human_speed() -> BotProfile {
        BotProfile {
            style: PlayStyle::Speed,
            fold_threshold: 0.45,
            call_yakuhai: true,
            call_tanyao: true,
            chase_honitsu: true,
            honitsu_min_tiles: 9,
            riichi_min_waits: 2,
            defend: true,
            damaten_all_last_lead: true,
            damaten_high_dora: 99,
            damaten_bad_wait_max: 0,
        }
    }

    /// 밸런스형 / 현대 오시히키: balanced push/fold, yakuhai and tanyao calls, high-dora damaten.
    pub fn human_balanced() -> BotProfile {
        BotProfile {
            style: PlayStyle::Balanced,
            fold_threshold: 0.70,
            call_yakuhai: true,
            call_tanyao: true,
            chase_honitsu: true,
            honitsu_min_tiles: 9,
            riichi_min_waits: 2,
            defend: true,
            damaten_all_last_lead: true,
            damaten_high_dora: 3,
            damaten_bad_wait_max: 0,
        }
    }

    /// 수비형 / 라스 회피파: strict folding, bad-wait/chase damaten, avoids 4th place.
    pub fn human_defense() -> BotProfile {
        BotProfile {
            style: PlayStyle::Defense,
            fold_threshold: 1.05,
            call_yakuhai: true,
            call_tanyao: false,
            chase_honitsu: false,
            honitsu_min_tiles: 14,
            riichi_min_waits: 4,
            defend: true,
            damaten_all_last_lead: true,
            damaten_high_dora: 2,
            damaten_bad_wait_max: 4,
        }
    }

    /// 타점형 / 멘젠·일색파: skips cheap yakuhai calls unless committing to honitsu.
    pub fn human_value() -> BotProfile {
        BotProfile {
            style: PlayStyle::Value,
            fold_threshold: 0.60,
            call_yakuhai: false,
            call_tanyao: false,
            chase_honitsu: true,
            honitsu_min_tiles: 8,
            riichi_min_waits: 2,
            defend: true,
            damaten_all_last_lead: true,
            damaten_high_dora: 3,
            damaten_bad_wait_max: 0,
        }
    }

    /// Assigns one of the four human play-style archetypes deterministically by seat.
    pub fn human_for_seat(seat: usize) -> BotProfile {
        match seat % 4 {
            0 => Self::human_speed(),
            1 => Self::human_balanced(),
            2 => Self::human_defense(),
            _ => Self::human_value(),
        }
    }
}
