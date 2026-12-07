# Task 4 Report — Client WebView Detection, Lobby/Settings Buttons & Install Guide Modal

## Summary
- Added `client/src/appEnv.ts`:
  - `isPlayerAppWebView()` matching ONLY `window.TrickcalPlayerApp` or `/\bTrickcalPlayerApp\//` in `navigator.userAgent` (never generic Android `; wv)`, so KakaoTalk / Discord / Instagram in-app browsers still see the download UI).
  - `isIosBrowser()` (iPhone/iPad/iPod + desktop-UA iPadOS `maxTouchPoints > 1`) and `formatBytesMb()`.
  - `fetchDownloadMeta()` with `credentials: "same-origin"`, `AbortSignal.timeout(4000)`, in-flight deduplication, 200-JSON session caching, null-safe normalization, and `resetDownloadMetaCache()`.
- Added `client/src/ui/appDownload.ts`:
  - `appDownloadIconButton(meta)` (`44x44` compact `[data-open-app-download]` button for `.home-options`) and `appDownloadMenuButton(meta)` (`class="opt-action"` `[data-open-app-download]` button for Settings `기타`).
  - `openAppDownloadDialog(meta, opener)` and `closeAppDownloadDialog()` mounted directly on `document.body` (`<dialog class="panel app-download-dialog">`), stopping `cancel`/`Escape`/`Tab` propagation so closing from inside `options-dialog` leaves `options-dialog` open and restores focus to the opener, rendering the exact Korean strings from Plan 29 (including `version_name ?? "수동 배포"`, logged-in account continuity notice, iOS notice, 3 install steps, and in-app browser tip).
- Updated `client/src/ui/lobby.ts` to prepend `[data-open-app-download]` before `[data-open-options]` in `.home-options` when `!isPlayerAppWebView()` and `meta?.available === true` (guarding `screen.isConnected`).
- Updated `client/src/ui/options.ts` to insert `[data-open-app-download]` in `기타` immediately before `privacy` (`개인정보 처리 안내`, after `reset`, `confirm`, and `status`) when `!isPlayerAppWebView()` and `meta?.available === true`.
- Updated `client/src/styles/lobby.css` (`.home-options` `flex-wrap: nowrap`, `.home-options > button` `44x44px`, `.home-top:has([data-open-app-download]) { padding-right: 6.25rem }`, and `@media (max-width: 560px)` `position: static; margin-left: auto; padding-right: 0`) and `client/src/styles/hud.css` (`.app-download-dialog` and `a.btn-primary.app-download-button` using the 6-color palette tokens without touching `base.css` or `touchTargets.test.ts`).
- Added unit tests in `client/src/appEnv.test.ts` (5 tests), `client/src/ui/appDownload.test.ts` (3 tests), `client/src/ui/lobby.test.ts` (+1 test), and `client/src/ui/options.test.ts` (+1 test).

## Files Changed
- `client/src/appEnv.ts`
- `client/src/appEnv.test.ts`
- `client/src/ui/appDownload.ts`
- `client/src/ui/appDownload.test.ts`
- `client/src/ui/lobby.ts`
- `client/src/ui/lobby.test.ts`
- `client/src/ui/options.ts`
- `client/src/ui/options.test.ts`
- `client/src/styles/lobby.css`
- `client/src/styles/hud.css`
- `.superpowers/sdd/29_web-app-download/task-4-report.md`

## Verification
- `npm run typecheck`: passed (0 errors).
- `npx vitest run src/appEnv.test.ts src/ui/appDownload.test.ts src/ui/options.test.ts src/ui/lobby.test.ts src/ui/account.test.ts src/touchTargets.test.ts`: 6 files, 61 tests passed (including unmodified `account.test.ts` and `touchTargets.test.ts`).
  - Note: Across the full 52-file client suite, 51/52 files (491/492 tests) pass; the single failure in untouched `src/lines.test.ts` (`그윈 home: expected null to be truthy`) is pre-existing on `origin/master` (`1a80832`).
- `npm run build`: passed.
