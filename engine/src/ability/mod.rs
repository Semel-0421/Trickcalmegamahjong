//! Apostle ability metadata, seat assignments, and (later) runtime hooks.

pub mod meta;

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
