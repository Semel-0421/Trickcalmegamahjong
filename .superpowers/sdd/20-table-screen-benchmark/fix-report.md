# Fix report: own 3D hand hidden, larger call buttons

Commits: 483a8e6 (hide own 3D hand), bcfeb4b (larger call buttons).

## Fix 1
`Table3D` (client/src/scene/table3d.ts) hides my own standing tiles (hand and draw zones with a known face) after the deal lands; opponents' hands, my melds, rivers, walls and the deal animation are unchanged. Hidden tiles still move, so a discard flies out of the hidden hand. `pick` ignores hidden meshes. Test: "hides my own hand and draw in 3D but keeps opponents, rivers and walls"; pick tests now use a dora tile. The 3D hand is not used at hand end (the result is a DOM overlay), so no reveal path is affected.

## Fix 2
room.css: `.is3d .action-bar button` min-width max(4.4rem, 9vw), min-height max(2.75rem, 6vh). hud.css phone landscape (max-height 520px): min-height max(44px, 15vh), min-width max(44px, 12vw). The `is-default` gold ring is kept. touchTargets.test.ts regex updated to the new phone rule.

## Measured (capture step 06, fractional box)
- PC 1920x1080: 9.0%W x 6.0%H (172.8 x 64.8 px), was about 3.7 x 4.1.
- Phone 812x375: 12.0%W x 15.0%H (Chi, Pass). Bar bottom at 71.2% of H, own hand starts at 75.4%, so no overlap with the hand row; ability button (y 79%) and portraits not overlapped (smoke B7/P1 pass).

## Captures
.superpowers/sdd/20-table-screen-benchmark/scratch/fix/{05-ingame,06-call}-{pc,phone}.png plus measure.json (not committed). Step 05 shows no 3D hand row under the DOM hand at either size.

## Tests
- client `npx vitest run`: 347 passed; `npm run typecheck`: clean.
- phone-smoke (iPhone SE, Galaxy S9+, iPad Mini; scratch/fix/smoke/auto-report.md): B6, B7, B9, B10, P1 PASS on all. C16 FAIL on Galaxy S9+ and iPad Mini (13.6-13.7 fps, environmental). Min action button seen: 68x48 (SE), 79x48 (S9+), 92x46 (iPad).
