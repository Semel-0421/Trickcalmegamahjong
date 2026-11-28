# Project skills

Third-party Claude Code skills vendored for this repository. Each was read in full before install
(no network calls beyond localhost, no secrets, no instructions aimed at the agent). Files are
unmodified copies at the pinned commit; update by re-fetching at a new SHA and re-reviewing.

Installed 2026-11-29 for [plan 20](../../docs/plans/20_table-screen-benchmark.md).

| Skill | Source | Commit | License | Use here |
|---|---|---|---|---|
| `webapp-testing` | https://github.com/anthropics/skills/tree/e4bb5d960d87126ff3b3a8af1a104b7db67560ba/skills/webapp-testing | `e4bb5d960d87126ff3b3a8af1a104b7db67560ba` | Apache-2.0 (`LICENSE.txt`) | Python Playwright captures at 1920×1080 and 812×375, console logs, `scripts/with_server.py` |
| `threejs-fundamentals` | https://github.com/CloudAI-X/threejs-skills/blob/0e181866f095b5f06d005133876e926515390d95/skills/threejs-fundamentals/SKILL.md | `0e181866f095b5f06d005133876e926515390d95` | MIT (`LICENSE`) | Camera, FOV, resize and coordinates for `client/src/scene/` (targets three r186; the client uses 0.187) |

## Local notes

- The `webapp-testing` examples use port 5173. That port belongs to the always-on play server
  (AGENTS.md "Reserved ports"). Run test servers on another port, e.g. `--port 5199 --strictPort`,
  and stop them when done.
- The examples write to `/tmp` and `/mnt/user-data/outputs`. Write captures under
  `.superpowers/sdd/<plan>/scratch/` (git-ignored) instead.
- The `threejs-fundamentals` import-map example points to a CDN. The client bundles three through
  Vite; do not add CDN imports.
