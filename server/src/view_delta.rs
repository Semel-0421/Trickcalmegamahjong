use engine::{event::Event, view::PlayerView};
use protocol::{ServerMsg, TimerInfo};
use serde::{Serialize, Serializer, ser::SerializeMap};

#[derive(Default)]
pub(crate) struct UpdateStream {
    previous: Option<PlayerView>,
}

#[derive(Serialize)]
struct Delta<'a> {
    #[serde(rename = "type")]
    kind: &'static str,
    patch: ViewPatch<'a>,
    events: &'a [Event],
    timer: &'a TimerInfo,
}

struct ViewPatch<'a>(&'a PlayerView, &'a PlayerView);

impl Serialize for ViewPatch<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let Self(before, after) = *self;
        let mut map = serializer.serialize_map(None)?;
        macro_rules! changes {
            ($($field:ident),+ $(,)?) => {
                // Keep this exhaustive as PlayerView grows.
                let PlayerView { $($field),+ } = after;
                $(if &before.$field != $field {
                    map.serialize_entry(stringify!($field), $field)?;
                })+
            };
        }
        changes!(
            seat,
            dealer,
            my_hand,
            my_draw,
            others_hand_sizes,
            melds,
            rivers,
            riichi,
            dora_indicators,
            scores,
            deposits,
            honba,
            round,
            wall_remaining,
            wall_break,
            legal_actions,
            sp,
            uses_left,
            effects,
            wall_choice,
            private_notes,
            prompt,
        );
        map.end()
    }
}

impl UpdateStream {
    pub(crate) fn encode(&mut self, message: ServerMsg) -> serde_json::Result<String> {
        let encoded = match (&message, &self.previous) {
            (
                ServerMsg::Update {
                    view,
                    events,
                    timer,
                },
                Some(previous),
            ) if previous.seat == view.seat
                && !events.is_empty()
                && !events
                    .iter()
                    .any(|event| matches!(event, Event::Dealt { .. })) =>
            {
                serde_json::to_string(&Delta {
                    kind: "view_delta",
                    patch: ViewPatch(previous, view),
                    events,
                    timer,
                })
            }
            _ => serde_json::to_string(&message),
        }?;
        match message {
            ServerMsg::Update { view, .. } => self.previous = Some(view),
            ServerMsg::Joined { .. } | ServerMsg::GameOver { .. } => self.previous = None,
            _ => (),
        }
        Ok(encoded)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine::{
        game::Game,
        rules::Rules,
        tile::{Seat, TileId},
    };
    use serde_json::{Value, json};

    fn update(view: PlayerView, events: Vec<Event>) -> ServerMsg {
        ServerMsg::Update {
            view,
            events,
            timer: Box::default(),
        }
    }

    #[test]
    fn round_trip_delta_with_optional_clear_and_reconnect_snapshot() {
        let game = Game::new(Rules::default(), 1u64.into());
        let mut before = game.view(Seat(0));
        before.wall_choice = Some(vec![TileId(1)]);
        let mut after = before.clone();
        after.wall_choice = None;
        after.wall_remaining -= 1;
        after.scores[0] = 900_000_000_000_000_000;
        let events = vec![Event::DrewHidden { seat: Seat(1) }];
        let mut stream = UpdateStream::default();
        let first: Value =
            serde_json::from_str(&stream.encode(update(before, vec![])).unwrap()).unwrap();
        assert_eq!(first["type"], "update");
        let encoded = stream
            .encode(update(after.clone(), events.clone()))
            .unwrap();
        let full = serde_json::to_string(&update(after.clone(), events)).unwrap();
        assert!(encoded.len() < full.len());
        let delta: Value = serde_json::from_str(&encoded).unwrap();
        assert_eq!(delta["type"], "view_delta");
        assert_eq!(delta["patch"]["wall_choice"], Value::Null);
        assert!(delta["patch"].get("rivers").is_none());
        let mut restored = first["view"].as_object().unwrap().clone();
        for (key, value) in delta["patch"].as_object().unwrap() {
            if key == "wall_choice" && value.is_null() {
                restored.remove(key);
            } else {
                restored.insert(key.clone(), value.clone());
            }
        }
        assert_eq!(
            Value::Object(restored),
            serde_json::from_str::<Value>(&full).unwrap()["view"]
        );
        let reconnect: Value =
            serde_json::from_str(&stream.encode(update(after, vec![])).unwrap()).unwrap();
        assert_eq!(reconnect["type"], json!("update"));
    }
}
