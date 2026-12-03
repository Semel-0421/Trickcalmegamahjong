//! Settlement of a finished round: win payments with pao, and exhaustive-draw noten payments
//! (09 sections 8-10).

use crate::ability::Personality;
use crate::ability::personality::scale_payment;
use crate::event::PaoYaku;
use crate::points::{Payment, base_points, honba_han, round_up_100, win_payment};
use crate::rules::consts::NOTEN_PENALTY_TOTAL;
use crate::tile::Seat;
use crate::win::WinResult;
use crate::yaku::{Yaku, han as yaku_han};

/// Personality context for the payment multiplier. Inactive when `abilities` is false.
#[derive(Clone, Copy, Debug, Default)]
pub struct PersonalityCtx {
    pub abilities: bool,
    pub seats: [Option<Personality>; 4],
}

impl PersonalityCtx {
    pub fn off() -> Self {
        Self::default()
    }

    fn scale(self, amount: i128, winner: Seat, payer: Seat) -> i128 {
        scale_payment(
            amount,
            self.abilities,
            self.seats[winner.0 as usize],
            self.seats[payer.0 as usize],
        )
    }
}

/// Point movement of one round, per seat. `delta` sums to `deposits_taken`: the winner's entry
/// already includes the riichi sticks taken from the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScoreDelta {
    pub delta: [i128; 4],
    pub deposits_taken: i128,
}

/// Atamahane: of several ron claimants only the first seat after the discarder wins.
pub fn pick_atamahane(from: Seat, claimants: &[Seat]) -> Option<Seat> {
    (1..4)
        .map(|k| Seat((from.0 + k) % 4))
        .find(|s| claimants.contains(s))
}

fn pao_yaku(p: PaoYaku) -> Yaku {
    match p {
        PaoYaku::Daisangen => Yaku::Daisangen,
        PaoYaku::Daisuushii => Yaku::Daisuushii,
        PaoYaku::Suukantsu => Yaku::Suukantsu,
    }
}

/// Settle a win. `from` is `None` for tsumo, else the discarder (or the kakan player).
/// `deposits` is every riichi stick on the table; the winner takes all of it.
/// `pao` lists the liabilities the winner's calls incurred; one only applies when its
/// yakuman is part of the result.
///
/// Pao (09 section 9): the liable base is the base points of the confirmed yakuman plus the
/// honba han, at the same fu. Its ron-style amount is paid by the liable seat alone (tsumo, or
/// the liable seat's own ron) or halved with the discarder (another seat's ron). The rest of
/// the base is settled as an ordinary win.
pub fn settle_win(
    winner: Seat,
    from: Option<Seat>,
    dealer: Seat,
    result: &WinResult,
    deposits: i128,
    pao: &[(PaoYaku, Seat)],
) -> ScoreDelta {
    settle_win_with(
        winner,
        from,
        dealer,
        result,
        deposits,
        pao,
        PersonalityCtx::off(),
    )
}

/// Adjustments applied after points and before the personality multiplier (A13).
/// A plain value leaves every payment unchanged.
#[derive(Clone, Debug, Default)]
pub struct PaymentMods {
    pub halve: [bool; 4],
    /// This payer's share is computed `han` higher. The difference is added.
    pub extra_han: [u32; 4],
    /// Like `extra_han`, but only when this seat is the discarder.
    pub extra_ron_han: [u32; 4],
    /// Fixed points this seat pays the winner, before personality.
    pub fixed: [i128; 4],
    /// Extra points split across the payers in their pre-personality payment ratio.
    /// The remainder goes to the lowest seat index. Personality does not scale it:
    /// the amount was already a settled payment.
    pub stored: i128,
    /// Ron only: the two seats who are not the discarder each pay half of the
    /// discarder's unadjusted ron amount.
    pub spread_ron: bool,
    pub spread_ron_skip: [bool; 4],
}

/// Like [`settle_win`], then applies the personality multiplier to each payment when enabled.
pub fn settle_win_with(
    winner: Seat,
    from: Option<Seat>,
    dealer: Seat,
    result: &WinResult,
    deposits: i128,
    pao: &[(PaoYaku, Seat)],
    personalities: PersonalityCtx,
) -> ScoreDelta {
    settle_win_adjusted(
        winner,
        from,
        dealer,
        result,
        deposits,
        pao,
        personalities,
        &PaymentMods::default(),
    )
}

/// [`settle_win_with`] plus payment adjustments.
#[allow(clippy::too_many_arguments)]
pub fn settle_win_adjusted(
    winner: Seat,
    from: Option<Seat>,
    dealer: Seat,
    result: &WinResult,
    deposits: i128,
    pao: &[(PaoYaku, Seat)],
    personalities: PersonalityCtx,
    pay: &PaymentMods,
) -> ScoreDelta {
    let w = winner.0 as usize;
    let winner_is_dealer = winner == dealer;
    let mut delta = [0i128; 4];

    let mut liabilities: Vec<(Seat, i128)> = Vec::new();
    let mut seen: Vec<PaoYaku> = Vec::new();
    for &(p, payer) in pao {
        if payer == winner || seen.contains(&p) {
            continue;
        }
        let y = pao_yaku(p);
        if !result.yaku.iter().any(|&(found, _)| found == y) {
            continue;
        }
        seen.push(p);
        let extra = if liabilities.is_empty() {
            honba_han(result.honba_han)
        } else {
            0
        };
        liabilities.push((payer, base_points(result.fu, yaku_han(y, false) + extra)));
    }
    let liable: i128 = liabilities
        .iter()
        .fold(0i128, |a, &(_, b)| a.saturating_add(b))
        .min(result.base);
    let rest = result.base - liable;

    // Ordinary part, then payment adjustments, then personality (A13).
    let mut ordinary = [0i128; 4];
    for s in 0..4u8 {
        if s == winner.0 {
            continue;
        }
        let seat = Seat(s);
        let raw = payer_share(rest, winner_is_dealer, from, dealer, seat);
        let mut amount = raw;
        let mut boost = pay.extra_han[s as usize];
        if from == Some(seat) {
            boost = boost.saturating_add(pay.extra_ron_han[s as usize]);
        }
        if boost > 0 {
            let boosted = boosted_base(rest, boost);
            let higher = payer_share(boosted, winner_is_dealer, from, dealer, seat);
            amount = amount.saturating_add(higher.saturating_sub(raw));
        }
        if pay.spread_ron
            && let Some(discarder) = from
            && seat != discarder
            && !pay.spread_ron_skip[s as usize]
        {
            let full = payer_share(rest, winner_is_dealer, from, dealer, discarder);
            amount = amount.saturating_add(round_up_100(full / 2));
        }
        if pay.halve[s as usize] {
            amount = round_up_100(amount / 2);
        }
        amount = amount.saturating_add(pay.fixed[s as usize]);
        ordinary[s as usize] = amount;
    }
    let mut stored_weights = ordinary;
    for s in 0..4u8 {
        if s == winner.0 {
            continue;
        }
        let seat = Seat(s);
        let scaled = personalities.scale(ordinary[s as usize], winner, seat);
        delta[s as usize] = delta[s as usize].saturating_sub(scaled);
    }

    // Liable part. Both halves of a split use the winner / liable-seat relation.
    // The discarder's own personality applies only to an ordinary (non-pao) payment.
    for (payer, base) in liabilities {
        let Payment::Ron { amount, .. } = win_payment(base, winner_is_dealer, false, Some(payer))
        else {
            unreachable!("a ron payment was requested")
        };
        match from {
            Some(d) if d != payer => {
                let half = round_up_100(amount / 2 + amount % 2);
                stored_weights[payer.0 as usize] =
                    stored_weights[payer.0 as usize].saturating_add(half);
                stored_weights[d.0 as usize] = stored_weights[d.0 as usize].saturating_add(half);
                let half = personalities.scale(half, winner, payer);
                delta[payer.0 as usize] = delta[payer.0 as usize].saturating_sub(half);
                delta[d.0 as usize] = delta[d.0 as usize].saturating_sub(half);
            }
            _ => {
                stored_weights[payer.0 as usize] =
                    stored_weights[payer.0 as usize].saturating_add(amount);
                delta[payer.0 as usize] = delta[payer.0 as usize]
                    .saturating_sub(personalities.scale(amount, winner, payer));
            }
        }
    }
    for (payment, stored_share) in delta
        .iter_mut()
        .zip(split_stored(pay.stored, &stored_weights))
    {
        *payment = payment.saturating_sub(stored_share);
    }

    delta[w] = delta
        .iter()
        .fold(deposits, |total, &payment| total.saturating_sub(payment));
    ScoreDelta {
        delta,
        deposits_taken: deposits,
    }
}

fn payer_share(
    base: i128,
    winner_is_dealer: bool,
    from: Option<Seat>,
    dealer: Seat,
    seat: Seat,
) -> i128 {
    match win_payment(base, winner_is_dealer, from.is_none(), from) {
        Payment::Tsumo {
            dealer_pays,
            child_pays,
        } => {
            if seat == dealer {
                dealer_pays
            } else {
                child_pays
            }
        }
        Payment::Ron { from, amount } => {
            if seat == from {
                amount
            } else {
                0
            }
        }
    }
}

fn boosted_base(base: i128, han: u32) -> i128 {
    let shift = han.min(16);
    match 1i128.checked_shl(shift).filter(|&factor| factor > 0) {
        Some(factor) => base.saturating_mul(factor),
        None => i128::MAX,
    }
}

/// Split `stored` by the positive payment weights. Remainder goes to the lowest seat.
fn split_stored(stored: i128, weights: &[i128; 4]) -> [i128; 4] {
    let mut shares = [0i128; 4];
    if stored <= 0 {
        return shares;
    }
    // shortcut: halve extreme weights before multiplying, revisit if score precision grows again.
    let mut weights = *weights;
    while weights
        .iter()
        .any(|&weight| weight > i128::MAX / stored.max(4))
    {
        weights = weights.map(|weight| weight / 2);
    }
    let weight: i128 = weights.iter().filter(|&&n| n > 0).copied().sum();
    if weight <= 0 {
        return shares;
    }
    let mut order: Vec<usize> = (0..4).filter(|&i| weights[i] > 0).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(i));
    let mut given = 0i128;
    for (n, &i) in order.iter().enumerate() {
        let share = if n + 1 == order.len() {
            stored.saturating_sub(given)
        } else {
            stored.saturating_mul(weights[i]) / weight
        };
        given = given.saturating_add(share);
        shares[i] = share;
    }
    shares
}

/// Noten payments of an exhaustive draw: 3,000,000 moves from noten to tenpai seats
/// (nothing when none or all are tenpai).
pub fn settle_draw(tenpai: [bool; 4]) -> ScoreDelta {
    let n = tenpai.iter().filter(|&&t| t).count() as i128;
    let mut delta = [0; 4];
    if n != 0 && n != 4 {
        for (d, &t) in delta.iter_mut().zip(&tenpai) {
            *d = if t {
                NOTEN_PENALTY_TOTAL / n
            } else {
                -NOTEN_PENALTY_TOTAL / (4 - n)
            };
        }
    }
    ScoreDelta {
        delta,
        deposits_taken: 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ability::Personality;

    fn result(yaku: Vec<(Yaku, u32)>, honba: u32, fu: u32) -> WinResult {
        let han: u32 = yaku.iter().map(|y| y.1).sum::<u32>() + honba_han(honba);
        WinResult {
            yaku,
            dora: 0,
            red: 0,
            ura: 0,
            honba_han: honba_han(honba),
            han,
            fu,
            base: base_points(fu, han),
            wait: None,
            kotsu: 0,
            shuntsu: 0,
            bodies: Vec::new(),
        }
    }

    fn riichi_30fu_1han() -> WinResult {
        result(vec![(Yaku::Riichi, 1)], 0, 30)
    }

    #[test]
    fn atamahane_first_seat_wins() {
        // discarder seat 0; seats 2 and 3 both claim: seat 2 is first after the discarder
        let winner = pick_atamahane(Seat(0), &[Seat(3), Seat(2)]).unwrap();
        assert_eq!(winner, Seat(2));
        let r = riichi_30fu_1han();
        let s = settle_win(winner, Some(Seat(0)), Seat(1), &r, 2_000_000, &[]);
        // seat 2 is a child: ron 1,000; deposits on top; seat 3 untouched
        assert_eq!(s.delta, [-1_000, 0, 1_000 + 2_000_000, 0]);
        assert_eq!(pick_atamahane(Seat(3), &[Seat(0), Seat(1)]), Some(Seat(0)));
        assert_eq!(pick_atamahane(Seat(0), &[]), None);
    }

    #[test]
    fn winner_takes_deposits() {
        let s = settle_win(Seat(1), None, Seat(0), &riichi_30fu_1han(), 3_000_000, &[]);
        assert_eq!(s.deposits_taken, 3_000_000);
        assert_eq!(s.delta, [-500, 500 + 300 + 300 + 3_000_000, -300, -300]);
    }

    #[test]
    fn noten_payments() {
        let m = 1_000_000;
        assert_eq!(
            settle_draw([true, false, false, false]).delta,
            [3 * m, -m, -m, -m]
        );
        assert_eq!(
            settle_draw([false, true, false, true]).delta,
            [-1_500_000, 1_500_000, -1_500_000, 1_500_000]
        );
        assert_eq!(
            settle_draw([true, true, true, false]).delta,
            [m, m, m, -3 * m]
        );
        assert_eq!(settle_draw([false; 4]).delta, [0; 4]);
        assert_eq!(settle_draw([true; 4]).delta, [0; 4]);
    }

    #[test]
    fn pao_tsumo_09_example() {
        // dealer seat 0; seat 1 tsumo, daisangen + 3 yakuhai = 16 han 40 fu; pao seat 2.
        let r = result(
            vec![
                (Yaku::Daisangen, 13),
                (Yaku::Haku, 1),
                (Yaku::Hatsu, 1),
                (Yaku::Chun, 1),
            ],
            0,
            40,
        );
        assert_eq!(r.han, 16);
        let s = settle_win(
            Seat(1),
            None,
            Seat(0),
            &r,
            0,
            &[(PaoYaku::Daisangen, Seat(2))],
        );
        assert_eq!(s.delta[0], -18_350_100);
        assert_eq!(s.delta[2], -14_418_000);
        assert_eq!(s.delta[3], -9_175_100);
        assert_eq!(s.delta[1], 18_350_100 + 14_418_000 + 9_175_100);
        assert_eq!(s.delta.iter().sum::<i128>(), 0);
    }

    #[test]
    fn pao_ron_by_other_splits_half() {
        // single yakuman, child winner: ron 5,242,900, halves rounded up to 100 each
        let r = result(vec![(Yaku::Daisangen, 13)], 0, 40);
        let s = settle_win(
            Seat(1),
            Some(Seat(3)),
            Seat(0),
            &r,
            0,
            &[(PaoYaku::Daisangen, Seat(2))],
        );
        assert_eq!(s.delta[2], -2_621_500);
        assert_eq!(s.delta[3], -2_621_500);
        assert_eq!(s.delta[0], 0);
        assert_eq!(s.delta[1], 5_243_000);
        // the liable seat's own ron: it pays all
        let s = settle_win(
            Seat(1),
            Some(Seat(2)),
            Seat(0),
            &r,
            0,
            &[(PaoYaku::Daisangen, Seat(2))],
        );
        assert_eq!(s.delta[2], -5_242_900);
    }

    #[test]
    fn stored_payment_is_collected_from_responsibility_payers() {
        let result = result(vec![(Yaku::Daisangen, 13)], 0, 40);
        let pao = [(PaoYaku::Daisangen, Seat(2))];
        let baseline = settle_win(Seat(1), Some(Seat(3)), Seat(0), &result, 0, &pao);
        let with_stored = settle_win_adjusted(
            Seat(1),
            Some(Seat(3)),
            Seat(0),
            &result,
            0,
            &pao,
            PersonalityCtx::off(),
            &PaymentMods {
                stored: 1_000,
                ..PaymentMods::default()
            },
        );
        let extra =
            std::array::from_fn::<_, 4, _>(|seat| with_stored.delta[seat] - baseline.delta[seat]);
        assert_eq!(extra, [0, 1_000, -500, -500]);
    }

    #[test]
    fn tsumo_per_payer() {
        // Child winner Pure, 1 han 30 fu tsumo: base dealer 500 / children 300 / 300.
        let r = riichi_30fu_1han();
        let ctx = PersonalityCtx {
            abilities: true,
            seats: [
                Some(Personality::Cool), // dealer
                Some(Personality::Pure), // winner
                Some(Personality::Mad),  // child
                Some(Personality::Pure), // child
            ],
        };
        let s = settle_win_with(Seat(1), None, Seat(0), &r, 0, &[], ctx);
        assert_eq!(s.delta[0], -600); // 500 × 1.2
        assert_eq!(s.delta[2], -300); // 300 × 0.9 → 270 → 300
        assert_eq!(s.delta[3], -300); // 300 × 1.0
        assert_eq!(s.delta[1], 600 + 300 + 300);

        // 3 han so ×0.9 does not round back onto the unscaled hundred.
        let bigger = result(vec![(Yaku::Riichi, 1)], 2, 30);
        let s = settle_win_with(Seat(1), None, Seat(0), &bigger, 0, &[], ctx);
        assert_eq!(s.delta[0], -2_400); // 2,000 × 1.2
        assert_eq!(s.delta[2], -900); // 1,000 × 0.9
        assert_eq!(s.delta[3], -1_000);
        assert_eq!(s.delta[1], 2_400 + 900 + 1_000);

        let mut missing = ctx;
        missing.seats[0] = None;
        let s = settle_win_with(Seat(1), None, Seat(0), &r, 0, &[], missing);
        assert_eq!(s.delta[0], -500);

        let off = PersonalityCtx {
            abilities: false,
            seats: ctx.seats,
        };
        let s = settle_win_with(Seat(1), None, Seat(0), &r, 0, &[], off);
        assert_eq!(s.delta[0], -500);
    }

    #[test]
    fn deposits_not_multiplied() {
        let r = riichi_30fu_1han();
        let ctx = PersonalityCtx {
            abilities: true,
            seats: [
                Some(Personality::Cool),
                Some(Personality::Pure),
                Some(Personality::Mad),
                Some(Personality::Pure),
            ],
        };
        let s = settle_win_with(Seat(1), None, Seat(0), &r, 3_000_000, &[], ctx);
        assert_eq!(s.deposits_taken, 3_000_000);
        assert_eq!(s.delta[0], -600);
        assert_eq!(s.delta[2], -300);
        assert_eq!(s.delta[3], -300);
        assert_eq!(s.delta[1], 600 + 300 + 300 + 3_000_000);
        assert_eq!(s.delta.iter().sum::<i128>(), 3_000_000);
    }

    #[test]
    fn pao_portion_uses_liable_seat() {
        // Child Pure, liable Cool, discarder Mad. Both halves use Pure>Cool.
        let r = result(vec![(Yaku::Daisangen, 13)], 0, 40);
        let ctx = PersonalityCtx {
            abilities: true,
            seats: [
                Some(Personality::Cheerful),
                Some(Personality::Pure),
                Some(Personality::Cool),
                Some(Personality::Mad),
            ],
        };
        let s = settle_win_with(
            Seat(1),
            Some(Seat(3)),
            Seat(0),
            &r,
            0,
            &[(PaoYaku::Daisangen, Seat(2))],
            ctx,
        );
        assert_eq!(s.delta[2], -3_145_800);
        assert_eq!(s.delta[3], -3_145_800);
        assert_eq!(s.delta[0], 0);
        assert_eq!(s.delta[1], 6_291_600);

        let mut missing = ctx;
        missing.seats[2] = None;
        let s = settle_win_with(
            Seat(1),
            Some(Seat(3)),
            Seat(0),
            &r,
            0,
            &[(PaoYaku::Daisangen, Seat(2))],
            missing,
        );
        assert_eq!(s.delta[2], -2_621_500);
        assert_eq!(s.delta[3], -2_621_500);

        let s = settle_win_with(
            Seat(1),
            None,
            Seat(0),
            &r,
            0,
            &[(PaoYaku::Daisangen, Seat(2))],
            ctx,
        );
        assert_eq!(s.delta[2], -6_291_500);
        assert_eq!(s.delta[0], 0);
        assert_eq!(s.delta[3], 0);
        assert_eq!(s.delta[1], 6_291_500);
    }

    #[test]
    fn pao_suukantsu_only_on_daiminkan() {
        // The round records a Suukantsu liability only when the 4th kan is a daiminkan
        // (Round::track_pao); settlement applies a liability only when its yakuman is in the
        // result. Without a recorded liability the win is an ordinary tsumo.
        let r = result(vec![(Yaku::Suukantsu, 13)], 0, 40);
        let liable = settle_win(
            Seat(1),
            None,
            Seat(0),
            &r,
            0,
            &[(PaoYaku::Suukantsu, Seat(2))],
        );
        assert_eq!(liable.delta[2], -5_242_900);
        assert_eq!(liable.delta[0], 0);
        assert_eq!(liable.delta[3], 0);
        let ordinary = settle_win(Seat(1), None, Seat(0), &r, 0, &[]);
        assert_eq!(ordinary.delta[0], -2_621_500);
        assert!(ordinary.delta[2] < 0 && ordinary.delta[3] < 0);
        // a liability whose yakuman is not in the result is ignored
        let other = result(vec![(Yaku::Riichi, 1)], 0, 30);
        let ignored = settle_win(
            Seat(1),
            None,
            Seat(0),
            &other,
            0,
            &[(PaoYaku::Suukantsu, Seat(2))],
        );
        assert_eq!(ignored.delta[2], -300);
    }

    #[test]
    fn payment_adjustments_conserve() {
        let mut x = 1u64;
        for _ in 0..40 {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1);
            let han = (x % 6) as u32 + 1;
            let r = result(vec![(Yaku::Riichi, 1)], han, 30);
            let winner = Seat((x % 4) as u8);
            let tsumo = x.is_multiple_of(2);
            let from = if tsumo {
                None
            } else {
                Some(Seat((winner.0 + 1 + (x % 3) as u8) % 4))
            };
            let mut pay = PaymentMods::default();
            pay.halve[(x as usize) % 4] = x.is_multiple_of(5);
            pay.extra_han[((x >> 3) as usize) % 4] = (x % 3) as u32;
            pay.extra_ron_han[((x >> 7) as usize) % 4] = ((x >> 1) % 3) as u32;
            pay.fixed[((x >> 5) as usize) % 4] = ((x % 4) as i128) * 500_000;
            pay.stored = ((x % 7) as i128) * 1_000;
            pay.spread_ron = from.is_some() && x.is_multiple_of(3);
            let d = settle_win_adjusted(
                winner,
                from,
                Seat(0),
                &r,
                1_000,
                &[],
                PersonalityCtx::off(),
                &pay,
            );
            assert_eq!(d.delta.iter().sum::<i128>(), d.deposits_taken);
            assert!(d.delta[winner.0 as usize] >= 0);
            for s in 0..4 {
                if s != winner.0 as usize {
                    assert!(d.delta[s] <= 0);
                }
            }
        }
    }

    #[test]
    fn each_payment_effect_conserves() {
        let mut x = 7u64;
        for effect in 0..6 {
            for _ in 0..24 {
                x = x.wrapping_mul(6364136223846793005).wrapping_add(1);
                let han = (x % 8) as u32 + 1;
                let fu = 20 + ((x >> 2) % 6) as u32 * 2;
                let r = result(vec![(Yaku::Riichi, 1)], han, fu);
                let winner = Seat((x % 4) as u8);
                let tsumo = effect != 5 && x.is_multiple_of(2);
                let from = if tsumo {
                    None
                } else {
                    Some(Seat((winner.0 + 1 + (x % 3) as u8) % 4))
                };
                let mut pay = PaymentMods::default();
                match effect {
                    0 => pay.halve[(x as usize) % 4] = true,
                    1 => pay.extra_han[((x >> 3) as usize) % 4] = 1 + (x % 2) as u32,
                    2 => pay.extra_ron_han[((x >> 4) as usize) % 4] = 1,
                    3 => pay.fixed[((x >> 5) as usize) % 4] = 500_000,
                    4 => pay.stored = 1_000 + ((x % 9) as i128) * 100,
                    _ => pay.spread_ron = from.is_some(),
                }
                let d = settle_win_adjusted(
                    winner,
                    from,
                    Seat((x % 4) as u8),
                    &r,
                    1_000_000,
                    &[],
                    PersonalityCtx::off(),
                    &pay,
                );
                assert_eq!(d.delta.iter().sum::<i128>(), d.deposits_taken);
                for s in 0..4 {
                    if s != winner.0 as usize {
                        assert!(d.delta[s] <= 0);
                    }
                }
            }
        }
    }
}
