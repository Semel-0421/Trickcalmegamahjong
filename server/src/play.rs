use crate::apostle::{SeatApostle, to_engine_seat};
use crate::room::{hex, random_bytes};
use engine::{
    action::{Action, ActionError},
    dice::DiceRoll,
    event::Event,
    game::Game,
    rules::{AbilityConfig, GameLength, LocalYakumanSet, Rules},
    seed::GameSeed,
    tile::Seat,
    wall::Wall,
};
use protocol::{ErrorCode, ServerMsg};
use sha2::{Digest, Sha256};

// None broadcasts public data; Some(seat) carries that seat's filtered snapshot.
pub(crate) type Delivery = (Option<Seat>, ServerMsg);

pub(crate) struct Play {
    pub game: Game,
    apostles: [SeatApostle; 4],
    seed: GameSeed,
    salt: [u8; 16],
}

/// One switch for all 11 local yakuman (plan 12 task 5).
pub fn local_yakuman_set(on: bool) -> LocalYakumanSet {
    if on {
        return LocalYakumanSet::default();
    }
    LocalYakumanSet {
        renhou: false,
        sekijou_sannen: false,
        daisharin: false,
        daichikurin: false,
        daisuurin: false,
        benikujaku: false,
        hyakumangoku: false,
        kinmonkyou: false,
        suurenkou: false,
        kokuiisou: false,
        daichisei: false,
    }
}

impl Play {
    pub fn new(
        length: GameLength,
        seed: GameSeed,
        apostles: [SeatApostle; 4],
        local_yakuman: bool,
    ) -> Result<Self, ErrorCode> {
        Self::new_with_dice(
            length,
            seed,
            apostles,
            local_yakuman,
            DiceRoll::from_seed(&seed),
        )
    }

    /// Same as `new` with an explicit first-dealer roll (tests pin the dealer).
    pub fn new_with_dice(
        length: GameLength,
        seed: GameSeed,
        apostles: [SeatApostle; 4],
        local_yakuman: bool,
        dice: DiceRoll,
    ) -> Result<Self, ErrorCode> {
        Self::build(length, seed, apostles, local_yakuman, dice, None)
    }

    /// Dev/test rigging: the first hand is dealt from `wall`.
    #[cfg(any(test, feature = "dev-deal"))]
    pub fn new_rigged(
        length: GameLength,
        seed: GameSeed,
        apostles: [SeatApostle; 4],
        local_yakuman: bool,
        dice: DiceRoll,
        wall: Wall,
    ) -> Result<Self, ErrorCode> {
        Self::build(length, seed, apostles, local_yakuman, dice, Some(wall))
    }

    fn build(
        length: GameLength,
        seed: GameSeed,
        apostles: [SeatApostle; 4],
        local_yakuman: bool,
        dice: DiceRoll,
        wall: Option<Wall>,
    ) -> Result<Self, ErrorCode> {
        let salt = random_bytes()?;
        let rules = Rules {
            length,
            local_yakuman: local_yakuman_set(local_yakuman),
            abilities: true,
            ability: AbilityConfig::default(),
            ability_version: engine::rules::AbilityVersion::V2,
        };
        let engine_apostles = std::array::from_fn(|i| Some(to_engine_seat(&apostles[i])));
        let game = match wall {
            Some(wall) => Game::new_with_wall(rules, seed, engine_apostles, dice, wall),
            None => Game::new_with_dice(rules, seed, engine_apostles, dice),
        };
        Ok(Self {
            game,
            seed,
            salt,
            apostles,
        })
    }

    pub fn apostle_name(&self, seat: Seat) -> &str {
        &self.apostles[seat.0 as usize].name
    }

    fn commitment(&self) -> ServerMsg {
        let (round_index, notation) = self.game.wall_commitment_inputs();
        let hash = Sha256::digest([self.salt.as_slice(), notation.as_bytes()].concat());
        ServerMsg::WallCommit {
            round_index,
            hash_hex: hex(&hash),
        }
    }

    pub fn opening(&self, recipients: [bool; 4]) -> Vec<Delivery> {
        let mut messages = vec![(None, self.commitment())];
        self.updates(self.game.opening_events(), recipients, &mut messages);
        messages
    }

    pub fn apply(
        &mut self,
        seat: Seat,
        action: Action,
        recipients: [bool; 4],
    ) -> Result<Vec<Delivery>, ErrorCode> {
        let events = self.game.apply(seat, action).map_err(|e| match e {
            ActionError::NotYourTurn => ErrorCode::NotYourTurn,
            ActionError::Illegal => ErrorCode::IllegalAction,
        })?;
        let mut messages = Vec::new();
        if events
            .iter()
            .any(|e| matches!(e, Event::Win { .. } | Event::Draw { .. }))
        {
            let (round_index, notation) = self.game.wall_commitment_inputs();
            messages.push((
                None,
                ServerMsg::WallReveal {
                    round_index,
                    notation,
                    salt_hex: hex(&self.salt),
                },
            ));
        }
        self.updates(&events, recipients, &mut messages);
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

    pub fn start_next_round(
        &mut self,
        entropy: impl FnOnce() -> Result<[u8; 16], ErrorCode>,
        recipients: [bool; 4],
    ) -> Result<Vec<Delivery>, ErrorCode> {
        if !self.game.is_between_rounds() {
            return Ok(Vec::new());
        }
        self.salt = entropy()?;
        let events = self.game.start_next_round();
        let mut messages = vec![(None, self.commitment())];
        self.updates(&events, recipients, &mut messages);
        Ok(messages)
    }

    fn updates(&self, events: &[Event], mut recipients: [bool; 4], messages: &mut Vec<Delivery>) {
        if !recipients.contains(&true) {
            // Room delivery still consumes the events for progression when all seats are offline.
            recipients[0] = true;
        }
        for (i, connected) in recipients.into_iter().enumerate() {
            if !connected {
                continue;
            }
            let seat = Seat(i as u8);
            let view = self.game.view(seat);
            messages.push((
                Some(seat),
                ServerMsg::Update {
                    view,
                    events: Game::events_for(seat, events),
                    timer: Box::default(),
                },
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bot::{BotProfile, choose_with};

    #[test]
    fn entropy_failure_preserves_action_and_commitment() {
        let seed = GameSeed::from(1);
        let mut play = Play {
            game: Game::new(Rules::default(), seed),
            seed,
            salt: [3; 16],
            apostles: std::array::from_fn(|_| SeatApostle {
                name: "test".into(),
                personality: protocol::Personality::Pure,
            }),
        };
        let opening = play.opening([false, true, false, false]);
        let updates: Vec<_> = opening
            .iter()
            .filter_map(|(seat, msg)| match msg {
                ServerMsg::Update { view, .. } => Some((*seat, view.seat)),
                _ => None,
            })
            .collect();
        assert_eq!(updates, [(Some(Seat(1)), Seat(1))]);
        for _ in 0..10_000 {
            let seat = (0..4)
                .map(Seat)
                .find(|s| !play.game.legal_actions(*s).is_empty())
                .unwrap();
            let view = play.game.view(seat);
            let apostle = play.apostle_name(seat);
            let action = choose_with(&view, &BotProfile::standard(), Some(apostle));
            let mut candidate = play.game.clone();
            let events = candidate.apply(seat, action).unwrap();
            if events
                .iter()
                .any(|e| matches!(e, Event::Win { .. } | Event::Draw { .. }))
            {
                let (reveal_index, reveal_notation) = play.game.wall_commitment_inputs();
                let messages = play.apply(seat, action, [true; 4]).unwrap();
                assert!(messages.iter().any(|(_, msg)| matches!(
                    msg,
                    ServerMsg::WallReveal { round_index, notation, .. }
                        if *round_index == reveal_index && *notation == reveal_notation
                )));
                let before = (
                    play.game.wall_commitment_inputs(),
                    play.game.view(seat),
                    play.commitment(),
                );
                assert_eq!(
                    play.start_next_round(|| Err(ErrorCode::BadMessage), [true; 4])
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
                let messages = play.start_next_round(|| Ok([7; 16]), [true; 4]).unwrap();
                assert!(
                    messages
                        .iter()
                        .any(|(_, msg)| matches!(msg, ServerMsg::WallCommit { .. }))
                );
                assert_eq!(play.salt, [7; 16]);
                // every seat gets the new hand's wall-break dice, and its view carries the break
                let updates: Vec<_> = messages
                    .iter()
                    .filter_map(|(_, msg)| match msg {
                        ServerMsg::Update { view, events, .. } => Some((view, events)),
                        _ => None,
                    })
                    .collect();
                assert_eq!(updates.len(), 4);
                for (view, events) in updates {
                    let Some(Event::WallBreakRolled { break_at, .. }) = events.first() else {
                        panic!("a later hand opens with the wall-break dice");
                    };
                    assert_eq!(*break_at, view.wall_break.seat);
                    assert_eq!(view.wall_break, play.game.wall_break());
                }
                return;
            }
            play.game = candidate;
        }
        panic!("a round must end");
    }

    #[test]
    fn game_starts_with_chosen_apostles() {
        let apostles = [
            SeatApostle {
                name: "슈팡".into(),
                personality: protocol::Personality::Cheerful,
            },
            SeatApostle {
                name: "코미".into(),
                personality: protocol::Personality::Gloomy,
            },
            SeatApostle {
                name: "칸나".into(),
                personality: protocol::Personality::Cheerful,
            },
            SeatApostle {
                name: "요미".into(),
                personality: protocol::Personality::Gloomy,
            },
        ];
        let play = Play::new(GameLength::Tonpuu, GameSeed::from(99), apostles, true).unwrap();
        assert!(play.game.rules().abilities);
        assert_eq!(
            play.game.apostles()[0].as_ref().map(|a| a.apostle.as_str()),
            Some("슈팡")
        );
        assert_eq!(play.apostle_name(Seat(2)), "칸나");
    }
}

#[cfg(test)]
mod local_yakuman_tests {
    use super::local_yakuman_set;

    #[test]
    fn switch_turns_all_eleven_off() {
        let off = serde_json::to_value(local_yakuman_set(false)).unwrap();
        let on = serde_json::to_value(local_yakuman_set(true)).unwrap();
        assert_eq!(off.as_object().unwrap().len(), 11);
        assert!(off.as_object().unwrap().values().all(|v| v == false));
        assert!(on.as_object().unwrap().values().all(|v| v == true));
    }
}
