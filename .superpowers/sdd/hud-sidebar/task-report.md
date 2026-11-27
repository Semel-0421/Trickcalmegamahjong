# HUD sidebar and seat nicknames

Took over the stalled Cursor session on `epid-p17-profiles` (HEAD `bcd0129`). Preserved the uncommitted nickname and sidebar draft. Did not change the public 8787/5173 servers, and did not push.

## Kept from bcd0129

- Dora panel stays top-left (`hud-info` in `style.css` unchanged). Live measure: x=5, y=5, width 126.5 (inset ≤ 24).
- Left and right portraits stay at the stage mid-edge (`top: 48%`).
- Match meta and five dora slots are unchanged in `hud3d.ts`.

## Added

- A one-line nickname under or beside each portrait (`seat-nickname` in `hud3d.ts`, layout in `table-sidebar.css`).
- In-game sidebar for 쯔모기리, 후로없음, 자동화료, 자동정리. Arrow toggles it, Escape closes it, and `sessionStorage` key `trickcal.sidebar.open` keeps it open across redraws and reload.
- On landscape heights ≤ 340px the open bar is a 2×2 group just to the right of the dora panel, and the self portrait shifts down so the 44px targets clear it.

## Checks

- `npx vitest run src/ui/table.test.ts src/ui/hud3d.test.ts`: 37 passed.
- Private server `127.0.0.1:18821` + Vite `127.0.0.1:15221`, real bot game, `node .superpowers/sdd/hud-sidebar/check.mjs`:
  - 568×320 ok
  - 667×375 ok
  - 12-character nicknames fully visible, not clipped, not covering dora, hand, hint, seats, or the 44px sidebar targets.
- Screenshots: `open-568x320.png`, `open-667x375.png`.
