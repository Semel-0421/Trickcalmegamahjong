# Task 3 report
Hand-built Vite + TS (strict) + Vitest client (vite 8.3.8). Notice test failed before notice.ts existed; then 2/2 tests pass, `npm run build` passes, `npm run dev` starts (ready in ~300ms; page not screenshotted). With client/src/wasm removed, npm test fails with "run: python tools/build_wasm.py" (dynamic import keeps it from being a module-not-found).
