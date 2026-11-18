# Task 6 — full browser game

## Run

- Before implementation, `python tools/dev.py` failed because the launcher did not exist. After implementation it launched the Rust server and Vite together.
- The test used real Microsoft Edge 157.0.4341.60 in headless mode with Playwright driving the visible DOM at `http://localhost:5173`. Both the Vite page and the Rust health endpoint returned HTTP 200. The browser played one human seat in a Tonpuu room with three bots, clicking offered tile/action controls and advancing each result.
- The first trial completed in 15.062 seconds and displayed both a win and a draw. It had one console error. A second diagnostic trial identified the missing resource as `/favicon.ico`. The page now declares its own generated tile icon.

## Successful trial

| Check | Observed |
| --- | --- |
| Lobby | `트릭컬 판타지 마작 대전`, nickname, `반장전`/`동풍전`, room creation/join controls |
| Room | Test nickname marked `방장`, room code and copy button, three empty seats, `시작` |
| Table | `동1국`, `본장 0 · 공탁 0 · 남은 패 65`, four scores and the `5초 + 20초` display. The three empty seats became `봇`. At 1280×720 the document width was 1280 and the footer was visible. |
| Reload | Reloaded after a discard. The session still held seat 0, the table returned at `동1국`, and the lobby was absent after reconnect completed. |
| Phone viewport | At 375×812, the document width was 375px, the hand client width was 362px, the hand scroll width was 410px, and actual horizontal hand scrolling reached 48px. The board and fan notice were visible. [Phone screenshot](task-6-phone.png) |
| Win overlay | Both ron and tsumo occurred. One ron displayed `4판 40부 · 획득 3,010,300점`, winning tiles, indicators, yaku, and per-seat score changes. |
| Draw overlay | No draw in the clean trial. The first trial displayed `유국`, two bot tenpai hands, and per-seat deltas of −1,500,000, −1,500,000, +1,500,000, and +1,500,000. |
| Game over | `게임 종료`, ranked scores, placement points and uma, seed, and `패산 검증: 모든 국 일치`. The test seat finished second with 25,995,800. `로비로` returned to the lobby and removed the session from storage. |
| Time and errors | 13.722 seconds from initial navigation to game over, excluding service startup. 61 action clicks, four hand outcomes, zero browser console errors or page exceptions, and no failed HTTP responses observed. |
| Shutdown | Sent the Windows console interrupt to the launcher. It exited with code 0 and both listener ports closed. |

The phone check used a resized browser viewport. Physical touch input and browser engines other than Edge were outside this run.

`python tools/check.py` printed `OK` immediately before the task commit. All 40 client tests passed.
