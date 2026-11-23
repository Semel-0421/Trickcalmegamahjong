//! Apostle ability metadata, seat assignments, and runtime hooks.

mod apostles;
pub mod branch;
pub mod cond;
pub mod hooks;
pub mod meta;
pub(crate) mod odds;
pub mod personality;
pub mod registry;
pub mod state;
pub mod v2;

pub use hooks::{Ability, AbilityCtx, Effect, UseOption};
pub use personality::multiplier;
pub use registry::implementation;
pub use state::{AbilityState, MarkKind, PrivateNote, VisibleEffect, WaitSuit};

#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};

/// Personality used for the payment multiplier (01 §5). Resonance is only a catalog
/// marker; seats always store a concrete choice.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum Personality {
    Pure,
    Cool,
    Mad,
    Cheerful,
    Gloomy,
    Resonance,
}

/// Apostle chosen for one seat at game start.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeatApostle {
    pub apostle: String,
    pub personality: Personality,
}
