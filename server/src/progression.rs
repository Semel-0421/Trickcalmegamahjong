//! Outside-match progression: match event tracking, quest evaluation, and HTTP API.

use crate::{
    AppState,
    auth::{guard, session_user},
    db::progress::{ActionError, kst_day_string},
    economy::{CosmeticSlot, Economy},
};
use axum::{
    Json, Router,
    body::Bytes,
    extract::State,
    http::{HeaderMap, Method, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use engine::{event::Event, hand::Meld, yaku::Yaku};
use std::{
    collections::{HashMap, HashSet},
    time::{SystemTime, UNIX_EPOCH},
};

fn now_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

fn apostle_matches(actual: &str, base: &str) -> bool {
    actual == base || (actual.starts_with(base) && actual[base.len()..].starts_with('('))
}

fn yaku_mission_key(y: Yaku) -> &'static str {
    use Yaku::*;
    match y {
        Riichi => "ach_yaku:Riichi",
        DoubleRiichi => "ach_yaku:DoubleRiichi",
        Ippatsu => "ach_yaku:Ippatsu",
        MenzenTsumo => "ach_yaku:MenzenTsumo",
        Haitei => "ach_yaku:Haitei",
        Houtei => "ach_yaku:Houtei",
        Rinshan => "ach_yaku:Rinshan",
        Chankan => "ach_yaku:Chankan",
        Pinfu => "ach_yaku:Pinfu",
        Tanyao => "ach_yaku:Tanyao",
        Iipeikou => "ach_yaku:Iipeikou",
        YakuhaiSeatWind => "ach_yaku:YakuhaiSeatWind",
        YakuhaiRoundWind => "ach_yaku:YakuhaiRoundWind",
        Haku => "ach_yaku:Haku",
        Hatsu => "ach_yaku:Hatsu",
        Chun => "ach_yaku:Chun",
        Chiitoitsu => "ach_yaku:Chiitoitsu",
        SanshokuDoujun => "ach_yaku:SanshokuDoujun",
        Ittsu => "ach_yaku:Ittsu",
        Chanta => "ach_yaku:Chanta",
        SanshokuDoukou => "ach_yaku:SanshokuDoukou",
        Sanankou => "ach_yaku:Sanankou",
        Sankantsu => "ach_yaku:Sankantsu",
        Toitoi => "ach_yaku:Toitoi",
        Shousangen => "ach_yaku:Shousangen",
        Honroutou => "ach_yaku:Honroutou",
        Honitsu => "ach_yaku:Honitsu",
        Junchan => "ach_yaku:Junchan",
        Ryanpeikou => "ach_yaku:Ryanpeikou",
        Chinitsu => "ach_yaku:Chinitsu",
        Kokushi => "ach_yaku:Kokushi",
        Kokushi13 => "ach_yaku:Kokushi13",
        Suuankou => "ach_yaku:Suuankou",
        SuuankouTanki => "ach_yaku:SuuankouTanki",
        Daisangen => "ach_yaku:Daisangen",
        Shousuushii => "ach_yaku:Shousuushii",
        Daisuushii => "ach_yaku:Daisuushii",
        Tsuuiisou => "ach_yaku:Tsuuiisou",
        Chinroutou => "ach_yaku:Chinroutou",
        Ryuuiisou => "ach_yaku:Ryuuiisou",
        JunseiRyuuiisou => "ach_yaku:JunseiRyuuiisou",
        Chuuren => "ach_yaku:Chuuren",
        JunseiChuuren => "ach_yaku:JunseiChuuren",
        Suukantsu => "ach_yaku:Suukantsu",
        Tenhou => "ach_yaku:Tenhou",
        Chiihou => "ach_yaku:Chiihou",
        Renhou => "ach_yaku:Renhou",
        SekijouSannen => "ach_yaku:SekijouSannen",
        Daisharin => "ach_yaku:Daisharin",
        Daichikurin => "ach_yaku:Daichikurin",
        Daisuurin => "ach_yaku:Daisuurin",
        Benikujaku => "ach_yaku:Benikujaku",
        Hyakumangoku => "ach_yaku:Hyakumangoku",
        Kinmonkyou => "ach_yaku:Kinmonkyou",
        Suurenkou => "ach_yaku:Suurenkou",
        Kokuiisou => "ach_yaku:Kokuiisou",
        Daichisei => "ach_yaku:Daichisei",
        SevenSisters => "ach_yaku:SevenSisters",
        WorldTreeEldr => "ach_yaku:WorldTreeEldr",
        Bolttagu => "ach_yaku:Bolttagu",
        CultLeaderAdvent => "ach_yaku:CultLeaderAdvent",
    }
}

/// Tracks per-seat match events for daily missions, apostle unlock quests, and achievements.
#[derive(Debug, Default, Clone)]
pub struct MatchTracker {
    hands_won: [i64; 4],
    riichi_or_ability: [i64; 4],
    dealt_in: [bool; 4],
    conditions: [HashMap<&'static str, i64>; 4],
    apostles: [Option<String>; 4],
    riichi_active: [bool; 4],
    current_dealer: Option<u8>,
    dealer_streak: i64,
    rounds_played: i64,
    deal_in_count: [i64; 4],
    win_30k: [i64; 4],
    ron_after_opp_riichi: [i64; 4],
    caused_tobi: [i64; 4],
    bolttagu_wins: [i64; 4],
    consec_wins: [i64; 4],
    had_consec_2_wins: [bool; 4],
    was_4th: [bool; 4],
    honba3_seen: [bool; 4],
    draw_tenpai: [i64; 4],
    dealer_extensions: [i64; 4],
    dora8_wins: [i64; 4],
    riichi_ippatsu_wins: [i64; 4],
    riichi_ippatsu_tsumo: [i64; 4],
    riichi_count: [i64; 4],
    world_tree_wins: [i64; 4],
    cult_leader_wins: [i64; 4],
    seven_sisters_wins: [i64; 4],
    total_win_points: [i64; 4],
    yaku_won: [HashSet<Yaku>; 4],
}

impl MatchTracker {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    fn record_4th_place(&mut self, scores_after: [i128; 4]) {
        let mut order: [usize; 4] = [0, 1, 2, 3];
        order.sort_by_key(|&i| (std::cmp::Reverse(scores_after[i]), i));
        if scores_after[order[3]] < scores_after[order[0]] {
            self.was_4th[order[3]] = true;
        }
    }

    fn seat_has_apostle(&self, seat: usize, base: &str) -> bool {
        self.apostles
            .get(seat)
            .and_then(|o| o.as_deref())
            .is_some_and(|a| apostle_matches(a, base))
    }

    fn any_has_apostle(&self, base: &str) -> bool {
        self.apostles
            .iter()
            .flatten()
            .any(|a| apostle_matches(a, base))
    }

    pub fn observe_events(&mut self, events: &[Event]) {
        for ev in events {
            match ev {
                Event::Dealt { dealer, .. } => {
                    self.riichi_active = [false; 4];
                    self.current_dealer = Some(dealer.0);
                    self.rounds_played += 1;
                }
                Event::RiichiAccepted { seat, .. } => {
                    let s = usize::from(seat.0);
                    if s < 4 {
                        self.riichi_or_ability[s] += 1;
                        self.riichi_active[s] = true;
                        self.riichi_count[s] += 1;
                    }
                }
                Event::AbilityUsed { seat, apostle, .. } => {
                    let s = usize::from(seat.0);
                    if s < 4 {
                        self.riichi_or_ability[s] += 1;
                        *self.conditions[s].entry("ability_used").or_insert(0) += 1;
                        self.apostles[s] = Some(apostle.clone());
                    }
                }
                Event::Win {
                    winner,
                    from,
                    melds,
                    result,
                    dealer,
                    honba,
                    deltas,
                    scores_after,
                    ..
                } => {
                    let w = usize::from(winner.0);
                    if w >= 4 {
                        continue;
                    }
                    self.hands_won[w] += 1;
                    let c = &mut self.conditions[w];
                    *c.entry("win").or_insert(0) += 1;

                    let scores_before: [i128; 4] =
                        std::array::from_fn(|i| scores_after[i].saturating_sub(deltas[i]));
                    let max_score = *scores_before.iter().max().unwrap_or(&0);
                    let min_score = *scores_before.iter().min().unwrap_or(&0);

                    if let Some(loser) = from {
                        let l = usize::from(loser.0);
                        if l < 4 && l != w {
                            self.dealt_in[l] = true;
                            self.deal_in_count[l] += 1;
                            *c.entry("win_ron").or_insert(0) += 1;
                            if scores_before[l] == max_score && scores_before[w] < max_score {
                                *c.entry("ron_off_leader").or_insert(0) += 1;
                            }
                            if self
                                .riichi_active
                                .iter()
                                .enumerate()
                                .any(|(i, &r)| i != w && r)
                            {
                                self.ron_after_opp_riichi[w] += 1;
                            }
                        }
                    } else {
                        *c.entry("win_tsumo").or_insert(0) += 1;
                    }

                    let is_open = melds.iter().any(|m| !matches!(m, Meld::Ankan { .. }));
                    if is_open {
                        *c.entry("win_open").or_insert(0) += 1;
                    } else {
                        *c.entry("win_menzen").or_insert(0) += 1;
                    }

                    let has_riichi = result
                        .yaku
                        .iter()
                        .any(|(y, _)| matches!(y, Yaku::Riichi | Yaku::DoubleRiichi));
                    if has_riichi {
                        *c.entry("win_riichi").or_insert(0) += 1;
                    }
                    let has_ippatsu = result.yaku.iter().any(|(y, _)| *y == Yaku::Ippatsu);
                    if has_riichi && has_ippatsu {
                        self.riichi_ippatsu_wins[w] += 1;
                        if from.is_none() {
                            self.riichi_ippatsu_tsumo[w] += 1;
                        }
                    }

                    if result.yaku.len() >= 3 {
                        *c.entry("win_yaku_ge_3").or_insert(0) += 1;
                    }
                    if result.han >= 5 {
                        *c.entry("win_han_ge_5").or_insert(0) += 1;
                    }
                    if result.han >= 8 {
                        *c.entry("win_han_ge_8").or_insert(0) += 1;
                    }

                    if scores_before[w] == min_score {
                        *c.entry("win_while_last").or_insert(0) += 1;
                    }

                    let has_dragon = result
                        .yaku
                        .iter()
                        .any(|(y, _)| matches!(y, Yaku::Haku | Yaku::Hatsu | Yaku::Chun));
                    if has_dragon {
                        *c.entry("yaku:Haku|yaku:Hatsu|yaku:Chun").or_insert(0) += 1;
                    }

                    // Achievement trackers
                    if deltas[w] >= 30_000 {
                        self.win_30k[w] += 1;
                    }
                    if deltas[w] > 0 {
                        self.total_win_points[w] = self.total_win_points[w]
                            .saturating_add(i64::try_from(deltas[w]).unwrap_or(i64::MAX));
                    }
                    if scores_after
                        .iter()
                        .enumerate()
                        .any(|(i, &sc)| i != w && sc < 0)
                    {
                        self.caused_tobi[w] += 1;
                    }
                    for &(y, _) in &result.yaku {
                        self.yaku_won[w].insert(y);
                        match y {
                            Yaku::Bolttagu => self.bolttagu_wins[w] += 1,
                            Yaku::WorldTreeEldr => self.world_tree_wins[w] += 1,
                            Yaku::CultLeaderAdvent => self.cult_leader_wins[w] += 1,
                            Yaku::SevenSisters => self.seven_sisters_wins[w] += 1,
                            _ => {}
                        }
                    }
                    if result.dora + result.red + result.ura >= 8 {
                        self.dora8_wins[w] += 1;
                    }

                    self.consec_wins[w] += 1;
                    for i in 0..4 {
                        if i != w {
                            self.consec_wins[i] = 0;
                        }
                    }
                    if self.consec_wins[w] >= 2 {
                        self.had_consec_2_wins[w] = true;
                    }

                    let d = usize::from(dealer.0);
                    if winner == dealer {
                        self.dealer_extensions[w] += 1;
                        self.dealer_streak += 1;
                    } else {
                        self.dealer_streak = 0;
                    }
                    if *honba >= 3 || self.dealer_streak >= 3 {
                        self.honba3_seen[w] = true;
                        if d < 4 {
                            self.honba3_seen[d] = true;
                        }
                    }

                    self.record_4th_place(*scores_after);
                    self.riichi_active = [false; 4];
                }
                Event::Draw {
                    tenpai,
                    scores_after,
                    ..
                } => {
                    self.consec_wins = [0; 4];
                    for (s, &is_tenpai) in tenpai.iter().enumerate() {
                        if is_tenpai {
                            self.draw_tenpai[s] += 1;
                        }
                    }
                    if let Some(d) = self.current_dealer.map(usize::from)
                        && d < 4
                    {
                        if tenpai[d] {
                            self.dealer_extensions[d] += 1;
                            self.dealer_streak += 1;
                            if self.dealer_streak >= 3 {
                                self.honba3_seen[d] = true;
                            }
                        } else {
                            self.dealer_streak = 0;
                        }
                    }
                    self.record_4th_place(*scores_after);
                    self.riichi_active = [false; 4];
                }
                _ => {}
            }
        }
    }

    pub fn mission_deltas(&self, seat: usize) -> Vec<(&'static str, i64)> {
        let mut out = vec![("play_game", 1)];
        if seat >= 4 {
            return out;
        }
        if self.hands_won[seat] > 0 {
            out.push(("win_hand", self.hands_won[seat]));
        }
        if self.riichi_or_ability[seat] > 0 {
            out.push(("ability_or_riichi", self.riichi_or_ability[seat]));
        }

        // Achievements Q1..Q30 (Q28 streak handled in db::progress::settle_match_progress)
        if self.deal_in_count[seat] > 0 {
            out.push(("ach:Q1", self.deal_in_count[seat]));
        }
        if self.win_30k[seat] > 0 {
            out.push(("ach:Q2", self.win_30k[seat]));
        }
        if self.apostles[seat].as_deref() == Some("네르(빡침)")
            && self.ron_after_opp_riichi[seat] > 0
        {
            out.push(("ach:Q3", self.ron_after_opp_riichi[seat]));
        }
        if self.seat_has_apostle(seat, "에르핀") {
            if self.caused_tobi[seat] > 0 {
                out.push(("ach:Q4", self.caused_tobi[seat]));
            }
            if self.bolttagu_wins[seat] > 0 {
                out.push(("ach:Q5", self.bolttagu_wins[seat]));
            }
        }
        if self.bolttagu_wins[seat] > 0 {
            out.push(("ach:Q6", self.bolttagu_wins[seat]));
        }
        if self.seat_has_apostle(seat, "비비") {
            if self.had_consec_2_wins[seat] {
                out.push(("ach:Q7", 1));
            }
            if self.was_4th[seat] {
                out.push(("ach_if_1st:Q8", 1));
            }
        }
        if self.any_has_apostle("버터") && self.any_has_apostle("디아나") {
            out.push(("ach_if_1st:Q9", 1));
        }
        if self.honba3_seen[seat] {
            out.push(("ach:Q10", 1));
        }
        for &y in &self.yaku_won[seat] {
            out.push((yaku_mission_key(y), 1));
        }
        if self.seat_has_apostle(seat, "코미") && self.draw_tenpai[seat] > 0 {
            out.push(("ach:Q12", self.draw_tenpai[seat]));
        }
        if self.seat_has_apostle(seat, "오팔") {
            out.push(("ach_if_1st:Q13", 1));
            if self.dealt_in[seat] {
                out.push(("ach_if_1st:Q14", 1));
            }
        }
        if self.seat_has_apostle(seat, "란") {
            if self.dealer_extensions[seat] > 0 {
                out.push(("ach:Q15", self.dealer_extensions[seat]));
            }
            out.push(("ach:Q16", 1));
        }
        if self.seat_has_apostle(seat, "이드") {
            if self.draw_tenpai[seat] > 0 {
                out.push(("ach:Q17", self.draw_tenpai[seat]));
            }
            if self.dora8_wins[seat] > 0 {
                out.push(("ach:Q18", self.dora8_wins[seat]));
            }
        }
        if self.seat_has_apostle(seat, "실비아") {
            if self.any_has_apostle("리뉴아") {
                out.push(("ach_if_1st:Q19", 1));
            }
            if self.riichi_ippatsu_wins[seat] > 0 {
                out.push(("ach:Q20", self.riichi_ippatsu_wins[seat]));
            }
        }
        if self.seat_has_apostle(seat, "스피키") {
            out.push(("ach:Q21", 1));
        }
        if self.seat_has_apostle(seat, "나이아") && self.riichi_count[seat] > 0 {
            out.push(("ach:Q22", self.riichi_count[seat]));
        }
        if self.world_tree_wins[seat] > 0 {
            out.push(("ach:Q23", self.world_tree_wins[seat]));
        }
        if self.cult_leader_wins[seat] > 0 {
            out.push(("ach:Q24", self.cult_leader_wins[seat]));
        }
        if self.seven_sisters_wins[seat] > 0 {
            out.push(("ach:Q25", self.seven_sisters_wins[seat]));
        }
        if self.total_win_points[seat] > 0 {
            out.push(("ach:Q26", self.total_win_points[seat]));
        }
        if self.rounds_played > 0 {
            out.push(("ach:Q29", self.rounds_played));
        }
        if self.riichi_ippatsu_tsumo[seat] > 0 {
            out.push(("ach:Q30", self.riichi_ippatsu_tsumo[seat]));
        }

        // Expanded Trickcal meme achievements Q31..Q50
        let cond_val = |k: &str| self.conditions[seat].get(k).copied().unwrap_or(0);
        if self.seat_has_apostle(seat, "에르핀") {
            if self.hands_won[seat] > 0 {
                out.push(("ach:Q31", self.hands_won[seat]));
            }
            out.push(("ach_if_1st:Q32", 1));
        }
        if self.seat_has_apostle(seat, "네르") {
            let rons = cond_val("win_ron");
            if rons > 0 {
                out.push(("ach:Q33", rons));
            }
            if !self.dealt_in[seat] {
                out.push(("ach_if_1st:Q34", 1));
            }
        }
        if self.seat_has_apostle(seat, "티그") && cond_val("win_han_ge_5") > 0 {
            out.push(("ach:Q35", cond_val("win_han_ge_5")));
        }
        if self.seat_has_apostle(seat, "버터") && self.dealt_in[seat] && self.hands_won[seat] > 0
        {
            out.push(("ach:Q36", self.hands_won[seat]));
        }
        if self.apostles[seat].as_deref() == Some("시온 더 다크불릿")
            && cond_val("ability_used") > 0
        {
            out.push(("ach:Q37", cond_val("ability_used")));
        }
        if self.apostles[seat].as_deref() == Some("스피키(메이드)") && self.hands_won[seat] > 0
        {
            out.push(("ach:Q38", self.hands_won[seat]));
        }
        if self.seat_has_apostle(seat, "코미") && cond_val("win_menzen") > 0 {
            out.push(("ach:Q39", cond_val("win_menzen")));
        }
        if self.seat_has_apostle(seat, "죠안") {
            out.push(("ach_if_1st:Q40", 1));
        }
        if self.seat_has_apostle(seat, "리뉴아") && cond_val("win_riichi") > 0 {
            out.push(("ach:Q41", cond_val("win_riichi")));
        }
        if (self.seat_has_apostle(seat, "림") && self.any_has_apostle("셰이디"))
            || (self.seat_has_apostle(seat, "셰이디") && self.any_has_apostle("림"))
        {
            out.push(("ach_if_1st:Q42", 1));
        }
        if self.seat_has_apostle(seat, "셰이디") && cond_val("ability_used") > 0 {
            out.push(("ach:Q43", cond_val("ability_used")));
        }
        if self.seat_has_apostle(seat, "우로스") {
            out.push(("ach_if_1st:Q44", 1));
        }
        if self.seat_has_apostle(seat, "벨라") && cond_val("win_tsumo") > 0 {
            out.push(("ach:Q45", cond_val("win_tsumo")));
        }
        out.push(("ach:Q46", 1));
        if cond_val("ability_used") > 0 {
            out.push(("ach:Q47", cond_val("ability_used")));
        }
        if cond_val("win_tsumo") > 0 {
            out.push(("ach:Q48", cond_val("win_tsumo")));
        }
        if self.seat_has_apostle(seat, "에피카") && self.dealer_extensions[seat] > 0 {
            out.push(("ach:Q49", self.dealer_extensions[seat]));
        }
        if cond_val("win_yaku_ge_3") > 0 {
            out.push(("ach:Q27", cond_val("win_yaku_ge_3")));
        }
        if cond_val("win_han_ge_8") > 0 {
            out.push(("ach:Q50", cond_val("win_han_ge_8")));
        }

        out
    }

    pub fn quest_deltas<'a>(&self, seat: usize, economy: &'a Economy) -> Vec<(&'a str, i64)> {
        if seat >= 4 {
            return vec![];
        }
        let mut out = Vec::new();
        for (apostle, def) in &economy.quests {
            let delta = if def.condition == "no_dealin_game" {
                i64::from(!self.dealt_in[seat])
            } else {
                *self.conditions[seat]
                    .get(def.condition.as_str())
                    .unwrap_or(&0)
            };
            if delta > 0 {
                out.push((apostle.as_str(), delta));
            }
        }
        out
    }
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/me/progress", get(get_progress))
        .route("/me/missions/claim", post(claim_missions))
        .route("/me/achievements/claim", post(claim_achievements))
        .route("/me/apostles/unlock", post(unlock_apostle))
        .route("/shop", get(get_shop))
        .route("/shop/buy", post(buy_item))
        .route("/me/equip", post(equip_item))
}

fn action_status(err: ActionError) -> StatusCode {
    match err {
        ActionError::NotFound => StatusCode::NOT_FOUND,
        ActionError::AlreadyOwned => StatusCode::CONFLICT,
        ActionError::InsufficientFunds => StatusCode::PAYMENT_REQUIRED,
        ActionError::NotOwned => StatusCode::FORBIDDEN,
    }
}

async fn get_progress(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let Some(auth) = state.auth.clone() else {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    };
    let Some((_, user)) = session_user(&auth, &headers) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let day = kst_day_string(now_secs());
    let res = auth.db().lock().ok().and_then(|db| {
        db.full_progress(user.id, &day, &state.economy)
            .ok()
            .flatten()
    });
    match res {
        Some(p) => Json(p).into_response(),
        None => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

async fn claim_missions(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let auth = match guard(&state, &headers, &Method::POST) {
        Ok(a) => a,
        Err(code) => return code.into_response(),
    };
    let Some((_, user)) = session_user(&auth, &headers) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let day = kst_day_string(now_secs());
    match auth
        .db()
        .lock()
        .map(|db| db.claim_daily_missions(user.id, &day, &state.economy))
    {
        Ok(Ok(result)) => Json(result).into_response(),
        _ => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

async fn claim_achievements(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let auth = match guard(&state, &headers, &Method::POST) {
        Ok(a) => a,
        Err(code) => return code.into_response(),
    };
    let Some((_, user)) = session_user(&auth, &headers) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let target_id = if body.is_empty() {
        None
    } else {
        match serde_json::from_slice::<serde_json::Value>(&body) {
            Ok(v) => v["id"].as_str().map(String::from),
            Err(_) => return StatusCode::BAD_REQUEST.into_response(),
        }
    };
    match auth
        .db()
        .lock()
        .map(|db| db.claim_achievements(user.id, &state.economy, target_id.as_deref()))
    {
        Ok(Ok(result)) => Json(result).into_response(),
        Ok(Err((ae, _))) => action_status(ae).into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

async fn unlock_apostle(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let auth = match guard(&state, &headers, &Method::POST) {
        Ok(a) => a,
        Err(code) => return code.into_response(),
    };
    let Some((_, user)) = session_user(&auth, &headers) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let Some(apostle) = serde_json::from_slice::<serde_json::Value>(&body)
        .ok()
        .and_then(|v| v["apostle"].as_str().map(String::from))
    else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    let now = now_secs();
    match auth
        .db()
        .lock()
        .map(|db| db.unlock_apostle_with_stickers(user.id, &state.economy, &apostle, now))
    {
        Ok(Ok(())) => StatusCode::NO_CONTENT.into_response(),
        Ok(Err((ae, _))) => action_status(ae).into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

async fn get_shop(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let (owned, equipped) = if let Some(auth) = state.auth.clone() {
        if let Some((_, user)) = session_user(&auth, &headers) {
            auth.db()
                .lock()
                .ok()
                .map(|db| {
                    (
                        db.inventory(user.id).unwrap_or_default(),
                        db.equipped(user.id).ok(),
                    )
                })
                .unwrap_or_default()
        } else {
            Default::default()
        }
    } else {
        Default::default()
    };
    let items: Vec<serde_json::Value> = state
        .economy
        .config
        .shop
        .iter()
        .map(|item| {
            let is_equipped = equipped.as_ref().is_some_and(|e| match item.slot {
                CosmeticSlot::TileBack => e.tile_back.as_deref() == Some(item.id.as_str()),
                CosmeticSlot::TableMat => e.table_mat.as_deref() == Some(item.id.as_str()),
                CosmeticSlot::Title => e.title.as_deref() == Some(item.id.as_str()),
            });
            serde_json::json!({
                "id": item.id,
                "slot": item.slot,
                "name": item.name,
                "currency": item.currency,
                "price": item.price,
                "value": item.value,
                "owned": owned.contains(&item.id),
                "equipped": is_equipped,
            })
        })
        .collect();
    Json(serde_json::json!({ "items": items })).into_response()
}

async fn buy_item(State(state): State<AppState>, headers: HeaderMap, body: Bytes) -> Response {
    let auth = match guard(&state, &headers, &Method::POST) {
        Ok(a) => a,
        Err(code) => return code.into_response(),
    };
    let Some((_, user)) = session_user(&auth, &headers) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let Some(item_id) = serde_json::from_slice::<serde_json::Value>(&body)
        .ok()
        .and_then(|v| v["item_id"].as_str().map(String::from))
    else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    let now = now_secs();
    match auth
        .db()
        .lock()
        .map(|db| db.buy_shop_item(user.id, &state.economy, &item_id, now))
    {
        Ok(Ok(())) => StatusCode::NO_CONTENT.into_response(),
        Ok(Err((ae, _))) => action_status(ae).into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

async fn equip_item(State(state): State<AppState>, headers: HeaderMap, body: Bytes) -> Response {
    let auth = match guard(&state, &headers, &Method::POST) {
        Ok(a) => a,
        Err(code) => return code.into_response(),
    };
    let Some((_, user)) = session_user(&auth, &headers) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let Ok(val) = serde_json::from_slice::<serde_json::Value>(&body) else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    let Ok(slot) = serde_json::from_value::<CosmeticSlot>(val["slot"].clone()) else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    let item_id = val["item_id"].as_str();
    match auth
        .db()
        .lock()
        .map(|db| db.equip_item(user.id, &state.economy, slot, item_id))
    {
        Ok(Ok(eq)) => Json(eq).into_response(),
        Ok(Err((ae, _))) => action_status(ae).into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine::{
        tile::{Seat, TileId},
        win::WinResult,
    };

    #[test]
    fn pure_all_green_uses_its_own_achievement_key() {
        let mut tracker = MatchTracker::default();
        tracker.yaku_won[0].insert(Yaku::JunseiRyuuiisou);
        let deltas = tracker.mission_deltas(0);
        assert!(deltas.contains(&("ach_yaku:JunseiRyuuiisou", 1)));
        assert!(!deltas.contains(&("ach_yaku:Ryuuiisou", 1)));
    }

    fn win_result(yaku: Vec<(Yaku, u32)>, dora: u32, han: u32) -> WinResult {
        WinResult {
            yaku,
            dora,
            red: 0,
            ura: 0,
            honba_han: 0,
            han,
            fu: 30,
            base: 1000,
            wait: None,
            kotsu: 0,
            shuntsu: 0,
            bodies: vec![],
        }
    }

    #[test]
    fn tracker_emits_achievement_deltas() {
        let mut tracker = MatchTracker::default();
        tracker.observe_events(&[
            Event::Dealt {
                dealer: Seat(0),
                hands: [vec![], vec![], vec![], vec![]],
                dora_indicator: TileId(0),
            },
            Event::AbilityUsed {
                seat: Seat(0),
                apostle: "비비".into(),
                ability: "ab".into(),
                target: None,
            },
            Event::AbilityUsed {
                seat: Seat(1),
                apostle: "네르(빡침)".into(),
                ability: "ab".into(),
                target: None,
            },
            Event::AbilityUsed {
                seat: Seat(2),
                apostle: "에르핀(왕도)".into(),
                ability: "ab".into(),
                target: None,
            },
            Event::RiichiAccepted { seat: Seat(0) },
            // Round 1: seat 1 ron off riichi seat 0 (Q3 for seat 1, Q1 for seat 0) -> seat 0 drops to 4th
            Event::Win {
                winner: Seat(1),
                from: Some(Seat(0)),
                win_tile: TileId(0),
                hand: vec![],
                melds: vec![],
                result: win_result(vec![(Yaku::Tanyao, 1)], 0, 1),
                ura_indicators: vec![],
                dealer: Seat(0),
                honba: 0,
                deposits: 0,
                pao: vec![],
                deltas: [-50_000, 50_000, 0, 0],
                scores_after: [24_950_000, 25_050_000, 25_000_000, 25_000_000],
            },
            // Round 2: seat 0 wins with WorldTreeEldr + 30k+ (Q2, Q23, Q26)
            Event::Dealt {
                dealer: Seat(1),
                hands: [vec![], vec![], vec![], vec![]],
                dora_indicator: TileId(0),
            },
            Event::Win {
                winner: Seat(0),
                from: None,
                win_tile: TileId(0),
                hand: vec![],
                melds: vec![],
                result: win_result(vec![(Yaku::WorldTreeEldr, 26)], 0, 26),
                ura_indicators: vec![],
                dealer: Seat(0),
                honba: 3,
                deposits: 0,
                pao: vec![],
                deltas: [1_200_000, -400_000, -400_000, -400_000],
                scores_after: [26_150_000, 24_650_000, 24_600_000, 24_600_000],
            },
            // Round 3: seat 0 wins again -> consecutive 2 wins for 비비 (Q7) + was_4th (ach_if_1st:Q8)
            Event::Win {
                winner: Seat(0),
                from: None,
                win_tile: TileId(0),
                hand: vec![],
                melds: vec![],
                result: win_result(vec![(Yaku::Riichi, 1), (Yaku::Ippatsu, 1)], 0, 2),
                ura_indicators: vec![],
                dealer: Seat(0),
                honba: 4,
                deposits: 0,
                pao: vec![],
                deltas: [30_000, -10_000, -10_000, -10_000],
                scores_after: [26_180_000, 24_640_000, 24_590_000, 24_590_000],
            },
            // Seat 2 wins with Bolttagu causing tobi (Q4, Q5, Q6)
            Event::Win {
                winner: Seat(2),
                from: Some(Seat(3)),
                win_tile: TileId(0),
                hand: vec![],
                melds: vec![],
                result: win_result(vec![(Yaku::Bolttagu, 13)], 0, 13),
                ura_indicators: vec![],
                dealer: Seat(2),
                honba: 0,
                deposits: 0,
                pao: vec![],
                deltas: [0, 0, 25_000_000, -25_000_000],
                scores_after: [26_180_000, 24_640_000, 49_590_000, -410_000],
            },
        ]);

        let d0 = tracker.mission_deltas(0);
        assert!(d0.contains(&("ach:Q1", 1)));
        assert!(d0.contains(&("ach:Q2", 2)));
        assert!(d0.contains(&("ach:Q7", 1)));
        assert!(d0.contains(&("ach_if_1st:Q8", 1)));
        assert!(d0.contains(&("ach:Q10", 1)));
        assert!(d0.contains(&("ach:Q23", 1)));
        assert!(d0.contains(&("ach:Q26", 1_230_000)));
        assert!(d0.contains(&("ach:Q29", 2)));
        assert!(d0.contains(&("ach:Q30", 1)));
        assert!(d0.contains(&("ach:Q46", 1)));
        assert!(d0.contains(&("ach:Q48", 2)));
        assert!(d0.contains(&("ach:Q50", 1)));
        assert!(d0.contains(&("ach_yaku:WorldTreeEldr", 1)));

        let d1 = tracker.mission_deltas(1);
        assert!(d1.contains(&("ach:Q3", 1)));
        assert!(d1.contains(&("ach:Q33", 1)));
        assert!(d1.contains(&("ach_yaku:Tanyao", 1)));

        let d2 = tracker.mission_deltas(2);
        assert!(d2.contains(&("ach:Q4", 1)));
        assert!(d2.contains(&("ach:Q5", 1)));
        assert!(d2.contains(&("ach:Q6", 1)));
        assert!(d2.contains(&("ach:Q31", 1)));
        assert!(d2.contains(&("ach_if_1st:Q32", 1)));
    }
}
