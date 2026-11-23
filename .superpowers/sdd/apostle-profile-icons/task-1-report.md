# Task 1 report — Apostle portraits and playable roster

- Added 21 transparent WebP portraits from the original fan-art idle cells, including the Daya (Pure Shine) reference.
- The room and quick-play pickers share the portrait manifest, hide unfinished apostles, and sort the visible roster by Korean name. The server uses the same manifest for manual selection and random assignments.
- The 3D and fallback DOM profiles show the portrait next to the player's identity. The compact portrait layout keeps profiles separate, and the turn hint sits clear of the opposite profile.

## Verification

- Added failing tests for the picker, the 3D and fallback profiles, and server selection and random assignment before implementing the change.
- All gates in the repository check script passed, including the Rust workspace, protocol/WASM checks, 121 client tests, and the production build.
- A local Edge run used the real WebSocket server. It checked all 21 picker images, sorted results, direct rejection of an unfinished apostle, four in-game portraits, desktop and narrow/compact mobile viewport layouts, and the WebGL-disabled fallback.
- Checked that the production output contains all 21 manifest portraits and that every portrait is 128 by 128 RGBA.
