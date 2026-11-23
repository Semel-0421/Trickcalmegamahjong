# HUD report (feedback items 3 and 6)

- Redone on master 164fa51 (real portraits via profilePortrait, landscape-only phones).
- hud3d.ts: seat cards get a `seat-pos-{bottom,right,top,left}` class; portrait enlarged (2.6rem, 1.9rem on short landscape), card narrower. Left card sits below the new panel.
- New top-left `.hud-info` panel: dora tiles, `리치봉 × deposits` (stick count), `연장봉 × honba`. Old `.dora-card` removed from the 3D HUD; 2D `.dora` in table.ts untouched; panel.ts untouched.
- Tests: 25 files / 215 passed; typecheck and build clean. 2 test changes in hud3d.test.ts.
- Not done: visual check/screenshots at 1280x720 and 812x375. Used untracked client/src/wasm copied from main checkout (not committed).
