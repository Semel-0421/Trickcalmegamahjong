// Bundle 1: one met and one not-met test per apostle added in M7 Task 1.
//
// Honba is 3 so a payment reduction still leaves han. `no_dora` makes east the
// only indicator dora. A child who has not drawn has `draws` set to 1 so the
// ron is not renhou.
//
// First round (사리/레비): before the dealer's second discard. That discard
// itself is outside. Other seats' discards do not close it.
//
// Neti's dora count follows the indicators in force now. A later indicator
// recounts tiles already in her river (`neti_later_dora_recounts_old_discards`).

use crate::points::round_up_100;

const PINFU: &str = "234m456p678s34s55p";
const PINFU_DEAL: &str = "147m258p369s2s123z";
const ITTSU: &str = "123m456m789m222p9s";
const SANSHOKU: &str = "123m123p123s222z9s";
const CHIN: &str = "123m456m789m222m9m";
const DEAL9M: &str = "147p258s369s9m123z";
const HON_PIN: &str = "123p456p789p555z9p";
const DEAL9P: &str = "147m258s369s9p123z";
const HON_MAN: &str = "123m456m789m555z9m";
const IIPEI: &str = "112233m456p78s99s";
const DEAL6S: &str = "147m258p369s6s123z";
const K3: &str = "111m222p333s456m9s";
const K4: &str = "111m222m333m5z";
const DEAL5Z: &str = "147p258s369s5z123z";
const EAST: &str = "123m456m789m555z1z";
const ONE: &str = "123456789m1112z";
const TWO: &str = "123456789p111m1z";
const SOU: &str = "123s456s789s555z9s";
const HATSU: &str = "123s456s222s666z9s";
const PLAIN: &str = "123m456p789s555z9s";
const NICOLE: &str = "123m555z666z777z9m";
const INKL: &str = "222p444p888p123p9p";
const ARAG: &str = "111p456m789m555z9s";
const OPEN7: &str = "789m555z9s";
const OPEN4: &str = "555z9s";
const OPEN10: &str = "456m789m555z9s";
const PONS: &str = "555z789m9s";
const MAESTRO: &str = "23456m345p456s99s";
const DEAL4M: &str = "147p258s369s4m123z";
const CHII: &str = "1122m3344p5566s7z";
const DEAL7Z: &str = "147m258p369s7z123z";
const BUTTER: &str = "789m55p99s";
const LONG: &str = "1z2z3z4z5z6z7z1p2p3p4p5p6p7p8p9p1s2s3s";
const SHORT: &str = "2z6z";

struct RonCase {
    apostle: &'static str,
    seat: u8,
    hands: [&'static str; 4],
    live: &'static str,
    win: &'static str,
    winner: u8,
    prep: fn(&mut Round),
    mid: fn(&mut Round),
    delta: i32,
    fired: bool,
    sp_start: u8,
    sp_after: u8,
}

fn nop(_: &mut Round) {}

fn haku_dora(r: &mut Round) {
    // Chun indicator: haku is dora. North ura: east, absent from the haku hand.
    r.wall.set_indicators(TileId(133), TileId(121));
}

fn rich_payer(r: &mut Round) {
    r.scores[0] = consts::START_SCORE + 1_000;
}

fn poor_payer(r: &mut Round) {
    r.scores[0] = consts::START_SCORE / 2;
}

fn seat2_leads(r: &mut Round) {
    r.scores[2] = consts::START_SCORE + 5_000;
}

fn dealer_second_discard(r: &mut Round) {
    // `play` discards from the dealer, so one previous discard makes that the second.
    r.discards[0] = 1;
}

fn payer_riichi(r: &mut Round) {
    r.riichi[0] = true;
}

fn winner1_riichi(r: &mut Round) {
    r.riichi[1] = true;
}

fn dora_thrown(r: &mut Round) {
    // East is the indicator dora after `no_dora`. Called or not, it stays a discard.
    r.rivers[1].push(ghost(TileId(27 * 4 + 1)));
}

fn prior_nine(r: &mut Round) {
    // Third copy of 9s. The dealt hands take the first two.
    r.rivers[2].push(ghost(TileId(107)));
}

fn dozen(r: &mut Round) {
    for _ in 0..12 {
        r.rivers[1].push(ghost(TileId(132)));
    }
}

fn suji6(r: &mut Round) {
    r.rivers[1].push(ghost(TileId(23 * 4 + 1)));
}

fn not_suji(r: &mut Round) {
    r.rivers[1].push(ghost(TileId(22 * 4 + 1)));
}

fn chase(r: &mut Round) {
    r.riichi_order.push(Seat(1));
    r.riichi_order.push(Seat(0));
}

fn two_riichi(r: &mut Round) {
    r.riichi[2] = true;
    r.riichi[3] = true;
}

fn mark_declare(r: &mut Round) {
    r.rivers[0].last_mut().expect("discard").riichi_declare = true;
}

fn not_east_dora(r: &mut Round) {
    // 8p indicator: dora is 9p, which IDLE9 does not hold.
    r.wall.set_indicators(TileId(16 * 4 + 1), TileId(121));
}

fn chi_at(low: u8, from: u8) -> Meld {
    let mut tiles = [
        TileId(low * 4 + 1),
        TileId((low + 1) * 4 + 1),
        TileId((low + 2) * 4 + 1),
    ];
    tiles.sort();
    Meld::Chi {
        tiles,
        called: TileId((low + 1) * 4 + 1),
        from: Seat(from),
    }
}

fn pon_kind(kind: u8, from: u8) -> Meld {
    let tiles = [
        TileId(kind * 4 + 1),
        TileId(kind * 4 + 2),
        TileId(kind * 4 + 3),
    ];
    Meld::Pon {
        tiles,
        called: tiles[0],
        from: Seat(from),
    }
}

fn w1_two(r: &mut Round) {
    r.melds[1] = vec![chi_at(9, 0), chi_at(18, 0)];
}

fn w3_two(r: &mut Round) {
    r.melds[3] = vec![chi_at(9, 0), chi_at(18, 0)];
}

fn w1_three(r: &mut Round) {
    r.melds[1] = vec![chi_at(0, 0), chi_at(3, 0), chi_at(15, 0)];
}

fn w1_two_chi_only(r: &mut Round) {
    r.melds[1] = vec![chi_at(9, 0), chi_at(18, 0)];
}

fn w1_pons(r: &mut Round) {
    r.melds[1] = vec![pon_kind(1, 0), pon_kind(2, 0)];
}

fn w1_from_other(r: &mut Round) {
    r.melds[1] = vec![chi_at(9, 2), chi_at(18, 2)];
}

fn w2_one(r: &mut Round) {
    r.melds[2] = vec![chi_at(9, 0)];
}

fn w1_one(r: &mut Round) {
    r.melds[1] = vec![chi_at(9, 0)];
}

fn w1_pon4(r: &mut Round) {
    r.melds[1] = vec![pon_kind(12, 0)];
}

fn payer_two(r: &mut Round) {
    r.melds[0] = vec![chi_at(9, 1), chi_at(18, 1)];
}

fn payer_one(r: &mut Round) {
    r.melds[0] = vec![chi_at(9, 1)];
}

fn others_open(r: &mut Round) {
    r.melds[0] = vec![chi_at(9, 1)];
    r.melds[2] = vec![chi_at(18, 0)];
    r.melds[3] = vec![chi_at(0, 0)];
}

fn two_others(r: &mut Round) {
    r.melds[0] = vec![chi_at(9, 1)];
    r.melds[2] = vec![chi_at(18, 0)];
}

fn butter_open(r: &mut Round) {
    r.melds[1] = vec![chi_at(0, 0), chi_at(3, 0)];
}

fn ghost(tile: TileId) -> RiverTile {
    RiverTile {
        tile,
        tsumogiri: false,
        riichi_declare: false,
        called_by: None,
        face_down: None,
    }
}

fn ron_deltas(base: i64, winner: u8, from: u8, deposits: i64) -> [i64; 4] {
    let factor = if winner == 0 { 6 } else { 4 };
    let amount = round_up_100(base.saturating_mul(factor));
    let mut deltas = [0i64; 4];
    deltas[from as usize] -= amount;
    deltas[winner as usize] += amount + deposits;
    deltas
}

fn tsumo_deltas(base: i64) -> [i64; 4] {
    let each = round_up_100(base.saturating_mul(2));
    [each * 3, -each, -each, -each]
}

fn take_ron(r: &mut Round, winner: u8) -> Vec<Event> {
    for _ in 0..4 {
        if has(r, winner, Action::Ron) {
            return act(r, winner, Action::Ron);
        }
        let mut stepped = false;
        for s in 0..4u8 {
            if s != winner && has(r, s, Action::Pass) {
                act(r, s, Action::Pass);
                stepped = true;
                break;
            }
        }
        if !stepped {
            break;
        }
    }
    panic!("seat {winner} was not offered ron");
}

fn play(c: &RonCase, apostle: bool) -> (Round, Vec<Event>) {
    let (mut r, _) = fresh(c.hands, c.live, 0);
    no_dora(&mut r);
    r.honba = 3;
    if c.winner != 0 {
        r.draws[c.winner as usize] = 1;
    }
    (c.prep)(&mut r);
    if apostle {
        let mut names = [None; 4];
        names[c.seat as usize] = Some(c.apostle);
        r.test_arm(names, c.sp_start);
    }
    let tile = tile(&r, 0, c.win);
    act(&mut r, 0, Action::Discard(tile));
    (c.mid)(&mut r);
    let ev = take_ron(&mut r, c.winner);
    (r, ev)
}

fn score_ron(c: RonCase) {
    let (r, ev) = play(&c, true);
    let (_, plain) = play(&c, false);
    let (deltas, res) = expect_win(&ev);
    let (_, base) = expect_win(&plain);
    assert_eq!(
        res.han as i32,
        base.han as i32 + c.delta,
        "{} han {:?} vs {:?}",
        c.apostle,
        res.yaku,
        base.yaku
    );
    assert_eq!(res.fu, base.fu, "{} fu", c.apostle);
    assert_eq!(res.base, base_points(res.fu, res.han), "{}", c.apostle);
    assert_eq!(
        deltas,
        ron_deltas(res.base, c.winner, 0, 0),
        "{} points",
        c.apostle
    );
    assert_eq!(
        ability_fired(&ev, Seat(c.seat), c.apostle),
        c.fired,
        "{}",
        c.apostle
    );
    assert_eq!(r.ability[c.seat as usize].sp, c.sp_after, "{}", c.apostle);
}

macro_rules! pair {
    ($met:ident, $miss:ident, $ap:literal, $seat:expr, $d:expr,
        $h:expr, $live:expr, $tile:expr, $w:expr, $prep:expr, $mid:expr,
        $h2:expr, $live2:expr, $tile2:expr, $w2:expr, $prep2:expr, $mid2:expr) => {
        #[test]
        fn $met() {
            score_ron(RonCase {
                apostle: $ap,
                seat: $seat,
                hands: $h,
                live: $live,
                win: $tile,
                winner: $w,
                prep: $prep,
                mid: $mid,
                delta: $d,
                fired: true,
                sp_start: 100,
                sp_after: 0,
            });
        }
        #[test]
        fn $miss() {
            score_ron(RonCase {
                apostle: $ap,
                seat: $seat,
                hands: $h2,
                live: $live2,
                win: $tile2,
                winner: $w2,
                prep: $prep2,
                mid: $mid2,
                delta: 0,
                fired: false,
                sp_start: 100,
                sp_after: 100,
            });
        }
    };
}

fn leader_elsewhere(r: &mut Round) {
    haku_dora(r);
    seat2_leads(r);
}

fn miss(
    apostle: &'static str,
    hands: [&'static str; 4],
    live: &'static str,
    win: &'static str,
    prep: fn(&mut Round),
) {
    score_ron(RonCase {
        apostle,
        seat: 1,
        hands,
        live,
        win,
        winner: 1,
        prep,
        mid: nop,
        delta: 0,
        fired: false,
        sp_start: 100,
        sp_after: 100,
    });
}

pair!(
    ricotta_condition_met,
    ricotta_condition_not_met,
    "리코타",
    1,
    2,
    [PINFU_DEAL, PINFU, IDLE, IDLE],
    SHORT,
    "2s",
    1,
    rich_payer,
    nop,
    [PINFU_DEAL, PINFU, IDLE, IDLE],
    SHORT,
    "2s",
    1,
    nop,
    nop
);
pair!(
    eshur_condition_met,
    eshur_condition_not_met,
    "에슈르",
    1,
    2,
    [IDLE9, K3, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    nop,
    nop,
    [DEAL7Z, CHII, IDLE, IDLE],
    SHORT,
    "7z",
    1,
    nop,
    nop
);
pair!(
    polang_condition_met,
    polang_condition_not_met,
    "폴랑",
    1,
    2,
    [IDLE9, ITTSU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    nop,
    nop,
    [IDLE9, PLAIN, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    nop,
    nop
);
pair!(
    kanta_condition_met,
    kanta_condition_not_met,
    "칸타",
    1,
    2,
    [IDLE9, SANSHOKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    nop,
    nop,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    nop,
    nop
);
pair!(
    patra_condition_met,
    patra_condition_not_met,
    "파트라",
    1,
    2,
    [PINFU_DEAL, PINFU, IDLE, IDLE],
    SHORT,
    "2s",
    1,
    nop,
    payer_riichi,
    [PINFU_DEAL, PINFU, IDLE, IDLE],
    SHORT,
    "2s",
    1,
    nop,
    nop
);
pair!(
    cui_condition_met,
    cui_condition_not_met,
    "큐이",
    3,
    2,
    [PINFU_DEAL, IDLE, IDLE, PINFU],
    SHORT,
    "2s",
    3,
    nop,
    nop,
    [PINFU_DEAL, PINFU, IDLE, IDLE],
    SHORT,
    "2s",
    1,
    nop,
    nop
);
pair!(
    rupo_condition_met,
    rupo_condition_not_met,
    "루포",
    1,
    2,
    [PINFU_DEAL, PINFU, IDLE, IDLE],
    SHORT,
    "2s",
    1,
    nop,
    nop,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    nop,
    nop
);
pair!(
    diana_condition_met,
    diana_condition_not_met,
    "디아나",
    3,
    2,
    [IDLE9, IDLE, IDLE, OPEN7],
    SHORT,
    "9s",
    3,
    w3_two,
    nop,
    [IDLE9, OPEN7, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    w1_two,
    nop
);
pair!(
    mings_condition_met,
    mings_condition_not_met,
    "밍스",
    1,
    2,
    [IDLE9, OPEN4, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    w1_three,
    nop,
    [IDLE9, OPEN7, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    w1_two_chi_only,
    nop
);
pair!(
    yumimi_condition_met,
    yumimi_condition_not_met,
    "유미미",
    2,
    2,
    [IDLE9, IDLE, OPEN10, IDLE],
    SHORT,
    "9s",
    2,
    w2_one,
    nop,
    [IDLE9, OPEN10, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    w1_one,
    nop
);
pair!(
    chopi_condition_met,
    chopi_condition_not_met,
    "쵸피",
    1,
    2,
    [IDLE9, PONS, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    w1_pons,
    nop,
    [IDLE9, OPEN7, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    w1_two,
    nop
);
pair!(
    rone_mayor_condition_met,
    rone_mayor_condition_not_met,
    "로네(시장)",
    1,
    2,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    two_riichi,
    nop,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    nop,
    nop
);
pair!(
    cache_condition_met,
    cache_condition_not_met,
    "캐시",
    1,
    2,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    nop,
    mark_declare,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    nop,
    nop
);
pair!(
    taida_condition_met,
    taida_condition_not_met,
    "타이다",
    1,
    2,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    nop,
    nop,
    [IDLE9, HAKU, IDLE, IDLE],
    LONG,
    "9s",
    1,
    nop,
    nop
);
pair!(
    rage_condition_met,
    rage_condition_not_met,
    "레이지",
    1,
    2,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    nop,
    nop,
    [PINFU_DEAL, PINFU, IDLE, IDLE],
    SHORT,
    "2s",
    1,
    nop,
    nop
);
pair!(
    maestro_condition_met,
    maestro_condition_not_met,
    "마에스트로 2호",
    1,
    2,
    [DEAL4M, MAESTRO, IDLE, IDLE],
    SHORT,
    "4m",
    1,
    nop,
    nop,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    nop,
    nop
);
pair!(
    ifrit_condition_met,
    ifrit_condition_not_met,
    "이프리트",
    1,
    2,
    [DEAL9M, HON_MAN, IDLE, IDLE],
    SHORT,
    "9m",
    1,
    nop,
    nop,
    [DEAL9P, HON_PIN, IDLE, IDLE],
    SHORT,
    "9p",
    1,
    nop,
    nop
);
pair!(
    nicole_condition_met,
    nicole_condition_not_met,
    "니콜",
    1,
    2,
    [DEAL9M, NICOLE, IDLE, IDLE],
    SHORT,
    "9m",
    1,
    nop,
    nop,
    [DEAL9M, HON_MAN, IDLE, IDLE],
    SHORT,
    "9m",
    1,
    nop,
    nop
);
pair!(
    inkl_condition_met,
    inkl_condition_not_met,
    "잉클",
    1,
    3,
    [DEAL9P, INKL, IDLE, IDLE],
    SHORT,
    "9p",
    1,
    nop,
    nop,
    [DEAL9P, HON_PIN, IDLE, IDLE],
    SHORT,
    "9p",
    1,
    nop,
    nop
);
pair!(
    meluna_condition_met,
    meluna_condition_not_met,
    "멜루나",
    1,
    3,
    [IDLE9, HATSU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    nop,
    nop,
    [IDLE9, SOU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    nop,
    nop
);
pair!(
    blanche_condition_met,
    blanche_condition_not_met,
    "블랑셰",
    1,
    3,
    [DEAL9M, CHIN, IDLE, IDLE],
    SHORT,
    "9m",
    1,
    nop,
    nop,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    nop,
    nop
);
pair!(
    aurora_condition_met,
    aurora_condition_not_met,
    "오로라",
    3,
    2,
    [DEAL9P, IDLE, IDLE, HON_PIN],
    SHORT,
    "9p",
    3,
    nop,
    nop,
    [DEAL9P, HON_PIN, IDLE, IDLE],
    SHORT,
    "9p",
    1,
    nop,
    nop
);
pair!(
    arco_condition_met,
    arco_condition_not_met,
    "아르코",
    1,
    2,
    [DEAL9M, CHIN, IDLE, IDLE],
    SHORT,
    "9m",
    1,
    poor_payer,
    nop,
    [DEAL9M, CHIN, IDLE, IDLE],
    SHORT,
    "9m",
    1,
    nop,
    nop
);
pair!(
    lim_condition_met,
    lim_condition_not_met,
    "림",
    1,
    1,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    prior_nine,
    nop,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    nop,
    nop
);
pair!(
    beru_condition_met,
    beru_condition_not_met,
    "베루",
    1,
    2,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    dozen,
    nop,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    nop,
    nop
);
pair!(
    mejong_condition_met,
    mejong_condition_not_met,
    "메죵",
    1,
    2,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    suji6,
    nop,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    not_suji,
    nop
);
pair!(
    sari_condition_met,
    sari_condition_not_met,
    "사리",
    1,
    2,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    nop,
    nop,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    dealer_second_discard,
    nop
);
pair!(
    rebi_condition_met,
    rebi_condition_not_met,
    "레비",
    1,
    3,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    nop,
    nop,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    dealer_second_discard,
    nop
);
pair!(
    sherum_condition_met,
    sherum_condition_not_met,
    "셰럼",
    1,
    2,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    payer_one,
    nop,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    nop,
    nop
);
pair!(
    velvet_condition_met,
    velvet_condition_not_met,
    "벨벳",
    1,
    2,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    chase,
    nop,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    nop,
    nop
);
pair!(
    asana_condition_met,
    asana_condition_not_met,
    "아사나",
    1,
    2,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    nop,
    nop,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    winner1_riichi,
    nop
);
pair!(
    picora_condition_met,
    picora_condition_not_met,
    "피코라",
    1,
    2,
    [PINFU_DEAL, PINFU, IDLE, IDLE],
    SHORT,
    "2s",
    1,
    nop,
    nop,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    nop,
    nop
);
pair!(
    snoki_condition_met,
    snoki_condition_not_met,
    "스노키",
    1,
    3,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    others_open,
    nop,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    two_others,
    nop
);
pair!(
    rion_condition_met,
    rion_condition_not_met,
    "리온",
    1,
    2,
    [IDLE9, OPEN7, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    w1_two,
    nop,
    [IDLE9, OPEN7, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    w1_from_other,
    nop
);
pair!(
    daya_condition_met,
    daya_condition_not_met,
    "다야",
    1,
    3,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    haku_dora,
    nop,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    nop,
    nop
);
pair!(
    rud_condition_met,
    rud_condition_not_met,
    "루드",
    1,
    2,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    haku_dora,
    nop,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    nop,
    nop
);
pair!(
    sylph_condition_met,
    sylph_condition_not_met,
    "실피르",
    2,
    3,
    [IDLE9, IDLE, HAKU, IDLE],
    SHORT,
    "9s",
    2,
    haku_dora,
    nop,
    [IDLE9, IDLE, HAKU, IDLE],
    SHORT,
    "9s",
    2,
    nop,
    nop
);
pair!(
    ritz_condition_met,
    ritz_condition_not_met,
    "리츠",
    1,
    3,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    haku_dora,
    nop,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    leader_elsewhere,
    nop
);
pair!(
    neti_condition_met,
    neti_condition_not_met,
    "네티",
    1,
    1,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    dora_thrown,
    nop,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    nop,
    nop
);
pair!(
    eshur_mado_condition_met,
    eshur_mado_condition_not_met,
    "에슈르(마도)",
    1,
    1,
    [DEAL6S, IIPEI, IDLE, IDLE],
    SHORT,
    "6s",
    1,
    nop,
    nop,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    nop,
    nop
);
pair!(
    hilde_condition_met,
    hilde_condition_not_met,
    "힐데",
    1,
    3,
    [PINFU_DEAL, PINFU, IDLE, IDLE],
    SHORT,
    "2s",
    1,
    nop,
    nop,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    nop,
    nop
);
pair!(
    naia_condition_met,
    naia_condition_not_met,
    "나이아",
    1,
    3,
    [DEAL9P, HON_PIN, IDLE, IDLE],
    SHORT,
    "9p",
    1,
    nop,
    nop,
    [DEAL9M, HON_MAN, IDLE, IDLE],
    SHORT,
    "9m",
    1,
    nop,
    nop
);
pair!(
    butter_condition_met,
    butter_condition_not_met,
    "버터",
    1,
    2,
    [IDLE9, BUTTER, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    butter_open,
    nop,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    nop,
    nop
);
pair!(
    beni_condition_met,
    beni_condition_not_met,
    "베니",
    0,
    -2,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    payer_two,
    nop,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    payer_one,
    nop
);
pair!(
    bana_condition_met,
    bana_condition_not_met,
    "바나",
    0,
    -1,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    payer_two,
    nop,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    payer_one,
    nop
);
pair!(
    rone_condition_met,
    rone_condition_not_met,
    "로네",
    0,
    -2,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    nop,
    nop,
    [TENPAI, HAKU, IDLE, IDLE],
    "9s6z",
    "9s",
    1,
    nop,
    nop
);
pair!(
    orr_condition_met,
    orr_condition_not_met,
    "오르",
    0,
    -2,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    nop,
    payer_riichi,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    nop,
    nop
);
pair!(
    gabia_condition_met,
    gabia_condition_not_met,
    "가비아",
    0,
    -2,
    [ONE, EAST, IDLE, IDLE],
    SHORT,
    "1z",
    1,
    nop,
    nop,
    [IDLE9, EAST, IDLE, IDLE],
    SHORT,
    "1z",
    1,
    nop,
    nop
);
pair!(
    bigwood_condition_met,
    bigwood_condition_not_met,
    "빅우드",
    0,
    -1,
    [ONE, EAST, IDLE, IDLE],
    SHORT,
    "1z",
    1,
    nop,
    nop,
    [TWO, EAST, IDLE, IDLE],
    SHORT,
    "1z",
    1,
    nop,
    nop
);
pair!(
    dudu_condition_met,
    dudu_condition_not_met,
    "두두",
    0,
    -1,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    nop,
    nop,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    not_east_dora,
    nop
);
pair!(
    aragnia_condition_met,
    aragnia_condition_not_met,
    "아라그니아",
    1,
    3,
    [IDLE9, ARAG, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    nop,
    nop,
    [IDLE9, HAKU, IDLE, IDLE],
    SHORT,
    "9s",
    1,
    nop,
    nop
);

#[test]
fn aishia_condition_not_met() {
    miss("아이시아", [IDLE9, HAKU, IDLE, IDLE], SHORT, "9s", nop);
}
#[test]
fn hailey_condition_not_met() {
    miss("헤일리", [IDLE9, HAKU, IDLE, IDLE], SHORT, "9s", nop);
}
#[test]
fn sila_condition_not_met() {
    miss("실라", [IDLE9, SOU, IDLE, IDLE], SHORT, "9s", nop);
}
#[test]
fn mago_condition_not_met() {
    miss("마고", [IDLE9, HAKU, IDLE, IDLE], SHORT, "9s", nop);
}
#[test]
fn marie_condition_not_met() {
    miss("마리", [IDLE9, HAKU, IDLE, IDLE], SHORT, "9s", nop);
}
#[test]
fn elena_condition_not_met() {
    miss("엘레나", [IDLE9, HAKU, IDLE, IDLE], SHORT, "9s", nop);
}
#[test]
fn amelia_plain_ron_gains_one() {
    score_ron(RonCase {
        apostle: "아멜리아",
        seat: 1,
        hands: [IDLE9, HAKU, IDLE, IDLE],
        live: SHORT,
        win: "9s",
        winner: 1,
        prep: nop,
        mid: nop,
        delta: 1,
        fired: true,
        sp_start: 100,
        sp_after: 0,
    });
}

#[test]
fn alette_condition_met() {
    score_ron(RonCase {
        apostle: "알레트",
        seat: 0,
        hands: [IDLE9, HAKU, IDLE, IDLE],
        live: SHORT,
        win: "9s",
        winner: 1,
        prep: nop,
        mid: nop,
        delta: -2,
        fired: true,
        sp_start: 100,
        sp_after: 0,
    });
}

#[test]
fn alette_condition_not_met() {
    score_ron(RonCase {
        apostle: "알레트",
        seat: 0,
        hands: [IDLE9, HAKU, IDLE, IDLE],
        live: SHORT,
        win: "9s",
        winner: 1,
        prep: nop,
        mid: nop,
        delta: 0,
        fired: false,
        sp_start: 0,
        sp_after: 0,
    });
}

#[test]
fn eshur_four_triplets_add_three() {
    score_ron(RonCase {
        apostle: "에슈르",
        seat: 1,
        hands: [DEAL5Z, K4, IDLE, IDLE],
        live: SHORT,
        win: "5z",
        winner: 1,
        prep: w1_pon4,
        mid: nop,
        delta: 3,
        fired: true,
        sp_start: 100,
        sp_after: 0,
    });
}

#[test]
fn neti_later_dora_recounts_old_discards() {
    let (mut r, _) = fresh([IDLE9, HAKU, IDLE, IDLE], SHORT, 0);
    let mut preview = r.wall.clone();
    preview.reveal_kan_dora();
    let new_dora = preview.dora_indicators()[1].kind().dora_from_indicator();
    let first_indicator = if new_dora == TileKind(27) {
        TileId(16 * 4 + 1)
    } else {
        TileId(30 * 4 + 1)
    };
    r.wall.set_indicators(first_indicator, TileId(121));
    let old_dora = first_indicator.kind().dora_from_indicator();
    assert_ne!(old_dora, new_dora);
    r.rivers[0].extend([
        ghost(TileId(old_dora.0 * 4 + 1)),
        ghost(TileId(new_dora.0 * 4 + 1)),
    ]);

    assert_eq!(r.discarded_dora(Seat(0)), 1);
    r.reveal_dora();
    assert_eq!(r.wall.dora_indicators().len(), 2);
    assert_eq!(r.discarded_dora(Seat(0)), 2);
}

#[test]
fn neti_called_discard_is_recounted_too() {
    let (mut r, _) = fresh([IDLE9, HAKU, IDLE, IDLE], SHORT, 0);
    no_dora(&mut r);
    r.rivers[1].push(ghost(TileId(27 * 4 + 1)));
    r.rivers[1][0].called_by = Some(Seat(2));
    assert_eq!(r.discarded_dora(Seat(1)), 1);
    r.wall.set_indicators(TileId(16 * 4 + 1), TileId(121));
    assert_eq!(r.discarded_dora(Seat(1)), 0);
}

#[test]
fn sari_other_discards_stay_inside_until_the_dealer_throws_again() {
    let run = |on: bool| {
        let (mut r, _) = fresh([IDLE, HAKU, IDLE9, IDLE], "1z2z3z", 0);
        no_dora(&mut r);
        r.draws[1] = 1;
        if on {
            r.test_arm([None, Some("사리"), None, None], 100);
        }
        discard_drawn(&mut r);
        discard_drawn(&mut r);
        discard_kind(&mut r, 2, "9s");
        take_ron(&mut r, 1)
    };
    let with = han_of(&run(true));
    let plain = han_of(&run(false));
    assert_eq!(with, plain + 2);
}

#[test]
fn rebi_other_discards_stay_inside_until_the_dealer_throws_again() {
    let run = |on: bool| {
        let (mut r, _) = fresh([IDLE, HAKU, IDLE9, IDLE], "1z2z3z", 0);
        no_dora(&mut r);
        r.draws[1] = 1;
        if on {
            r.test_arm([None, Some("레비"), None, None], 100);
        }
        discard_drawn(&mut r);
        discard_drawn(&mut r);
        discard_kind(&mut r, 2, "9s");
        take_ron(&mut r, 1)
    };
    let with = han_of(&run(true));
    let plain = han_of(&run(false));
    assert_eq!(with, plain + 3);
}

#[allow(clippy::too_many_arguments)]
fn assert_delta(
    label: &str,
    ev: &[Event],
    plain: &[Event],
    delta: i32,
    winner: u8,
    from: u8,
    deposits: i64,
    tsumo: bool,
) {
    let (deltas, res) = expect_win(ev);
    let (_, base) = expect_win(plain);
    assert_eq!(
        res.han as i32,
        base.han as i32 + delta,
        "{label} {:?} vs {:?}",
        res.yaku,
        base.yaku
    );
    assert_eq!(res.fu, base.fu, "{label} fu");
    assert_eq!(res.base, base_points(res.fu, res.han), "{label}");
    let expect = if tsumo {
        tsumo_deltas(res.base)
    } else {
        ron_deltas(res.base, winner, from, deposits)
    };
    assert_eq!(deltas, expect, "{label} points");
}

fn spoil(r: &mut Round) {
    r.rivers[0].push(ghost(TileId(121)));
}

fn dealer_tsumo(
    apostle: &str,
    on: bool,
    hand: &str,
    live: &str,
    prep: fn(&mut Round),
) -> (Round, Vec<Event>) {
    let (mut r, _) = fresh([hand, IDLE, IDLE, IDLE], live, 0);
    no_dora(&mut r);
    r.honba = 3;
    prep(&mut r);
    if on {
        r.test_arm([Some(apostle), None, None, None], 100);
    }
    spoil(&mut r);
    let ev = act(&mut r, 0, Action::Tsumo);
    (r, ev)
}

fn tsumo_case(apostle: &str, hand: &str, live: &str, prep: fn(&mut Round), delta: i32) {
    let (r, ev) = dealer_tsumo(apostle, true, hand, live, prep);
    let (_, plain) = dealer_tsumo(apostle, false, hand, live, prep);
    assert!(ability_fired(&ev, Seat(0), apostle));
    assert_eq!(r.ability[0].sp, 0);
    assert_delta(apostle, &ev, &plain, delta, 0, 0, 0, true);
}

#[test]
fn hailey_condition_met() {
    tsumo_case("헤일리", HAKU, "9s2z", nop, 3);
}

#[test]
fn sila_condition_met() {
    tsumo_case("실라", SOU, "9s2z", nop, 2);
}

#[test]
fn mago_condition_met() {
    tsumo_case("마고", OPEN7, "9s2z", w1_two_on_dealer, 2);
}

fn w1_two_on_dealer(r: &mut Round) {
    r.melds[0] = vec![chi_at(9, 1), chi_at(18, 1)];
}

#[test]
fn haidi_condition_met() {
    haidi(1, 2, true);
}

#[test]
fn haidi_condition_not_met() {
    haidi(2, 0, false);
}

fn haidi(rivers: u8, delta: i32, fired: bool) {
    let run = |on: bool| {
        let (mut r, _) = fresh([HAKU, IDLE, IDLE, IDLE], "9s2z", 0);
        no_dora(&mut r);
        r.honba = 3;
        if on {
            r.test_arm([Some("하이디"), None, None, None], 100);
        }
        r.rivers[1].push(ghost(TileId(26 * 4 + 3)));
        if rivers == 2 {
            r.rivers[2].push(ghost(TileId(26 * 4)));
        }
        let ev = act(&mut r, 0, Action::Tsumo);
        (r, ev)
    };
    let (r, ev) = run(true);
    let (_, plain) = run(false);
    assert_eq!(ability_fired(&ev, Seat(0), "하이디"), fired);
    assert_eq!(r.ability[0].sp, if fired { 0 } else { 100 });
    assert_delta("하이디", &ev, &plain, delta, 0, 0, 0, true);
}

#[test]
fn aishia_condition_met() {
    let run = |on: bool| {
        let (mut r, _) = fresh([HAKU, IDLE9, IDLE, IDLE], "1z2z3z", 0);
        no_dora(&mut r);
        r.honba = 3;
        if on {
            r.test_arm([Some("아이시아"), None, None, None], 100);
        }
        let drawn = drawn(&r);
        act(&mut r, 0, Action::Discard(drawn));
        pass_all(&mut r);
        let nine = tile(&r, 1, "9s");
        act(&mut r, 1, Action::Discard(nine));
        let ev = take_ron(&mut r, 0);
        (r, ev)
    };
    let (r, ev) = run(true);
    let (_, plain) = run(false);
    assert!(ability_fired(&ev, Seat(0), "아이시아"));
    assert_eq!(r.ability[0].sp, 0);
    assert_delta("아이시아", &ev, &plain, 1, 0, 1, 0, false);
}

fn kan_win(apostle: Option<&str>) -> (Round, Vec<Event>, Vec<Event>) {
    let (mut r, mut a) = fresh(["222m345p678p123s9s", IDLE, IDLE, IDLE], "2m6z7z", 0);
    no_dora(&mut r);
    r.honba = 3;
    if let Some(name) = apostle {
        r.test_arm([Some(name), None, None, None], 100);
    }
    let nine = a.take(kind("9s"));
    r.wall
        .set_rinshan(vec![nine, TileId(8), TileId(12), TileId(16)]);
    let called = act(&mut r, 0, Action::Ankan(kind("2m")));
    let won = act(&mut r, 0, Action::Tsumo);
    (r, called, won)
}

#[test]
fn marie_condition_met() {
    let (r, called, won) = kan_win(Some("마리"));
    let (_, _, plain) = kan_win(None);
    assert!(ability_fired(&called, Seat(0), "마리"));
    // The kan spends the gauge; the rinshan draw then adds one step.
    assert_eq!(r.ability[0].sp, 10);
    assert_delta("마리", &won, &plain, 1, 0, 0, 0, true);
}

#[test]
fn elena_condition_met() {
    let (r, called, won) = kan_win(Some("엘레나"));
    let (_, _, plain) = kan_win(None);
    assert!(ability_fired(&called, Seat(0), "엘레나"));
    assert_eq!(r.ability[0].sp, 10);
    assert_delta("엘레나", &won, &plain, 3, 0, 0, 0, true);
}

#[test]
fn amelia_condition_met() {
    let run = |on: bool| {
        let robber = "13m456p789p789s55z";
        let (mut r, mut a) = fresh(["147p147s1234z", robber, IDLE, IDLE], "2m6z", 0);
        no_dora(&mut r);
        r.honba = 3;
        r.draws[1] = 1;
        r.melds[0] = vec![pon_meld(&mut a, "2m", 2)];
        if on {
            r.test_arm([None, Some("아멜리아"), None, None], 100);
        }
        let fourth = drawn(&r);
        act(&mut r, 0, Action::Kakan(fourth));
        let ev = act(&mut r, 1, Action::Ron);
        (r, ev)
    };
    let (r, ev) = run(true);
    let (_, plain) = run(false);
    assert!(ability_fired(&ev, Seat(1), "아멜리아"));
    assert_eq!(r.ability[1].sp, 0);
    assert_delta("아멜리아", &ev, &plain, 3, 1, 0, 0, false);
}

fn riichi_case(
    apostle: &str,
    on: bool,
    hand: &str,
    live: &str,
    win: &str,
    prep: fn(&mut Round),
    after: fn(&mut Round),
) -> (Round, Vec<Event>, Vec<Event>) {
    let (mut r, _) = fresh([IDLE, hand, IDLE, IDLE], live, 0);
    no_dora(&mut r);
    r.honba = 3;
    prep(&mut r);
    if on {
        r.test_arm([None, Some(apostle), None, None], 100);
    }
    let first = drawn(&r);
    act(&mut r, 0, Action::Discard(first));
    let second = drawn(&r);
    let declared = act(&mut r, 1, Action::Riichi(second));
    after(&mut r);
    let winning = tile(&r, 2, win);
    act(&mut r, 2, Action::Discard(winning));
    let ev = take_ron(&mut r, 1);
    (r, declared, ev)
}

#[allow(clippy::too_many_arguments)]
fn assert_riichi(
    apostle: &str,
    hand: &str,
    live: &str,
    win: &str,
    prep: fn(&mut Round),
    after: fn(&mut Round),
    delta: i32,
    score_fires: bool,
) {
    let (r, declared, ev) = riichi_case(apostle, true, hand, live, win, prep, after);
    let (_, _, plain) = riichi_case(apostle, false, hand, live, win, prep, after);
    assert!(ability_fired(&declared, Seat(1), apostle));
    assert_eq!(r.ability[1].sp, 0);
    assert_eq!(ability_fired(&ev, Seat(1), apostle), score_fires);
    assert_delta(
        apostle,
        &ev,
        &plain,
        delta,
        1,
        2,
        consts::RIICHI_DEPOSIT,
        false,
    );
}

fn ura_fives(r: &mut Round) {
    r.wall.set_indicators(TileId(120), TileId(21 * 4 + 1));
}

fn late_draws(r: &mut Round) {
    r.draws[1] = r.draws_at_riichi[1].expect("riichi") + 4;
}

fn six_discards(r: &mut Round) {
    r.discards[1] = r.discards_at_riichi[1].expect("riichi") + 6;
}

fn eighteen_discards(r: &mut Round) {
    r.discards[1] = r.discards_at_riichi[1].expect("riichi") + 18;
}

#[test]
fn erpin_condition_met() {
    assert_riichi("에르핀", TENPAI, "2z6z3p", "3p", nop, nop, 2, true);
}

#[test]
fn erpin_condition_not_met() {
    assert_riichi("에르핀", TENPAI, "2z6z3p", "3p", nop, late_draws, 0, false);
}

#[test]
fn kisha_condition_met() {
    assert_riichi("키샤", TENPAI, "2z6z3p", "3p", nop, six_discards, 1, true);
}

#[test]
fn kisha_condition_not_met() {
    assert_riichi("키샤", TENPAI, "2z6z3p", "3p", nop, nop, 0, false);
}

#[test]
fn kisha_bonus_caps_at_three() {
    assert_riichi(
        "키샤",
        TENPAI,
        "2z6z3p",
        "3p",
        nop,
        eighteen_discards,
        3,
        true,
    );
}

#[test]
fn kidian_condition_met() {
    assert_riichi("키디언", TENPAI, "2z6z3p", "3p", ura_fives, nop, 2, true);
}

#[test]
fn kidian_condition_not_met() {
    assert_riichi("키디언", TENPAI, "2z6z3p", "3p", nop, nop, 0, false);
}

fn makasha(draws: u8, on: bool) -> (Round, Vec<Event>, Vec<Event>) {
    let (mut r, _) = prepared([HAKU, IDLE, IDLE, IDLE], "9s2z", 0);
    no_dora(&mut r);
    r.honba = 3;
    if on {
        r.test_arm([Some("마카샤"), None, None, None], 100);
    }
    let opening = r.start_draw(Seat(0));
    r.draws[0] = draws;
    let won = act(&mut r, 0, Action::Tsumo);
    (r, opening, won)
}

#[test]
fn makasha_condition_met() {
    let (r, opening, won) = makasha(7, true);
    let (_, _, plain) = makasha(7, false);
    assert!(ability_fired(&opening, Seat(0), "마카샤"));
    assert!(ability_fired(&won, Seat(0), "마카샤"));
    assert_eq!(r.ability[0].sp, 0);
    assert_delta("마카샤", &won, &plain, 2, 0, 0, 0, true);
}

#[test]
fn makasha_condition_not_met() {
    let (r, opening, won) = makasha(1, true);
    let (_, _, plain) = makasha(1, false);
    assert!(ability_fired(&opening, Seat(0), "마카샤"));
    assert!(!ability_fired(&won, Seat(0), "마카샤"));
    assert_eq!(r.ability[0].sp, 0);
    assert_delta("마카샤", &won, &plain, 0, 0, 0, 0, true);
}

fn sparat(lead_self: bool, on: bool) -> (Round, Vec<Event>, Vec<Event>) {
    let (mut r, _) = prepared([IDLE9, HAKU, IDLE, IDLE], "1z2z3z4z5z", 0);
    no_dora(&mut r);
    r.honba = 3;
    if lead_self {
        r.scores[1] = consts::START_SCORE + 1_000;
    }
    if on {
        r.test_arm([None, Some("스패럿"), None, None], 100);
    }
    let mut log = r.start_draw(Seat(0));
    for _ in 0..4 {
        let seat = r.turn_seat().expect("turn").0;
        let drawn = drawn(&r);
        log.extend(act(&mut r, seat, Action::Discard(drawn)));
        pass_all(&mut r);
    }
    let nine = tile(&r, 0, "9s");
    act(&mut r, 0, Action::Discard(nine));
    let ev = take_ron(&mut r, 1);
    (r, log, ev)
}

#[test]
fn sparat_condition_met() {
    let (r, log, ev) = sparat(false, true);
    let (_, _, plain) = sparat(false, false);
    assert!(ability_fired(&log, Seat(1), "스패럿"));
    assert!(ability_fired(&ev, Seat(1), "스패럿"));
    assert_eq!(r.ability[1].sp, 0);
    assert_delta("스패럿", &ev, &plain, 2, 1, 0, 0, false);
}

#[test]
fn sparat_condition_not_met() {
    let (r, log, ev) = sparat(true, true);
    let (_, _, plain) = sparat(true, false);
    assert!(ability_fired(&log, Seat(1), "스패럿"));
    assert!(!ability_fired(&ev, Seat(1), "스패럿"));
    assert_eq!(r.ability[1].sp, 0);
    assert_delta("스패럿", &ev, &plain, 0, 1, 0, 0, false);
}

fn discard_any(r: &mut Round) -> Vec<Event> {
    let seat = r.turn_seat().expect("a seat to act").0;
    let tile = match &r.phase {
        Phase::Turn(t) => t.drawn.unwrap_or_else(|| {
            r.hands[seat as usize]
                .iter()
                .copied()
                .find(|tile| tile.kind().is_honor())
                .unwrap_or(r.hands[seat as usize][0])
        }),
        other => panic!("expected a turn, got {other:?}"),
    };
    let ev = act(r, seat, Action::Discard(tile));
    pass_all(r);
    ev
}

fn until_draws(r: &mut Round, seat: u8, n: u8, ev: &mut Vec<Event>) {
    let mut guard = 0;
    while r.draws[seat as usize] < n {
        ev.extend(discard_any(r));
        guard += 1;
        assert!(guard < 40, "ran out of turns before seat {seat} drew {n}");
    }
}

const CYCLE: &str = "5z6z7z5z6z7z5z6z7z5z6z7z8m9m";

#[test]
fn roni_condition_met() {
    let (mut r, _) = fresh(["123m456m789m123z", IDLE, IDLE, IDLE], CYCLE, 0);
    r.scores[1] = consts::START_SCORE + 1_000;
    r.test_arm([Some("로니"), Some("test-reactive"), None, None], 100);
    assert!(has(
        &r,
        0,
        Action::UseAbility {
            target: Some(Seat(1)),
            choice: None,
        }
    ));
    let mut ev = act(
        &mut r,
        0,
        Action::UseAbility {
            target: Some(Seat(1)),
            choice: None,
        },
    );
    assert!(ability_fired(&ev, Seat(0), "로니"));
    assert_eq!(r.ability[0].sp, 0);
    until_draws(&mut r, 1, 3, &mut ev);
    assert!(!ability_fired(&ev, Seat(1), "test-reactive"));
    until_draws(&mut r, 1, 4, &mut ev);
    assert!(ability_fired(&ev, Seat(1), "test-reactive"));
}

#[test]
fn roni_condition_not_met() {
    let (mut r, _) = fresh([IDLE, IDLE, IDLE, IDLE], SHORT, 0);
    r.scores[1] = consts::START_SCORE + 1_000;
    r.test_arm([Some("로니"), None, None, None], 100);
    assert!(
        !r.legal_actions(Seat(0))
            .iter()
            .any(|a| matches!(a, Action::UseAbility { .. }))
    );
}

#[test]
fn mute_condition_met() {
    let (mut r, _) = fresh(
        ["123456789m1234z", IDLE, IDLE, IDLE],
        "5z6z7z5z6z7z5z6z7z5z6z7z8p9p",
        0,
    );
    r.scores[1] = consts::START_SCORE + 1_000;
    r.test_arm([Some("뮤트"), Some("test-reactive"), None, None], 100);
    assert!(has(
        &r,
        0,
        Action::UseAbility {
            target: Some(Seat(1)),
            choice: None,
        }
    ));
    let mut ev = act(
        &mut r,
        0,
        Action::UseAbility {
            target: Some(Seat(1)),
            choice: None,
        },
    );
    assert!(ability_fired(&ev, Seat(0), "뮤트"));
    until_draws(&mut r, 1, 3, &mut ev);
    assert!(!ability_fired(&ev, Seat(1), "test-reactive"));
    until_draws(&mut r, 1, 4, &mut ev);
    assert!(ability_fired(&ev, Seat(1), "test-reactive"));
}

#[test]
fn mute_condition_not_met() {
    let (mut r, _) = fresh([IDLE, IDLE, IDLE, IDLE], SHORT, 0);
    r.scores[1] = consts::START_SCORE + 1_000;
    r.test_arm([Some("뮤트"), None, None, None], 100);
    assert!(
        !r.legal_actions(Seat(0))
            .iter()
            .any(|a| matches!(a, Action::UseAbility { .. }))
    );
}

fn delia(mark: bool) -> (Round, Vec<Event>) {
    let (mut r, _) = fresh([D3, CHI45, IDLE, IDLE], "6z7z6z7z6z7z6z7z8p9p2m5m", 0);
    if mark {
        r.riichi[2] = true;
        r.riichi_order.push(Seat(2));
    }
    r.test_arm([None, Some("델리아"), Some("test-reactive"), None], 100);
    let three = tile(&r, 0, "3m");
    act(&mut r, 0, Action::Discard(three));
    let four = of_kind(&r, 1, "4m")[0];
    let five = of_kind(&r, 1, "5m")[0];
    let ev = act(&mut r, 1, Action::Chi([four, five]));
    (r, ev)
}

#[test]
fn delia_condition_met() {
    let (mut r, mut ev) = delia(true);
    assert!(ability_fired(&ev, Seat(1), "델리아"));
    assert_eq!(r.ability[1].sp, 0);
    until_draws(&mut r, 2, 1, &mut ev);
    assert!(!ability_fired(&ev, Seat(2), "test-reactive"));
    until_draws(&mut r, 2, 2, &mut ev);
    assert!(ability_fired(&ev, Seat(2), "test-reactive"));
}

#[test]
fn delia_condition_not_met() {
    let (mut r, mut ev) = delia(false);
    assert!(!ability_fired(&ev, Seat(1), "델리아"));
    assert_eq!(r.ability[1].sp, 100);
    until_draws(&mut r, 2, 1, &mut ev);
    assert!(ability_fired(&ev, Seat(2), "test-reactive"));
}

#[test]
fn komi_swimsuit_condition_met() {
    let (mut r, _) = fresh(
        ["3m147m258p369s123z", "33m147p258s36s123z", IDLE, IDLE],
        "5z6z7z5z6z7z5z6z7z5z6z7z8m9m2m5m8p9p1s",
        0,
    );
    r.test_arm(
        [Some("test-reactive"), Some("코미(수영복)"), None, None],
        100,
    );
    let three = tile(&r, 0, "3m");
    act(&mut r, 0, Action::Discard(three));
    let pair = pon_pair(&r, 1, "3m");
    let mut ev = act(&mut r, 1, Action::Pon(pair));
    assert!(ability_fired(&ev, Seat(1), "코미(수영복)"));
    assert_eq!(r.ability[1].sp, 0);
    let start = r.draws[0];
    until_draws(&mut r, 0, start + 3, &mut ev);
    assert!(!ability_fired(&ev, Seat(0), "test-reactive"));
    until_draws(&mut r, 0, start + 4, &mut ev);
    assert!(ability_fired(&ev, Seat(0), "test-reactive"));
}

#[test]
fn komi_swimsuit_condition_not_met() {
    let (mut r, _) = fresh([D3, CHI45, IDLE, IDLE], "6z7z6z7z6z7z6z7z8p9p2m5m", 0);
    r.test_arm(
        [Some("test-reactive"), Some("코미(수영복)"), None, None],
        100,
    );
    let three = tile(&r, 0, "3m");
    act(&mut r, 0, Action::Discard(three));
    let four = of_kind(&r, 1, "4m")[0];
    let five = of_kind(&r, 1, "5m")[0];
    let mut ev = act(&mut r, 1, Action::Chi([four, five]));
    assert!(!ability_fired(&ev, Seat(1), "코미(수영복)"));
    let start = r.draws[0];
    until_draws(&mut r, 0, start + 1, &mut ev);
    assert!(ability_fired(&ev, Seat(0), "test-reactive"));
}
