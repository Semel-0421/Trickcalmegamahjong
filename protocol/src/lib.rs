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
        /// Room options chosen at creation. Absent = server defaults.
        #[serde(default)]
        settings: Option<RoomSettings>,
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
    /// Host only, before the start: change the room's options from the waiting room.
    UpdateRoom {
        length: GameLength,
        public: bool,
        settings: RoomSettings,
    },
    NextRound,
    Act {
        action: Action,
    },
    Emote {
        emote: u8,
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
    Emote {
        seat: Seat,
        emote: u8,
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
    /// Options chosen at creation; None when the creator sent none (server defaults).
    #[serde(default)]
    pub settings: Option<RoomSettings>,
}

/// Room options picked at creation (plan 12 tasks 4-5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
pub struct RoomSettings {
    /// Time bank in seconds: 30, 60 or 300.
    pub base_s: u16,
    /// Per-turn time in seconds, used before the bank: 5, 10 or 15.
    pub bonus_s: u8,
    /// All 11 local yakuman on or off (engine `LocalYakumanSet`). Default on.
    #[serde(default = "default_true")]
    pub local_yakuman: bool,
    /// Absent in older clients; the room then uses the server's default pace.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub bot_speed: Option<BotSpeed>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
pub enum BotSpeed {
    Normal,
    Fast,
    Instant,
}

fn default_true() -> bool {
    true
}

impl RoomSettings {
    pub const BASE_S: [u16; 3] = [30, 60, 300];
    pub const BONUS_S: [u8; 3] = [5, 10, 15];

    pub fn is_valid(&self) -> bool {
        Self::BASE_S.contains(&self.base_s) && Self::BONUS_S.contains(&self.bonus_s)
    }
}

impl Default for RoomSettings {
    fn default() -> Self {
        Self {
            base_s: 30,
            bonus_s: 10,
            local_yakuman: true,
            bot_speed: None,
        }
    }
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
    ApostleLocked,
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
    /// Starter (기본) apostle: usable by guests and every account without unlocking.
    pub starter: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn update_sends_large_scores_as_decimal_json_numbers() {
        let game = engine::game::Game::new(Default::default(), engine::seed::GameSeed::from(1));
        let mut view = game.view(Seat(0));
        let score = (1i128 << 100) + 25_000_000;
        view.scores = [score, -score, 0, 0];
        let msg = ServerMsg::Update {
            view,
            events: Vec::new(),
            timer: Box::default(),
        };
        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains(&format!(r#""scores":[{score},-{score},0,0]"#)));
        let ServerMsg::Update { view, .. } = serde_json::from_str(&json).unwrap() else {
            panic!("expected update");
        };
        assert_eq!(view.scores, [score, -score, 0, 0]);
    }

    #[test]
    fn client_msg_round_trip() {
        let cases = [
            (
                ClientMsg::CreateRoom {
                    settings: None,
                    nickname: "host".into(),
                    length: GameLength::Tonpuu,
                    public: false,
                    apostle: None,
                },
                json!({"type":"create_room","nickname":"host","length":"Tonpuu","public":false,"apostle":null,"settings":null}),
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
                ClientMsg::Emote { emote: 2 },
                json!({"type":"emote","emote":2}),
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
            settings: None,
        };
        let msg = ServerMsg::Room(room.clone());
        let value = serde_json::to_value(&msg).unwrap();
        assert_eq!(value["type"], "room");
        assert_eq!(value["seats"][0]["kind"], "empty");
        assert_eq!(
            serde_json::from_value::<ServerMsg>(value).unwrap(),
            ServerMsg::Room(room)
        );
        let emote = ServerMsg::Emote {
            seat: Seat(1),
            emote: 3,
        };
        assert_eq!(
            serde_json::to_value(&emote).unwrap(),
            json!({"type":"emote","seat":1,"emote":3})
        );
    }

    #[test]
    fn room_settings_accept_old_clients_and_validate_bot_speed() {
        let old = json!({"base_s": 30, "bonus_s": 10, "local_yakuman": true});
        let settings: RoomSettings = serde_json::from_value(old.clone()).unwrap();
        assert_eq!(settings, RoomSettings::default());
        assert_eq!(serde_json::to_value(settings).unwrap(), old);
        let mut with_speed = old;
        with_speed["bot_speed"] = json!("fast");
        let settings: RoomSettings = serde_json::from_value(with_speed.clone()).unwrap();
        assert_eq!(settings.bot_speed, Some(BotSpeed::Fast));
        with_speed["bot_speed"] = json!("warp");
        assert!(serde_json::from_value::<RoomSettings>(with_speed).is_err());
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
