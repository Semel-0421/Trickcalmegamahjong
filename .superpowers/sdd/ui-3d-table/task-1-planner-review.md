# ui-3d-table Task 1 — Planner review (2026-11-19)

Compared uncommitted work in `client/` against `docs/plans/ui-3d-table.md` Task 1.

## Files (uncommitted)

- `client/package.json` / `package-lock.json`: `three` `0.187.0`, `@types/three` `0.187.0` (pinned).
- `client/src/scene/tween.ts`, `client/src/scene/tween.test.ts`.

## Interface checklist

| Planned | Observed |
|---|---|
| `Ease`, `easeOutCubic`, `easeInOutQuad`, `easeOutBack` | Present |
| `Tweens.add(durationMs, step, ease?)` → `Promise<void>` | Present |
| `Tweens.update(nowMs)` | Present; `speed` multiplies delta |
| `Tweens.finishAll()` → `k=1` + resolve | Present |
| `Tweens.speed` | Present |

## Tests vs plan Step 1

| Plan test name | File |
|---|---|
| tween reaches 1 at duration | `reaches 1 at duration` |
| speed 2 halves duration | `speed 2 halves duration` |
| finishAll resolves pending with k=1 | `finishAll resolves pending with k=1` |

Extra: ease endpoint sanity test (acceptable).

## Verdict

**Implementation matches the plan.** Codex still owes plan Steps 2–3: `npm test -- tween`, `npm run build`, commit `feat(client): three.js and scene tweens` (or equivalent), `task-1-report.md`. Planner did not run npm in this environment.

## Minor (non-blocking)

- `finishAll` does not reset `last`; only relevant if the same `Tweens` instance is reused after a long idle — acceptable unless Director reuses instances oddly.