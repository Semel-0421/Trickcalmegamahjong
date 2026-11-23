# UI: 3D Table and Presentation Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. One commit per task, report in `.superpowers/sdd/ui-3d-table/task-N-report.md`.

**Status (2026-11-19):** Tasks 0–4 and 8 done (plus HUD/reference passes, see `.superpowers/sdd/ui-3d-table/`). Remaining: 5, 6, 7, 9 (Builder: Codex, worktree `ui3d-presentation`) and 8a (Builder: Codex, worktree `ui3d-tile-faces`).

**Goal:** Replace the DOM table board with a three.js 3D table that animates every server event (deal, draw, discard, tsumogiri, riichi, calls, dora) and plays tiered win presentations with 2D cut-ins, without ever delaying player input.

**Architecture:** `state.ts` keeps applying `update` immediately (input always uses the newest `view`). A new `client/src/scene/` layer turns `view` into a pure layout (`layout.ts`), and a `Director` (`director.ts`) plays `events` from a queue as tweens between layouts on a `TableScene` (three.js, `scene/table3d.ts`). HUD, buttons, cut-ins and result screens stay DOM on top of the canvas (`client/src/overlay/`). Win/draw presentations finish before the client sends the existing `next_round` ready message; the server already waits for all humans (`server/src/room.rs` `advance_if_ready`), so **no protocol change**.

**Tech Stack:** TypeScript strict, Vite 8, `three` (pin exact version at install; only new runtime dependency), Vitest + jsdom (WebGL is not available in jsdom: scene code takes an injectable renderer), Blender 4.x headless scripts for `.glb` assets.

**Spec:** `docs/superpowers/specs/2026-11-18-3d-table-presentation-design.md`

## Global Constraints

- No ripped game assets in the repo (`07_2차창작가이드라인.md` line 32). Standings and skill icons are generated placeholders; fixed sizes: standing 1024×2048 transparent PNG with fixed upper-body baseline, skill icon 256×256.
- No change to `protocol/` or generated `client/src/protocol/*.ts`. Win/draw wait reuses `ClientMsg` `next_round`.
- Server result wait cap: `result_ms` 10_000 → 30_000 (spec "30초 상한").
- Input is never blocked by animation: legal-action buttons and hand clicks use the newest `view`; non-win animations fast-forward when it is my turn.
- Win presentation is never skipped or truncated. Catch-up applies only to non-win events.
- Win tier uses han without `honba_han` (see Task 2 for the exact rule).
- Mobile target: mid-range Android, landscape, ≥ 30 fps; low-spec mode turns off shadows and cuts particles. Tile mesh ≤ 300 triangles.
- Lobby, room and game-over screens stay DOM; only the table board becomes 3D. Camera fixed behind my seat, zooms only during win tiers 4–5.
- UI text Korean; code/commits English. Commit by path.

## Review Focus

1. Reconnect mid-hand: first `update` after reconnect must place everything instantly from `view` with no replayed animations (Task 3 test `reconnect snaps without animation`).
2. Burst of events (bots acting fast, several `update`s in < 100 ms): queue must speed up and the scene must end exactly on the last `view` layout (Task 3 test `burst ends on latest layout`).
3. My turn arrives while discards are still animating: pending non-win animations complete instantly and hand clicks work (Task 3 test `my turn flushes queue`).
4. One `Win` per update (atamahane, no double ron); `next_round` sent once after the presentation (Task 7 test `single win per update readies once`).
5. WebGL unavailable (old device / context lost): client falls back to the existing DOM board instead of a blank screen (Task 4 test `falls back to DOM board without WebGL`).

---

### Task 0: Server result wait cap

**Files:**
- Modify: `server/src/config.rs:15`
- Test: existing config test or new `#[test] fn result_wait_cap_is_30s()` in `server/src/config.rs`

- [x] **Step 1:** Write test asserting `TimerConfig::default().result_ms == 30_000`. Run `cargo test -p server result_wait_cap` → FAIL.
- [x] **Step 2:** Change default to `30_000`. Run `cargo test -p server` → PASS.
- [x] **Step 3:** Commit `feat(server): wait up to 30s for win presentations` (done 2026-11-19; report `.superpowers/sdd/ui-3d-table/task-0-report.md`).

Planner review 2026-11-19: uncommitted `tween.ts` matches this task (see `.superpowers/sdd/ui-3d-table/task-1-planner-review.md`). Codex still runs tests, build, commit, report.

### Task 1: three.js dependency and scene scaffolding

**Files:**
- Modify: `client/package.json` (add `three`, `@types/three`, exact versions)
- Create: `client/src/scene/tween.ts`, `client/src/scene/tween.test.ts`

**Interfaces — Produces:**
- `type Ease = (t: number) => number`; `easeOutCubic`, `easeInOutQuad`, `easeOutBack`
- `class Tweens { add(durationMs: number, step: (k: number) => void, ease?: Ease): Promise<void>; update(nowMs: number): void; finishAll(): void; speed: number }` — `finishAll` calls every pending step with `k = 1` and resolves promises; `speed` multiplies elapsed time.

- [ ] **Step 1:** Tests: `tween reaches 1 at duration`, `speed 2 halves duration`, `finishAll resolves pending with k=1`.
- [ ] **Step 2:** Run `npm test -- tween` → FAIL. Implement. → PASS.
- [ ] **Step 3:** `npm run build` passes. Commit.

### Task 2: Win tier classifier

**Files:**
- Create: `client/src/scene/winTier.ts`, `client/src/scene/winTier.test.ts`

**Interfaces — Produces:** `type WinTier = 1 | 2 | 3 | 4 | 5`; `winTier(r: WinResult): WinTier`; `drawTier = 1`.

Rule (with `h = r.han - r.honba_han`, `b = r.fu * 2 ** (h + 2)`):
- 5 if any `r.yaku` entry has han ≥ 13 (yakuman yaku)
- 4 if `h >= 11` (sanbaiman, counted yakuman)
- 3 if `h >= 6` (haneman, baiman)
- 2 if `h >= 5 || b >= 2000` (mangan incl. 4h30fu+/3h60fu+)
- else 1

- [ ] **Step 1:** Tests (exact cases): `{han:3,fu:30,honba_han:0}`→1; `{han:4,fu:40,honba_han:0}`→2; `{han:3,fu:70,honba_han:0}`→2; `{han:6,honba_han:1,fu:30}`→2 (honba excluded); `{han:8}`→3; `{han:13, yaku:[["Riichi",1],...]}` (no yakuman yaku) →4; `yaku:[["Kokushi",13]]`→5.
- [ ] **Step 2:** FAIL → implement → PASS. Commit.

### Task 3: Layout and Director (pure, tested)

**Files:**
- Create: `client/src/scene/layout.ts`, `client/src/scene/director.ts`, tests for each

**Interfaces — Produces:**
- `type Zone = "wall" | "hand" | "draw" | "river" | "meld" | "dora" | "dead"`
- `type Slot = { tile: TileId | null; zone: Zone; seat: Seat; pos: [number, number, number]; rotY: number; faceUp: boolean; sideways: boolean; dim: boolean }`
- `layout(view: PlayerView): Map<string, Slot>` — key is `t<TileId>` for known tiles, `w<seat>-<i>` / `h<seat>-<i>` for hidden ones. Wall: 136 − 14 dead − dealt, split clockwise from a fixed break (client-side, consistent with `wall_remaining`; no dice). Coordinates in table units: table 1.0 = 1 tile width; my seat at +z.
- `interface SceneSink { snap(l: Map<string, Slot>): void; animate(step: Step): Promise<void> }`
- `type Step = { kind: "draw" | "discard" | "tsumogiri" | "riichi" | "call" | "dora" | "deal" | "riichiStick"; event: Event; from: Map<string, Slot>; to: Map<string, Slot> } | { kind: "win" | "draw-end"; event: Event; tier: WinTier; index: number }`
- `class Director { constructor(sink: SceneSink, overlay: OverlaySink, mySeat: () => Seat); push(update: { view: PlayerView; events: Event[] }, opts?: { reconnect?: boolean }): void; idle(): Promise<void>; onPresentationDone(cb: () => void): void }`
- `interface OverlaySink { cutIn(seat: Seat, kind: "riichi" | "ability" | "win", tier?: WinTier): Promise<void>; callPopup(seat: Seat, text: "치" | "퐁" | "깡"): Promise<void>; winScreen(event: Event, tier: WinTier, index: number): Promise<void> }`

Rules: one step per event, `to` computed by applying the event to the previous layout (or using the update's `view` layout for the last event). Queue length > 2 → `tweens.speed = 2`, > 6 → snap to latest. When the newest `view.legal_actions` is non-empty for my seat and has `Discard`/`Tsumo`/`Ron`, finish non-win steps immediately. Win/Draw steps always play fully; after the last of them in an update, fire `onPresentationDone` once.

- [ ] **Step 1:** Layout tests: `136 tiles accounted for after Dealt`, `wall shrinks by one on Drew`, `my_draw sits right of hand with gap`, `riichi river tile is sideways`, `tsumogiri tile dim`.
- [ ] **Step 2:** Director tests with fake sinks: `reconnect snaps without animation`, `burst ends on latest layout`, `my turn flushes queue`, `win never fast-forwarded`, `presentation done fires once per update`.
- [ ] **Step 3:** FAIL → implement → PASS. Commit.

### Task 4: TableScene (three.js) with procedural placeholder tiles

**Files:**
- Create: `client/src/scene/table3d.ts`, `client/src/scene/tileMesh.ts`, `client/src/scene/table3d.test.ts`
- Modify: `client/src/ui/table.ts` (mount canvas behind HUD; DOM board only as fallback), `client/src/style.css`

**Interfaces — Consumes:** `Slot`, `Step`, `SceneSink`, `Tweens`. **Produces:** `createTableScene(canvas: HTMLCanvasElement, opts: { renderer?: RendererLike; lowSpec: boolean }): TableScene & SceneSink | null` (null when WebGL missing); `TableScene.pick(x: number, y: number): TileId | null`; `TableScene.dispose()`.

Tiles: rounded box geometry ≤ 300 tris, face texture from existing `tileSvg` drawn onto a canvas atlas (until Task 8 `.glb`). Camera: fixed perspective behind my seat. Scene is created once per table screen and kept across `render()` calls (do not rebuild on each state change).

- [ ] **Step 1:** Tests with a fake `RendererLike`: `snap places one mesh per slot`, `pick returns tile under ray`, `falls back to DOM board without WebGL` (createTableScene returns null → `tableScreen` renders old `.board`).
- [ ] **Step 2:** FAIL → implement → PASS.
- [ ] **Step 3:** Manual: `npm run dev`, bot game; tiles visible, hand click discards (uses `view.legal_actions`), 1280×720 and phone landscape. Screenshot in report. Commit.

### Task 5: Event animations and sound

**Files:**
- Modify: `client/src/scene/table3d.ts` (`animate` per `Step.kind`)
- Create: `client/src/scene/sfx.ts` (WebAudio-synthesized clicks; no audio files)

Durations (ms, at speed 1): deal 1200 total; draw 250 (my draw: +80 hop); discard 220 lift + land with 60 ms shake; tsumogiri 200 straight from draw slot; riichi discard rotates 90° + overlay `cutIn(seat,"riichi")` 900; riichi stick slide 300; call: tile flies to meld 300 + `callPopup` 600 (깡 popup scaled 1.3); dora flip 300.

- [ ] **Step 1:** Test: `each Step.kind resolves within its duration at speed 1` (fake clock).
- [ ] **Step 2:** Implement → PASS. Manual check in a bot game; record a short GIF in report. Commit.

### Task 6: Overlay: cut-ins, call popups, placeholder art

**Files:**
- Create: `client/src/overlay/cutin.ts`, `client/src/overlay/popup.ts`, `client/src/overlay/art.ts`, tests
- Create: `tools/gen_placeholder_art.py` → `client/public/art/placeholder/standing_<n>.png` (1024×2048) and `icon_<n>.png` (256×256), colored silhouette + name text, 8 variants

**Interfaces — Produces:** `artFor(seat: Seat): { standing: string; icon: string }` (debug mapping seat → placeholder until M5 사도 select); implements `OverlaySink.cutIn` and `callPopup`. Debug trigger: URL `?debug=cutin` adds a button firing `cutIn(mySeat,"ability")` with icon + standing + dialogue text.

- [ ] **Step 1:** Tests: `cutIn removes itself after resolve`, `artFor is stable per seat`.
- [ ] **Step 2:** Implement, run generator, `npm test` PASS. Commit (PNGs < 300 KB each).

**Amendment (2026-11-19):** the user's art track delivered real apostle cut-in clips (Daya Pure Shine sample: 13 animated WebP clips, 352×352, 20 fps, `manifest.json`; rules in `asset-work/사도_연출_제작규칙.md`). Cut-ins are flat 2D frames facing the camera, with a floor shadow, the near table edge in front and a small camera shift (`docs/design/05_결정기록.md` 2026-11-19). So Task 6 plays the clips (copied to `client/public/art/apostles/daya/`) through `clipFor(apostle, action)`; the generated 1024×2048 standing art becomes generated 352×352 `cutin_<n>.png` fallback stills for apostles without clips. Details: `.superpowers/sdd/ui-3d-table/task-6-codex-brief.md`.

### Task 7: Win and draw presentations, ready handshake

**Files:**
- Create: `client/src/overlay/winScreen.ts`, test
- Modify: `client/src/ui/render.ts:30` and `client/src/main.ts` (send `next_round` from `Director.onPresentationDone` + result overlay confirm, not before)

Tiers (cumulative): 1 text "론"/"쯔모" + hand reveal + score; 2 + apostle clip cut-in (`ron` / `tsumo_win`), light shake; 3 + 0.5 s slow-mo, flash, particles; 4 + camera zoom, strong shake, background dim; 5 + two-stage cut-in, full-screen effect, layered sfx. Draw: "유국" text + tenpai hands revealed (tier 1). Result overlay (existing `handOverlay`) appears after presentation; its confirm button sends `next_round`; if the user does nothing, auto-send 4 s after the overlay appears.

- [ ] **Step 1:** Tests: `next_round not sent before presentation done`, `draw shows tenpai hands`.
- [ ] **Step 2:** Implement → PASS. Manual: force tiers via `?debug=win<1-5>`; GIF in report. Commit.

### Task 8: Blender assets

**Files:**
- Create: `tools/blender/build_assets.py` (run `blender -b -P tools/blender/build_assets.py -- client/public/models`)
- Create: `client/public/models/tile.glb`, `table.glb`, `riichi_stick.glb`
- Modify: `client/src/scene/tileMesh.ts` (load `.glb` via `GLTFLoader`; keep procedural fallback on load error)

Tile: beveled box, ≤ 300 tris, UV face mapped to the atlas from Task 4. Table: felt top + frame, ≤ 5k tris. Each `.glb` < 1 MB.

- [ ] **Step 1:** Test: `falls back to procedural tile when glb fails`.
- [ ] **Step 2:** Run script, implement loader → PASS. Manual check. Commit.

### Task 9: Low-spec mode and performance check

**Files:**
- Modify: `client/src/scene/table3d.ts`, `client/src/ui/table.ts` (toggle "저사양 모드", saved in `localStorage` with try/catch)

Auto-enable low-spec when average frame time > 40 ms over the first 3 s.

- [ ] **Step 1:** Test: `low spec disables shadows and particles`.
- [ ] **Step 2:** Implement → PASS. Manual: Chrome DevTools 4× CPU throttle, phone landscape; record fps in report. Commit.

### Task 8a: Trickcal-style tile faces (added 2026-11-19)

Decisions: `docs/design/05_결정기록.md` 2026-11-19. Reference set (CC0, layout only): FluffyStuff riichi-mahjong-tiles. Draw new art; never paste official icons.

**Files:**
- Create: `tools/tiles/build_faces.py` (renders 38 cells: 34 kinds + 3 red fives + back → one atlas PNG, 128×172 px per face)
- Create: `client/public/tiles/atlas.png` (fallback font build, committed), `client/assets-private/tiles/atlas.png` (Hungeul build, gitignored)
- Modify: `client/src/scene/tileMesh.ts` (prefer `assets-private` atlas in dev when present)

Faces: man = Arabic numeral 1-9 in Hungeul over a red "만" in Hungeul (user decision 2026-11-19: Hungeul has no CJK glyphs; private test build uses Hungeul only, no kanji, no fallback font for man); pin = gold coins in standard pin layouts; sou = elif stalks in standard sou layouts, 1-sou = elif bundle; winds = element background (wind, fire, water, earth) with a large centered Hungeul 동/남/서/북; haku = sugar cube, hatsu = world-tree sprout (green), chun = red cult seal. Red fives keep a red accent.

- [ ] **Step 1:** Test: `atlas has 38 cells of 128x172` (Python, `tools/tiles/test_build_faces.py`).
- [ ] **Step 2:** Implement, render both builds, eyeball readability at 48 px tile width. Commit only the public atlas.
