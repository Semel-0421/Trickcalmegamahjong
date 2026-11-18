//! Game seed and per-round random streams (see docs/design/10_참고분석.md section 1.3).

use rand::SeedableRng;
use rand_chacha::ChaCha20Rng;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// A 256-bit game seed. The server draws it from OS randomness; tests and the
/// simulator convert a `u64`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct GameSeed(pub [u8; 32]);

impl From<u64> for GameSeed {
    fn from(n: u64) -> GameSeed {
        let mut bytes = [0u8; 32];
        bytes[..8].copy_from_slice(&n.to_le_bytes());
        GameSeed(bytes)
    }
}

/// Stream name for the wall shuffle.
pub const STREAM_WALL: &str = "wall";
/// Stream name reserved for ability randomness (M6).
pub const STREAM_ABILITY: &str = "ability";

/// `ChaCha20(SHA-256(seed || stream || round_index as u32 LE))`.
/// `round_index` is 0 for the first round and +1 for every round played.
pub fn round_rng(seed: &GameSeed, stream: &str, round_index: u32) -> ChaCha20Rng {
    let mut hasher = Sha256::new();
    hasher.update(seed.0);
    hasher.update(stream.as_bytes());
    hasher.update(round_index.to_le_bytes());
    let digest: [u8; 32] = hasher.finalize().into();
    ChaCha20Rng::from_seed(digest)
}
