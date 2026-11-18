//! Apostle catalog and choice validation (M5).

use bot::ability::{AbilityMeta, all_abilities, find_apostle, is_resonance_apostle, limit_display};
use protocol::{ApostleChoice, ApostleInfo, ErrorCode, Personality, SeatApostle, SeatInfo};
use rand::RngExt;
use std::sync::OnceLock;

static CATALOG: OnceLock<Vec<ApostleInfo>> = OnceLock::new();

pub fn catalog() -> &'static [ApostleInfo] {
    CATALOG.get_or_init(|| all_abilities().iter().map(meta_to_info).collect())
}

pub fn csv_to_personality(s: &str) -> Personality {
    match s {
        "순수" => Personality::Pure,
        "냉정" => Personality::Cool,
        "광기" => Personality::Mad,
        "활발" => Personality::Cheerful,
        "우울" => Personality::Gloomy,
        "공명" => Personality::Resonance,
        _ => Personality::Pure,
    }
}

fn meta_to_info(m: &AbilityMeta) -> ApostleInfo {
    ApostleInfo {
        name: m.apostle.clone(),
        race: m.race.clone(),
        personality: csv_to_personality(&m.personality),
        eldain: m.eldain,
        ability_name: m.name.clone(),
        trigger: m.trigger.clone(),
        limit: limit_display(&m.limit),
        effect: m.effect.clone(),
        kind: m.kind.label_ko().to_string(),
    }
}

pub fn is_play_personality(p: Personality) -> bool {
    !matches!(p, Personality::Resonance)
}

const PLAY_PERSONALITIES: [Personality; 5] = [
    Personality::Pure,
    Personality::Cool,
    Personality::Mad,
    Personality::Cheerful,
    Personality::Gloomy,
];

pub fn validate_choice(choice: &ApostleChoice) -> Result<(), ErrorCode> {
    let meta = find_apostle(&choice.apostle).ok_or(ErrorCode::UnknownApostle)?;
    if is_resonance_apostle(&meta.apostle) {
        match choice.personality.filter(|p| is_play_personality(*p)) {
            Some(_) => Ok(()),
            None => Err(ErrorCode::NeedPersonality),
        }
    } else if choice.personality.is_some() {
        Err(ErrorCode::BadMessage)
    } else {
        Ok(())
    }
}

pub fn apply_choice(
    seat: &mut SeatInfo,
    apostle: String,
    personality: Option<Personality>,
) -> Result<(), ErrorCode> {
    validate_choice(&ApostleChoice {
        apostle: apostle.clone(),
        personality,
    })?;
    let meta = find_apostle(&apostle).expect("validated");
    let previous_resonance = seat.apostle.as_deref().is_some_and(is_resonance_apostle);
    seat.apostle = Some(apostle);
    if is_resonance_apostle(&meta.apostle) {
        seat.personality = personality;
    } else {
        seat.personality = None;
        if previous_resonance {
            seat.personality = None;
        }
    }
    Ok(())
}

pub fn effective_personality(
    seat: &SeatInfo,
    meta: &AbilityMeta,
) -> Result<Personality, ErrorCode> {
    if is_resonance_apostle(&meta.apostle) {
        seat.personality
            .filter(|p| is_play_personality(*p))
            .ok_or(ErrorCode::NeedPersonality)
    } else {
        Ok(csv_to_personality(&meta.personality))
    }
}

pub fn assign_random_apostle(seat: &mut SeatInfo, rng: &mut impl RngExt) {
    let all = all_abilities();
    let meta = &all[rng.random_range(0..all.len())];
    seat.apostle = Some(meta.apostle.clone());
    seat.personality = if is_resonance_apostle(&meta.apostle) {
        Some(PLAY_PERSONALITIES[rng.random_range(0..PLAY_PERSONALITIES.len())])
    } else {
        None
    };
}

pub fn seat_apostles(seats: &[SeatInfo; 4]) -> Result<[SeatApostle; 4], ErrorCode> {
    let mut out: [SeatApostle; 4] = std::array::from_fn(|_| SeatApostle {
        apostle: String::new(),
        personality: Personality::Pure,
    });
    for (i, slot) in out.iter_mut().enumerate() {
        let seat = &seats[i];
        let name = seat.apostle.as_ref().ok_or(ErrorCode::ApostleMissing)?;
        let meta = find_apostle(name).ok_or(ErrorCode::UnknownApostle)?;
        slot.apostle = name.clone();
        slot.personality = effective_personality(seat, meta)?;
    }
    Ok(out)
}
