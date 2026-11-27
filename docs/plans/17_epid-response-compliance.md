# Epid Games inquiry — compliance implementation

- Builder: Codex
- Model / effort: default Codex, medium
- Branch: `epid-response-compliance` (Orca worktree)
- May touch: `docs/design/`, `docs/plans/`, `docs/patchnotes/`, `client/src/`, `client/public/tiles/`, `client/public/apostles/`, `client/vite.config.ts`, `tools/`, `tools/audio/`, `client/src/audio/`, `README.md`, `.gitignore`, `tools/check.py`, `CLAUDE.local.md`
- Must not touch: `data/abilities.csv`, `engine/**`, `bot/**`, `server/**`, `protocol/**` (unless a task explicitly needs a one-line notice string in server — prefer client-only), open parallel plans on `ui/table.ts` / `hud3d.ts` without merge coordination
- Design refs: `docs/design/08_에피드_회신_요약.md`, `docs/design/07_2차창작가이드라인.md`, `docs/design/05_결정기록.md`, `docs/에피드_문의_초안.md`, `docs/plans/12_bgm-riichi-remix.md`

> **For agentic workers:** Use superpowers:subagent-driven-development or executing-plans. One commit per task; report in `.superpowers/sdd/17_epid-response-compliance/task-N-report.md`.

**Status (2026-11-27):** Partial. Tasks 1–2 done on main. Task 0 docs done (user full-reply archive optional). Task 3 assets present; phone-smoke sign-off open. Tasks 4–5 remaining.

**Goal:** Turn the Epid reply (summary in `08_에피드_회신_요약.md`) into documented rules, automated checks, and shippable public assets—Hungeul tile rasters allowed, fan pose art allowed, ripped face icons forbidden, BGM remix only (no original soundtrack playback).

**Prerequisite:** Plan 10 step 6 (reply received). This plan does **not** launch M9 hosting; it clears the asset/legal gate for a future M9 public build.

## Decision matrix (authoritative for this plan)

| Topic | Public release |
|---|---|
| Fan game + apostle names/settings | Allowed (non-profit, existing FAN_NOTICE) |
| Hungeul **raster** tile faces | Allowed; **no** Hungeul `.otf` in repo or client bundle |
| Original game BGM in-client | **Forbidden** |
| User-made **remix** BGM | Allowed per `12_bgm-riichi-remix` + credits in UI |
| Fan reinterpretation poses/portraits | Allowed in `client/public/apostles/` |
| Cropped original standing-art face icons | **Forbidden** everywhere |

If task text conflicts with a later **full** Epid email, stop and ask the user; update `08` and `05` first.

## Tasks

### Task 0 — Archive reply and freeze the matrix (Claude + user)

- User places the full reply under `asset-work/epid-reply/` (e.g. `reply-2026-11-26.eml` or `.pdf` + `.txt`). **Do not commit** if it contains personal email; keep gitignored or redacted summary only.
- User tells Claude any **extra conditions** from the reply (credit lines, forbidden uses).
- Claude updates `08_에피드_회신_요약.md`, adds `## 2026-11-26 (에피드 회신)` to `05_결정기록.md`, and revises `07_2차창작가이드라인.md` §“이 프로젝트에 적용” (Hungeul raster OK public; ripped icons never; BGM remix only).
- Mark plan 10 step 6 **done** in `10_epid-inquiry.ko.md` / `.md` with reply date.
- **Pass:** Matrix in `08` matches user-confirmed summary; `05` and `07` consistent; no contradiction with `01_m0-scaffold` FAN_NOTICE tests unless user approves new copy.

### Task 1 — Hungeul raster for production builds — **DONE**

**Problem:** Dev serves `assets-private/tiles/atlas.png` via `/tiles/private-atlas.png`; production/Vite `build` only ships `client/public/tiles/atlas.png`. Epid allows Hungeul **images** in public builds.

- [x] Regenerate **public** atlas with the same pipeline as private (`tools/tiles/build_faces.py`), using local Hungeul font path documented in handoff (font stays gitignored).
- [x] Commit updated `client/public/tiles/atlas.png` only (no font file).
- [x] Ensure `TUNNEL=1` builds still block `private-atlas` and font paths (`12_dev-tunnel` tests); tunnel players see the **public** Hungeul raster atlas.
- [x] Add or extend test: production `vite build` output contains `tiles/atlas.png` and does **not** contain `private-atlas`, `.otf`, or `assets-private`.
- [x] Document in `README.md` “Public release tiles” one paragraph: raster only, font not distributed.

**Pass:** report `.superpowers/sdd/17_epid-response-compliance/task-1-report.md`; commit `04cc17a` on main.

### Task 2 — Ban ripped icons; enforce fan portraits only — **DONE**

- [x] Grep/audit `client/public/`, `client/src/`, `asset-work/` for `epid-eldain-icon`, cropped reference demos, or paths documented as ripped samples.
- [x] Ensure runtime only uses `client/public/apostles/portraits/*.webp` and poses under `poses/` (fan art). No code path loads `asset-work/` samples.
- [x] Add `tools/check_epid_assets.py` (or extend `check.py`): fail if known ripped filenames exist under `client/public` or if portrait JSON references missing fan files while allowing placeholders from `art/placeholder/`.
- [x] Remove or relocate any accidental ripped PNG from tracked public paths (replace with existing fan webp or placeholder).
- [x] Update patchnote template if needed: “character art is fan reinterpretation, not official assets.”

**Pass:** report `task-2-report.md`; `check_epid_assets` wired into `tools/check.py`.

### Task 3 — Fan pose integration (plan 6 approval)

Depends on fan sheets already in `client/public/apostles/` (20 eldain + daya).

- Merge or re-apply `apostle-profile-icons` work if not on master: profile plate motions, ability toast timing—**only** fan pose assets.
- Verify 137 apostles: non-pilot apostles keep placeholders until fan art exists (no ripped fallback).
- **Pass:** `tools/phone-smoke` no portrait overlap regression; reports in `.superpowers/sdd/17_epid-response-compliance/task-3-report.md`.

### Task 4 — BGM: remix-only public path

Implements Epid answer on Q5; builds on completed or in-progress `12_bgm-riichi-remix`.

- **Never** ship original soundtrack FLAC/OGG from the game IP in `client/public/` or `dev-assets` on deploy.
- Move approved remix `.ogg` files to a **public** path (e.g. `client/public/audio/bgm/`) with `manifest.json` (title, base, riichi tracks). Keep sources and Demucs models gitignored.
- Split or extend `client/src/audio/bgm.ts`: production build plays remix manifest; dev may still use dev-assets for iteration if gitignored.
- Add credits line in options or about dialog: fan remix, not official BGM; composers credited per manifest (Warak / Trickcal Revive soundtrack as **inspiration only**).
- Guard: unit test that production bundle has no file named like original track slugs from `12_bgm` table.

**Pass:** `npm run build` includes only remix oggs; audio plays after user gesture; no original rip files in dist listing.

### Task 5 — Compliance regression suite

- Document matrix in `docs/design/08` as machine-checkable checklist.
- Wire `tools/check_epid_assets.py` + tile/bgm checks into `tools/check.py`.
- Update `15_ui-tooling.ko.md` line “원작 그림 ~ 에피드 답변 전” → “답변 반영 후 규칙은 08 참조”.
- Update `CLAUDE.local.md`: Epid step 6 done; M9 may proceed asset-wise after tasks 1–4 on master.

**Pass:** `python tools/check.py` green; Builder report lists dist/asset audit.

## Verification (all tasks)

- `python tools/check.py`
- `cd client && npm test -- --pool=threads --maxWorkers=3`
- `cd client && npm run build`
- Optional: `node tools/phone-smoke/smoke.mjs http://127.0.0.1:5173`

## Out of scope

- M9 hosting, accounts, social login (`D4` unchanged).
- Committing Hungeul font, original BGM, or ripped icons.
- Changing ability rules or CSV.

## After merge

- User re-reads public build on tunnel **without** private atlas.
- Planner opens or refreshes **M9** plan with “Epid asset gate cleared” prerequisite.