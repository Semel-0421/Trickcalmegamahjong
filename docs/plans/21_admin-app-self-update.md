# Plan 21 — Admin app self-update

Implementer: Codex. Scope: `tools/admin-daemon/`, `admin-app/`, `README.md`, `docs/`. Builds on plan 13 (admin app) and the daemon's auto-deploy (`deploy.rs`).

**Status:** implemented 2026-11-30 by Claude (user request; Codex was out of quota). Install uses an `ACTION_VIEW` intent through a FileProvider instead of a PackageInstaller session: same one-tap Android confirm, less code. The Gradle version is computed in `build.gradle.kts`, so the daemon passes no property.

## Goal
When a new admin-app build exists, the phone app offers it and installs it from inside the app. No more sending APK files by hand.

## Design
```
push to main (admin-app/ changed)
  → daemon auto-deploy pulls it
  → daemon builds the APK in the background (gradlew assembleDebug)
  → daemon serves /app/version and /app/apk (token, Tailscale only)
  → app sees a higher versionCode → banner "새 버전 0.1.N" → download → verify → Android install prompt
```

### Version numbers (no manual bumps)
- `versionCode` = number of commits touching `admin-app/` (`git rev-list --count HEAD -- admin-app`), passed to Gradle as `-PappVersionCode=N`. `versionName` = `0.1.N`.
- Fallback when the property is absent (local dev builds): read the same git count in `build.gradle.kts`; if git is unavailable, use 1.
- The new code must be greater than the installed 2 (today's count is well above 2; assert it in a test or the build).

### Signing
- Keep debug signing with this PC's `~/.android/debug.keystore`, the key that signed the installed 0.1.2. Same package + same key keeps the app data (pairing token) across updates.
- The daemon builds on the same PC, so the key always matches. If the PC or keystore changes, the user must uninstall once (README note).

### Daemon (`tools/admin-daemon`)
1. `deploy::plan`: add `build_apk: bool`, true for any path under `admin-app/`. Unit test.
2. New module `apk.rs`:
   - `build(root)`: runs `admin-app/gradlew.bat assembleDebug -PappVersionCode=N` with `ANDROID_HOME` from env or `D:\Android\android-sdk` fallback (configurable), `--no-daemon`. Runs on a blocking task; never blocks deploy or restarts. One build at a time; a request arriving mid-build is queued once.
   - On success copy `app-debug.apk` to `%LOCALAPPDATA%\trickcal-admin\apk\trickcal-admin.apk` and write `meta.json` {versionCode, versionName, size, sha256, builtAt, commit} from `output-metadata.json` plus a computed SHA-256.
   - On failure keep the previous APK and record `lastError`; log a `deploy` event "앱 빌드 실패".
   - At daemon start: if no cached APK, or its `commit` differs from the latest commit touching `admin-app/`, build once.
3. Routes (behind the token middleware, same as `/status`; never on the tunnel):
   - `GET /app/version` → meta + `{building, lastError}`; 404-free: `versionCode: null` when none built.
   - `GET /app/apk` → the file, `application/vnd.android.package-archive`, `Content-Length`, ETag = sha256.
4. Tests: plan() for `admin-app/` paths; meta parsing from a sample `output-metadata.json`; routes reject missing token.

### App (`admin-app`)
1. `buildConfig = true`; compare `BuildConfig.VERSION_CODE` with `/app/version`.
2. Check on app start and on pull-to-refresh / a "업데이트 확인" button in Settings — not in the 5 s status loop.
3. Banner on the dashboard: "새 버전 0.1.N (현재 0.1.M) — 업데이트". Settings shows current version, latest available version, build status / error.
4. Update flow:
   - Download `/app/apk` to `cacheDir/update.apk` with progress; verify size and SHA-256; on mismatch delete and show an error.
   - If `packageManager.canRequestPackageInstalls()` is false, open `ACTION_MANAGE_UNKNOWN_APP_SOURCES` for this package with a short explanation, then resume.
   - Install with `PackageInstaller` session (manifest: `REQUEST_INSTALL_PACKAGES`); handle the status broadcast (pending user action → launch the confirm intent; success; failure message).
   - Android always shows its own confirm dialog; that one tap is expected.
5. Unit tests: version compare, meta JSON parsing, SHA-256 check.

### README
"앱 업데이트" section: first install of this version is manual (0.1.2 has no updater); after that updates come from the app; uninstall-once note if the signing key changes; where build logs are.

## Tasks (one commit each)
1. Gradle: automatic versionCode/versionName + `buildConfig`.
2. Daemon: `build_apk` in plan, `apk.rs` builder + startup check, tests.
3. Daemon: `/app/version`, `/app/apk` routes + tests.
4. App: update check, banner, settings info.
5. App: download, verify, PackageInstaller install + tests.
6. README + report in `.superpowers/sdd/21_admin-app-self-update/`.

## Done when
1. `cargo test -p admin-daemon` and `gradlew testDebugUnitTest assembleDebug` pass.
2. The user installs the new APK once by hand; pairing still works.
3. A commit that changes only an `admin-app/` string is pushed to `main`; within a few minutes the daemon has built it and `/app/version` shows the higher code.
4. On the phone (mobile data, Tailscale) the banner appears; one tap on 업데이트 plus Android's confirm installs it; the app reopens on the new version and is still paired.
5. A corrupted download (wrong hash) is refused without installing.
6. `/app/*` is unreachable without the token and through the tunnel.
