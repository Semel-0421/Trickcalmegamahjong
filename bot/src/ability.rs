//! Special-ability (사도 능력) data and the use/keep decision from `docs/design/10_참고분석.md` §3.2.
//!
//! Metadata lives in `engine::ability::meta` (parsed from `data/abilities.csv`).

pub use engine::ability::meta::*;

/// Situation the caller estimates for one use decision.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AbilityContext {
    /// Points gained by using the ability now, estimated by the caller.
    pub gain_now: f64,
    pub uses_left: u8,
    pub rounds_left: u32,
    /// Points value of one charge kept for later (see `base_gain_default`).
    pub base_gain: f64,
    /// Threat of the most dangerous opponent, 0.0..=1.0.
    pub threat: f32,
    pub shanten: i8,
    pub draws_left: u8,
    /// True when the hand cannot win without this ability (no yaku, or furiten).
    pub cannot_win_without: bool,
}

/// Decides whether to use the ability now, per `docs/design/10_참고분석.md` §3.2.
pub fn should_use(meta: &AbilityMeta, ctx: &AbilityContext) -> bool {
    if ctx.uses_left == 0 {
        return false;
    }
    match meta.kind {
        AbilityKind::Bonus
        | AbilityKind::Replace
        | AbilityKind::Dora
        | AbilityKind::Score
        | AbilityKind::Defense
        | AbilityKind::Counter => {
            if ctx.rounds_left <= 1 {
                return ctx.gain_now > 0.0;
            }
            let keep = ctx.base_gain * f64::from(ctx.rounds_left) / f64::from(ctx.uses_left);
            ctx.gain_now >= keep
        }
        AbilityKind::Wall | AbilityKind::Odds | AbilityKind::Predict => {
            meta.eldain && ctx.shanten <= 2 && ctx.draws_left >= 6
        }
        AbilityKind::Seal | AbilityKind::Disrupt | AbilityKind::Info | AbilityKind::Delay => {
            ctx.threat >= 0.6
        }
        // 아멜리아(R41) also arms +1 han, so she uses it as soon as it is offered (menzen tenpai).
        AbilityKind::Release if meta.apostle == "아멜리아(R41)" => true,
        AbilityKind::Relax | AbilityKind::Furiten | AbilityKind::Release => ctx.cannot_win_without,
        _ => ctx.rounds_left <= 2,
    }
}

/// Placeholder base gain: a quarter of a 13-han child ron (3,932,200 points). Tuned in M8.
pub fn base_gain_default() -> f64 {
    3_932_200.0 * 0.25
}

#[cfg(test)]
mod tests {
    use super::*;

    fn first_of(kind: AbilityKind) -> AbilityMeta {
        all_abilities()
            .iter()
            .find(|m| m.kind == kind)
            .cloned()
            .expect("an ability of this kind exists")
    }

    fn ctx() -> AbilityContext {
        AbilityContext {
            gain_now: 0.0,
            uses_left: 1,
            rounds_left: 8,
            base_gain: 1_000_000.0,
            threat: 0.0,
            shanten: 3,
            draws_left: 0,
            cannot_win_without: false,
        }
    }

    #[test]
    fn parses_138_abilities() {
        let all = all_abilities();
        assert_eq!(all.len(), 138);
        let first = &all[0];
        assert_eq!(first.race, "요정");
        assert_eq!(first.apostle, "클로에");
        assert!(first.eldain);
        assert_eq!(first.name, "쁘띠 세바스티안");
        assert_eq!(first.limit, Limit::PerGame(1));
        assert_eq!(first.kind, AbilityKind::Odds);
        let stack = all.iter().find(|m| m.name == "이젠 피하지 않아").unwrap();
        assert_eq!(stack.limit, Limit::Stack("잎 수".to_string()));
    }

    #[test]
    fn bonus_used_when_gain_exceeds_keep_value() {
        let meta = first_of(AbilityKind::Bonus);
        // keep value = 1,000,000 * 4 / 2 = 2,000,000
        let c = AbilityContext {
            gain_now: 3_000_000.0,
            uses_left: 2,
            rounds_left: 4,
            ..ctx()
        };
        assert!(should_use(&meta, &c));
        let c = AbilityContext {
            gain_now: 1_999_999.0,
            ..c
        };
        assert!(!should_use(&meta, &c));
    }

    #[test]
    fn bonus_saved_early_small_gain() {
        let meta = first_of(AbilityKind::Bonus);
        // keep value = 1,000,000 * 8 / 2 = 4,000,000; a 1,000,000 gain is not worth spending now
        let c = AbilityContext {
            gain_now: 1_000_000.0,
            uses_left: 2,
            rounds_left: 8,
            ..ctx()
        };
        assert!(!should_use(&meta, &c));
    }

    #[test]
    fn last_round_uses_any_positive_gain() {
        let meta = first_of(AbilityKind::Bonus);
        let c = AbilityContext {
            gain_now: 1.0,
            uses_left: 2,
            rounds_left: 1,
            ..ctx()
        };
        assert!(should_use(&meta, &c));
        let c = AbilityContext { gain_now: 0.0, ..c };
        assert!(!should_use(&meta, &c));
    }

    #[test]
    fn no_uses_left_never() {
        let c = AbilityContext {
            gain_now: 1e12,
            uses_left: 0,
            rounds_left: 1,
            threat: 1.0,
            cannot_win_without: true,
            ..ctx()
        };
        assert!(!should_use(&first_of(AbilityKind::Bonus), &c));
        assert!(!should_use(&first_of(AbilityKind::Seal), &c));
        assert!(!should_use(&first_of(AbilityKind::Relax), &c));
        assert!(!should_use(&first_of(AbilityKind::Sp), &c));
    }

    #[test]
    fn wall_only_for_eldain_near_tenpai() {
        let eldain_wall = first_of(AbilityKind::Wall);
        assert!(eldain_wall.eldain);
        let mut plain_wall = eldain_wall.clone();
        plain_wall.eldain = false;
        let near = AbilityContext {
            shanten: 2,
            draws_left: 6,
            ..ctx()
        };
        assert!(should_use(&eldain_wall, &near));
        assert!(
            !should_use(&plain_wall, &near),
            "non-엘다인 abilities never use the wall rule"
        );
        assert!(!should_use(
            &eldain_wall,
            &AbilityContext {
                shanten: 3,
                draws_left: 6,
                ..ctx()
            }
        ));
        assert!(!should_use(
            &eldain_wall,
            &AbilityContext {
                shanten: 2,
                draws_left: 5,
                ..ctx()
            }
        ));
    }

    #[test]
    fn seal_on_riichi_threat() {
        let seal = first_of(AbilityKind::Seal);
        assert!(should_use(
            &seal,
            &AbilityContext {
                threat: 0.6,
                ..ctx()
            }
        ));
        assert!(!should_use(
            &seal,
            &AbilityContext {
                threat: 0.59,
                ..ctx()
            }
        ));
    }

    #[test]
    fn relax_when_cannot_win_without() {
        let relax = first_of(AbilityKind::Relax);
        assert!(should_use(
            &relax,
            &AbilityContext {
                cannot_win_without: true,
                ..ctx()
            }
        ));
        assert!(!should_use(
            &relax,
            &AbilityContext {
                cannot_win_without: false,
                gain_now: 1e12,
                ..ctx()
            }
        ));
    }
}
