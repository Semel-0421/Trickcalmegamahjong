//! What one seat may see: its own tiles, everything public, never other hands, the wall or
//! the ura indicators (those appear only inside a `Win` event).

use crate::ability::{PrivateNote, VisibleEffect};
use crate::action::Action;
use crate::dice::WallBreak;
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
    /// Absolute seat of the current dealer (친).
    pub dealer: Seat,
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
    #[serde(deserialize_with = "crate::points::deserialize_scores")]
    pub scores: [i128; 4],
    #[serde(deserialize_with = "crate::points::deserialize_points")]
    pub deposits: i128,
    pub honba: u32,
    /// Round wind tile and dealer number 1..=4.
    pub round: (TileKind, u8),
    pub wall_remaining: usize,
    /// Where this hand's wall is broken (the dealer's dice), so a reconnect can lay out the wall.
    pub wall_break: WallBreak,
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
    /// Facts only this seat may read (B28). Empty for most seats.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", ts(optional))]
    pub private_notes: Option<Vec<PrivateNote>>,
    /// The ability choice this seat has to make now, when the plain action bar cannot show it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", ts(optional))]
    pub prompt: Option<AbilityPrompt>,
}

/// What kind of ability choice a seat faces. The matching actions are in `legal_actions`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum PromptKind {
    /// Pick one of `tiles` as the next draw; the choice is the tile's index.
    WallChoice,
    /// 벨라: pick an opponent's river tile and a hand tile (`Action::RiverExchange`).
    RiverExchange,
    /// 비비: `tiles` are the shown indicator and the hidden slot; swap with choice 1 or play on.
    ViviSwap,
    /// 리뉴아: pick the ippatsu draw among `tiles` by index.
    RinyuaDesignate,
    /// 바롱: pick the tile kind (0..=33) the river tile `tiles[0]` shows to the others.
    BaronDisguise,
    /// 셰이디(역전): pick one of `tiles` (by index) as your own dora.
    ShadyDora,
    /// 셰이디(역전): pick the opponent whose latest discard is hidden.
    ShadyHide,
    /// 셰이디(역전): pick the opponent who is sealed for 3 draws.
    ShadySeal,
    /// 우로스: the free wall cycle is on offer (choice 0).
    Cycle,
    /// v2 리뉴아: declare riichi with the active ability (`Action::RiichiAbility`).
    RiichiAbility,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct AbilityPrompt {
    pub kind: PromptKind,
    /// Tiles the choice is about, in choice order. Empty when the actions say it all.
    pub tiles: Vec<TileId>,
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
            dealer: self.dealer(),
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
            wall_break: self.wall_break(),
            legal_actions: self.legal_actions(seat),
            sp: r.ability_sp(),
            uses_left: r.ability_uses(),
            effects: r.visible_effects(),
            wall_choice: r.wall_choice_for(seat),
            private_notes: Some(r.private_notes_for(seat)).filter(|notes| !notes.is_empty()),
            prompt: r.prompt_for(seat),
        }
    }

    /// The events as `seat` may see them: other seats' dealt hands are removed and their draws
    /// become `DrewHidden`. Face-down discards stay hidden until a ron or a call reveals them.
    /// Wall swaps are omitted entirely.
    pub fn events_for(seat: Seat, events: &[Event]) -> Vec<Event> {
        let disguised = |owner: Seat, tile: TileId| -> Option<TileId> {
            if owner == seat {
                return None;
            }
            events.iter().find_map(|e| match e {
                Event::Disguised {
                    seat: s,
                    tile: t,
                    kind,
                } if *s == owner && *t == tile && !discard_revealed(events, owner, tile) => {
                    Some(TileId::disguised_as(*kind))
                }
                _ => None,
            })
        };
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
                    let shown = if hidden {
                        FACE_DOWN_TILE
                    } else {
                        disguised(*s, *tile).unwrap_or(*tile)
                    };
                    Some(Event::Discarded {
                        seat: *s,
                        tile: shown,
                        tsumogiri: *tsumogiri,
                        riichi: *riichi,
                        face_down: if hidden { Some(true) } else { None },
                    })
                }
                Event::Disguised {
                    seat: s,
                    tile,
                    kind,
                } => Some(Event::Disguised {
                    seat: *s,
                    tile: disguised(*s, *tile).unwrap_or(*tile),
                    kind: *kind,
                }),
                Event::RiverExchanged {
                    seat: by,
                    from,
                    index,
                    taken,
                    placed,
                } if *by != seat => Some(Event::RiverExchanged {
                    seat: *by,
                    from: *from,
                    index: *index,
                    taken: disguised(*from, *taken).unwrap_or(*taken),
                    placed: *placed,
                }),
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
    fn every_view_carries_the_hands_wall_break() {
        let g = Game::new(Rules::default(), 42.into());
        for me in 0..4u8 {
            assert_eq!(g.view(Seat(me)).wall_break, g.wall_break());
        }
        let json = serde_json::to_value(g.view(Seat(0))).unwrap();
        assert_eq!(json["wall_break"]["stacks"], g.wall_break().stacks);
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

    #[test]
    fn reconnect_gets_the_same_filtered_view_and_old_json_still_loads() {
        use crate::ability::{Personality, SeatApostle};
        use rand::{RngExt, SeedableRng};
        let names = ["셰이디", "바롱", "리스티", "벨라"];
        let apostles: [Option<SeatApostle>; 4] = std::array::from_fn(|i| {
            Some(SeatApostle {
                apostle: names[i].to_owned(),
                personality: Personality::Pure,
            })
        });
        let rules = Rules {
            abilities: true,
            ..Rules::default()
        };
        let mut g = Game::new_with_apostles(rules, 77.into(), apostles);
        let mut rng = rand_chacha::ChaCha20Rng::seed_from_u64(5);
        for _ in 0..400 {
            if g.result().is_some() {
                break;
            }
            let Some(seat) = (0..4u8).map(Seat).find(|s| !g.legal_actions(*s).is_empty()) else {
                break;
            };
            let actions = g.legal_actions(seat);
            let pick = actions[rng.random_range(0..actions.len())];
            g.apply(seat, pick).expect("a legal action");
            g.start_next_round();
            for s in (0..4u8).map(Seat) {
                let view = g.view(s);
                assert_eq!(view, g.view(s), "a reconnect sees the same view");
                let json = serde_json::to_value(&view).expect("serializes");
                let back: PlayerView = serde_json::from_value(json.clone()).expect("round trip");
                assert_eq!(back, view);
                let mut old = json;
                let object = old.as_object_mut().expect("an object");
                object.remove("private_notes");
                object.remove("prompt");
                let loaded: PlayerView = serde_json::from_value(old).expect("old shape loads");
                assert!(loaded.private_notes.is_none() && loaded.prompt.is_none());
            }
        }
    }
}
