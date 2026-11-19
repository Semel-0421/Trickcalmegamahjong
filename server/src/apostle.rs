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
            .map(|meta| ApostleInfo {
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
                trigger: meta.trigger.clone(),
                limit: match &meta.limit {
                    Limit::PerGame(count) => count.to_string(),
                    Limit::Stack(condition) => condition.clone(),
                },
                effect: meta.effect.clone(),
                kind: meta.kind_label.clone(),
            })
            .collect()
    })
}

pub(crate) fn catalog() -> ServerMsg {
    ServerMsg::Catalog {
        apostles: apostles().to_vec(),
    }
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
        let apostle = apostles()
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
        let catalog = apostles();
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
