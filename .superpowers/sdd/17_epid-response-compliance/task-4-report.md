# Plan 17 Task 4 — Remix BGM public path

Builder: Cursor. Branch: `cursor/clear-epid-gates-4750`.  
User decision 2026-11-27: 「모든 차단 해제. 허락됨」 — listen/credit/public-bundle hold lifted.

## Done

- [x] `client/src/audio/bgm.ts` loads `/audio/bgm/` in production; DEV falls back to `/dev-bgm/`.
- [x] Options dialog shows `BGM_CREDIT_KO` fan-remix credit.
- [x] `client/public/audio/bgm/manifest.json` + per-track `.json` + README.
- [x] `tools/audio/publish_public_bgm.py` copies masters from `client/dev-assets/bgm/` (no FLAC/WAV).
- [x] `tools/check_epid_assets.py` bans `.wav` and OST-like public BGM ids.

## Not on this cloud VM

Revision-6 mastered `.ogg` files live only on the private PC (`client/dev-assets/bgm/`, gitignored). This checkout ships the public path + metadata; run `publish_public_bgm.py` there to place binaries before a music-on deploy.
