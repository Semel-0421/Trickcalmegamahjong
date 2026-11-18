use crate::{
    config::TimerConfig,
    room::{hex, random_bytes},
};
use engine::{
    action::{Action, ActionError},
    event::Event,
    game::Game,
    rules::{GameLength, Rules},
    seed::GameSeed,
    tile::Seat,
};
use protocol::{ErrorCode, ServerMsg, TimerInfo};
use sha2::{Digest, Sha256};

// None broadcasts public data; Some(seat) carries that seat's filtered snapshot.
pub(crate) type Delivery = (Option<Seat>, ServerMsg);

pub(crate) struct Play {
    pub game: Game,
    seed: GameSeed,
    salt: [u8; 16],
    timer: TimerConfig,
}

impl Play {
    pub fn new(length: GameLength, timer: TimerConfig) -> Result<Self, ErrorCode> {
        let seed = GameSeed(random_bytes()?);
        let salt = random_bytes()?;
        Ok(Self {
            game: Game::new(
                Rules {
                    length,
                    ..Rules::default()
                },
                seed,
            ),
            seed,
            salt,
            timer,
        })
    }

    fn commitment(&self) -> ServerMsg {
        let (round_index, notation) = self.game.wall_commitment_inputs();
        let hash = Sha256::digest([self.salt.as_slice(), notation.as_bytes()].concat());
        ServerMsg::WallCommit {
            round_index,
            hash_hex: hex(&hash),
        }
    }

    pub fn opening(&self) -> Vec<Delivery> {
        let mut messages = vec![(None, self.commitment())];
        self.updates(self.game.opening_events(), &mut messages);
        messages
    }

    pub fn apply(
        &mut self,
        seat: Seat,
        action: Action,
        entropy: impl FnOnce() -> Result<[u8; 16], ErrorCode>,
    ) -> Result<Vec<Delivery>, ErrorCode> {
        // Obtain entropy before the engine can advance or consume the action.
        let next_salt = entropy()?;
        let (round_index, notation) = self.game.wall_commitment_inputs();
        let events = self.game.apply(seat, action).map_err(|e| match e {
            ActionError::NotYourTurn => ErrorCode::NotYourTurn,
            ActionError::Illegal => ErrorCode::IllegalAction,
        })?;
        let mut messages = Vec::new();
        if events
            .iter()
            .any(|e| matches!(e, Event::Win { .. } | Event::Draw { .. }))
        {
            messages.push((
                None,
                ServerMsg::WallReveal {
                    round_index,
                    notation,
                    salt_hex: hex(&self.salt),
                },
            ));
            if self.game.result().is_none() {
                self.salt = next_salt;
                messages.push((None, self.commitment()));
            }
        }
        self.updates(&events, &mut messages);
        if let Some(result) = self.game.result() {
            messages.push((
                None,
                ServerMsg::GameOver {
                    result,
                    seed_hex: hex(&self.seed.0),
                },
            ));
        }
        Ok(messages)
    }

    fn updates(&self, events: &[Event], messages: &mut Vec<Delivery>) {
        for i in 0..4 {
            let seat = Seat(i);
            let view = self.game.view(seat);
            let deciding = !view.legal_actions.is_empty();
            // shortcut: initial clock values only; Task 5 adds running turn/reserve clocks.
            let timer = TimerInfo {
                seat: deciding.then_some(seat),
                turn_ms_left: if deciding { self.timer.turn_ms } else { 0 },
                reserve_ms_left: [self.timer.reserve_ms; 4],
            };
            messages.push((
                Some(seat),
                ServerMsg::Update {
                    view,
                    events: Game::events_for(seat, events),
                    timer,
                },
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bot::{BotProfile, choose};

    #[test]
    fn entropy_failure_preserves_action_and_commitment() {
        let seed = GameSeed::from(1);
        let mut play = Play {
            game: Game::new(Rules::default(), seed),
            seed,
            salt: [3; 16],
            timer: TimerConfig::default(),
        };
        for _ in 0..10_000 {
            let seat = (0..4)
                .map(Seat)
                .find(|s| !play.game.legal_actions(*s).is_empty())
                .unwrap();
            let action = choose(&play.game.view(seat), &BotProfile::standard());
            let mut candidate = play.game.clone();
            let events = candidate.apply(seat, action).unwrap();
            if events
                .iter()
                .any(|e| matches!(e, Event::Win { .. } | Event::Draw { .. }))
            {
                let before = (
                    play.game.wall_commitment_inputs(),
                    play.game.view(seat),
                    play.commitment(),
                );
                assert_eq!(
                    play.apply(seat, action, || Err(ErrorCode::BadMessage))
                        .unwrap_err(),
                    ErrorCode::BadMessage
                );
                assert_eq!(
                    (
                        play.game.wall_commitment_inputs(),
                        play.game.view(seat),
                        play.commitment()
                    ),
                    before
                );
                let messages = play.apply(seat, action, || Ok([7; 16])).unwrap();
                assert!(
                    messages
                        .iter()
                        .any(|(_, msg)| matches!(msg, ServerMsg::WallReveal { .. }))
                );
                assert_eq!(play.salt, [7; 16]);
                return;
            }
            play.game = candidate;
        }
        panic!("a round must end");
    }
}
