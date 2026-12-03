# Task 1 report — Lobby art and primary actions

- Owner: Codex. Branch: `codex/lobby-art`. Base: `4481f42`.
- Scope: lobby markup, lobby styles, three built-in WebP images, lobby regression tests, and handoff documentation. No server or table changes.
- Implementation: the lobby background selector restores the last valid browser-local choice and defaults to the plaza. The redesigned primary actions wire to public room creation, joining an open public room, and private bot practice. Open room browsing and matchmaking remain accessible.
- Verification: client build and 485 Vitest tests. Edge/Playwright ran the application against an isolated local game server and confirmed background switching and reload persistence, public room creation and quick join, and opening the bot apostle picker. At 1440×900, 812×375, and 667×375, checked that the measured controls fit the viewport and meet 44×44 CSS px, and that the document does not scroll. Confirmed the no-room notification is visible at 667×375.
- Build prerequisite: reused the locally built engine WASM files from the base checkout. They are ignored and excluded from the commit. Start a clean build with `python tools/build_wasm.py` per the repository workflow.
- Review: [Korean production and reuse notes](../../../docs/design/28_로비_배경과_버튼.md). Screenshots alongside this report capture the actual client. Verification used browser emulation and stopped its isolated services. Physical-device testing, whole-game UI checks, review, merge, push, and release are pending.
