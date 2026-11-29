# Task 5 report: larger lobby quick-start button

Files changed: `client/src/styles/lobby.css` (two rules; no test change needed).

Cause: `hud.css` `.home-actions .home-card > button` (min-width 7.5rem, min-height 48px) outranked the lobby rule, so the new rule uses `.home-actions .home-card.home-practice > button`.
Colours unchanged (`#ffd166` / `#3a2408`). PC: min-width 16vw, min-height 7vh, font 1.4rem. Phone (max-width 760 / max-height 480): min-width 18vw, min-height 15dvh.

## Measured (Playwright, `getBoundingClientRect`)
| Viewport | Width | Height | Target |
|---|---|---|---|
| 1920x1080 | 307.2 px = 16.0 % | 75.6 px = 7.0 % | >= 15 % (288) and >= 6 % (65) |
| 812x375 mobile+touch | 146.2 px = 18.0 % | 56.3 px = 15.0 % | >= 15 % and >= 14 % |

Lobby scrollHeight == innerHeight at both (no scroll). Screenshots in scratch/ (git-ignored).

## Commands
- `npm ci` ok. `npx vitest run src/ui/lobby.test.ts`: 17 passed.
- `check-no-scroll` (private server 127.0.0.1:8798, TRICKCAL_BOT_MS=0, vite 5199): at 1920x1080 lobby, room-picker-closed, room-picker-open, table, hand-result PASS; gameover timed out (240 s, not reached; bot pacing, unrelated to the lobby). The 812x375 full run was not completed; the lobby at 812x375 was checked directly (no scroll, see above).
- Processes I started (vite 5199, cargo server 8798) were stopped. Port 8797 was already in use by someone else and was left alone.

## Follow-up: create and public-room cards in one row
`lobby.css`: appended a `@media (min-width: 561px)` block; `.home-actions.home-modes` becomes two equal columns, quick-start spans both, create and public-room cards sit side by side (single-column card internals, buttons min 44x44). No markup change. vitest lobby: 17 passed. Vite on 5198 (stopped).
Boxes [x, y, w, h] (card / button):
- 1920x1080: practice 1340,163,544,132; create 1340,309,265,178 (btn 103x44); board 1619,309,265,178 (btn 118x44); scrollH 1080 = innerH.
- 812x375: practice 296,66,503,63; create 296,133,249,102 (btn 95x44); board 550,133,249,102 (btn 110x44); scrollH 375 = innerH.
- 667x375: practice 246,66,409,63; create 246,133,202,102 (btn 95x44); board 452,133,202,102 (btn 110x44); scrollH 375 = innerH.
Screenshots: scratch/lobby-row-pc.png, lobby-row-phone.png (git-ignored).
