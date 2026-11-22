# Home screen first line (feedback 2026-11-22 item 7)

Branch: feedback-1122-home (based on master 164fa51)

## Changes
- `client/src/lines.ts`: removed the fixed greeting "교주님, 오늘도 한 판 해요!" from the common pool.
- `client/src/ui/lobby.ts`:
  - Removed the fixed speech line and the default Daya art from the markup (blank GIF until a speaker exists).
  - Speaker = chosen apostle, else one apostle featured per lobby visit.
  - Featured pick: `rng()` chooses among catalog apostles that have a portrait and written home lines (21 in client data). Picked once; later refreshes keep it.
  - The speaker's pose and one of its home greetings (`apostleLine(name, "home", rng)`) are shown. Clicking cycles through its lines as before.
  - `lobby()` takes an optional 5th argument `rng` (default `Math.random`).
- Tests: `client/src/lines.test.ts` (no fixed line in pool), `client/src/ui/lobby.test.ts` (no fixed line / no Daya art, rng-driven random pick, rng-zero pick, pick kept across refreshes, chosen apostle kept).

## Verification
- `npm test` (vitest, threads pool): 25 files, 220 tests passed. Required building `client/src/wasm` first via `python tools/build_wasm.py` (generated, git-ignored).
- `npm run typecheck`: passes.
- `npm run build`: passes.
- The default vitest fork pool timed out in this environment; `--pool=threads` works.
