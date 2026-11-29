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
