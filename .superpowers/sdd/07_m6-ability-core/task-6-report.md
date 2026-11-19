# Task 6 report: wiring (server, bot, sim, HUD)

## Result

- `python tools/check.py`: OK
- Release sim: 2000 hanchan games, random representatives, 0 errors (20.4s)
- Browser check: OK (요미, see below)
- No push. `client/src/scene/` unchanged.

## Browser check (요미)

- Stack: `python tools/dev.py` → `http://localhost:5173/` (Vite; WS proxied to `:8787`)
- Flow: lobby → **봇과 바로 대국** → 반장전 → **요미** → auto-play until ability fires (Playwright/Chromium, `tools/browser_yomi_check.py`)
- Observed: SP gauge on scores row reached **100/100**; after **리치** at full SP, HUD cut-in **`요미 능력 발동!`** (~96 turns, first game)
- Screenshot: `.superpowers/sdd/07_m6-ability-core/task-6-browser-yomi.png`

## Release sim ability uses

레테 1604, 다야 1594, 요미 1502, 칸나 781, 벨리타 712, 슈팡 478, 이드 391, 코미 81, 에피카 75, 라이카 12
