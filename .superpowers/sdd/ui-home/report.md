# Home screen fixes — Builder report

Branch: `Semel-0421/ui-home-fixes`. The six item commits are local.

| Item | Commit | Verification | 1280×720 | 812×375 |
| --- | --- | --- | --- | --- |
| 1. Practice picker modal | `a00f45c` | Regression test covers modal semantics, search focus, Escape, and restored trigger focus. Edge verified Escape in both viewports. | [Screenshot](fix-1.png) | [Screenshot](fix-1-812x375.png) |
| 2. Landscape layout and board disclosure | `d7bda28` | Regression test covers the count, expansion state, and board refresh. Edge verified that expansion keeps the profile and footer in view with no page scroll. | [Screenshot](fix-2.png) | [Screenshot](fix-2-812x375.png) |
| 3. Nickname requirement | `a1052d8` | Regression test covers the visible reason and title on practice, create, join, and public-room actions, and restores the labels when the nickname is entered. | [Screenshot](fix-3.png) | [Screenshot](fix-3-812x375.png) |
| 4. Touch targets and focus | `fd32efa` | The public switch test verifies that its label toggles the checkbox and that Create sends the new value. Edge verified 44 px targets and the white radio focus ring in both viewports. | [Screenshot](fix-4.png) | [Screenshot](fix-4-812x375.png) |
| 5. Host artwork and last-confirmed avatar | `b34c0a3` | Client integration test drives both pickers, sends the normal messages, and verifies the corresponding avatar after each return. Edge verified a normal-room selection, avatar image loading, and the placeholder after reload. | [Screenshot](fix-5.png) | [Screenshot](fix-5-812x375.png) |
| 6. Game length, empty board, and lobby typography | `ad0a6ba` | Regression test verifies that the create-card radio updates the quick-play label and that practice sends the matching length. Edge verified the selected label, sky background, and compact footer. | [Screenshot](fix-6.png) | [Screenshot](fix-6-812x375.png) |

Planner decision for item 5: the avatar reflects the last confirmed apostle from either the practice picker or a normal room picker. It persists through lobby returns in the current page session and resets on reload. It uses the existing portrait manifest and falls back to the placeholder. The approved scope expansion covers `client/src/state.ts`, `client/src/main.ts`, and `client/src/ui/render.ts`.

Client gates passed for each item. The final run passed 159 tests across 21 files, `npm run typecheck`, and `npm run build`. jsdom logged its missing canvas implementation. Vite warned about the absent private atlas and a bundle chunk larger than 500 kB.

Captured in headless Edge against the PowerShell-launched game server on port 8787 and `npx vite` on port 5176. The generated WASM files were copied from the local project checkout for verification. The screenshots and report are local workspace artifacts. Physical device testing was not performed.

## Items 7-8 (fullscreen toggle, one screen)

| Item | Commit | Verification |
| --- | --- | --- |
| 7. Fullscreen toggle | see git log (`feat(client): fullscreen toggle on every screen`) | 8 unit tests: API call, exit, label/aria-pressed follow `fullscreenchange`, webkit prefix, hidden when unsupported, rejection leaves state, survives render, idempotent. Screenshots: [PC](fix-7-pc.png), [phone](fix-7-phone.png) (headless Edge, toggle clicked). |
| 8. One screen, no scroll | `fix(client): fit every screen in one viewport` plus `test(client): no-scroll matrix and fullscreen evidence` | `npm run check:no-scroll`: 60/60 PASS (5 sizes x 6 screens x with/without toggle click). Each case also fails on clipped `main`, missing footer, result panel outside viewport, or toggle overlapping seat cards/quick settings. Screenshots `fix-8-<screen>[+fs]-<w>x<h>.png`. |

Matrix screens: lobby, room-picker-closed (room just created), room-picker-open (an apostle selected in the picker), table, hand-result, gameover, at 1280x720, 1366x768, 1920x1080, 812x375, 667x375.

Nothing is hidden. Inner scroll regions beyond the plan, because the content can genuinely grow: room seat list (ability cards), the ability card inside the apostle sheet on phone landscape, and the "participants and abilities" popover on the table (opens upward over the stage). At 667x375 the picker's ability card and the hand-result score list scroll inside their panels.

Not verified: real fullscreen entry/Esc (headless keeps the viewport; only the layout after the click was checked), physical phones, iOS Safari (button is absent there by design), and the non-WebGL DOM table fallback (it scrolls inside its own container, not tuned). Verified against a locally started server with TRICKCAL_BOT_MS=0.
