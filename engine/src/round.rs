//! One round (kyoku): deal, draw, discard, riichi, tsumo, ron, furiten (09 sections 3-5).
//! Calls and kans are added in Task 9. Settlement and game progression live elsewhere:
//! the round ends with a `Win` or `Draw` event (see `Round::outcome`).

use crate::action::{Action, ActionError};
use crate::event::{Event, PaoYaku};
use crate::fu::WinContext;
use crate::hand::{Counts, Meld, is_pure_karaten, waits};
use crate::rules::{Rules, consts};
use crate::tile::{Seat, TileId, TileKind};
use crate::wall::Wall;
use crate::win::{WinResult, evaluate};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RiverTile {
    pub tile: TileId,
    pub tsumogiri: bool,
    pub riichi_declare: bool,
    pub called_by: Option<Seat>,
}

/// What the seat to act holds and may do.
#[derive(Clone, Debug)]
struct Turn {
    seat: Seat,
    /// The tile just drawn (also in the hand); `None` after a chi or pon.
    drawn: Option<TileId>,
    /// The drawn tile is a rinshan tile.
    rinshan: bool,
    /// Kinds that may not be discarded (kuikae).
    forbidden: Vec<TileKind>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Resp {
    /// Nothing to decide.
    Idle,
    Waiting,
    Pass,
    Ron,
}

#[derive(Clone, Debug, Default)]
struct Opts {
    ron: bool,
}

/// Responses to a discard (or a kakan) from the three other seats.
#[derive(Clone, Debug)]
struct Pending {
    from: Seat,
    tile: TileId,
    /// `Some(is_double)` when the discard declares riichi.
    declare: Option<bool>,
    resp: [Resp; 4],
    opts: [Opts; 4],
    /// The tile would complete the seat's hand (ignoring furiten).
    ron_chance: [bool; 4],
}

#[derive(Clone, Debug)]
enum Phase {
    Turn(Turn),
    Pending(Pending),
    Ended,
}

#[derive(Clone, Debug)]
pub struct Round {
    rules: Rules,
    wall: Wall,
    hands: [Vec<TileId>; 4],
    melds: [Vec<Meld>; 4],
    rivers: [Vec<RiverTile>; 4],
    dealer: Seat,
    round_wind: TileKind,
    honba: u32,
    scores: [i64; 4],
    deposits: i64,
    riichi: [bool; 4],
    double_riichi: [bool; 4],
    ippatsu: [bool; 4],
    furiten_temp: [bool; 4],
    furiten_riichi: [bool; 4],
    /// Draws taken per seat (rinshan included).
    draws: [u8; 4],
    /// Any chi, pon or kan so far this round.
    any_call: bool,
    pao: [Vec<(PaoYaku, Seat)>; 4],
    phase: Phase,
    outcome: Option<Event>,
}

fn ix(s: Seat) -> usize {
    s.0 as usize
}

fn counts(tiles: &[TileId]) -> Counts {
    let mut c = [0u8; 34];
    for t in tiles {
        c[t.kind().0 as usize] += 1;
    }
    c
}

impl Round {
    /// Deal 13 tiles to each seat; the dealer then draws. Returns the round and the opening events.
    pub fn new(
        rules: Rules,
        wall: Wall,
        dealer: Seat,
        round_wind: TileKind,
        honba: u32,
        scores: [i64; 4],
        deposits: i64,
    ) -> (Round, Vec<Event>) {
        let mut r = Round::blank(rules, wall, dealer, round_wind, honba, scores, deposits);
        for _ in 0..13 {
            for i in 0..4 {
                let t = r.wall.draw().expect("a fresh wall holds the opening deal");
                r.hands[i].push(t);
            }
        }
        for h in &mut r.hands {
            h.sort();
        }
        let mut events = vec![Event::Dealt {
            dealer,
            hands: r.hands.clone(),
            dora_indicator: r.wall.dora_indicators()[0],
        }];
        events.extend(r.start_draw(dealer));
        (r, events)
    }

    fn blank(
        rules: Rules,
        wall: Wall,
        dealer: Seat,
        round_wind: TileKind,
        honba: u32,
        scores: [i64; 4],
        deposits: i64,
    ) -> Round {
        Round {
            rules,
            wall,
            hands: Default::default(),
            melds: Default::default(),
            rivers: Default::default(),
            dealer,
            round_wind,
            honba,
            scores,
            deposits,
            riichi: [false; 4],
            double_riichi: [false; 4],
            ippatsu: [false; 4],
            furiten_temp: [false; 4],
            furiten_riichi: [false; 4],
            draws: [0; 4],
            any_call: false,
            pao: Default::default(),
            phase: Phase::Ended,
            outcome: None,
        }
    }

    pub fn scores(&self) -> [i64; 4] {
        self.scores
    }

    /// Riichi sticks on the table (carried in plus accepted this round), in points.
    pub fn deposits(&self) -> i64 {
        self.deposits
    }

    pub fn honba(&self) -> u32 {
        self.honba
    }

    pub fn dealer(&self) -> Seat {
        self.dealer
    }

    pub fn round_wind(&self) -> TileKind {
        self.round_wind
    }

    pub fn hand(&self, seat: Seat) -> &[TileId] {
        &self.hands[ix(seat)]
    }

    pub fn melds(&self, seat: Seat) -> &[Meld] {
        &self.melds[ix(seat)]
    }

    pub fn river(&self, seat: Seat) -> &[RiverTile] {
        &self.rivers[ix(seat)]
    }

    pub fn in_riichi(&self, seat: Seat) -> bool {
        self.riichi[ix(seat)]
    }

    pub fn dora_indicators(&self) -> &[TileId] {
        self.wall.dora_indicators()
    }

    pub fn wall_remaining(&self) -> usize {
        self.wall.remaining()
    }

    /// The `Win` or `Draw` event once the round is over.
    pub fn outcome(&self) -> Option<&Event> {
        self.outcome.as_ref()
    }

    pub fn is_over(&self) -> bool {
        self.outcome.is_some()
    }

    /// The seat whose turn it is (holds a drawn or called tile), if any.
    pub fn turn_seat(&self) -> Option<Seat> {
        match &self.phase {
            Phase::Turn(t) => Some(t.seat),
            _ => None,
        }
    }

    // ---- evaluation helpers ----

    fn seat_wind(&self, seat: Seat) -> TileKind {
        TileKind(27 + (seat.0 + 4 - self.dealer.0) % 4)
    }

    fn base_ctx(&self, seat: Seat, win_tile: TileKind, tsumo: bool) -> WinContext {
        let i = ix(seat);
        let menzen = self.melds[i].iter().all(|m| !m.is_open());
        let mut ctx = WinContext::new(
            self.seat_wind(seat),
            self.round_wind,
            win_tile,
            tsumo,
            menzen,
        );
        ctx.riichi = self.riichi[i];
        ctx.double_riichi = self.double_riichi[i];
        ctx.ippatsu = self.ippatsu[i];
        ctx
    }

    fn evaluate_hand(&self, seat: Seat, closed: &[TileId], ctx: &WinContext) -> Option<WinResult> {
        let dora: Vec<TileKind> = self
            .wall
            .dora_indicators()
            .iter()
            .map(|t| t.kind().dora_from_indicator())
            .collect();
        let ura: Vec<TileKind> = self
            .wall
            .ura_indicators()
            .iter()
            .map(|t| t.kind().dora_from_indicator())
            .collect();
        evaluate(
            &counts(closed),
            closed,
            &self.melds[ix(seat)],
            ctx,
            &dora,
            &ura,
            self.honba,
            &self.rules,
        )
    }

    /// Tsumo result for the seat to act (its drawn tile completes the hand).
    fn tsumo_result(&self, turn: &Turn) -> Option<WinResult> {
        let drawn = turn.drawn?;
        let seat = turn.seat;
        let i = ix(seat);
        let mut ctx = self.base_ctx(seat, drawn.kind(), true);
        ctx.rinshan = turn.rinshan;
        ctx.haitei = !turn.rinshan && self.wall.remaining() == 0;
        let first = self.draws[i] == 1 && self.rivers[i].is_empty() && !self.any_call;
        ctx.tenhou = first && seat == self.dealer;
        ctx.chiihou = first && seat != self.dealer;
        self.evaluate_hand(seat, &self.hands[i], &ctx)
    }

    /// Ron result for `seat` on `tile` (a discard, or a kakan tile when `chankan`).
    /// Furiten is not considered here.
    fn ron_result(&self, seat: Seat, tile: TileId, chankan: bool) -> Option<WinResult> {
        let i = ix(seat);
        let mut ctx = self.base_ctx(seat, tile.kind(), false);
        ctx.chankan = chankan;
        ctx.houtei = !chankan && self.wall.remaining() == 0;
        ctx.renhou = self.draws[i] == 0 && !self.any_call;
        let mut closed = self.hands[i].clone();
        closed.push(tile);
        self.evaluate_hand(seat, &closed, &ctx)
    }

    /// Waits of a 13-tile hand (`13 - 3 x melds` concealed tiles).
    fn hand_waits(&self, seat: Seat) -> Vec<TileKind> {
        waits(&counts(&self.hands[ix(seat)]), self.melds[ix(seat)].len())
    }

    fn is_furiten(&self, seat: Seat) -> bool {
        let i = ix(seat);
        if self.furiten_temp[i] || self.furiten_riichi[i] {
            return true;
        }
        let w = self.hand_waits(seat);
        self.rivers[i].iter().any(|r| w.contains(&r.tile.kind()))
    }

    /// Formal tenpai (pure karaten excluded) for a 13-tile hand.
    fn is_tenpai_counts(&self, closed: &Counts, melds: &[Meld]) -> bool {
        let w = waits(closed, melds.len());
        !w.is_empty() && !is_pure_karaten(closed, melds, &w)
    }

    /// A chi, pon or kan happened: ippatsu is lost for everyone and the call
    /// ends tenhou/chiihou/double riichi/renhou chances.
    #[allow(dead_code)] // used by the call paths added in Task 9
    fn note_call(&mut self) {
        self.any_call = true;
        self.ippatsu = [false; 4];
    }

    fn mark_miss(&mut self, seat: Seat) {
        if self.riichi[ix(seat)] {
            self.furiten_riichi[ix(seat)] = true;
        } else {
            self.furiten_temp[ix(seat)] = true;
        }
    }

    // ---- actions ----

    pub fn legal_actions(&self, seat: Seat) -> Vec<Action> {
        match &self.phase {
            Phase::Turn(t) if t.seat == seat => self.turn_actions(t),
            Phase::Pending(p) if p.resp[ix(seat)] == Resp::Waiting => {
                let mut v = Vec::new();
                if p.opts[ix(seat)].ron {
                    v.push(Action::Ron);
                }
                v.push(Action::Pass);
                v
            }
            _ => Vec::new(),
        }
    }

    fn turn_actions(&self, t: &Turn) -> Vec<Action> {
        let s = t.seat;
        let i = ix(s);
        let mut v = Vec::new();
        for &tile in &self.hands[i] {
            if self.riichi[i] && Some(tile) != t.drawn {
                continue;
            }
            if t.forbidden.contains(&tile.kind()) {
                continue;
            }
            v.push(Action::Discard(tile));
        }
        if t.drawn.is_none() {
            return v;
        }
        if self.tsumo_result(t).is_some() {
            v.push(Action::Tsumo);
        }
        if self.can_declare_riichi(s) {
            for &tile in &self.hands[i] {
                let mut c = counts(&self.hands[i]);
                c[tile.kind().0 as usize] -= 1;
                if self.is_tenpai_counts(&c, &self.melds[i]) {
                    v.push(Action::Riichi(tile));
                }
            }
        }
        v
    }

    fn can_declare_riichi(&self, s: Seat) -> bool {
        let i = ix(s);
        !self.riichi[i] && self.melds[i].iter().all(|m| !m.is_open()) && self.wall.remaining() > 0
    }

    pub fn apply(&mut self, seat: Seat, action: Action) -> Result<Vec<Event>, ActionError> {
        if !self.legal_actions(seat).contains(&action) {
            let can_act = match &self.phase {
                Phase::Turn(t) => t.seat == seat,
                Phase::Pending(p) => p.resp[ix(seat)] == Resp::Waiting,
                Phase::Ended => false,
            };
            return Err(if can_act {
                ActionError::Illegal
            } else {
                ActionError::NotYourTurn
            });
        }
        match action {
            Action::Discard(t) => Ok(self.do_discard(seat, t, false)),
            Action::Riichi(t) => Ok(self.do_discard(seat, t, true)),
            Action::Tsumo => Ok(self.do_tsumo(seat)),
            Action::Ron | Action::Pass => Ok(self.answer(seat, action)),
            _ => Err(ActionError::Illegal),
        }
    }

    fn do_tsumo(&mut self, seat: Seat) -> Vec<Event> {
        let Phase::Turn(turn) = std::mem::replace(&mut self.phase, Phase::Ended) else {
            unreachable!("tsumo is only legal on a turn")
        };
        let result = self
            .tsumo_result(&turn)
            .expect("tsumo was checked as legal");
        let tile = turn.drawn.expect("tsumo has a drawn tile");
        self.finish_win(seat, None, tile, result)
    }

    fn finish_win(
        &mut self,
        winner: Seat,
        from: Option<Seat>,
        win_tile: TileId,
        result: WinResult,
    ) -> Vec<Event> {
        let i = ix(winner);
        let mut hand = self.hands[i].clone();
        if from.is_some() {
            hand.push(win_tile);
        }
        hand.sort();
        let in_riichi = self.riichi[i] || self.double_riichi[i];
        let ev = Event::Win {
            winner,
            from,
            win_tile,
            hand,
            melds: self.melds[i].clone(),
            result,
            ura_indicators: if in_riichi {
                self.wall.ura_indicators()
            } else {
                Vec::new()
            },
            dealer: self.dealer,
            honba: self.honba,
            deposits: self.deposits,
            pao: self.pao[i].clone(),
        };
        self.phase = Phase::Ended;
        self.outcome = Some(ev.clone());
        vec![ev]
    }

    fn do_discard(&mut self, seat: Seat, tile: TileId, riichi: bool) -> Vec<Event> {
        let Phase::Turn(turn) = std::mem::replace(&mut self.phase, Phase::Ended) else {
            unreachable!("a discard is only legal on a turn")
        };
        let i = ix(seat);
        let pos = self.hands[i]
            .iter()
            .position(|&t| t == tile)
            .expect("the tile was checked to be in hand");
        self.hands[i].remove(pos);
        let tsumogiri = turn.drawn == Some(tile);
        self.ippatsu[i] = false;
        self.furiten_temp[i] = false;
        let declare = riichi.then(|| self.rivers[i].is_empty() && !self.any_call);
        self.rivers[i].push(RiverTile {
            tile,
            tsumogiri,
            riichi_declare: riichi,
            called_by: None,
        });
        let mut events = vec![Event::Discarded {
            seat,
            tile,
            tsumogiri,
            riichi,
        }];
        events.extend(self.open_pending(seat, tile, declare));
        events
    }

    /// Ask the other seats about the discard; resolve at once when nobody has a choice.
    fn open_pending(&mut self, from: Seat, tile: TileId, declare: Option<bool>) -> Vec<Event> {
        let mut p = Pending {
            from,
            tile,
            declare,
            resp: [Resp::Idle; 4],
            opts: Default::default(),
            ron_chance: [false; 4],
        };
        for k in 1..4 {
            let s = Seat((from.0 + k) % 4);
            let i = ix(s);
            p.ron_chance[i] = self.ron_result(s, tile, false).is_some();
            let ron_legal = p.ron_chance[i] && !self.is_furiten(s);
            p.opts[i] = Opts { ron: ron_legal };
            if ron_legal {
                p.resp[i] = Resp::Waiting;
            }
        }
        self.settle_pending(p)
    }

    /// Store the pending state, or resolve it when every seat has answered.
    fn settle_pending(&mut self, p: Pending) -> Vec<Event> {
        if p.resp.contains(&Resp::Waiting) {
            self.phase = Phase::Pending(p);
            Vec::new()
        } else {
            self.resolve(p)
        }
    }

    fn answer(&mut self, seat: Seat, action: Action) -> Vec<Event> {
        let Phase::Pending(mut p) = std::mem::replace(&mut self.phase, Phase::Ended) else {
            unreachable!("answers are only legal while pending")
        };
        p.resp[ix(seat)] = if action == Action::Ron {
            Resp::Ron
        } else {
            Resp::Pass
        };
        self.settle_pending(p)
    }

    fn resolve(&mut self, p: Pending) -> Vec<Event> {
        // Atamahane: the first ron after the discarder wins.
        for k in 1..4 {
            let s = Seat((p.from.0 + k) % 4);
            if p.resp[ix(s)] == Resp::Ron {
                let result = self
                    .ron_result(s, p.tile, false)
                    .expect("ron was checked as legal");
                return self.finish_win(s, Some(p.from), p.tile, result);
            }
        }
        for k in 1..4 {
            let s = Seat((p.from.0 + k) % 4);
            if p.ron_chance[ix(s)] {
                self.mark_miss(s);
            }
        }
        let mut events = Vec::new();
        if let Some(double) = p.declare {
            self.accept_riichi(p.from, double);
            events.push(Event::RiichiAccepted { seat: p.from });
        }
        events.extend(self.start_draw(p.from.next()));
        events
    }

    fn accept_riichi(&mut self, seat: Seat, double: bool) {
        let i = ix(seat);
        self.riichi[i] = true;
        self.double_riichi[i] = double;
        self.ippatsu[i] = true;
        self.scores[i] -= consts::RIICHI_DEPOSIT;
        self.deposits += consts::RIICHI_DEPOSIT;
    }

    fn start_draw(&mut self, seat: Seat) -> Vec<Event> {
        let Some(tile) = self.wall.draw() else {
            return self.end_draw();
        };
        let i = ix(seat);
        self.hands[i].push(tile);
        self.hands[i].sort();
        self.draws[i] += 1;
        self.phase = Phase::Turn(Turn {
            seat,
            drawn: Some(tile),
            rinshan: false,
            forbidden: Vec::new(),
        });
        vec![Event::Drew { seat, tile }]
    }

    /// Exhaustive draw after the last tile.
    fn end_draw(&mut self) -> Vec<Event> {
        let mut tenpai = [false; 4];
        let mut hands: [Vec<TileId>; 4] = Default::default();
        for i in 0..4 {
            tenpai[i] = self.is_tenpai_counts(&counts(&self.hands[i]), &self.melds[i]);
            if tenpai[i] {
                hands[i] = self.hands[i].clone();
            }
        }
        let ev = Event::Draw { tenpai, hands };
        self.phase = Phase::Ended;
        self.outcome = Some(ev.clone());
        vec![ev]
    }
}

#[cfg(test)]
mod tests;
