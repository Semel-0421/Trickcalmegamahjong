# Task 1 report
- Added `three@0.187.0` (runtime) and `@types/three@0.187.0` (dev), exact versions.
- `client/src/scene/tween.ts`: `Ease`, `easeOutCubic`, `easeInOutQuad`, `easeOutBack`, `Tweens` (`add`, `update`, `finishAll`, `speed`). First `update` call only sets the clock origin (dt = 0).
- Tests (`tween.test.ts`): reaches 1 at duration, speed 2 halves duration, finishAll resolves with k=1, eases hit 0/1. Failed first (no module), then 4/4 pass.
- `npm run typecheck` and `npm run build` pass.
- Deviations: none.
