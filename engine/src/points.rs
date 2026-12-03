//! Aotenjou point math: no limits, base = fu * 2^(han + 2).

use crate::rules::consts::HONBA_HAN_CAP;
use crate::tile::Seat;

fn as_points<E: serde::de::Error>(number: serde_json::Number) -> Result<i128, E> {
    number
        .as_i128()
        .ok_or_else(|| E::custom("expected integer points in i128 range"))
}

// The tagged protocol buffers its payload before reading the score fields.
pub(crate) fn deserialize_points<'de, D: serde::Deserializer<'de>>(d: D) -> Result<i128, D::Error> {
    as_points(serde::Deserialize::deserialize(d)?)
}

pub(crate) fn deserialize_scores<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<[i128; 4], D::Error> {
    let [a, b, c, d] = serde::Deserialize::deserialize(d)?;
    Ok([as_points(a)?, as_points(b)?, as_points(c)?, as_points(d)?])
}

/// `fu * 2^(han + 2)`, saturating only when the result exceeds 128-bit points.
pub fn base_points(fu: u32, han: u32) -> i128 {
    let shift = han.saturating_add(2);
    if fu == 0 {
        return 0;
    }
    if shift >= 127 || i128::from(fu) > (i128::MAX >> shift) {
        i128::MAX
    } else {
        i128::from(fu) << shift
    }
}

/// Round up to the next multiple of 100 (saturating near `i128::MAX`).
pub fn round_up_100(x: i128) -> i128 {
    let r = x.rem_euclid(100);
    if r == 0 { x } else { x.saturating_add(100 - r) }
}

/// Extra han from honba: `min(honba, 3)`.
pub fn honba_han(honba: u32) -> u32 {
    honba.min(HONBA_HAN_CAP)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Payment {
    Ron {
        from: Seat,
        amount: i128,
    },
    /// Per-payer amounts. When the winner is the dealer, all three children pay
    /// `child_pays` and `dealer_pays` is set equal to it (there is no dealer payer).
    Tsumo {
        dealer_pays: i128,
        child_pays: i128,
    },
}

/// Payment for a win with the given base points.
/// Ron: child x4, dealer x6. Tsumo: dealer-paid x2 / child-paid x1 (dealer win: x2 each).
/// Every amount is rounded up to 100. A ron without `from` is a caller bug and
/// is attributed to seat 0 rather than panicking.
pub fn win_payment(base: i128, winner_is_dealer: bool, tsumo: bool, from: Option<Seat>) -> Payment {
    let mul = |k: i128| round_up_100(base.saturating_mul(k));
    if tsumo {
        if winner_is_dealer {
            let each = mul(2);
            Payment::Tsumo {
                dealer_pays: each,
                child_pays: each,
            }
        } else {
            Payment::Tsumo {
                dealer_pays: mul(2),
                child_pays: mul(1),
            }
        }
    } else {
        Payment::Ron {
            from: from.unwrap_or(Seat(0)),
            amount: mul(if winner_is_dealer { 6 } else { 4 }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn child_ron(fu: u32, han: u32) -> i128 {
        match win_payment(base_points(fu, han), false, false, Some(Seat(1))) {
            Payment::Ron { amount, .. } => amount,
            _ => unreachable!(),
        }
    }

    #[test]
    fn child_ron_30fu_table() {
        let cases = [
            (1, 1_000),
            (8, 122_900),
            (10, 491_600),
            (12, 1_966_100),
            (13, 3_932_200),
            (14, 7_864_400),
            (15, 15_728_700),
            (16, 31_457_300),
        ];
        for (han, want) in cases {
            assert_eq!(child_ron(30, han), want, "han {han}");
        }
    }

    #[test]
    fn dealer_ron_1han_30fu() {
        let p = win_payment(base_points(30, 1), true, false, Some(Seat(2)));
        assert_eq!(
            p,
            Payment::Ron {
                from: Seat(2),
                amount: 1_500
            }
        );
    }

    #[test]
    fn tsumo_payments() {
        let b = base_points(30, 1);
        assert_eq!(
            win_payment(b, false, true, None),
            Payment::Tsumo {
                dealer_pays: 500,
                child_pays: 300
            }
        );
        assert_eq!(
            win_payment(b, true, true, None),
            Payment::Tsumo {
                dealer_pays: 500,
                child_pays: 500
            }
        );
    }

    #[test]
    fn honba_han_caps_at_three() {
        assert_eq!(honba_han(0), 0);
        assert_eq!(honba_han(2), 2);
        assert_eq!(honba_han(5), 3);
    }

    #[test]
    fn round_up_100_works() {
        assert_eq!(round_up_100(0), 0);
        assert_eq!(round_up_100(100), 100);
        assert_eq!(round_up_100(101), 200);
        assert_eq!(round_up_100(960), 1_000);
    }

    #[test]
    fn huge_han_saturates_without_panic() {
        assert_eq!(base_points(30, 200), i128::MAX);
        assert_eq!(base_points(20, 56), 20i128 << 58);
        assert_eq!(base_points(20, 100), 20i128 << 102);
        assert_eq!(base_points(20, 121), i128::MAX);
        assert!(matches!(
            win_payment(i128::MAX, true, false, Some(Seat(1))),
            Payment::Ron { .. }
        ));
        assert_eq!(base_points(0, 5), 0);
    }
}
