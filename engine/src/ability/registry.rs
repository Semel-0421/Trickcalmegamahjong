//! Apostle name → ability implementation. Real apostles arrive in later tasks.
//! Test builds register dummy apostles used by the core tests.

use super::hooks::Ability;
use super::meta::{self, ActivationKind};

#[cfg(test)]
use super::hooks::{AbilityCtx, Effect, UseOption};
#[cfg(test)]
use crate::tile::Seat;

/// The implementation for an apostle, if one is linked.
pub fn implementation(apostle: &str) -> Option<&'static dyn Ability> {
    #[cfg(test)]
    if let Some(ability) = test_ability(apostle) {
        return Some(ability);
    }
    super::apostles::by_name(apostle)
}

/// `Some(uses)` when this name's cap is fixed here (test dummies). `None` falls through to CSV.
pub(crate) fn configured_uses(name: &str) -> Option<Option<u8>> {
    #[cfg(test)]
    {
        test_profile(name).map(|(_, uses)| uses)
    }
    #[cfg(not(test))]
    {
        let _ = name;
        None
    }
}

/// CSV type is not 패산 or 확률, and an implementation exists (B21).
pub(crate) fn copyable(name: &str) -> bool {
    let Some(row) = meta::by_name(name) else {
        return false;
    };
    if matches!(row.kind, meta::AbilityKind::Wall | meta::AbilityKind::Odds) {
        return false;
    }
    super::apostles::by_name(name).is_some()
}

pub(crate) fn activation_of(name: &str) -> ActivationKind {
    #[cfg(test)]
    if let Some((kind, _)) = test_profile(name) {
        return kind;
    }
    meta::by_name(name)
        .map(|m| m.activation_kind())
        .unwrap_or(ActivationKind::Reactive)
}

#[cfg(test)]
fn test_profile(name: &str) -> Option<(ActivationKind, Option<u8>)> {
    Some(match name {
        "test-active" => (ActivationKind::Active, Some(1)),
        "test-reactive" => (ActivationKind::Reactive, None),
        "test-call" => (ActivationKind::Reactive, None),
        "test-seal" => (ActivationKind::Active, Some(1)),
        _ => return None,
    })
}

#[cfg(test)]
fn test_ability(name: &str) -> Option<&'static dyn Ability> {
    match name {
        "test-active" => Some(&TEST_ACTIVE),
        "test-reactive" => Some(&TEST_REACTIVE),
        "test-call" => Some(&TEST_CALL),
        "test-seal" => Some(&TEST_SEAL),
        _ => None,
    }
}

#[cfg(test)]
struct TestActive;

#[cfg(test)]
impl Ability for TestActive {
    fn name(&self) -> &'static str {
        "test-active"
    }

    fn active_option(&self, _ctx: &AbilityCtx) -> Option<UseOption> {
        Some(UseOption {
            targets: Vec::new(),
            choices: Vec::new(),
        })
    }

    fn on_use(&self, _ctx: &AbilityCtx, _target: Option<Seat>, _choice: Option<u8>) -> Vec<Effect> {
        vec![Effect::AddHan(1)]
    }
}

#[cfg(test)]
struct TestReactive;

#[cfg(test)]
impl Ability for TestReactive {
    fn name(&self) -> &'static str {
        "test-reactive"
    }

    fn on_draw(&self, _ctx: &AbilityCtx) -> Vec<Effect> {
        vec![Effect::AddHan(1)]
    }
}

#[cfg(test)]
struct TestCall;

#[cfg(test)]
impl Ability for TestCall {
    fn name(&self) -> &'static str {
        "test-call"
    }

    fn on_call(&self, _ctx: &AbilityCtx) -> Vec<Effect> {
        vec![Effect::AddHan(1)]
    }

    fn on_opponent_call(&self, _ctx: &AbilityCtx) -> Vec<Effect> {
        vec![Effect::AddHan(1)]
    }
}

#[cfg(test)]
struct TestSeal;

#[cfg(test)]
impl Ability for TestSeal {
    fn name(&self) -> &'static str {
        "test-seal"
    }

    fn active_option(&self, _ctx: &AbilityCtx) -> Option<UseOption> {
        Some(UseOption {
            targets: Vec::new(),
            choices: Vec::new(),
        })
    }

    /// No target seals seats 1 and 2. A target seals that seat.
    fn on_use(&self, _ctx: &AbilityCtx, target: Option<Seat>, _choice: Option<u8>) -> Vec<Effect> {
        match target {
            Some(seat) => vec![Effect::Seal { seat, draws: 12 }],
            None => vec![
                Effect::Seal {
                    seat: Seat(1),
                    draws: 12,
                },
                Effect::Seal {
                    seat: Seat(2),
                    draws: 12,
                },
            ],
        }
    }
}

#[cfg(test)]
static TEST_ACTIVE: TestActive = TestActive;
#[cfg(test)]
static TEST_REACTIVE: TestReactive = TestReactive;
#[cfg(test)]
static TEST_CALL: TestCall = TestCall;
#[cfg(test)]
static TEST_SEAL: TestSeal = TestSeal;

#[cfg(test)]
mod every_row_tests {
    use super::*;

    #[test]
    fn every_csv_row_has_an_implementation() {
        let rows = meta::all_abilities();
        assert_eq!(rows.len(), 137);
        let missing: Vec<&str> = rows
            .iter()
            .filter(|r| implementation(&r.apostle).is_none())
            .map(|r| r.apostle.as_str())
            .collect();
        assert!(missing.is_empty(), "no implementation for {missing:?}");
    }
}
