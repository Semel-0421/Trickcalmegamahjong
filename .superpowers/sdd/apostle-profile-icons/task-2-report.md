# Task 2 report — In-game profile motion and ability notice

- Added 21 WebP atlases from the delivered 4×4 pose sheets, with 16 cells per apostle. Each artwork has a stable lower edge for profile playback.
- Displayed idle/blink, draw, discard, chii, pon, all kans, riichi, ron, tsumo, victory, exhaustive draw, loss, and the two ability poses in the 3D, fallback, and hand-result profiles, as applicable.
- Ability notices, actor highlights, and activation tags expire three seconds from the server event. Rerenders and unrelated events keep the original expiration time. The mobile notice is below the table.
- Motion follows each seat's server events. Calls and subsequent draws keep their order. When updates arrive in a burst, the profile skips queued poses that would lag live play. Result profiles reflect the win or draw event without delaying the results dialog.

## Verification

- Unit tests cover the exact three-second lifetime across rerenders, actor-only tagging, kan/draw ordering, riichi acceptance deduplication, ability frames, ron/tsumo and winner/loser poses.
- Local Edge verified a real discard and replayed synthetic server updates for skill animation, the 3-second timeout, kan plus replacement draw, and the hand-result portraits. The skill overlay was inspected at a mobile viewport.
- The public tunnel was stopped before development. Temporary loopback servers used for verification were stopped afterwards.
- All repository gates passed, including 123 client tests and the production build. The production build contains all 21 atlases (336 transparent cells).
