# Fullscreen Toggle and One-Screen Layout Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Every screen can switch to fullscreen on phone and PC, and no screen scrolls the page at the listed viewport sizes.

**Architecture:** A standalone fullscreen module mounts one fixed button on `document.body`, outside `#app`, so `render()` never removes it. Layout work is CSS only: the app shell becomes a fixed `100dvh` grid, and only growing lists scroll inside their own panels. A Playwright script checks each screen at each size.

**Tech Stack:** TypeScript, Vite, Vitest (jsdom), plain CSS, Playwright (dev dependency, script only).

**Spec:** `.superpowers/sdd/ui-home/codex-brief-2.md` (items 7–8), which adds to `.superpowers/sdd/ui-home/codex-brief.md`.

## Global Constraints

- Branch: `Semel-0421/ui-home-fixes` (worktree `C:/Users/Administrator/orca/workspaces/Trickcalmegamahjong/ui-home-fixes`). Do not commit to master, and do not push.
- Allowed changes: `client/src/**`, `client/index.html`, tests, and `client/package.json` (devDependency only). Do not change the server, protocol, or engine.
- Button labels: `aria-label` "전체화면" when off, "전체화면 끝내기" when on, and `aria-pressed` matches the state.
- Viewport sizes: 1280×720, 1366×768, 1920×1080, 812×375, and 667×375.
- No-scroll rule: `document.scrollingElement.scrollHeight <= innerHeight`, checked both with and without fullscreen.
- The fan-notice footer stays visible on every screen. On phones it is one line and ends with an ellipsis when cut.
- Commit once per task. Put screenshots in `.superpowers/sdd/ui-home/fix-7*.png` and `fix-8-*.png`, and append rows 7–8 to `.superpowers/sdd/ui-home/report.md`.
- If a screen cannot fit without hiding game information, stop and say so in report.md. Do not hide anything.

## Review Focus

1. **iPhone Safari has no Fullscreen API.** The button must be absent there, not shown as a control that does nothing. This is pinned in Task 1, `hides when unsupported`.
2. **Pressing Esc or F11 exits fullscreen.** The label and `aria-pressed` must follow the change. This is pinned in Task 1, `label follows fullscreenchange`.
3. **`requestFullscreen` rejects** (for example, when not triggered by a user gesture). There must be no unhandled rejection and the state must not change. This is pinned in Task 1, `rejection leaves state`.
4. **The table screen's top-right corner** already holds a seat card and the settings button. The fullscreen button must not overlap either. This is pinned in Task 3's overlap check.
5. **Opening the apostle picker in a room at 667×375** is the case most likely to overflow. This is pinned in Task 3's size matrix (`room-picker-open`).

---

### Task 1: Fullscreen toggle module

**Files:**
- Create: `client/src/fullscreen.ts`
- Create: `client/src/fullscreen.test.ts`
- Modify: `client/src/main.ts` (call `mountFullscreenToggle(document)` once at startup; move the existing landscape-lock logic out of the `pointerdown` handler into the module and import it)
- Modify: `client/src/style.css` (add a `.fullscreen-toggle` block)

**Interfaces:**
- Produces:
  - `fullscreenSupported(doc: Document): boolean`. True when `requestFullscreen` or `webkitRequestFullscreen` exists on `doc.documentElement`, and `fullscreenEnabled` or `webkitFullscreenEnabled` is not false.
  - `isFullscreen(doc: Document): boolean`. Checks `fullscreenElement ?? webkitFullscreenElement`.
  - `toggleFullscreen(doc: Document): Promise<void>`. Enters or exits fullscreen. After entering on a touch device (`matchMedia("(pointer: coarse)")`), it calls `screen.orientation.lock("landscape")` and ignores errors. It catches every rejection.
  - `mountFullscreenToggle(doc: Document): HTMLButtonElement | null`. Appends `<button class="fullscreen-toggle" type="button">` to `doc.body`. Returns null and appends nothing when the API is unsupported. It is idempotent: a second call returns the existing button. It listens to `fullscreenchange` and `webkitfullscreenchange`.

- [ ] **Step 1: Write the failing tests** in `fullscreen.test.ts` (jsdom; stub `documentElement.requestFullscreen` and `document.exitFullscreen` with `vi.fn()`):
  - `hides when unsupported`: with no request method, `mountFullscreenToggle(document)` returns `null` and `document.querySelector(".fullscreen-toggle")` is `null`.
  - `click enters fullscreen`: the button is clicked once, and `requestFullscreen` is called once.
  - `click exits when fullscreen`: with `fullscreenElement` set to `documentElement`, a click calls `exitFullscreen` once.
  - `label follows fullscreenchange`: set `fullscreenElement`, then dispatch `fullscreenchange`. The button then has `aria-label` "전체화면 끝내기" and `aria-pressed` "true". Clear it and dispatch again, and the label is "전체화면" and `aria-pressed` is "false".
  - `webkit prefix works`: with only `webkitRequestFullscreen` defined, a click calls it.
  - `rejection leaves state`: `requestFullscreen` rejects. Awaiting `toggleFullscreen` does not throw, and `aria-pressed` stays "false".
  - `survives render`: mount the button, then call `document.getElementById("app")!.replaceChildren()`. The button is still in the document.
  - `mount is idempotent`: two calls give one `.fullscreen-toggle`.
- [ ] **Step 2:** Run `npm test -- fullscreen` in `client/`. Expected: FAIL (module not found).
- [ ] **Step 3: Implement `client/src/fullscreen.ts`** using the interfaces above. The icon is inline SVG: four corner brackets when off, and inward brackets when on.
- [ ] **Step 4: Add CSS.** The button is `position: fixed` with top and right at `max(.5rem, env(safe-area-inset-*))`. It is 2.25rem round, has `z-index` above the table HUD and below `#rotate-gate`, and uses the existing chunky button style. Add `body:has(dialog[open]) .fullscreen-toggle` with no extra rule needed, because the top layer already covers it.
- [ ] **Step 5:** Run `npm test` in `client/`. Expected: all tests pass, including the earlier 159.
- [ ] **Step 6: Commit** with the message `feat(client): fullscreen toggle on every screen`.

### Task 2: One-screen layout CSS

**Files:**
- Modify: `client/src/style.css` (`#app` around line 44, the `.lobby`/`.home-*` block around lines 742–890, room and apostle picker around lines 298–330, `.hand-result-content` around line 274, game over around lines 288–293, `footer`)
- Modify: `client/src/ui/room.ts` or `result.ts` only if a wrapper element is needed for an inner scroll region

**Interfaces:**
- Consumes: the `.fullscreen-toggle` from Task 1. The top-right corner of every screen needs a clear 2.75rem square for it.
- Produces: the shell contract that Task 3 tests against:
  - `html, body { height: 100%; overflow: hidden }`.
  - `#app { height: 100dvh; display: grid; grid-template-rows: minmax(0,1fr) auto }`.
  - `main` has `min-height: 0; overflow: hidden`.
  - The footer is one line with `white-space: nowrap; overflow: hidden; text-overflow: ellipsis`.

- [ ] **Step 1:** Apply the shell contract. Replace `min-height: calc(100dvh - …)` and `max-height: 14rem` style caps with `min-height: 0` flex and grid children.
- [ ] **Step 2: Add inner scroll regions** (`overflow: auto; overscroll-behavior: contain; min-height: 0`) only on these: apostle grid, public room list (`.home-board` / `.board-list`), yaku list in the hand result, and the game-over table body. Nothing else scrolls.
- [ ] **Step 3: Compact the phone-landscape layout** with `@media (max-height: 420px)`. Reduce vertical padding and gaps, and lay the room screen's picker and seat list out side by side, so 667×375 fits. Do not hide any score, seat, timer, or ability text.
- [ ] **Step 4:** Run `npm test` in `client/`. Expected: all pass, with no snapshot or DOM-structure regressions.
- [ ] **Step 5: Commit** with the message `fix(client): fit every screen in one viewport`.

### Task 3: No-scroll check script and evidence

**Files:**
- Create: `client/scripts/check-no-scroll.mjs`
- Modify: `client/package.json` (devDependency `playwright`; script `"check:no-scroll": "node scripts/check-no-scroll.mjs"`)
- Output: `.superpowers/sdd/ui-home/fix-7-{pc,phone}.png`, `fix-8-<screen>-<w>x<h>.png`, and `report.md` rows 7–8

**Interfaces:**
- Consumes: the dev server (`npm run dev`, with the URL from env `BASE_URL`, defaulting to `http://localhost:5173`) and a running game server for the room, table, and result screens. Reach the table through practice mode against bots; this path already exists in the lobby.
- Produces: exit code 0 when every case passes, and 1 otherwise. One line per case on stdout: `PASS|FAIL <screen> <w>x<h> scrollH=<n> innerH=<n>`.

- [ ] **Step 1: Write the script.** It launches Chromium (use the Edge channel if Chromium is not installed). For each size in the Global Constraints and each screen in `lobby`, `room-picker-closed`, `room-picker-open`, `table`, `hand-result`, and `gameover`, it navigates to the screen and asserts the no-scroll rule. It also asserts that `footer` has a nonzero height inside the viewport. On `table`, it asserts that the bounding box of `.fullscreen-toggle` does not intersect any `.seat-card` or the settings button. It saves a screenshot for each case. Run the whole matrix twice: once normally, and once after clicking `.fullscreen-toggle`. Headless fullscreen keeps the viewport size, and the second pass proves the click does not break the layout. To reach `hand-result` and `gameover`, it plays practice games with auto-discard until those screens appear, giving up after 120s per screen.
- [ ] **Step 2:** Run `npm run check:no-scroll`. Expected: every line reads `PASS`, and the exit code is 0. If any case fails, fix it in Task 2's CSS, then commit again with Task 2's message prefix `fix(client):`.
- [ ] **Step 3: Check by hand on PC.** In Edge at 1280×720, click the button, confirm the page goes fullscreen, then press Esc and confirm the button returns to "전체화면". Save `fix-7-pc.png`. Check phone landscape with DevTools device mode at 812×375 and save `fix-7-phone.png`.
- [ ] **Step 4:** Append rows 7–8 to `report.md`, with the PASS table and the paths to the screenshots.
- [ ] **Step 5: Commit** with the message `test(client): no-scroll matrix and fullscreen evidence`.
