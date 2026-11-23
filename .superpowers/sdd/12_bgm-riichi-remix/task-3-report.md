# Task 3 report: client BGM module (dev only)
Builder: Claude Code.
- `client/src/audio/bgm.ts`: `BgmDirector` (pure decisions) + Web Audio `Player` (track gain → master gain → destination). Exports `createBgm()` with `screen`, `update`, `setMasterVolume(0..1)`.
- Title on lobby/room/gameover; table music follows updates. Base by round wind (`WIND_TRACK`: E furry_forest, S candyfloss, other candyfloss); same wind keeps looping across hands; wind change = 1.5 s crossfade.
- Riichi: any seat's `RiichiAccepted` → random riichi track; first from base = 1.5 s crossfade, later riichi = stop current (0.3 s) and start a different pick from the start. `Dealt` → back to base. Joined mid-hand after a riichi → riichi track.
- Autoplay: AudioContext resumes on the first pointerdown/keydown anywhere.
- Missing track file: warns once in console, keeps the current track. Missing manifest: one warning, silence.
- Dev serving: `devBgm()` Vite plugin (`apply: "serve"`) maps `/dev-bgm/<id>.ogg|json` to `client/dev-assets/bgm/`; names restricted to `[a-z0-9_]+.(ogg|json)`.
- Production: `if (!import.meta.env.DEV ...) return noop` constant-folds; `vite build` dist has 0 audio files and no `dev-bgm`, `dev-assets` or `.ogg` string.
- Wiring: marked BGM lines in `client/src/main.ts` only.
- Evidence: `vitest run` 17 files / 127 tests pass (8 new in `bgm.test.ts`); `tsc --noEmit` exit 0 (needed the git-ignored `client/src/wasm` build copied from the main checkout).
- Not verified: listening in a browser (user ear check).
