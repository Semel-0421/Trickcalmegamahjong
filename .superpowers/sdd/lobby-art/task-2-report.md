# Task 2 report — Approved lobby layout and categorized options

- Owner: Codex. Branch: `codex/lobby-art`. Parent: `36641d5`.
- Scope: lobby controls and progression entry points; lobby-only options modes wired to the existing settings and fullscreen APIs; related tests, browser probes, design and approval mockup. Removed the rejected quick-join shortcut. Bot practice remains reachable inside the public room list. No room or table layout changes.
- Verification: production client build and 483 client tests. Edge/Playwright against an isolated local server at 1440×900, 812×375 and 667×375 checked main action labels, 44 CSS px targets, page fit, options tab transitions and default focus, lobby background, matchmaking setup, bot apostle picker and public room creation. A separate browser fixture verified five authenticated toolbar icons and fullscreen entry/exit. The 667px screenshots use fixture account data. Verification services stopped.
- Pending: physical-device testing, whole-game UI checks, review, merge, push and release.
