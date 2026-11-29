# profile-plate report (revision 2, merged with master c6decf2)

Spec: docs/feedback/2026-11-23-next-patch.md. Branch profile-plate.

## Changes
- Seat cards are square apostle portraits only; name and ability show in a body popover (tap/hover/focus; closes on outside tap, Escape or after 3 s). Turn = glowing border.
- Portrait placement: left seat top-left corner (dora panel moved right of it), right seat at the right edge below the top row, across seat at the free corner between the across river and right river (projected from world (7.7, 0.4, -7.7), kept below the hint), me above my hand.
- My SP bar and uses-left sit beside the ability button (`.ability-meter`).
- Center plate: lines laid out from shared constants (`plateBoxes`), unit-tested for non-intersecting boxes inside the plate for every seat/dealer/riichi/long-score combination. Rounded-rect backing (was an oval that clipped corners). Texture size = next power of two >= longest projected edge x min(2, dpr), 512..2048 (1024 low-spec).
- tools/phone-smoke: P1 check (square, 3D wall overlap, fullscreen toggle overlap, SP label visible and topmost, no error toast sampling), screenshots wait for toast to go, extra desktop sizes 812x375 and 667x375.

## P1 (landscape, branch merged with c6decf2, 4 portraits per sample, all PASS)
| device | min side | non-square | wall-tile overlaps | toggle overlaps | HUD overlaps | SP label bad |
|---|---|---|---|---|---|---|
| iPhone SE 568x320 | 44.0 | 0 | 0 | 0 | 0 | 0 |
| iPhone 14 750x340 | 44.0 | 0 | 0 | 0 | 0 | 0 |
| Pixel 7 863x360 | 44.0 | 0 | 0 | 0 | 0 | 0 |
| Galaxy S9+ 658x320 | 44.0 | 0 | 0 | 0 | 0 | 0 |
| iPad Mini 1024x768 | 53.8 | 0 | 0 | 0 | 0 | 0 |
| 1280x720 | 50.4 | 0 | 0 | 0 | 0 | 0 |
| 812x375 | 44.0 | 0 | 0 | 0 | 0 | 0 |
| 667x375 | 44.0 | 0 | 0 | 0 | 0 | 0 |

## P2
MIN_FONT = 55 design units of 512 (scores 56). At 667x375: plate far edge 113.8 px, near 126.2, height 97.3 -> smallest text 55 x 113.8 / 512 = 12.2 CSS px wide (10.5 px tall after tilt). Texture 512 px >= 126.2 x 2 = 252 at dpr 2 (test covers 667x375, 812x375, 1280x720, 1920x1080, low-spec and 2048 clamps).

## P4
- vitest 33 files pass, typecheck and build pass.
- `npm run check:no-scroll`: 14 failing cases on this branch and the same 14 on master c6decf2 (lobby 667x375/812x375 main-clipped, setup timeouts); no difference.
- phone-smoke landscape: every device passes P1, A4, B5-B8, B10, B12; B9 on iPhone 14 failed once (one-tap toggle tap timeout) and passed on rerun (flaky). Baseline master was not separately re-run for passing items.
- Screenshots: table-1280x720.png, table-812x375.png.
