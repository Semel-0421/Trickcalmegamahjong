//! Local yakuman (09 section 6.3). Switched-off ones are never returned.

use super::{Analysis, Yaku};
use crate::rules::LocalYakumanSet;

/// Seven pairs 22 33 44 55 66 77 88 of the suit starting at index `start`.
fn wheel(an: &Analysis, start: usize) -> bool {
    an.counts.iter().enumerate().all(|(k, &c)| {
        let want = if (start + 1..=start + 7).contains(&k) {
            2
        } else {
            0
        };
        c == want
    })
}

pub(super) fn detect(an: &Analysis, set: &LocalYakumanSet, out: &mut Vec<Yaku>) {
    let ctx = an.ctx;
    let man_sum: u32 = an
        .counts
        .iter()
        .enumerate()
        .map(|(k, &c)| if k < 9 { (k as u32 + 1) * c as u32 } else { 0 })
        .sum();
    let mut checks = vec![
        (set.renhou && ctx.renhou, Yaku::Renhou),
        (
            set.sekijou_sannen && ctx.double_riichi && (ctx.haitei || ctx.houtei),
            Yaku::SekijouSannen,
        ),
        (set.daisuurin && wheel(an, 0), Yaku::Daisuurin),
        (set.daisharin && wheel(an, 9), Yaku::Daisharin),
        (set.daichikurin && wheel(an, 18), Yaku::Daichikurin),
        (
            set.benikujaku && an.all_tiles(|k| matches!(k.0, 18 | 22 | 24 | 26 | 33)),
            Yaku::Benikujaku,
        ),
        (
            set.hyakumangoku && an.all_tiles(|k| k.0 < 9) && man_sum >= 100,
            Yaku::Hyakumangoku,
        ),
        (
            set.kokuiisou && an.all_tiles(|k| matches!(k.0, 10 | 12 | 16 | 27..=30)),
            Yaku::Kokuiisou,
        ),
        (
            set.daichisei && an.is_chiitoi() && an.all_tiles(|k| k.is_honor()),
            Yaku::Daichisei,
        ),
    ];
    if an.is_standard() {
        // kinmonkyou: 123 345 567 789 of one suit, closed, any pair
        let mut lows: Vec<u8> = an.shuntsu().map(|g| g.kind.0).collect();
        lows.sort_unstable();
        let suit = lows.first().map(|l| l / 9);
        let kin = an.menzen
            && lows.len() == 4
            && lows.iter().all(|l| Some(l / 9) == suit)
            && lows.iter().map(|l| l % 9).eq([0, 2, 4, 6]);
        checks.push((set.kinmonkyou && kin, Yaku::Kinmonkyou));
        // suurenkou: four consecutive koutsu of one suit (kans included)
        let mut ks: Vec<u8> = an.koutsu().map(|g| g.kind.0).collect();
        ks.sort_unstable();
        let suuren = ks.len() == 4
            && ks[0] < 27
            && ks.iter().all(|k| k / 9 == ks[0] / 9)
            && ks.windows(2).all(|w| w[1] == w[0] + 1);
        checks.push((set.suurenkou && suuren, Yaku::Suurenkou));
    }
    out.extend(checks.into_iter().filter(|(on, _)| *on).map(|(_, y)| y));
}
