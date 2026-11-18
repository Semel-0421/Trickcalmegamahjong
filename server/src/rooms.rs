use crate::{
    code::new_code,
    config::TimerConfig,
    room::{RoomHandle, spawn_room},
};
use engine::{rules::GameLength, tile::Seat};
use protocol::{ClientMsg, ErrorCode, ServerMsg};
use rand::{
    SeedableRng,
    rngs::{StdRng, SysRng},
};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};
use tokio::sync::mpsc;

pub(crate) type Registry = Mutex<HashMap<String, RoomHandle>>;
pub(crate) type Outbox = mpsc::Sender<ServerMsg>;

#[derive(Clone)]
pub struct Rooms {
    registry: Arc<Registry>,
    timer: TimerConfig,
}

impl Rooms {
    pub fn new(timer: TimerConfig) -> Self {
        Self {
            registry: Arc::default(),
            timer,
        }
    }

    fn create(
        &self,
        nickname: String,
        length: GameLength,
        out: Outbox,
    ) -> Result<(RoomHandle, Seat), ErrorCode> {
        let mut rng = StdRng::try_from_rng(&mut SysRng).map_err(|_| ErrorCode::BadMessage)?;
        let mut registry = self.registry.lock().expect("registry lock");
        let code = new_code(&mut rng, |code| registry.contains_key(code));
        let handle = spawn_room(
            code.clone(),
            length,
            nickname,
            out,
            self.timer,
            Arc::downgrade(&self.registry),
        )?;
        registry.insert(code, handle.clone());
        Ok((handle, Seat(0)))
    }

    fn get(&self, code: &str) -> Result<RoomHandle, ErrorCode> {
        self.registry
            .lock()
            .expect("registry lock")
            .get(code)
            .filter(|h| !h.is_closed())
            .cloned()
            .ok_or(ErrorCode::RoomNotFound)
    }
}

pub struct Session {
    rooms: Rooms,
    out: Outbox,
    joined: Option<(RoomHandle, Seat)>,
}

impl Session {
    pub fn new(rooms: Rooms) -> (Self, mpsc::Receiver<ServerMsg>) {
        let (out, rx) = mpsc::channel(256);
        (
            Self {
                rooms,
                out,
                joined: None,
            },
            rx,
        )
    }

    pub async fn send(&mut self, msg: ClientMsg) {
        let result = self.dispatch(msg).await;
        if let Err(code) = result {
            let _ = self.out.try_send(error(code));
        }
    }

    async fn dispatch(&mut self, msg: ClientMsg) -> Result<(), ErrorCode> {
        match msg {
            ClientMsg::Ping => {
                let _ = self.out.try_send(ServerMsg::Pong);
            }
            ClientMsg::CreateRoom { nickname, length } => {
                if self.joined.is_some() {
                    return Err(ErrorCode::BadMessage);
                }
                let nickname = nickname_checked(nickname)?;
                self.joined = Some(self.rooms.create(nickname, length, self.out.clone())?);
            }
            ClientMsg::JoinRoom { code, nickname } => {
                if self.joined.is_some() {
                    return Err(ErrorCode::BadMessage);
                }
                let nickname = nickname_checked(nickname)?;
                let room = self.rooms.get(&code)?;
                let seat = room.join(nickname, self.out.clone()).await?;
                self.joined = Some((room, seat));
            }
            ClientMsg::Reconnect { .. } => return Err(ErrorCode::BadToken),
            msg => {
                let (room, seat) = self.joined.as_ref().ok_or(ErrorCode::RoomNotFound)?;
                room.send(*seat, msg).await?;
            }
        }
        Ok(())
    }

    pub(crate) fn bad_message(&self) {
        let _ = self.out.try_send(error(ErrorCode::BadMessage));
    }
}

fn nickname_checked(nickname: String) -> Result<String, ErrorCode> {
    let trimmed = nickname.trim();
    if nickname.chars().any(char::is_control) || !(1..=12).contains(&trimmed.chars().count()) {
        return Err(ErrorCode::BadNickname);
    }
    Ok(trimmed.into())
}

pub(crate) fn error(code: ErrorCode) -> ServerMsg {
    let message = match code {
        ErrorCode::BadMessage => "잘못된 메시지입니다.",
        ErrorCode::RoomNotFound => "방을 찾을 수 없습니다.",
        ErrorCode::RoomFull => "방이 가득 찼습니다.",
        ErrorCode::NotHost => "방장만 시작할 수 있습니다.",
        ErrorCode::NotStarted => "아직 대국을 시작하지 않았습니다.",
        ErrorCode::AlreadyStarted => "이미 시작한 대국입니다.",
        ErrorCode::IllegalAction => "허용되지 않은 행동입니다.",
        ErrorCode::NotYourTurn => "지금은 행동할 차례가 아닙니다.",
        ErrorCode::BadNickname => "닉네임은 제어 문자 없이 1~12자로 입력해 주세요.",
        ErrorCode::BadToken => "재접속 토큰을 확인해 주세요.",
    };
    ServerMsg::Error {
        code,
        message: message.into(),
    }
}
