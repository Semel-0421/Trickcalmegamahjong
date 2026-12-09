use crate::apostle::{SeatApostle, catalog};
use crate::auth::SharedDb;
use crate::board::Lobby;
use crate::db::match_records::NewMatchRecord;
use crate::match_stats::MatchStatsTracker;
use crate::play::{Delivery, Play};
use crate::progression::MatchTracker;
use crate::timer::Clocks;
use crate::{
    config::TimerConfig,
    rooms::{Outbox, Registry, error},
};
use bot::{BotProfile, choose_with};
use engine::action::Action;
use engine::{rules::GameLength, seed::GameSeed, tile::Seat};
use protocol::{ClientMsg, ErrorCode, RoomInfo, RoomSettings, SeatInfo, SeatKind, ServerMsg};
use rand::{
    SeedableRng, TryRng,
    rngs::{StdRng, SysRng},
};
use std::{sync::Weak, time::Duration};
use tokio::sync::{mpsc, oneshot};
use tokio::time::Instant;

#[derive(Clone)]
pub struct RoomHandle {
    tx: mpsc::Sender<Command>,
}

enum Command {
    Closed(Seat, Outbox),
    Reconnect(String, Outbox, oneshot::Sender<Result<Seat, ErrorCode>>),
    Join {
        nickname: (String, Option<i64>),
        out: Outbox,
        reply: oneshot::Sender<Result<Seat, ErrorCode>>,
    },
    Message {
        seat: Seat,
        out: Outbox,
        msg: ClientMsg,
    },
}

impl RoomHandle {
    pub fn is_closed(&self) -> bool {
        self.tx.is_closed()
    }

    pub(crate) async fn join(
        &self,
        nickname: (String, Option<i64>),
        out: Outbox,
    ) -> Result<Seat, ErrorCode> {
        let (reply, rx) = oneshot::channel();
        self.tx
            .send(Command::Join {
                nickname,
                out,
                reply,
            })
            .await
            .map_err(|_| ErrorCode::RoomNotFound)?;
        rx.await.map_err(|_| ErrorCode::RoomNotFound)?
    }

    pub(crate) async fn reconnect(&self, token: String, out: Outbox) -> Result<Seat, ErrorCode> {
        let (reply, rx) = oneshot::channel();
        self.tx
            .send(Command::Reconnect(token, out, reply))
            .await
            .map_err(|_| ErrorCode::RoomNotFound)?;
        rx.await.map_err(|_| ErrorCode::RoomNotFound)?
    }

    pub(crate) async fn send(
        &self,
        seat: Seat,
        out: Outbox,
        msg: ClientMsg,
    ) -> Result<(), ErrorCode> {
        self.tx
            .send(Command::Message { seat, out, msg })
            .await
            .map_err(|_| ErrorCode::RoomNotFound)
    }
}

struct Player {
    token: String,
    out: Option<Outbox>,
}

const EMOTE_COUNT: u8 = 6;
const EMOTE_COOLDOWN: Duration = Duration::from_secs(2);

struct Room {
    info: RoomInfo,
    players: [Option<Player>; 4],
    /// Account behind each human seat; None for guests and bots.
    users: [Option<i64>; 4],
    db: Option<SharedDb>,
    lobby: Option<Lobby>,
    timer: TimerConfig,
    clocks: Clocks,
    #[cfg(test)]
    seed: Option<GameSeed>,
    play: Option<Play>,
    wall_history: Vec<ServerMsg>,
    result_deadline: Option<Instant>,
    /// When the next paced bot action is due.
    bot_deadline: Option<Instant>,
    last_emote: [Option<Instant>; 4],
    ready: [bool; 4],
    tx: mpsc::WeakSender<Command>,
    disconnected_deadline: Option<Instant>,
    game_over_deadline: Option<tokio::time::Instant>,
    tracker: MatchTracker,
    stats: MatchStatsTracker,
}

pub(crate) fn random_bytes<const N: usize>() -> Result<[u8; N], ErrorCode> {
    let mut bytes = [0; N];
    SysRng
        .try_fill_bytes(&mut bytes)
        .map_err(|_| ErrorCode::BadMessage)?;
    Ok(bytes)
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub(crate) fn spawn_room(
    code: String,
    (length, public, apostle, settings): (
        GameLength,
        bool,
        Option<SeatApostle>,
        Option<RoomSettings>,
    ),
    (host, host_user): (String, Option<i64>),
    out: Outbox,
    timer: TimerConfig,
    #[cfg(test)] seed: Option<GameSeed>,
    (registry, lobby, db): (Weak<Registry>, Option<Lobby>, Option<SharedDb>),
) -> Result<RoomHandle, ErrorCode> {
    let token = hex(&random_bytes::<16>()?);
    let (tx, mut rx) = mpsc::channel(64);
    let mut room = Room {
        info: RoomInfo {
            code,
            length,
            host: Seat(0),
            seats: std::array::from_fn(|_| SeatInfo {
                nickname: None,
                kind: SeatKind::Empty,
                apostle: None,
                personality: None,
            }),
            started: false,
            settings,
            public,
            locked: false,
        },
        lobby,
        players: std::array::from_fn(|_| None),
        users: [host_user, None, None, None],
        db,
        timer,
        clocks: Clocks::new(timer),
        #[cfg(test)]
        seed,
        play: None,
        wall_history: Vec::new(),
        result_deadline: None,
        bot_deadline: None,
        last_emote: [None; 4],
        ready: [false; 4],
        tx: tx.downgrade(),
        disconnected_deadline: None,
        game_over_deadline: None,
        tracker: MatchTracker::default(),
        stats: MatchStatsTracker::default(),
    };
    let apostle = apostle.filter(|choice| room.may_use_apostle(Seat(0), &choice.name));
    room.add(Seat(0), host, out, token, apostle);
    let mut idle_deadline = tokio::time::Instant::now() + Duration::from_secs(30 * 60);
    tokio::spawn(async move {
        loop {
            let deadline = room
                .game_over_deadline
                .unwrap_or(idle_deadline)
                .min(room.disconnected_deadline.unwrap_or(idle_deadline));
            let decision = room.clocks.next().filter(|(at, _)| *at < deadline);
            let wake = decision
                .map_or(deadline, |(at, _)| at)
                .min(room.result_deadline.unwrap_or(deadline))
                .min(room.bot_deadline.unwrap_or(deadline));
            if Instant::now() >= wake {
                if wake == deadline {
                    break;
                }
                let result = if room.result_deadline == Some(wake) {
                    room.next_round()
                } else if room.bot_deadline == Some(wake) {
                    room.step_bot()
                } else {
                    room.expire(decision.expect("decision deadline").1)
                };
                if result.is_err() {
                    break;
                }
                idle_deadline = Instant::now() + Duration::from_secs(30 * 60);
                continue;
            }
            let Ok(Some(command)) = tokio::time::timeout_at(wake, rx.recv()).await else {
                if rx.is_closed() {
                    break;
                }
                continue;
            };
            if tokio::time::Instant::now() > deadline {
                break;
            }
            idle_deadline = tokio::time::Instant::now() + Duration::from_secs(30 * 60);
            match command {
                Command::Join {
                    nickname: (nickname, user),
                    out,
                    reply,
                } => {
                    let result = room.join(nickname, out);
                    if let Ok(seat) = &result {
                        room.users[seat.0 as usize] = user;
                    }
                    let _ = reply.send(result);
                }
                Command::Closed(seat, out) => room.disconnect(seat, &out),
                Command::Reconnect(token, out, reply) => {
                    let _ = reply.send(room.reconnect(&token, out));
                }
                Command::Message { seat, out, msg } => {
                    if room.matches(seat, &out) {
                        room.message(seat, msg);
                    }
                }
            }
        }
        if let Some(registry) = registry.upgrade() {
            let mut registry = registry.lock().expect("registry lock");
            if let Some(lobby) = &room.lobby {
                lobby.remove(room.info.code.clone());
            }
            registry.remove(&room.info.code);
        }
    });
    Ok(RoomHandle { tx })
}

impl Room {
    fn update_recipients(&self) -> [bool; 4] {
        self.players
            .each_ref()
            .map(|player| player.as_ref().is_some_and(|p| p.out.is_some()))
    }

    fn update_board(&self) {
        if let Some(lobby) = &self.lobby {
            lobby.update(&self.info);
        }
    }

    fn send(&mut self, seat: Seat, msg: ServerMsg) {
        if let Some(player) = &mut self.players[seat.0 as usize]
            && player
                .out
                .as_ref()
                .is_some_and(|out| out.try_send(msg).is_err())
        {
            // A slow socket must not block the actor or accumulate unbounded updates.
            // Keep the connection identity until its queued close is processed.
        }
    }

    fn broadcast(&mut self, msg: ServerMsg) {
        for i in 0..4 {
            self.send(Seat(i), msg.clone());
        }
    }

    fn add(
        &mut self,
        seat: Seat,
        nickname: String,
        out: Outbox,
        token: String,
        apostle: Option<SeatApostle>,
    ) {
        let i = seat.0 as usize;
        self.info.seats[i] = SeatInfo {
            nickname: Some(nickname),
            kind: SeatKind::Human,
            apostle: apostle.as_ref().map(|choice| choice.name.clone()),
            personality: apostle.map(|choice| choice.personality),
        };
        self.watch(seat, out.clone());
        self.disconnected_deadline = None;
        self.players[i] = Some(Player {
            token,
            out: Some(out),
        });
        self.update_board();
        let token = self.players[i].as_ref().expect("just joined").token.clone();
        self.send(
            seat,
            ServerMsg::Joined {
                code: self.info.code.clone(),
                seat,
                token,
                room: self.info.clone(),
            },
        );
        self.broadcast(ServerMsg::Room(self.info.clone()));
        self.send(seat, catalog());
    }

    fn watch(&self, seat: Seat, out: Outbox) {
        let tx = self.tx.clone();
        tokio::spawn(async move {
            out.closed().await;
            if let Some(tx) = tx.upgrade() {
                let _ = tx.send(Command::Closed(seat, out)).await;
            }
        });
    }

    fn matches(&self, seat: Seat, out: &Outbox) -> bool {
        self.players[seat.0 as usize]
            .as_ref()
            .and_then(|p| p.out.as_ref())
            .is_some_and(|current| current.same(out))
    }

    fn disconnect(&mut self, seat: Seat, out: &Outbox) {
        if !self.matches(seat, out) {
            return;
        }
        let i = seat.0 as usize;
        self.players[i].as_mut().unwrap().out = None;
        self.info.seats[i].kind = SeatKind::Disconnected;
        self.update_board();
        self.clocks.finish(seat, Instant::now());
        if !self
            .info
            .seats
            .iter()
            .any(|seat| seat.kind == SeatKind::Human)
        {
            self.disconnected_deadline = Some(Instant::now() + Duration::from_secs(120));
        }
        self.broadcast(ServerMsg::Room(self.info.clone()));
        if self.play.is_some() {
            let _ = self.advance_if_ready().and_then(|_| self.drive_bots());
        }
    }

    fn reconnect(&mut self, token: &str, out: Outbox) -> Result<Seat, ErrorCode> {
        let i = self
            .players
            .iter()
            .position(|p| p.as_ref().is_some_and(|p| p.token == token))
            .ok_or(ErrorCode::BadToken)?;
        let seat = Seat(i as u8);
        if let Some(previous) = self.players[i].as_mut().unwrap().out.replace(out.clone()) {
            previous.close();
        }
        self.watch(seat, out);
        self.info.seats[i].kind = SeatKind::Human;
        self.update_board();
        self.disconnected_deadline = None;
        self.broadcast(ServerMsg::Room(self.info.clone()));
        self.send(seat, catalog());
        for msg in self.wall_history.clone() {
            self.send(seat, msg);
        }
        if let Some(play) = &self.play {
            let msg = ServerMsg::Update {
                view: play.game.view(seat),
                events: Vec::new(),
                timer: Box::new(self.clocks.info(Instant::now())),
            };
            self.deliver(vec![(Some(seat), msg)]);
        }
        Ok(seat)
    }

    fn join(&mut self, nickname: String, out: Outbox) -> Result<Seat, ErrorCode> {
        if self.info.started {
            return Err(ErrorCode::AlreadyStarted);
        }
        let index = self
            .info
            .seats
            .iter()
            .position(|s| s.kind == SeatKind::Empty)
            .ok_or(ErrorCode::RoomFull)?;
        let token = hex(&random_bytes::<16>()?);
        let seat = Seat(index as u8);
        self.add(seat, nickname, out, token, None);
        Ok(seat)
    }

    fn message(&mut self, seat: Seat, msg: ClientMsg) {
        let result = match msg {
            ClientMsg::StartGame if seat != self.info.host => Err(ErrorCode::NotHost),
            ClientMsg::StartGame if self.info.started => Err(ErrorCode::AlreadyStarted),
            ClientMsg::StartGame => self.start(),
            ClientMsg::UpdateRoom { .. } if seat != self.info.host => Err(ErrorCode::NotHost),
            ClientMsg::UpdateRoom { .. } if self.info.started || self.info.locked => {
                Err(ErrorCode::AlreadyStarted)
            }
            ClientMsg::UpdateRoom { settings, .. } if !settings.is_valid() => {
                Err(ErrorCode::BadMessage)
            }
            ClientMsg::UpdateRoom {
                length,
                public,
                settings,
            } => {
                self.info.length = length;
                self.info.public = public;
                self.info.settings = Some(settings);
                self.timer.reserve_ms = u32::from(settings.base_s) * 1_000;
                self.timer.turn_ms = u32::from(settings.bonus_s) * 1_000;
                self.clocks = Clocks::new(self.timer);
                self.update_board();
                self.broadcast(ServerMsg::Room(self.info.clone()));
                Ok(())
            }
            ClientMsg::ChooseApostle { .. } if self.info.locked => Err(ErrorCode::Locked),
            ClientMsg::ChooseApostle {
                apostle,
                personality,
            } => SeatApostle::validate(protocol::ApostleChoice {
                apostle,
                personality,
            })
            .and_then(|choice| {
                if self.may_use_apostle(seat, &choice.name) {
                    Ok(choice)
                } else {
                    Err(ErrorCode::ApostleLocked)
                }
            })
            .map(|choice| {
                let info = &mut self.info.seats[seat.0 as usize];
                info.apostle = Some(choice.name);
                info.personality = Some(choice.personality);
                self.broadcast(ServerMsg::Room(self.info.clone()));
            }),
            ClientMsg::NextRound => {
                if self.result_deadline.is_some() {
                    self.ready[seat.0 as usize] = true;
                }
                self.advance_if_ready()
            }
            ClientMsg::Act { action } => self.apply(seat, action).and_then(|_| self.drive_bots()),
            ClientMsg::Emote { emote } if emote >= EMOTE_COUNT => Err(ErrorCode::BadMessage),
            ClientMsg::Emote { emote } => {
                self.try_emote(seat, emote);
                Ok(())
            }
            _ => Err(ErrorCode::BadMessage),
        };
        if let Err(code) = result {
            self.send(seat, error(code));
        }
    }

    /// Guests may use only starter apostles; accounts also use the ones they unlocked (Plan 25).
    fn may_use_apostle(&self, seat: Seat, apostle: &str) -> bool {
        let economy = crate::economy::shared();
        if economy.is_starter_apostle(apostle) {
            return true;
        }
        let Some(user) = self.users[seat.0 as usize] else {
            return false;
        };
        let Some(db) = &self.db else { return false };
        db.lock()
            .ok()
            .and_then(|db| db.is_apostle_unlocked(user, economy, apostle).ok())
            .unwrap_or(false)
    }

    fn try_emote(&mut self, seat: Seat, emote: u8) -> bool {
        if emote >= EMOTE_COUNT {
            return false;
        }
        let idx = seat.0 as usize;
        let now = Instant::now();
        if self.last_emote[idx]
            .is_some_and(|prev| now.saturating_duration_since(prev) < EMOTE_COOLDOWN)
        {
            return false;
        }
        self.last_emote[idx] = Some(now);
        self.broadcast(ServerMsg::Emote { seat, emote });
        true
    }

    fn deliver(&mut self, messages: Vec<Delivery>) {
        if messages
            .iter()
            .any(|(_, msg)| matches!(msg, ServerMsg::WallCommit { .. }))
        {
            self.clocks = Clocks::new(self.timer);
        }
        let now = Instant::now();
        if self.result_deadline.is_none()
            && self
                .play
                .as_ref()
                .is_some_and(|play| play.game.is_between_rounds())
        {
            self.result_deadline = Some(now + Duration::from_millis(self.timer.result_ms.into()));
            self.ready = [false; 4];
        }
        self.clocks.sync(
            std::array::from_fn(|i| {
                self.info.seats[i].kind == SeatKind::Human
                    && self
                        .play
                        .as_ref()
                        .is_some_and(|play| !play.game.legal_actions(Seat(i as u8)).is_empty())
            }),
            now,
        );
        let mut observed_update = false;
        let mut bot_emotes: Vec<(Seat, u8)> = Vec::new();
        for (seat, mut msg) in messages {
            if let ServerMsg::Update { timer, events, .. } = &mut msg {
                **timer = self.clocks.info(now);
                if !observed_update {
                    self.tracker.observe_events(events);
                    self.stats.observe_events(events);
                    bot_emotes = bot_emote_candidates(events);
                    observed_update = true;
                }
            }
            if matches!(
                msg,
                ServerMsg::WallCommit { .. } | ServerMsg::WallReveal { .. }
            ) {
                self.wall_history.push(msg.clone());
            }
            if let ServerMsg::GameOver { result, .. } = &msg {
                self.record_results(result);
                self.game_over_deadline =
                    Some(tokio::time::Instant::now() + Duration::from_secs(5 * 60));
            }
            if let Some(seat) = seat {
                self.send(seat, msg);
            } else {
                self.broadcast(msg);
            }
        }
        for (seat, emote) in bot_emotes {
            if self.info.seats[seat.0 as usize].kind == SeatKind::Bot
                && rand::random_range(0..10) < 3
            {
                self.try_emote(seat, emote);
            }
        }
    }

    /// Writes the final rank, profile record and outside-match progression of every logged-in seat; guests and bots have no account.
    fn record_results(&self, result: &engine::game::GameResult) {
        let ranks = result.ranks;
        let Some(db) = &self.db else { return };
        let Ok(db) = db.lock() else { return };
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs() as i64);
        let economy = crate::economy::shared();
        let is_hanchan = self.info.length == GameLength::Hanchan;
        let has_bots = self.info.seats.iter().any(|s| s.kind != SeatKind::Human);
        let connected = self.update_recipients();
        for (seat_idx, (user, rank)) in self.users.iter().zip(ranks).enumerate() {
            if let Some(user) = user {
                // Disconnected human seats are settled as 4th place (design doc 29 §6).
                let left_early = !connected[seat_idx];
                let effective_rank = settled_place(left_early, rank);
                let _ = db.record_game(*user, effective_rank, now);
                let missions = self.tracker.mission_deltas(seat_idx);
                let quests = self.tracker.quest_deltas(seat_idx, economy);
                let _ = db.settle_match_progress(
                    *user,
                    economy,
                    effective_rank,
                    is_hanchan,
                    has_bots,
                    &missions,
                    &quests,
                    now,
                );
                let apostle = self.info.seats[seat_idx].apostle.as_deref();
                let final_score = i64::try_from(result.final_scores[seat_idx]).unwrap_or(
                    if result.final_scores[seat_idx] < 0 {
                        i64::MIN
                    } else {
                        i64::MAX
                    },
                );
                let _ = db.insert_match_record(&NewMatchRecord {
                    user_id: *user,
                    ended_at: now,
                    hanchan: is_hanchan,
                    human_only: !has_bots,
                    apostle,
                    place: effective_rank,
                    final_score,
                    left_early,
                    counters: self.stats.counters(seat_idx),
                });
            }
        }
        for win in self.stats.high_han_wins() {
            if let Some(user) = self.users[win.seat] {
                let apostle = self.info.seats[win.seat].apostle.as_deref();
                let _ = db.insert_high_han_win(user, now, apostle, win);
            }
        }
    }

    fn start(&mut self) -> Result<(), ErrorCode> {
        for seat in &self.info.seats {
            if seat.kind == SeatKind::Human && seat.apostle.is_none() {
                return Err(ErrorCode::ApostleMissing);
            }
            if seat.apostle.is_some() && seat.personality.is_none() {
                return Err(ErrorCode::NeedPersonality);
            }
        }
        let mut rng = StdRng::try_from_rng(&mut SysRng).map_err(|_| ErrorCode::BadMessage)?;
        let choices = std::array::from_fn(|i| {
            let seat = &self.info.seats[i];
            if let Some((name, personality)) = seat.apostle.as_ref().zip(seat.personality) {
                SeatApostle {
                    name: name.clone(),
                    personality,
                }
            } else {
                SeatApostle::random(&mut rng)
            }
        });
        let seed = GameSeed(random_bytes()?);
        #[cfg(test)]
        let seed = self.seed.unwrap_or(seed);
        let local_yakuman = self.info.settings.is_none_or(|s| s.local_yakuman);
        #[cfg(all(not(test), not(feature = "dev-deal")))]
        let play = Play::new(self.info.length, seed, choices.clone(), local_yakuman)?;
        // Dev builds only: TRICKCAL_DEV_DEAL=ron|ron_self rigs the first hand (see dev_deal.rs).
        #[cfg(all(not(test), feature = "dev-deal"))]
        let play = match crate::dev_deal::from_env(&seed) {
            Some(deal) => Play::new_rigged(
                self.info.length,
                seed,
                choices.clone(),
                local_yakuman,
                deal.dice,
                deal.wall,
            )?,
            None => Play::new(self.info.length, seed, choices.clone(), local_yakuman)?,
        };
        // Seeded test rooms keep the host as dealer so scripted tests stay stable.
        #[cfg(test)]
        let play = match self.seed {
            Some(_) => Play::new_with_dice(
                self.info.length,
                seed,
                choices.clone(),
                local_yakuman,
                engine::dice::DiceRoll::host_dealer(),
            )?,
            None => Play::new(self.info.length, seed, choices.clone(), local_yakuman)?,
        };
        self.stats.reset();
        let opening = play.opening(self.update_recipients());
        self.play = Some(play);
        self.info.started = true;
        self.info.locked = true;
        for (seat, choice) in self.info.seats.iter_mut().zip(choices) {
            seat.apostle = Some(choice.name);
            seat.personality = Some(choice.personality);
            if seat.kind == SeatKind::Empty {
                seat.kind = SeatKind::Bot;
            }
        }
        self.update_board();
        self.broadcast(ServerMsg::Room(self.info.clone()));
        self.broadcast(ServerMsg::Started);
        self.deliver(opening);
        self.drive_bots()
    }

    fn apply(&mut self, seat: Seat, action: Action) -> Result<(), ErrorCode> {
        let recipients = self.update_recipients();
        let messages = self
            .play
            .as_mut()
            .ok_or(ErrorCode::NotStarted)?
            .apply(seat, action, recipients)?;
        self.clocks.finish(seat, Instant::now());
        self.deliver(messages);
        Ok(())
    }

    fn advance_if_ready(&mut self) -> Result<(), ErrorCode> {
        if self.result_deadline.is_some()
            && self
                .info
                .seats
                .iter()
                .zip(self.ready)
                .all(|(seat, ready)| seat.kind != SeatKind::Human || ready)
        {
            self.next_round()?;
        }
        Ok(())
    }

    fn next_round(&mut self) -> Result<(), ErrorCode> {
        let recipients = self.update_recipients();
        let messages = self
            .play
            .as_mut()
            .ok_or(ErrorCode::NotStarted)?
            .start_next_round(random_bytes, recipients)?;
        self.result_deadline = None;
        self.deliver(messages);
        self.drive_bots()
    }

    fn expire(&mut self, seat: Seat) -> Result<(), ErrorCode> {
        let view = self
            .play
            .as_ref()
            .ok_or(ErrorCode::NotStarted)?
            .game
            .view(seat);
        let action = if view.legal_actions.contains(&Action::Pass) {
            Action::Pass
        } else {
            view.my_draw
                .into_iter()
                .chain(view.my_hand.into_iter().rev())
                .map(Action::Discard)
                .find(|action| view.legal_actions.contains(action))
                // An interception can require a call choice and has no pass or discard.
                .or_else(|| {
                    view.legal_actions
                        .iter()
                        .copied()
                        .find(|action| matches!(action, Action::Pon(_) | Action::Chi(_)))
                })
                .ok_or(ErrorCode::IllegalAction)?
        };
        self.apply(seat, action)?;
        self.drive_bots()
    }

    /// The bot (or disconnected seat) that has something to do, if any.
    fn next_bot(&self) -> Option<Seat> {
        let play = self.play.as_ref()?;
        (0..4).map(Seat).find(|s| {
            matches!(
                self.info.seats[s.0 as usize].kind,
                SeatKind::Bot | SeatKind::Disconnected
            ) && !play.game.legal_actions(*s).is_empty()
        })
    }

    fn bot_action(&mut self, seat: Seat) -> Result<(), ErrorCode> {
        let play = self.play.as_ref().ok_or(ErrorCode::NotStarted)?;
        let view = play.game.view(seat);
        let apostle = play.apostle_name(seat);
        let action = choose_with(
            &view,
            &BotProfile::human_for_seat(seat.0 as usize),
            Some(apostle),
        );
        self.apply(seat, action)
    }

    /// Run instant bots in a burst or let the client animate each paced move.
    fn drive_bots(&mut self) -> Result<(), ErrorCode> {
        self.play.as_ref().ok_or(ErrorCode::NotStarted)?;
        let speed = self.info.settings.and_then(|settings| settings.bot_speed);
        let (min, max) = self.timer.bot_delay_bounds(speed);
        if max == 0 {
            while let Some(seat) = self.next_bot() {
                self.bot_action(seat)?;
            }
            return Ok(());
        }
        if self.next_bot().is_none() {
            self.bot_deadline = None;
        } else if self.bot_deadline.is_none() {
            let delay = rand::random_range(min..=max);
            self.bot_deadline = Some(Instant::now() + Duration::from_millis(delay.into()));
        }
        Ok(())
    }

    /// The paced bot timer fired: one bot acts, then the next one is scheduled.
    fn step_bot(&mut self) -> Result<(), ErrorCode> {
        self.bot_deadline = None;
        if let Some(seat) = self.next_bot() {
            self.bot_action(seat)?;
        }
        self.drive_bots()
    }
}

/// Disconnected human seats are settled as 4th place.
fn settled_place(left_early: bool, rank: u8) -> u8 {
    if left_early { 4 } else { rank }
}

fn bot_emote_candidates(events: &[engine::event::Event]) -> Vec<(Seat, u8)> {
    let mut out = Vec::new();
    for event in events {
        match event {
            engine::event::Event::Win { winner, from, .. } => {
                out.push((*winner, 0));
                if let Some(loser) = from
                    && loser != winner
                {
                    out.push((*loser, 1));
                }
            }
            engine::event::Event::RiichiAccepted { seat } => {
                out.push((*seat, 2));
            }
            _ => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rooms::{Rooms, Session};
    use engine::event::Event;

    #[test]
    fn left_early_seat_is_settled_fourth() {
        assert_eq!(settled_place(true, 1), 4);
        assert_eq!(settled_place(false, 2), 2);
    }

    #[tokio::test(start_paused = true)]
    async fn emote_broadcasts_and_enforces_cooldown_and_bounds() {
        let rooms = Rooms::new(TimerConfig::default());
        let (mut host, mut host_rx) = Session::new(rooms.clone());
        host.send(ClientMsg::CreateRoom {
            nickname: "host".into(),
            length: GameLength::Tonpuu,
            public: false,
            apostle: None,
            settings: None,
        })
        .await;
        let ServerMsg::Joined { code, .. } = host_rx.recv().await.unwrap() else {
            panic!("expected joined");
        };
        let (mut guest, mut guest_rx) = Session::new(rooms);
        guest
            .send(ClientMsg::JoinRoom {
                code,
                nickname: "guest".into(),
            })
            .await;

        host.send(ClientMsg::Emote { emote: 2 }).await;
        let mut host_got = None;
        while let Ok(msg) = tokio::time::timeout(Duration::from_millis(50), host_rx.recv()).await {
            if let Some(ServerMsg::Emote { seat, emote }) = msg {
                host_got = Some((seat, emote));
                break;
            }
        }
        assert_eq!(host_got, Some((Seat(0), 2)));

        let mut guest_got = None;
        while let Ok(msg) = tokio::time::timeout(Duration::from_millis(50), guest_rx.recv()).await {
            if let Some(ServerMsg::Emote { seat, emote }) = msg {
                guest_got = Some((seat, emote));
                break;
            }
        }
        assert_eq!(guest_got, Some((Seat(0), 2)));

        // Within 2s cooldown: ignored.
        host.send(ClientMsg::Emote { emote: 4 }).await;
        assert!(
            tokio::time::timeout(Duration::from_millis(50), host_rx.recv())
                .await
                .is_err()
        );

        // Out-of-range emote: BadMessage error.
        host.send(ClientMsg::Emote { emote: 6 }).await;
        assert!(matches!(
            host_rx.recv().await,
            Some(ServerMsg::Error {
                code: ErrorCode::BadMessage,
                ..
            })
        ));

        // After >= 2s cooldown: allowed again.
        tokio::time::advance(Duration::from_secs(2)).await;
        host.send(ClientMsg::Emote { emote: 5 }).await;
        assert_eq!(
            host_rx.recv().await,
            Some(ServerMsg::Emote {
                seat: Seat(0),
                emote: 5
            })
        );
    }

    #[test]
    fn bot_emote_candidates_map_win_deal_in_and_riichi() {
        let events = vec![
            Event::RiichiAccepted { seat: Seat(1) },
            Event::Win {
                winner: Seat(2),
                from: Some(Seat(3)),
                win_tile: engine::tile::TileId(0),
                hand: vec![],
                melds: vec![],
                result: engine::win::WinResult {
                    yaku: vec![],
                    dora: 0,
                    red: 0,
                    ura: 0,
                    honba_han: 0,
                    han: 1,
                    fu: 30,
                    base: 300,
                    wait: None,
                    kotsu: 0,
                    shuntsu: 0,
                    bodies: vec![],
                },
                ura_indicators: vec![],
                dealer: Seat(0),
                honba: 0,
                deposits: 0,
                pao: vec![],
                deltas: [0; 4],
                scores_after: [25_000_000; 4],
            },
        ];
        assert_eq!(
            bot_emote_candidates(&events),
            vec![(Seat(1), 2), (Seat(2), 0), (Seat(3), 1)]
        );
    }
}
