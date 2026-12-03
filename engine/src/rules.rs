//! Rules configuration and numeric constants.

use serde::{Deserialize, Serialize};

/// Numbers from the implementation rules (docs/design/09_구현규칙.md).
pub mod consts {
    pub const START_SCORE: i128 = 25_000_000;
    pub const RIICHI_DEPOSIT: i128 = 1_000_000;
    /// Total moved by the noten penalty.
    pub const NOTEN_PENALTY_TOTAL: i128 = 3_000_000;
    /// Honba adds `min(honba, HONBA_HAN_CAP)` han.
    pub const HONBA_HAN_CAP: u32 = 3;
    /// Uma added to the placement score for 1st..4th.
    pub const UMA: [i128; 4] = [30, 10, -10, -30];
    pub const PLACEMENT_DIVISOR: i128 = 500_000;
    /// Sum of all scores plus deposits on the table, always.
    pub const TOTAL_POINTS: i128 = 4 * START_SCORE;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub enum GameLength {
    Hanchan,
    Tonpuu,
}

/// One switch per local yakuman; the original (Trickcal) yaku are always on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalYakumanSet {
    pub renhou: bool,
    pub sekijou_sannen: bool,
    pub daisharin: bool,
    pub daichikurin: bool,
    pub daisuurin: bool,
    pub benikujaku: bool,
    pub hyakumangoku: bool,
    pub kinmonkyou: bool,
    pub suurenkou: bool,
    pub kokuiisou: bool,
    pub daichisei: bool,
}

impl Default for LocalYakumanSet {
    fn default() -> Self {
        LocalYakumanSet {
            renhou: true,
            sekijou_sannen: true,
            daisharin: true,
            daichikurin: true,
            daisuurin: true,
            benikujaku: true,
            hyakumangoku: true,
            kinmonkyou: true,
            suurenkou: true,
            kokuiisou: true,
            daichisei: true,
        }
    }
}

/// Placeholder SP numbers (tuned in M8).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AbilityConfig {
    pub sp_max: u8,
    pub sp_per_draw: u8,
}

impl Default for AbilityConfig {
    fn default() -> Self {
        AbilityConfig {
            sp_max: 100,
            sp_per_draw: 10,
        }
    }
}

/// Which ability set the 21 pilot apostles use. Every other apostle always plays v1.
/// `Rules::default()` stays `V1` so the M7 tests keep their meaning; rooms and the
/// simulator opt in to `V2` (the room default).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AbilityVersion {
    #[default]
    V1,
    V2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rules {
    pub length: GameLength,
    pub local_yakuman: LocalYakumanSet,
    /// When false, no SP and no ability hooks (plain M4 table).
    pub abilities: bool,
    pub ability: AbilityConfig,
    /// Passive/active (v2) abilities for the pilot apostles, or the M7 set (v1).
    #[serde(default)]
    pub ability_version: AbilityVersion,
}

impl Default for Rules {
    fn default() -> Self {
        Rules {
            length: GameLength::Hanchan,
            local_yakuman: LocalYakumanSet::default(),
            abilities: false,
            ability: AbilityConfig::default(),
            ability_version: AbilityVersion::V1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_rules_enable_all_local_yakuman() {
        let r = Rules::default();
        assert_eq!(r.length, GameLength::Hanchan);
        let l = r.local_yakuman;
        assert!(
            l.renhou
                && l.sekijou_sannen
                && l.daisharin
                && l.daichikurin
                && l.daisuurin
                && l.benikujaku
                && l.hyakumangoku
                && l.kinmonkyou
                && l.suurenkou
                && l.kokuiisou
                && l.daichisei
        );
    }

    #[test]
    fn constants_match_design() {
        assert_eq!(consts::TOTAL_POINTS, 100_000_000);
        assert_eq!(consts::UMA.iter().sum::<i128>(), 0);
    }

    #[test]
    fn rules_types_derive_serde() {
        // Compile-time check that the serde derives exist on the public types.
        fn needs_serde<T: Serialize + for<'a> Deserialize<'a>>() {}
        needs_serde::<Rules>();
        needs_serde::<GameLength>();
        needs_serde::<LocalYakumanSet>();
        needs_serde::<AbilityConfig>();
    }

    #[test]
    fn default_abilities_off_with_placeholder_sp() {
        let r = Rules::default();
        assert!(!r.abilities);
        assert_eq!(r.ability, AbilityConfig::default());
        assert_eq!(r.ability.sp_max, 100);
        assert_eq!(r.ability.sp_per_draw, 10);
    }
}
