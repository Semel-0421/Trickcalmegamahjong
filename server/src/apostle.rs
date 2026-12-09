use bot::ability::{Limit, all_abilities};
use protocol::{ApostleChoice, ApostleInfo, ErrorCode, Personality, ServerMsg};
use rand::RngExt;
use std::sync::OnceLock;

const PERSONALITIES: [Personality; 5] = [
    Personality::Pure,
    Personality::Cool,
    Personality::Mad,
    Personality::Cheerful,
    Personality::Gloomy,
];

fn apostles() -> &'static [ApostleInfo] {
    static CATALOG: OnceLock<Vec<ApostleInfo>> = OnceLock::new();
    CATALOG.get_or_init(|| {
        all_abilities()
            .iter()
            .map(|meta| {
                let v2 = engine::ability::v2::row(&meta.apostle)
                    .filter(|_| engine::ability::v2::is_pilot(&meta.apostle));
                ApostleInfo {
                    name: meta.apostle.clone(),
                    race: meta.race.clone(),
                    personality: match meta.personality.as_str() {
                        "순수" => Personality::Pure,
                        "냉정" => Personality::Cool,
                        "광기" => Personality::Mad,
                        "활발" => Personality::Cheerful,
                        "우울" => Personality::Gloomy,
                        "공명" => Personality::Resonance,
                        other => panic!("unknown apostle personality {other}"),
                    },
                    eldain: meta.eldain,
                    ability_name: meta.name.clone(),
                    trigger: v2.map_or_else(
                        || meta.trigger.clone(),
                        |row| {
                            if row.active_condition == "—" {
                                "내 차례".to_owned()
                            } else {
                                format!("내 차례 · {}", row.active_condition)
                            }
                        },
                    ),
                    limit: v2.map_or_else(
                        || match &meta.limit {
                            Limit::PerGame(count) => count.to_string(),
                            Limit::Stack(condition) => condition.clone(),
                        },
                        |row| row.active_limit.to_string(),
                    ),
                    effect: v2.map_or_else(
                        || meta.effect.clone(),
                        |row| {
                            format!(
                                "패시브: {} → {} / 액티브: {}",
                                row.passive_condition, row.passive_effect, row.active_effect
                            )
                        },
                    ),
                    kind: v2
                        .map_or_else(|| meta.kind_label.clone(), |_| "패시브 / 액티브".to_owned()),
                    starter: crate::economy::shared().is_starter_apostle(&meta.apostle),
                }
            })
            .collect()
    })
}

pub(crate) fn catalog() -> ServerMsg {
    ServerMsg::Catalog {
        apostles: apostles().to_vec(),
    }
}

fn playable_apostles() -> &'static [&'static ApostleInfo] {
    static PLAYABLE: OnceLock<Vec<&ApostleInfo>> = OnceLock::new();
    PLAYABLE.get_or_init(|| {
        let portraits: std::collections::BTreeMap<String, String> =
            serde_json::from_str(include_str!("../../client/src/apostle-portraits.json"))
                .expect("valid apostle portrait manifest");
        apostles()
            .iter()
            .filter(|entry| portraits.contains_key(&entry.name))
            .collect()
    })
}

#[derive(Clone)]
pub(crate) struct SeatApostle {
    pub name: String,
    pub personality: Personality,
}

pub(crate) fn to_engine_personality(p: Personality) -> engine::ability::Personality {
    use engine::ability::Personality as E;
    match p {
        Personality::Pure => E::Pure,
        Personality::Cool => E::Cool,
        Personality::Mad => E::Mad,
        Personality::Cheerful => E::Cheerful,
        Personality::Gloomy => E::Gloomy,
        Personality::Resonance => E::Resonance,
    }
}

pub(crate) fn to_engine_seat(choice: &SeatApostle) -> engine::ability::SeatApostle {
    engine::ability::SeatApostle {
        apostle: choice.name.clone(),
        personality: to_engine_personality(choice.personality),
    }
}

impl SeatApostle {
    pub fn validate(choice: ApostleChoice) -> Result<Self, ErrorCode> {
        let apostle = playable_apostles()
            .iter()
            .find(|entry| entry.name == choice.apostle)
            .ok_or(ErrorCode::UnknownApostle)?;
        let personality = if apostle.personality == Personality::Resonance {
            choice
                .personality
                .filter(|value| PERSONALITIES.contains(value))
                .ok_or(ErrorCode::NeedPersonality)?
        } else {
            apostle.personality
        };
        Ok(Self {
            name: choice.apostle,
            personality,
        })
    }

    pub fn random(rng: &mut impl RngExt) -> Self {
        let catalog = playable_apostles();
        let apostle = &catalog[rng.random_range(0..catalog.len())];
        let personality = if apostle.personality == Personality::Resonance {
            PERSONALITIES[rng.random_range(0..PERSONALITIES.len())]
        } else {
            apostle.personality
        };
        Self {
            name: apostle.name.clone(),
            personality,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::{SeedableRng, rngs::StdRng};

    #[test]
    fn v2_pilots_show_actual_passive_and_active_descriptions() {
        for row in engine::ability::v2::rows() {
            let info = apostles().iter().find(|a| a.name == row.apostle).unwrap();
            assert!(
                info.effect.contains(&row.passive_condition),
                "{}",
                row.apostle
            );
            assert!(info.effect.contains(&row.passive_effect), "{}", row.apostle);
            assert!(info.effect.contains(&row.active_effect), "{}", row.apostle);
            assert!(info.trigger.contains("내 차례"), "{}", row.apostle);
            assert_eq!(info.limit, row.active_limit.to_string());
        }
    }

    #[test]
    fn registered_apostles_validate_and_unknown_names_are_rejected() {
        let choice = |apostle: &str| ApostleChoice {
            apostle: apostle.into(),
            personality: None,
        };
        assert!(SeatApostle::validate(choice("요미")).is_ok());
        assert!(SeatApostle::validate(choice("가비아")).is_ok());
        assert!(matches!(
            SeatApostle::validate(choice("unknown-apostle")),
            Err(ErrorCode::UnknownApostle)
        ));
    }

    #[test]
    fn random_assignments_only_use_playable_apostles() {
        let mut rng = StdRng::seed_from_u64(4);
        for _ in 0..64 {
            let name = SeatApostle::random(&mut rng).name;
            assert!(
                playable_apostles().iter().any(|entry| entry.name == name),
                "assigned unfinished apostle {name}"
            );
        }
    }
}
