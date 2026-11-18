//! What one seat may see: its own tiles, everything public, never other hands, the wall or
//! the ura indicators (those appear only inside a `Win` event).

use crate::ability::VisibleEffect;
use crate::action::Action;
use crate::event::Event;
use crate::game::Game;
use crate::hand::Meld;
use crate::round::{FACE_DOWN_TILE, RiverTile};
use crate::tile::{Seat, TileId, TileKind};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct PlayerView {
    pub seat: Seat,
    /// Own concealed tiles, without the tile just drawn.
    pub my_hand: Vec<TileId>,
    /// Own tile just drawn (while it is this seat's turn to discard).
    pub my_draw: Option<TileId>,
    /// Concealed tiles per seat, own seat included (the drawn tile counts).
    pub others_hand_sizes: [u8; 4],
    pub melds: [Vec<Meld>; 4],
    pub rivers: [Vec<RiverTile>; 4],
    pub riichi: [bool; 4],
    pub dora_indicators: Vec<TileId>,
    pub scores: [i64; 4],
    pub deposits: i64,
    pub honba: u32,
    /// Round wind tile and dealer number 1..=4.
    pub round: (TileKind, u8),
    pub wall_remaining: usize,
    pub legal_actions: Vec<Action>,
    /// Current SP per seat. All zero when abilities are off.
    #[serde(default)]
    pub sp: [u8; 4],
    /// Remaining uses per seat. `None` when that seat has no numeric cap.
    #[serde(default)]
    pub uses_left: [Option<u8>; 4],
    /// Public ability effects still in force (seals, and later the visible ones).
    #[serde(default)]
    pub effects: Vec<VisibleEffect>,
    /// Tiles this seat may pick as its next draw. Absent for every other seat.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", ts(optional))]
    pub wall_choice: Option<Vec<TileId>>,
}

impl Game {
    pub fn view(&self, seat: Seat) -> PlayerView {
        let r = &self.round;
        let drawn = r.drawn(seat);
        let mut my_hand: Vec<TileId> = r.hand(seat).to_vec();
        if let Some(pos) = drawn.and_then(|d| my_hand.iter().position(|&t| t == d)) {
            my_hand.remove(pos);
        }
        let seats = [Seat(0), Seat(1), Seat(2), Seat(3)];
        PlayerView {
            seat,
            my_hand,
            my_draw: drawn,
            others_hand_sizes: seats.map(|s| r.hand(s).len() as u8),
            melds: seats.map(|s| r.melds(s).to_vec()),
            rivers: seats.map(|s| r.river_for(seat, s)),
            riichi: seats.map(|s| r.in_riichi(s)),
            dora_indicators: r.dora_indicators().to_vec(),
            scores: self.scores(),
            deposits: self.deposits(),
            honba: self.honba(),
            round: self.round_label(),
            wall_remaining: r.wall_remaining(),
            legal_actions: self.legal_actions(seat),
            sp: r.ability_sp(),
            uses_left: r.ability_uses(),
            effects: r.visible_effects(),
            wall_choice: r.wall_choice_for(seat),
        }
    }

    /// The events as `seat` may see them: other seats' dealt hands are removed and their draws
    /// become `DrewHidden`. Face-down discards stay hidden until a ron or a call reveals them.
    /// Wall swaps are omitted entirely.
    pub fn events_for(seat: Seat, events: &[Event]) -> Vec<Event> {
        events
            .iter()
            .filter_map(|e| match e {
                Event::Dealt {
                    dealer,
                    hands,
                    dora_indicator,
                } => {
                    let mut hands = hands.clone();
                    for (i, h) in hands.iter_mut().enumerate() {
                        if i != seat.0 as usize {
                            h.clear();
                        }
                    }
                    Some(Event::Dealt {
                        dealer: *dealer,
                        hands,
                        dora_indicator: *dora_indicator,
                    })
                }
                Event::Drew { seat: s, .. } if *s != seat => Some(Event::DrewHidden { seat: *s }),
                Event::Discarded {
                    seat: s,
                    tile,
                    tsumogiri,
                    riichi,
                    face_down,
                } => {
                    let hidden = *face_down == Some(true)
                        && *s != seat
                        && !discard_revealed(events, *s, *tile);
                    Some(Event::Discarded {
                        seat: *s,
                        tile: if hidden { FACE_DOWN_TILE } else { *tile },
                        tsumogiri: *tsumogiri,
                        riichi: *riichi,
                        face_down: if hidden { Some(true) } else { None },
                    })
                }
                Event::WallSwapped { .. } => None,
                other => Some(other.clone()),
            })
            .collect()
    }
}

/// A later ron or call has made this discard public.
fn discard_revealed(events: &[Event], discarder: Seat, tile: TileId) -> bool {
    events.iter().any(|e| match e {
        Event::Win {
            from: Some(seat),
            win_tile,
            ..
        } => *seat == discarder && *win_tile == tile,
        Event::Called { meld, .. } => meld_shows(meld, discarder, tile),
        _ => false,
    })
}

fn meld_shows(meld: &Meld, discarder: Seat, tile: TileId) -> bool {
    match meld {
        Meld::Chi { called, from, .. }
        | Meld::Pon { called, from, .. }
        | Meld::Daiminkan { called, from, .. } => *called == tile && *from == discarder,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::Rules;
    use serde_json::Value;

    /// Every integer inside tile-bearing fields (seats and kinds are skipped).
    fn tile_numbers(v: &Value, out: &mut Vec<u64>) {
        match v {
            Value::Number(n) => out.extend(n.as_u64()),
            Value::Array(a) => a.iter().for_each(|x| tile_numbers(x, out)),
            Value::Object(m) => {
                for (k, x) in m {
                    if !matches!(k.as_str(), "from" | "called_by") {
                        tile_numbers(x, out);
                    }
                }
            }
            _ => {}
        }
    }

    #[test]
    fn view_hides_other_hands() {
        let g = Game::new(Rules::default(), 42.into());
        for me in 0..4u8 {
            let view = g.view(Seat(me));
            let json = serde_json::to_value(&view).expect("serializes");
            let obj = json.as_object().expect("an object");
            let mut shown = Vec::new();
            for key in ["my_hand", "my_draw", "melds", "rivers", "dora_indicators"] {
                tile_numbers(&obj[key], &mut shown);
            }
            // no field that could carry a wall or other hands
            assert!(!obj.contains_key("hands") && !obj.contains_key("wall"));
            assert!(!obj.contains_key("ura_indicators"));
            for other in (0..4u8).filter(|&o| o != me) {
                for t in g.round.hand(Seat(other)) {
                    assert!(
                        !shown.contains(&(t.0 as u64)),
                        "seat {me} sees tile {} of seat {other}",
                        t.0
                    );
                }
            }
            // own information is complete and consistent
            assert_eq!(
                view.my_hand.len() + view.my_draw.iter().count(),
                g.round.hand(Seat(me)).len()
            );
            assert_eq!(view.others_hand_sizes, [14, 13, 13, 13]);
            // legal actions only name own tiles (seen through the typed value)
            for a in &view.legal_actions {
                match a {
                    Action::Discard(t) | Action::Riichi(t) | Action::Kakan(t) => {
                        assert!(g.round.hand(Seat(me)).contains(t))
                    }
                    _ => {}
                }
            }
        }
        // the dealt events are filtered as well
        let filtered = Game::events_for(Seat(1), g.opening_events());
        match &filtered[0] {
            Event::Dealt { hands, .. } => {
                assert!(hands[0].is_empty() && hands[2].is_empty() && hands[3].is_empty());
                assert_eq!(hands[1].len(), 13);
            }
            e => panic!("unexpected {e:?}"),
        }
        assert!(matches!(filtered[1], Event::DrewHidden { seat: Seat(0) }));
        let own = Game::events_for(Seat(0), g.opening_events());
        assert!(matches!(own[1], Event::Drew { seat: Seat(0), .. }));
    }

    #[test]
    fn tsumogiri_flag_in_river() {
        let mut g = Game::new(Rules::default(), 5.into());
        // Everyone passes whatever is offered, so turns go around the table.
        let mut flags: Vec<bool> = Vec::new();
        for step in 0..8 {
            let seat = (0..4u8)
                .map(Seat)
                .find(|&s| g.round.turn_seat() == Some(s))
                .expect("a seat is to discard");
            let view = g.view(seat);
            let draw = view.my_draw.expect("a drawn tile");
            // alternate: tsumogiri, then a tile from the hand
            let tsumogiri = step % 2 == 0;
            let tile = if tsumogiri { draw } else { view.my_hand[0] };
            flags.push(tsumogiri);
            g.apply(seat, Action::Discard(tile)).expect("legal discard");
            for s in 0..4u8 {
                while g.legal_actions(Seat(s)).contains(&Action::Pass) {
                    g.apply(Seat(s), Action::Pass).expect("pass");
                }
            }
            let river = &g.view(Seat(3)).rivers[seat.0 as usize];
            assert_eq!(river.last().expect("discarded").tsumogiri, tsumogiri);
            assert_eq!(river.last().expect("discarded").tile, tile);
        }
    }
}
