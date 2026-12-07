use crate::{
    apostle::SeatApostle,
    auth::SharedDb,
    board::Lobby,
    code::new_code,
    config::TimerConfig,
    room::{RoomHandle, spawn_room},
};
use engine::{rules::GameLength, tile::Seat};
use protocol::{ApostleChoice, ClientMsg, ErrorCode, RoomSettings, ServerMsg};
use rand::{
    SeedableRng,
    rngs::{StdRng, SysRng},
};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex, OnceLock},
    time::{Duration, Instant},
};
use tokio::sync::{mpsc, watch};

pub(crate) type Registry = Mutex<HashMap<String, RoomHandle>>;
#[derive(Clone)]
pub(crate) struct Outbox {
    tx: mpsc::Sender<ServerMsg>,
    shutdown: watch::Sender<bool>,
}

impl Outbox {
    pub fn same(&self, other: &Self) -> bool {
        self.tx.same_channel(&other.tx)
    }
    pub fn close(&self) {
        self.shutdown.send_replace(true);
    }
    pub async fn closed(&self) {
        let mut shutdown = self.shutdown.subscribe();
        tokio::select! {
            _ = shutdown.wait_for(|closed| *closed) => {},
            _ = self.tx.closed() => {},
        }
    }
    pub fn try_send(&self, msg: ServerMsg) -> Result<(), ()> {
        if *self.shutdown.borrow() {
            return Err(());
        }
        self.tx.try_send(msg).map_err(|_| {
            self.shutdown.send_replace(true);
        })
    }
}

pub(crate) async fn run_until_closed<T>(
    mut shutdown: watch::Receiver<bool>,
    work: impl std::future::Future<Output = T>,
) -> Option<T> {
    tokio::select! {
        biased;
        _ = shutdown.wait_for(|closed| *closed) => None,
        result = work => Some(result),
    }
}

#[derive(Clone, Copy)]
struct PendingMatchmade {
    length: GameLength,
    created_at: Instant,
}

const PENDING_MATCHMADE_TTL: Duration = Duration::from_secs(5 * 60);

#[derive(Clone)]
pub struct Rooms {
    registry: Arc<Registry>,
    pending: Arc<Mutex<HashMap<String, PendingMatchmade>>>,
    lobby: Arc<OnceLock<Lobby>>,
    timer: TimerConfig,
    max_rooms: Option<usize>,
    db: Option<SharedDb>,
    #[cfg(test)]
    seed: Option<engine::seed::GameSeed>,
}

/// A logged-in account attached to a connection.
#[derive(Clone, Debug)]
pub struct AuthUser {
    pub id: i64,
    pub nickname: String,
}

impl Rooms {
    pub fn new(timer: TimerConfig) -> Self {
        Self {
            registry: Arc::default(),
            pending: Arc::default(),
            lobby: Arc::default(),
            timer,
            max_rooms: None,
            db: None,
            #[cfg(test)]
            seed: None,
        }
    }

    #[cfg(test)]
    pub(crate) fn with_seed(timer: TimerConfig, seed: engine::seed::GameSeed) -> Self {
        Self {
            seed: Some(seed),
            ..Self::new(timer)
        }
    }

    /// Database used to record finished games for logged-in seats.
    pub fn with_db(mut self, db: Option<SharedDb>) -> Self {
        self.db = db;
        self
    }

    pub fn with_max_rooms(mut self, max_rooms: Option<usize>) -> Self {
        self.max_rooms = max_rooms;
        self
    }

    /// Rooms that are still running.
    pub fn open_rooms(&self) -> usize {
        self.registry
            .lock()
            .expect("registry lock")
            .values()
            .filter(|h| !h.is_closed())
            .count()
    }

    fn lobby(&self) -> &Lobby {
        self.lobby.get_or_init(Lobby::spawn)
    }

    fn create(
        &self,
        (nickname, user): (String, Option<i64>),
        length: GameLength,
        public: bool,
        apostle: Option<ApostleChoice>,
        settings: Option<RoomSettings>,
        out: Outbox,
    ) -> Result<(RoomHandle, Seat), ErrorCode> {
        if settings.is_some_and(|s| !s.is_valid()) {
            return Err(ErrorCode::BadMessage);
        }
        let mut timer = self.timer;
        if let Some(s) = settings {
            timer.reserve_ms = u32::from(s.base_s) * 1_000;
            timer.turn_ms = u32::from(s.bonus_s) * 1_000;
        }
        let apostle = apostle.map(SeatApostle::validate).transpose()?;
        let mut rng = StdRng::try_from_rng(&mut SysRng).map_err(|_| ErrorCode::BadMessage)?;
        let mut registry = self.registry.lock().expect("registry lock");
        let mut pending = self.pending.lock().expect("pending lock");
        let now = Instant::now();
        pending.retain(|_, p| now.duration_since(p.created_at) < PENDING_MATCHMADE_TTL);
        if let Some(max) = self.max_rooms {
            registry.retain(|_, h| !h.is_closed());
            if registry.len() + pending.len() >= max {
                return Err(ErrorCode::RoomFull);
            }
        }
        let code = new_code(&mut rng, |code| {
            registry.contains_key(code) || pending.contains_key(code)
        });
        let handle = spawn_room(
            code.clone(),
            (length, public, apostle, settings),
            (nickname, user),
            out,
            timer,
            #[cfg(test)]
            self.seed,
            (
                Arc::downgrade(&self.registry),
                Some(self.lobby().clone()),
                self.db.clone(),
            ),
        )?;
        registry.insert(code, handle.clone());
        Ok((handle, Seat(0)))
    }

    /// Reserves a private matchmade room code that materializes when the first player joins.
    pub fn create_matchmade_room(&self, length: GameLength) -> Result<String, ErrorCode> {
        let mut rng = StdRng::try_from_rng(&mut SysRng).map_err(|_| ErrorCode::BadMessage)?;
        let mut registry = self.registry.lock().expect("registry lock");
        let mut pending = self.pending.lock().expect("pending lock");
        let now = Instant::now();
        pending.retain(|_, p| now.duration_since(p.created_at) < PENDING_MATCHMADE_TTL);
        if let Some(max) = self.max_rooms {
            registry.retain(|_, h| !h.is_closed());
            if registry.len() + pending.len() >= max {
                return Err(ErrorCode::RoomFull);
            }
        }
        let code = new_code(&mut rng, |code| {
            registry.contains_key(code) || pending.contains_key(code)
        });
        pending.insert(
            code.clone(),
            PendingMatchmade {
                length,
                created_at: now,
            },
        );
        Ok(code)
    }

    async fn join_by_code(
        &self,
        code: &str,
        nickname: (String, Option<i64>),
        out: Outbox,
    ) -> Result<(RoomHandle, Seat), ErrorCode> {
        let existing = {
            let mut registry = self.registry.lock().expect("registry lock");
            let mut pending = self.pending.lock().expect("pending lock");
            let now = Instant::now();
            pending.retain(|_, p| now.duration_since(p.created_at) < PENDING_MATCHMADE_TTL);
            if let Some(handle) = registry.get(code).filter(|h| !h.is_closed()).cloned() {
                Some(Ok(handle))
            } else if let Some(pend) = pending.remove(code) {
                let handle = spawn_room(
                    code.to_string(),
                    (pend.length, false, None, None),
                    nickname.clone(),
                    out.clone(),
                    self.timer,
                    #[cfg(test)]
                    self.seed,
                    (
                        Arc::downgrade(&self.registry),
                        Some(self.lobby().clone()),
                        self.db.clone(),
                    ),
                );
                match handle {
                    Ok(h) => {
                        registry.insert(code.to_string(), h.clone());
                        return Ok((h, Seat(0)));
                    }
                    Err(e) => Some(Err(e)),
                }
            } else {
                None
            }
        };
        match existing {
            Some(Ok(room)) => {
                let seat = room.join(nickname, out).await?;
                Ok((room, seat))
            }
            Some(Err(e)) => Err(e),
            None => Err(ErrorCode::RoomNotFound),
        }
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
    user: Option<AuthUser>,
    out: Outbox,
    joined: Option<(RoomHandle, Seat)>,
    subscribed: bool,
    pub(crate) shutdown: watch::Receiver<bool>,
}

impl Drop for Session {
    fn drop(&mut self) {
        self.out.close();
        if self.subscribed {
            self.rooms.lobby().unsubscribe(self.out.clone());
        }
    }
}

impl Session {
    pub fn new(rooms: Rooms) -> (Self, mpsc::Receiver<ServerMsg>) {
        Self::with_user(rooms, None)
    }

    /// A connection that may carry a logged-in account; its nickname is the
    /// account nickname and its seat is recorded in the account stats.
    pub fn with_user(rooms: Rooms, user: Option<AuthUser>) -> (Self, mpsc::Receiver<ServerMsg>) {
        let (out, rx) = mpsc::channel(256);
        let (shutdown_tx, shutdown) = watch::channel(false);
        (
            Self {
                rooms,
                user,
                out: Outbox {
                    tx: out,
                    shutdown: shutdown_tx,
                },
                joined: None,
                subscribed: false,
                shutdown,
            },
            rx,
        )
    }

    pub async fn send(&mut self, msg: ClientMsg) {
        if *self.shutdown.borrow() {
            return;
        }
        let result = self.dispatch(msg).await;
        if let Err(code) = result {
            let _ = self.out.try_send(error(code));
        }
    }

    async fn dispatch(&mut self, msg: ClientMsg) -> Result<(), ErrorCode> {
        match msg {
            ClientMsg::Subscribe => {
                if !self.subscribed {
                    self.rooms.lobby().subscribe(self.out.clone());
                    self.subscribed = true;
                }
            }
            ClientMsg::Unsubscribe => {
                if self.subscribed {
                    self.rooms.lobby().unsubscribe(self.out.clone());
                    self.subscribed = false;
                }
            }
            ClientMsg::Ping => {
                let _ = self.out.try_send(ServerMsg::Pong);
            }
            ClientMsg::CreateRoom {
                nickname,
                length,
                public,
                apostle,
                settings,
            } => {
                if self.joined.is_some() {
                    return Err(ErrorCode::BadMessage);
                }
                let nickname = self.nickname(nickname)?;
                self.joined = Some(self.rooms.create(
                    nickname,
                    length,
                    public,
                    apostle,
                    settings,
                    self.out.clone(),
                )?);
            }
            ClientMsg::JoinRoom { code, nickname } => {
                if self.joined.is_some() {
                    return Err(ErrorCode::BadMessage);
                }
                let nickname = self.nickname(nickname)?;
                self.joined = Some(
                    self.rooms
                        .join_by_code(&code, nickname, self.out.clone())
                        .await?,
                );
            }
            ClientMsg::Reconnect { code, token } => {
                if self.joined.is_some() {
                    return Err(ErrorCode::BadMessage);
                }
                let room = self.rooms.get(&code)?;
                let seat = room.reconnect(token, self.out.clone()).await?;
                self.joined = Some((room, seat));
            }
            msg => {
                let (room, seat) = self.joined.as_ref().ok_or(ErrorCode::RoomNotFound)?;
                room.send(*seat, self.out.clone(), msg).await?;
            }
        }
        Ok(())
    }

    /// Account nickname for logged-in connections, else the checked guest one.
    fn nickname(&self, requested: String) -> Result<(String, Option<i64>), ErrorCode> {
        match &self.user {
            Some(user) => Ok((user.nickname.clone(), Some(user.id))),
            None => Ok((nickname_checked(requested)?, None)),
        }
    }

    pub(crate) fn bad_message(&self) {
        let _ = self.out.try_send(error(ErrorCode::BadMessage));
    }
}

pub fn nickname_checked(nickname: String) -> Result<String, ErrorCode> {
    let trimmed = nickname.trim();
    if nickname.chars().any(char::is_control) || !(1..=12).contains(&trimmed.chars().count()) {
        return Err(ErrorCode::BadNickname);
    }
    Ok(trimmed.into())
}

pub(crate) fn error(code: ErrorCode) -> ServerMsg {
    let message = match code {
        ErrorCode::UnknownApostle => "등록되지 않은 사도입니다.",
        ErrorCode::NeedPersonality => "공명 사도의 성격을 골라 주세요.",
        ErrorCode::Locked => "사도 선택이 잠겼습니다.",
        ErrorCode::ApostleMissing => "모든 참가자가 사도를 골라야 합니다.",
        ErrorCode::ApostleLocked => "아직 해금하지 않은 사도입니다.",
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[tokio::test]
    async fn overflow_closes_only_slow_session() {
        let rooms = Rooms::new(TimerConfig::default());
        let (mut slow, mut slow_rx) = Session::new(rooms.clone());
        slow.send(ClientMsg::CreateRoom {
            settings: None,
            nickname: "slow".into(),
            length: GameLength::Tonpuu,
            public: false,
            apostle: Some(protocol::ApostleChoice {
                apostle: "클로에".into(),
                personality: None,
            }),
        })
        .await;
        let ServerMsg::Joined { code, .. } = slow_rx.recv().await.unwrap() else {
            panic!("joined")
        };
        let (mut fast, mut fast_rx) = Session::new(rooms);
        fast.send(ClientMsg::JoinRoom {
            code,
            nickname: "fast".into(),
        })
        .await;
        fast_rx.recv().await.unwrap();
        fast.send(ClientMsg::ChooseApostle {
            apostle: "클로에".into(),
            personality: None,
        })
        .await;
        while let Some(msg) = fast_rx.recv().await {
            if matches!(msg, ServerMsg::Room(info) if info.seats[1].apostle.is_some()) {
                break;
            }
        }
        while slow_rx.try_recv().is_ok() {}
        for _ in 0..256 {
            slow.send(ClientMsg::Ping).await;
        }
        slow.send(ClientMsg::StartGame).await;
        let blocked_write = std::future::pending::<()>();
        assert!(
            tokio::time::timeout(
                Duration::from_secs(2),
                run_until_closed(slow.shutdown.clone(), blocked_write)
            )
            .await
            .expect("overflow must cancel even a blocked write")
            .is_none()
        );
        while slow_rx.try_recv().is_ok() {}
        slow.send(ClientMsg::Ping).await;
        assert!(
            slow_rx.try_recv().is_err(),
            "closed session must not keep replying"
        );
        let mut saw_update = false;
        while let Ok(msg) = fast_rx.try_recv() {
            saw_update |= matches!(msg, ServerMsg::Update { .. });
        }
        assert!(saw_update, "other peer must still receive the room update");
        fast.send(ClientMsg::Ping).await;
        assert_eq!(fast_rx.recv().await.unwrap(), ServerMsg::Pong);
    }

    async fn locked_probe(user: Option<AuthUser>, db: Option<SharedDb>, apostle: &str) -> ServerMsg {
        let rooms = Rooms::new(TimerConfig::default()).with_db(db);
        let (mut session, mut rx) = Session::with_user(rooms, user);
        session
            .send(ClientMsg::CreateRoom {
                settings: None,
                nickname: "probe".into(),
                length: GameLength::Tonpuu,
                public: false,
                apostle: None,
            })
            .await;
        rx.recv().await.unwrap();
        while rx.try_recv().is_ok() {}
        session
            .send(ClientMsg::ChooseApostle {
                apostle: apostle.into(),
                personality: None,
            })
            .await;
        rx.recv().await.unwrap()
    }

    fn account_db() -> (SharedDb, AuthUser) {
        let db = crate::db::Db::open_in_memory([7; 32]).unwrap();
        let id = db.find_or_create_user("test", "locked-probe", "probe", 0).unwrap();
        (
            std::sync::Arc::new(std::sync::Mutex::new(db)),
            AuthUser {
                id,
                nickname: "probe".into(),
            },
        )
    }

    #[tokio::test]
    async fn guest_cannot_choose_locked_apostle_but_can_choose_starter() {
        let msg = locked_probe(None, None, "그윈").await;
        assert!(matches!(
            msg,
            ServerMsg::Error {
                code: ErrorCode::ApostleLocked,
                ..
            }
        ));
        let msg = locked_probe(None, None, "클로에").await;
        assert!(matches!(msg, ServerMsg::Room(info) if info.seats[0].apostle.as_deref() == Some("클로에")));
    }

    #[tokio::test]
    async fn account_chooses_only_unlocked_apostles() {
        let (db, user) = account_db();
        let msg = locked_probe(Some(user.clone()), Some(db.clone()), "그윈").await;
        assert!(matches!(
            msg,
            ServerMsg::Error {
                code: ErrorCode::ApostleLocked,
                ..
            }
        ));
        {
            let guard = db.lock().unwrap();
            let economy = crate::economy::shared();
            let price = economy.sticker_price_for_apostle("그윈").expect("quest price");
            guard.grant_currencies_for_test(user.id, 0, price).unwrap();
            guard
                .unlock_apostle_with_stickers(user.id, economy, "그윈", 0)
                .unwrap();
        }
        let msg = locked_probe(Some(user), Some(db), "그윈").await;
        assert!(matches!(msg, ServerMsg::Room(info) if info.seats[0].apostle.as_deref() == Some("그윈")));
    }

    #[tokio::test]
    async fn create_room_drops_locked_home_apostle_for_guests() {
        let rooms = Rooms::new(TimerConfig::default());
        let (mut session, mut rx) = Session::new(rooms);
        session
            .send(ClientMsg::CreateRoom {
                settings: None,
                nickname: "probe".into(),
                length: GameLength::Tonpuu,
                public: false,
                apostle: Some(protocol::ApostleChoice {
                    apostle: "그윈".into(),
                    personality: None,
                }),
            })
            .await;
        let ServerMsg::Joined { room, .. } = rx.recv().await.unwrap() else {
            panic!("joined")
        };
        assert!(room.seats[0].apostle.is_none());
    }
}
