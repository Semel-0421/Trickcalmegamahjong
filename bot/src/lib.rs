//! Rule-based mahjong bot: reads only a `PlayerView` and returns a legal action.
#![forbid(unsafe_code)]

pub mod ability;
pub mod danger;
pub mod decide;
pub mod profile;
#[cfg(test)]
mod testkit;

pub use decide::{choose, choose_with};
pub use engine::shanten;
pub use profile::{BotProfile, PlayStyle};
