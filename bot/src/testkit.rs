//! Hand-built `PlayerView`s for tests.

use engine::action::Action;
use engine::hand::counts_from_notation;
use engine::round::RiverTile;
use engine::tile::{Seat, TileId, TileKind};
use engine::view::PlayerView;

/// Hands out distinct tile ids per kind (red fives last).
pub struct Pool {
    used: [u8; 34],
}

impl Default for Pool {
    fn default() -> Self {
        Pool { used: [0; 34] }
    }
}

impl Pool {
    pub fn take(&mut self, notation: &str) -> Vec<TileId> {
        let counts = counts_from_notation(notation);
        let mut out = Vec::new();
        for (k, &n) in counts.iter().enumerate() {
            for _ in 0..n {
                let copy = 3 - self.used[k];
                self.used[k] += 1;
                out.push(TileId(k as u8 * 4 + copy));
            }
        }
        out
    }

    pub fn one(&mut self, notation: &str) -> TileId {
        self.take(notation)[0]
    }
}

pub fn empty_view(seat: u8) -> PlayerView {
    PlayerView {
        seat: Seat(seat),
        dealer: Seat(0),
        my_hand: vec![],
        my_draw: None,
        others_hand_sizes: [13; 4],
        melds: Default::default(),
        rivers: Default::default(),
        riichi: [false; 4],
        dora_indicators: vec![],
        scores: [25_000; 4],
        deposits: 0,
        honba: 0,
        round: (TileKind(27), 1),
        wall_remaining: 60,
        wall_break: engine::dice::WallBreak {
            seat: Seat(0),
            stacks: 7,
        },
        legal_actions: vec![],
        sp: [0; 4],
        uses_left: [None; 4],
        effects: Vec::new(),
        wall_choice: None,
        private_notes: None,
        prompt: None,
    }
}

/// A view on own turn: `hand` plus a drawn tile, with a discard action for every tile.
pub fn turn_view(pool: &mut Pool, seat: u8, hand: &str, draw: &str) -> PlayerView {
    let mut v = empty_view(seat);
    v.my_hand = pool.take(hand);
    v.my_draw = Some(pool.one(draw));
    v.legal_actions = v
        .my_hand
        .iter()
        .chain(v.my_draw.iter())
        .map(|&t| Action::Discard(t))
        .collect();
    v
}

pub fn river_tile(tile: TileId) -> RiverTile {
    RiverTile {
        tile,
        tsumogiri: false,
        riichi_declare: false,
        called_by: None,
        face_down: None,
    }
}

pub fn kind_of(action: Action) -> TileKind {
    match action {
        Action::Discard(t) | Action::Riichi(t) => t.kind(),
        a => panic!("not a discard: {a:?}"),
    }
}

/// The kind of a single-tile notation such as `"5m"`.
pub fn k(notation: &str) -> TileKind {
    let c = counts_from_notation(notation);
    TileKind(c.iter().position(|&n| n == 1).expect("one tile") as u8)
}
