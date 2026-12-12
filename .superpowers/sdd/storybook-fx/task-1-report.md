# Storybook table effects

Codex / codex/room-picker / base dd821a1. Local first pass on calls, riichi, abilities and wins. No changes to game logic, table layout, sound, timing constants, tier definitions or yakuman assets.

- Call tags use seat-relative anchors, compact outlined shapes and original SVG sparks. The win effect remains centered on the winning tile. The old full-screen sweep stays excluded per design 27.
- Mid-hand banners pair the existing portrait with the action label, a riichi stick or ability name, and the original dialogue. Dedicated clips still take priority. Missing portraits fall back to existing art.
- Saved reduced-motion preferences now reach cut-ins, win FX and score counting. Prevent short CSS overrides from fading labels out for the full event.
- 521 client tests passed, including new checks for portrait fallback and reduced motion. Production bundle built. Chromium 568x320 and WebKit 667x375 overlay fixtures checked seven events, position, cleanup and reduced motion visibility. The screenshot test uses the previous table capture and synthetic events, not a replay.
- Local evidence in D:/Trickcalmegamahjong/asset-work/storybook-fx-20261212/ includes compare.png and mahjong-fx.mp4. The short silent video shows separate UI events on a static table capture. No handset or frame-rate validation. Not reviewed, merged, pushed or deployed.
- A separate 667x375 built-client bot run reached the hand result. It observed a pon, the round presentation and the winning tile impact. All five page overflow checkpoints passed.
