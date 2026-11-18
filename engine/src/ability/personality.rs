//! Personality payment multiplier (01 §5).

use super::Personality;

/// `(numerator, denominator)` for the winner/payer pair.
///
/// Cycle Pure > Cool > Mad > Pure: advantage ×12/10, disadvantage ×9/10.
/// Cheerful ↔ Gloomy both ways ×12/10. Same or unrelated ×1/1.
///
/// `Resonance` is a catalog marker; seats store the chosen concrete personality.
/// If it still appears here the ratio is 1/1.
pub fn multiplier(winner: Personality, payer: Personality) -> (u32, u32) {
    use Personality::*;
    if winner == payer {
        return (1, 1);
    }
    match (winner, payer) {
        (Cheerful, Gloomy) | (Gloomy, Cheerful) => (12, 10),
        (Resonance, _) | (_, Resonance) => (1, 1),
        _ => match (cycle_index(winner), cycle_index(payer)) {
            (Some(w), Some(p)) if (w + 1) % 3 == p => (12, 10),
            (Some(w), Some(p)) if (p + 1) % 3 == w => (9, 10),
            _ => (1, 1),
        },
    }
}

/// Pure = 0, Cool = 1, Mad = 2. The winner beats the next index.
fn cycle_index(p: Personality) -> Option<u8> {
    match p {
        Personality::Pure => Some(0),
        Personality::Cool => Some(1),
        Personality::Mad => Some(2),
        Personality::Cheerful | Personality::Gloomy | Personality::Resonance => None,
    }
}

/// Multiply an already-rounded payment, then round up to 100 again.
pub fn apply_multiplier(amount: i64, winner: Personality, payer: Personality) -> i64 {
    let (num, den) = multiplier(winner, payer);
    if num == den || amount <= 0 {
        return amount;
    }
    // Smallest multiple of 100 that is >= amount * num / den.
    // Integer division of a multiple of 100 is exact; the second round-up still
    // lifts 270 to 300 and 360 to 400. i128 keeps a saturated hand inside i64.
    let numer = i128::from(amount).saturating_mul(i128::from(num));
    let step = i128::from(den).saturating_mul(100);
    let units = if numer % step == 0 {
        numer / step
    } else {
        numer / step + 1
    };
    i64::try_from(units.saturating_mul(100)).unwrap_or(i64::MAX)
}

/// Apply the multiplier when abilities are on and both seats have a concrete personality.
pub fn scale_payment(
    amount: i64,
    abilities: bool,
    winner: Option<Personality>,
    payer: Option<Personality>,
) -> i64 {
    match (abilities, winner, payer) {
        (true, Some(w), Some(p)) => apply_multiplier(amount, w, p),
        _ => amount,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Personality::*;

    #[test]
    fn cycle_pure_cool_mad() {
        let advantage = [(Pure, Cool), (Cool, Mad), (Mad, Pure)];
        let disadvantage = [(Cool, Pure), (Mad, Cool), (Pure, Mad)];
        for (winner, payer) in advantage {
            assert_eq!(
                multiplier(winner, payer),
                (12, 10),
                "{winner:?} > {payer:?}"
            );
        }
        for (winner, payer) in disadvantage {
            assert_eq!(multiplier(winner, payer), (9, 10), "{winner:?} < {payer:?}");
        }
    }

    #[test]
    fn cheerful_gloomy_both_ways() {
        assert_eq!(multiplier(Cheerful, Gloomy), (12, 10));
        assert_eq!(multiplier(Gloomy, Cheerful), (12, 10));
    }

    #[test]
    fn same_personality_one() {
        for p in [Pure, Cool, Mad, Cheerful, Gloomy, Resonance] {
            assert_eq!(multiplier(p, p), (1, 1), "{p:?}");
        }
        let unrelated = [
            (Pure, Cheerful),
            (Cheerful, Pure),
            (Cool, Gloomy),
            (Gloomy, Cool),
            (Mad, Cheerful),
            (Cheerful, Mad),
            (Gloomy, Pure),
            (Pure, Gloomy),
        ];
        for (winner, payer) in unrelated {
            assert_eq!(multiplier(winner, payer), (1, 1), "{winner:?} ~ {payer:?}");
        }
    }

    #[test]
    fn resonance_ratio_is_one() {
        assert_eq!(multiplier(Resonance, Cool), (1, 1));
        assert_eq!(multiplier(Pure, Resonance), (1, 1));
        assert_eq!(multiplier(Resonance, Resonance), (1, 1));
        assert_eq!(scale_payment(500, true, Some(Pure), Some(Resonance)), 500);
        assert_eq!(scale_payment(1_000, true, Some(Pure), Some(Cool)), 1_200);
        assert_eq!(scale_payment(1_000, true, Some(Cool), Some(Pure)), 900);
        assert_eq!(scale_payment(300, true, Some(Pure), Some(Mad)), 300);
        assert_eq!(scale_payment(500, false, Some(Pure), Some(Cool)), 500);
        assert_eq!(scale_payment(500, true, None, Some(Cool)), 500);
    }
}
