#![forbid(unsafe_code)]

use engine::{
    action::Action, event::Event, game::GameResult, rules::GameLength, tile::Seat, view::PlayerView,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ts_rs::TS)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMsg {
    CreateRoom {
        nickname: String,
        length: GameLength,
        #[serde(default)]
        public: bool,
        apostle: Option<ApostleChoice>,
    },
    JoinRoom {
        code: String,
        nickname: String,
    },
    ChooseApostle {
        apostle: String,
        personality: Option<Personality>,
    },
    StartGame,
    NextRound,
    Act {
        action: Action,
    },
    Reconnect {
        code: String,
        token: String,
    },
    Subscribe,
    Unsubscribe,
    Ping,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ts_rs::TS)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMsg {
    Joined {
        code: String,
        seat: Seat,
        token: String,
        room: RoomInfo,
    },
    Room(RoomInfo),
    Board {
        rooms: Vec<BoardRoom>,
    },
    Catalog {
        apostles: Vec<ApostleInfo>,
    },
    Started,
    Update {
        view: PlayerView,
        events: Vec<Event>,
        timer: Box<TimerInfo>,
    },
    WallCommit {
        round_index: u32,
        hash_hex: String,
    },
    WallReveal {
        round_index: u32,
        notation: String,
        salt_hex: String,
    },
    GameOver {
        result: GameResult,
        seed_hex: String,
    },
    Error {
        code: ErrorCode,
        message: String,
    },
    Pong,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ts_rs::TS)]
pub struct BoardRoom {
    pub code: String,
    pub host: String,
    pub length: GameLength,
    pub humans: u8,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ts_rs::TS)]
pub struct RoomInfo {
    pub code: String,
    pub length: GameLength,
    pub host: Seat,
    pub seats: [SeatInfo; 4],
    pub started: bool,
    pub public: bool,
    pub locked: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ts_rs::TS)]
pub struct SeatInfo {
    pub nickname: Option<String>,
    pub kind: SeatKind,
    pub apostle: Option<String>,
    pub personality: Option<Personality>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
pub enum SeatKind {
    Human,
    Bot,
    Disconnected,
    Empty,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, ts_rs::TS)]
pub struct TimerInfo {
    pub acting: Vec<Seat>,
    pub turn_ms_left: [u32; 4],
    pub reserve_ms_left: [u32; 4],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    BadMessage,
    RoomNotFound,
    RoomFull,
    NotHost,
    NotStarted,
    AlreadyStarted,
    IllegalAction,
    NotYourTurn,
    BadNickname,
    BadToken,
    UnknownApostle,
    NeedPersonality,
    Locked,
    ApostleMissing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
pub enum Personality {
    Pure,
    Cool,
    Mad,
    Cheerful,
    Gloomy,
    Resonance,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
pub struct ApostleChoice {
    pub apostle: String,
    pub personality: Option<Personality>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
pub struct ApostleInfo {
    pub name: String,
    pub race: String,
    pub personality: Personality,
    pub eldain: bool,
    pub ability_name: String,
    pub trigger: String,
    pub limit: String,
    pub effect: String,
    pub kind: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn client_msg_round_trip() {
        let cases = [
            (
                ClientMsg::CreateRoom {
                    nickname: "host".into(),
                    length: GameLength::Tonpuu,
                    public: false,
                    apostle: None,
                },
                json!({"type":"create_room","nickname":"host","length":"Tonpuu","public":false,"apostle":null}),
            ),
            (
                ClientMsg::JoinRoom {
                    code: "ABC234".into(),
                    nickname: "guest".into(),
                },
                json!({"type":"join_room","code":"ABC234","nickname":"guest"}),
            ),
            (ClientMsg::StartGame, json!({"type":"start_game"})),
            (ClientMsg::NextRound, json!({"type":"next_round"})),
            (
                ClientMsg::Act {
                    action: Action::Discard(engine::tile::TileId(7)),
                },
                json!({"type":"act","action":{"Discard":7}}),
            ),
            (
                ClientMsg::Reconnect {
                    code: "ABC234".into(),
                    token: "token".into(),
                },
                json!({"type":"reconnect","code":"ABC234","token":"token"}),
            ),
            (ClientMsg::Subscribe, json!({"type":"subscribe"})),
            (ClientMsg::Unsubscribe, json!({"type":"unsubscribe"})),
            (ClientMsg::Ping, json!({"type":"ping"})),
        ];
        for (msg, expected) in cases {
            let value = serde_json::to_value(&msg).unwrap();
            assert_eq!(value, expected);
            assert_eq!(serde_json::from_value::<ClientMsg>(value).unwrap(), msg);
        }
    }

    #[test]
    fn server_msg_json_shape() {
        let msg = ServerMsg::Error {
            code: ErrorCode::RoomFull,
            message: "full".into(),
        };
        assert_eq!(
            serde_json::to_value(&msg).unwrap(),
            json!({"type":"error","code":"room_full","message":"full"})
        );
        let room = RoomInfo {
            code: "ABC234".into(),
            length: GameLength::Tonpuu,
            host: Seat(0),
            seats: std::array::from_fn(|_| SeatInfo {
                nickname: None,
                kind: SeatKind::Empty,
                apostle: None,
                personality: None,
            }),
            started: false,
            public: false,
            locked: false,
        };
        let msg = ServerMsg::Room(room.clone());
        let value = serde_json::to_value(&msg).unwrap();
        assert_eq!(value["type"], "room");
        assert_eq!(value["seats"][0]["kind"], "empty");
        assert_eq!(
            serde_json::from_value::<ServerMsg>(value).unwrap(),
            ServerMsg::Room(room)
        );
    }

    #[test]
    fn export_ts() {
        use ts_rs::{Config, TS};
        let out = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../client/src/protocol");
        // serde_json sends integer JSON numbers, not JavaScript bigint values.
        let cfg = Config::new().with_out_dir(&out).with_large_int("number");
        ClientMsg::export_all(&cfg).unwrap();
        ServerMsg::export_all(&cfg).unwrap();
        for name in [
            "ClientMsg",
            "ServerMsg",
            "Action",
            "PlayerView",
            "Event",
            "GameResult",
        ] {
            assert!(out.join(format!("{name}.ts")).is_file());
        }
    }
}
