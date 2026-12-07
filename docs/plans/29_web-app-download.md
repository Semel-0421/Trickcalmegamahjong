# Plan 29 — Web-to-Android App (`player-app` APK) Download
- Builder: Codex
- Model / effort: Codex default, medium
- Branch: `feat/web-app-download`
- May touch: `player-app/`, `tools/admin-daemon/src/apk.rs`, `tools/admin-daemon/src/deploy.rs`, `tools/admin-daemon/src/main.rs`, `tools/build_player_apk.py`, `tools/build-player-apk.ps1`, `tools/test_build_player_apk.py`, `tools/check.py`, `tools/test-tunnel-config.mjs`, `server/Cargo.toml`, `server/src/config.rs`, `server/src/download.rs`, `server/src/lib.rs`, `server/tests/download.rs`, `client/vite.config.ts`, `client/src/appEnv.ts`, `client/src/appEnv.test.ts`, `client/src/ui/appDownload.ts`, `client/src/ui/appDownload.test.ts`, `client/src/ui/lobby.ts`, `client/src/ui/lobby.test.ts`, `client/src/ui/options.ts`, `client/src/ui/options.test.ts`, `client/src/styles/lobby.css`, `client/src/styles/hud.css`, `README.md`, `player-app/README.ko.md`, `.superpowers/sdd/29_web-app-download/`
- Must not touch: `engine/`, `engine-wasm/`, `bot/`, `protocol/`, `Cargo.lock`, `data/abilities.csv`, `docs/design/`, `admin-app/`, `client/src/styles/base.css`, `client/src/ui/account.test.ts`, `client/src/touchTargets.test.ts`, `client/public/tiles/`, `client/assets-private/`, `client/dev-assets/`, live checkout (`D:\Trickcalmegamahjong`), live `%LOCALAPPDATA%\trickcal-admin`, reserved ports (`8787`, `5173`, `8790`, `3001`)
- Design refs: `docs/design/05_결정기록.md` (2026-12-07), `docs/design/07_2차창작가이드라인.md`, `docs/design/08_기술설계.md`, `docs/design/28_로비_배경과_버튼.md`, `DESIGN.md`, `player-app/README.ko.md`, `docs/plans/23_admin-app-self-update.md`, `docs/plans/27_ui-deslop.ko.md`, `docs/plans/28_player-app-self-update.ko.md`

**Status:** Approved & pre-commit audited (user decisions `D1=A, D2=B, D3=A-1, D4=A, D5=A` confirmed 2026-12-07). Ready for Builder execution on `feat/web-app-download`.

---

## Goal

Allow visitors opening the public web play URL (`https://usermic-5aoinhp.tail53203b.ts.net`) in any web browser to download and install a release-signed Android `player-app` APK (`dev.trickcal.player`), built automatically in the background by `admin-daemon` whenever `player-app/` changes on `main`:

1. Present a 3-step install guide and an explicit **guest-only play scope notice** (no Google/Kakao OAuth login or account sync inside the Android app) before starting the download.
2. Hide the download UI when running inside the `player-app` Android WebView via explicit custom User-Agent + read-only `@JavascriptInterface` detection — without falsely hiding it in third-party Android WebViews (`; wv)`) such as KakaoTalk.
3. Keep all binaries and keystore secrets out of git (`AGENTS.md` 5 MB & secret rule): store release signing keys in `%LOCALAPPDATA%\trickcal-admin\keys\` and serve immutable versioned APKs + metadata from `%LOCALAPPDATA%\trickcal-admin\downloads\` (overridable via `TRICKCAL_DOWNLOAD_DIR`).
4. Preserve mobile no-scroll (`npm run check:no-scroll`), `44×44 CSS px` touch targets in both landscape and `320×658` portrait (`tools/phone-smoke/smoke.mjs`), and the 6-color UI hierarchy (`docs/plans/27_ui-deslop.ko.md`).

---

## Confirmed User Decisions (2026-12-07)

| ID | Choice | Locked Specification |
|---|---|---|
| **D1** | **A — Dedicated Release Keystore + `assembleRelease`** | Sign `release` builds (`dev.trickcal.player`, no `.debug` suffix, WebView remote debugging off, `isMinifyEnabled = false`) with `%LOCALAPPDATA%\trickcal-admin\keys\player-release.jks` (PKCS12, alias `trickcal-player`) + `player-keystore.pass` (created exclusively once via lockfile + `keytool` if absent; overridable via `TRICKCAL_SECRETS`/`secrets.env` or env vars). **Shared signing key with Plan 28 (`Updater.java`)**: any `trickcal-player-<versionName>.apk` uploaded to GitHub Releases must be signed with this exact `player-release.jks` (exported via `tools/build_player_apk.py --release-copy <dir>`) so web-installed apps upgrade cleanly via in-app GitHub Release updates. Backed up alongside `hmac.key` & `backup.key`. |
| **D2** | **B — Automatic `admin-daemon` Build (+ CLI Helper)** | `tools/admin-daemon` (`deploy.rs` + `apk.rs` + `main.rs`) builds `player-app` asynchronously after daemon boot (and when Tailscale Funnel comes online) and whenever `origin/main` changes `player-app/`, writing to `%LOCALAPPDATA%\trickcal-admin\downloads\`. One-time live daemon upgrade uses `tools/install-always-on.ps1` from a non-MSIX PowerShell. Also provide `tools/build_player_apk.py` (`.ps1`) for manual CLI builds. |
| **D3** | **A-1 — Lobby `.home-options` + Settings `기타`, All Non-App Web Browsers** | Show both a compact `44×44px` button in Lobby `.home-options` (beside the settings gear) and an `"안드로이드 앱 다운로드"` button in Settings (`기타`, placed after `설정 초기화`) across **all web browsers** outside `player-app` WebView when `/download/meta.json` reports `available: true` (Android, Desktop, and iOS — showing an Android-only APK notice on iOS). |
| **D4** | **A — Auto `versionCode` + Semver-Sorted Release `versionName`** | Compute `versionCode` from `git rev-list --count HEAD -- .` in `rootDir` (`player-app/`, currently `4` on `master`) as `maxOf(3, count + 1)` (`>= 6` from Task 1 onward; overridable via `-PappVersionCode`; `preReleaseBuild` fails on git error or shallow clone). Default `versionName` to the highest numeric `(major, minor, patch)` in `rootDir.resolve("../docs/releases")` (`v0.1.11-alpha` > `v0.1.9-alpha`, matching `ReleaseUpdate.parseVersion`), fallback `"0.1.$appVersionCode"`, overridable via `-PappVersionName`. |
| **D5** | **A — Web Download + Hide in App WebView Only** | Plan 29 covers web download + hiding web download UI inside `player-app` WebView; in-app self-update is already handled by Plan 28 (`Updater.java` / GitHub Releases) and shares the same `player-release.jks` signing key and `MAJOR.MINOR.PATCH` `versionName`. |

---

## Architecture & Exact Contracts

### 1. Race-Safe Keystore Bootstrap & Immutable Downloads (`%LOCALAPPDATA%\trickcal-admin\`)
- **Credential Precedence**:
  1. Process env vars: `TRICKCAL_KEYSTORE_PATH`, `TRICKCAL_KEYSTORE_PASSWORD`, `TRICKCAL_KEY_ALIAS` (default `"trickcal-player"`), `TRICKCAL_KEY_PASSWORD` (defaulting to `TRICKCAL_KEYSTORE_PASSWORD`).
  2. Secrets file (`TRICKCAL_SECRETS` env path if set, else `<admin_dir>/secrets.env`): `PLAYER_KEYSTORE_PATH`, `PLAYER_KEYSTORE_PASSWORD`, `PLAYER_KEY_ALIAS`, `PLAYER_KEY_PASSWORD` (defaulting to `PLAYER_KEYSTORE_PASSWORD`).
  3. Auto-managed `<admin_dir>/keys/player-release.jks` + `<admin_dir>/keys/player-keystore.pass`:
     - Acquire lockfile `<admin_dir>/keys/player-keystore.lock` before inspecting or creating files.
     - **Irreversible-loss guard**: If `player-release.jks` already exists while `player-keystore.pass` is missing or empty after stripping UTF-8 BOM (`\u{feff}`) and whitespace, **abort with an error — never regenerate `player-keystore.pass` or overwrite `player-release.jks`**.
     - Otherwise, create `player-keystore.pass` exclusively (`OpenOptions::create_new(true)` in Rust; `open(..., "x")` in Python) containing 64 lowercase hex chars (32 CSPRNG bytes), or read existing.
     - If `player-release.jks` is absent, locate `keytool` (`keytool.exe` on Windows) across `JAVA_HOME/bin`, `PATH`, and Android Studio's bundled JBR (`C:\Program Files\Android\Android Studio\jbr\bin`, `%LOCALAPPDATA%\Programs\Android Studio\jbr\bin`), unlink any stale `player-release.<pid>.jks.tmp`, run `keytool -genkeypair -noprompt -storetype PKCS12 -keyalg RSA -keysize 2048 -validity 10000 -alias trickcal-player -dname "CN=Trickcal Player, O=Unofficial Fan Work" -storepass:env TRICKCAL_KEYSTORE_PASSWORD -keypass:env TRICKCAL_KEYSTORE_PASSWORD -keystore <tmp>`, and move `<tmp>` -> `player-release.jks` **only if `player-release.jks` still does not exist**. Log a one-time `"player-app-key-created"` event reminding the operator to back up `keys/`.
  - **Security & MSIX Invariants**: Passwords flow strictly via child-process env vars (never CLI args, logs, `/status`, or `/events`). `tools/build_player_apk.py` accepts `--admin-dir` / `TRICKCAL_ADMIN_DIR` and **refuses** any path containing `\Packages\Claude_` (`AGENTS.md` MSIX rule).

- **Immutable Versioned APK Storage (`TRICKCAL_DOWNLOAD_DIR` or `<admin_dir>/downloads/`)**:
  - To avoid Windows NTFS `MoveFileExW` `ERROR_SHARING_VIOLATION (32)` / `ERROR_ACCESS_DENIED (5)` when `server.exe` is streaming an APK to a downloader (and to prevent torn `(APK bytes, ETag)` reads), each build writes an **immutable versioned file** `trickcal-mahjong-v<version_code>-<commit8>.apk` (via `.tmp` -> rename) FIRST, then writes `player-app.json.tmp` -> `player-app.json` SECOND (with a short retry loop on Windows for Defender scans):
    ```json
    {
      "apk_file": "trickcal-mahjong-v4-56e9e240.apk",
      "version_code": 4,
      "version_name": "0.1.11-alpha",
      "size_bytes": 3145728,
      "sha256": "<64-char-hex>",
      "built_at": 1796580000,
      "commit": "<40-char-git-sha-from-git-log-player-app>",
      "game_url": "https://usermic-5aoinhp.tail53203b.ts.net/",
      "min_sdk": 26,
      "guest_only": true
    }
    ```
  - **Important**: `"commit"` in **both** `PlayerBuilder` (`apk.rs`) and `tools/build_player_apk.py` MUST be `git log -1 --format=%H -- player-app` (never `git rev-parse HEAD`), so CLI-built APKs are not immediately treated as stale by `admin-daemon`.
  - Keep a separate `PlayerMeta` struct (`size_bytes`) in `apk.rs` so `admin-app`'s existing `apk::Meta` (`size`) for `:8790/app/version` remains 100% unchanged.
  - Best-effort prune older `trickcal-mahjong-v*.apk` files in `downloads/`, retaining the current `apk_file` and 1 previous version (ignoring `Err` if an old file is still held open by an active download).

### 2. `admin-daemon` Auto-Build & Static Client Refresh (`tools/admin-daemon/`)
- **`deploy.rs`**:
  - Extend `Plan` with:
    - `pub build_player_apk: bool` — `true` when `f.starts_with("player-app/")`.
    - `pub daemon_changed: bool` — `true` when `f.starts_with("tools/admin-daemon/")` (logs `"daemon-update-needed"`: `"관리 프로그램 코드가 변경되었습니다. 일반 PowerShell에서 tools/install-always-on.ps1을 다시 실행하세요"`).
  - Also set `p.restart_client = true` whenever `f.starts_with("client/")` (fixing the stale HMR assumption in `deploy.rs`, since `procs.rs` runs static `npm run serve` = `npm run build && vite preview`; update `deploy.rs` comment and `client_source_needs_nothing` unit test accordingly).
- **`apk.rs` & `main.rs`**:
  - `resolve_game_url(&admin_dir)` checks: `TRICKCAL_PUBLIC_URL` env -> `TRICKCAL_PUBLIC_URL` in `TRICKCAL_SECRETS`/`<admin_dir>/secrets.env` -> `tunnel::tailscale_status_json()` via `funnel_url_from_status_json()`, normalizing trailing `/` (`https://usermic-5aoinhp.tail53203b.ts.net/`).
  - **Non-blocking boot & late-Tailscale retry**: Never call `player_apk.is_stale()` synchronously before `TcpListener::bind("127.0.0.1:8790")`. Run staleness checks inside `spawn_blocking` off the bind path, and re-check inside `deploy::watch`'s poll loop when no valid APK exists (or `commit`/`game_url` differs) and `resolve_game_url` is now available — caching the last failed `(commit, game_url)` pair so deterministic Gradle errors do not retry-loop every 30 s, and treating `resolve_game_url == None` as non-stale if a valid APK for the current `player-app/` commit already exists on disk.

### 3. Public HTTP Endpoints (`server/src/download.rs` + `client/vite.config.ts`)
- **`client/vite.config.ts` & `tools/test-tunnel-config.mjs`**:
  - Add `"^/download(/|$)": { target: httpTarget, timeout: 120_000, proxyTimeout: 120_000 }` to `gameProxy` (preserving `Range`, `If-Range`, `Content-Range`, and `ETag` headers across `vite dev` and `vite preview`). Keep `/admin/*` unproxied, and update `tools/test-tunnel-config.mjs` to assert the exact current `allowedHosts` (`['.trycloudflare.com', '.ts.net']`) and `gameProxy` keys while still asserting `/admin` is absent.
- **`server/src/download.rs` (merged in `server/src/lib.rs`)**:
  - `Config.download_dir: PathBuf` from `TRICKCAL_DOWNLOAD_DIR` env or `secrets::admin_dir().join("downloads")`. Update stale doc comment on `server/src/lib.rs:90-91`.
  - Use `tokio` features `["fs", "io-util"]`, `futures-util = { version = "0.3", features = ["sink"] }` (moved from `[dev-dependencies]` to `[dependencies]` with `"sink"` preserved), and `axum::body::Bytes` — **zero changes to `Cargo.lock`**.
  - `GET /download/meta.json` (`200 OK`, `Cache-Control: no-store`, never 404):
    - Resolves target APK path from `player-app.json`'s `apk_file` (validated as a single filename with no `/`, `\`, or `..`), falling back to `trickcal-mahjong.apk` when `player-app.json` is absent.
    - Missing/0-byte APK -> `{ "available": false, "filename": "trickcal-mahjong.apk", "download_url": null, "version_code": null, "version_name": null, "size_bytes": null, "sha256": null, "built_at": null, "min_sdk": 26, "guest_only": true }`.
    - Present APK -> `{ "available": true, "filename": "trickcal-mahjong.apk", "download_url": "/download/trickcal-mahjong.apk", "size_bytes": <actual_file_len>, "version_code": ..., "version_name": ..., "sha256": ..., "built_at": ..., "min_sdk": 26, "guest_only": true }` (only emitting `sha256` when `meta.size_bytes == actual_file_len`; null-safe fallback when `player-app.json` is absent).
  - `GET /download/trickcal-mahjong.apk` (`HEAD` supported automatically by Axum `get`):
    - Guarded by a `tokio::sync::Semaphore` (`4` concurrent streams; returns `503 Service Unavailable` with `Retry-After: 5` when saturated so residential uplink saturation cannot starve active WebSocket mahjong turns).
    - Opens the resolved APK file handle once, reads `file.metadata().await` on **that open handle** for exact length, and streams in 64 KiB chunks.
    - Supports single-range HTTP `Range: bytes=start-[end]` (honoring `If-Range` against quoted `ETag: "<sha256>"`), returning `206 Partial Content` + `Content-Range: bytes start-end/total` (or `416 Range Not Satisfiable` with `Content-Range: bytes */total` on invalid range), plus `Accept-Ranges: bytes`, `Content-Type: application/vnd.android.package-archive`, `Content-Disposition: attachment; filename="trickcal-mahjong.apk"`, `Content-Length`, `Cache-Control: no-cache`, `X-Content-Type-Options: nosniff`, and quoted `ETag: "<sha256>"` (when `sha256` matches file size).
    - Missing file -> `404 Not Found`.

### 4. WebView Security & Client UI (`player-app/` + `client/`)
- **`player-app/.../MainActivity.java`**:
  1. Append `" TrickcalPlayerApp/" + BuildConfig.VERSION_NAME + " (code=" + BuildConfig.VERSION_CODE + ")"` to `web.getSettings().getUserAgentString()`.
  2. Add `public static final class PlayerBridge` with `public` `@JavascriptInterface` methods `getVersionName()` and `getVersionCode()` (include an explicit warning comment that `addJavascriptInterface` is exposed to all frames/origins and privileged methods must never be added without `WebViewCompat.addWebMessageListener` origin pinning).
  3. In `shouldOverrideUrlLoading`, intercept `sameOrigin(game, uri)` paths starting with `"/download/"` (`return true;`) so a cached/manual link inside `WebView` never aborts the main frame into `showConnectionError()`.
- **`client/src/appEnv.ts`**:
  - `isPlayerAppWebView()`: `true` **only** when `window.TrickcalPlayerApp` exists OR `navigator.userAgent` matches `/\bTrickcalPlayerApp\//` (never generic `; wv)`).
  - `isIosBrowser()`: detects iPhone/iPad/iPod and iPadOS (`Macintosh` + `maxTouchPoints > 1`).
  - `fetchDownloadMeta()`: calls `fetch("/download/meta.json", { credentials: "same-origin", signal: AbortSignal.timeout(4000) })` inside `try { ... } catch { return null }` (**`credentials: "same-origin"` is mandatory** so `client/src/ui/account.test.ts:21` continues passing without touching `account.test.ts`), caches the in-flight/resolved result per session, and exports `resetDownloadMetaCache()` for test teardown.
  - `DownloadMeta` types `version_name: string | null`, `version_code: number | null`, `size_bytes: number` (rendering `"수동 배포"` if `version_name` is `null`).
- **UI Placement, Responsive Layout & Exact Korean Copy (`appDownload.ts`, `lobby.ts`, `options.ts`, `lobby.css`, `hud.css`)**:
  - Rendered **only** when `!isPlayerAppWebView()` and `meta?.available === true` (guarding `if (!screen.isConnected) return;` on async resolution):
    1. **Lobby `.home-options`**: compact `44×44px` secondary button `[data-open-app-download]` (`aria-label="안드로이드 앱 다운로드"`, `title="안드로이드 앱 다운로드"`, `<svg viewBox="0 0 24 24">` icon) placed before `[data-open-options]`.
       - Style `.home-options > button` in `lobby.css` with `width: 44px; height: 44px; padding: 0; border-radius: .75rem; border: 1.5px solid var(--bronze); background: var(--paper); color: var(--ink); --btn-edge: var(--bronze);` and `.lobby .home-options { flex-wrap: nowrap; }`.
       - Desktop/landscape: `.lobby .home-top:has([data-open-app-download]) { padding-right: 6.25rem; }`.
       - Portrait phones (`@media (max-width: 560px)`, including Galaxy S9+ `320×658` tested by `smoke.mjs` `P1.1`/`A4`): override `.lobby .home-options` to `position: static; margin-left: auto;` (with `.lobby .home-top { padding-right: 0; }`) so `.home-options` never overlaps `width: 100%` `.home-profile` or `#nickname`!
    2. **Settings (`options.ts` `기타` section)**: append `"안드로이드 앱 다운로드"` (`class="opt-action"`, `data-open-app-download`, `min-height: 44px`) **after `reset`, `confirm`, and `status` (immediately before `privacy` `"개인정보 처리 안내"`)** so `options.test.ts:190` (`control(".opt-action:not(.opt-danger)")` -> `설정 초기화`) never collides. Do not use `.opt-help` for critical copy inside `options.ts` (hidden in `.lobby-options-dialog`).
  - **Guide Modal (`<dialog class="panel app-download-dialog">`, appended directly to `document.body`)**:
    - Stops `cancel`/`Escape` propagation so opening from inside `options-dialog` closes only the guide modal and returns focus to the opener.
    - Because `base.css` (`Must not touch`) scopes `.btn-primary` and `--font-display` to `button`, explicitly style `a.btn-primary.app-download-button` in `hud.css`/`lobby.css` with `display: inline-flex; align-items: center; justify-content: center; min-height: 44px; min-width: 5.5rem; padding: .62rem 1.05rem; border: 2px solid var(--gold-deep); border-radius: var(--r-sm); background: var(--gold); color: var(--ink); box-shadow: 0 3px 0 var(--gold-deep); font-family: var(--font-display); font-weight: 400; text-decoration: none;` (zero off-palette colors; never duplicate `hud.css:160`'s `button:not(.hand-tile), summary, select` selector prefix tested by `client/src/touchTargets.test.ts:9`).
    - **Exact Korean UI Strings (identical across EN & KO)**:
      - Dialog title: `"안드로이드 앱 다운로드"`
      - Meta line: `"버전 ${meta.version_name ?? "수동 배포"} · ${formatBytesMb(meta.size_bytes)} · Android 8.0 이상"`
      - Guest-only box: `"안내: 현재 안드로이드 앱은 손님 대국 전용입니다. Google·카카오 소셜 로그인 및 랭크·재화·상점·전적 연동은 웹 브라우저에서 이용해 주세요."`
      - Logged-in extra line (when `getAccount() !== null`): `"지금 웹에서 로그인한 계정 기록은 앱으로 이어지지 않습니다."`
      - iOS notice (when `isIosBrowser()`): `"안드로이드 기기 전용 APK 파일입니다."`
      - 3-step install list:
        1. `"아래 'APK 다운로드' 버튼을 눌러 trickcal-mahjong.apk 파일을 받습니다."`
        2. `"다운로드 알림 또는 파일 앱에서 APK를 엽니다. ('출처를 알 수 없는 앱 설치 허용' 안내가 나오면 허용해 주세요.)"`
        3. `"설치 후 앱을 실행하면 바로 손님 대국을 플레이할 수 있습니다."`
      - In-app browser tip: `"카카오톡 등 인앱 브라우저에서 다운로드가 시작되지 않으면 Chrome 등 기본 브라우저로 열어 주세요."`
      - Buttons: `"APK 다운로드"` (`data-apk-download`, `href="/download/trickcal-mahjong.apk"`, `download="trickcal-mahjong.apk"`) and `"닫기"` (`data-app-download-close`).

---

## Tasks (One Commit Each, Path-Scoped, With Per-Task Report)

Every task `N` (`1..5`) commits its own `.superpowers/sdd/29_web-app-download/task-N-report.md` alongside its code paths (`git commit -- <paths>`, never `git add -A`).

### Task 1 — `player-app` Release Signing, Semver/Commit Versioning & WebView Guards
- **Files**: `player-app/app/build.gradle.kts`, `player-app/app/src/main/java/dev/trickcal/player/MainActivity.java`, `player-app/.gitignore`, `.superpowers/sdd/29_web-app-download/task-1-report.md`
- **Work**:
  - Implement `gitVersionCode()` in `rootDir` (`maxOf(3, count + 1)`, `-PappVersionCode` override; `preReleaseBuild` fails on git failure or shallow clone) and semver-tuple `defaultVersionName()` from `rootDir.resolve("../docs/releases")` (`-PappVersionName` override).
  - Configure `signingConfigs.create("release")` from `TRICKCAL_KEYSTORE_*` / Gradle properties / gitignored `keystore.properties`, attach to `buildTypes.release` (`isMinifyEnabled = false`) when credentials are present (keeping `./gradlew assembleDebug` working with zero env vars), and fail `preReleaseBuild` if signing inputs or `-PgameUrl` are missing.
  - Add `keystore.properties`, `*.jks`, `*.keystore`, `*.p12`, `*.apk`, `*.pass` to `player-app/.gitignore`.
  - Add `TrickcalPlayerApp/<versionName> (code=<versionCode>)` UA suffix, `public` `PlayerBridge` `@JavascriptInterface`, and `sameOrigin` `/download/*` main-frame interception in `MainActivity.java`.
- **Acceptance**: Generate a temporary PKCS12 keystore in OS temp dir, run `gradlew :app:testDebugUnitTest :app:assembleDebug :app:assembleRelease -PgameUrl=https://usermic-5aoinhp.tail53203b.ts.net/` (passing temp keystore via `TRICKCAL_KEYSTORE_*` env vars), verify `ReleaseUpdateTest` passes and `app/build/outputs/apk/release/app-release.apk` and `output-metadata.json` (`versionCode >= 6`, `versionName == "0.1.11-alpha"`), then delete the temp keystore.

### Task 2 — `admin-daemon` Background Player APK Builder, Static Client Refresh & CLI Script
- **Files**: `tools/admin-daemon/src/deploy.rs`, `tools/admin-daemon/src/apk.rs`, `tools/admin-daemon/src/main.rs`, `tools/build_player_apk.py`, `tools/build-player-apk.ps1`, `tools/test_build_player_apk.py`, `tools/check.py`, `.superpowers/sdd/29_web-app-download/task-2-report.md`
- **Work**:
  - Update `deploy::plan` (`build_player_apk` on `player-app/`, `restart_client = true` on any `client/`, `daemon_changed` event on `tools/admin-daemon/`) + unit tests in `deploy.rs`.
  - Implement `PlayerMeta` + `PlayerBuilder` in `tools/admin-daemon/src/apk.rs` (locked exclusive keystore bootstrap with irreversible-loss guard, `TRICKCAL_SECRETS`/`secrets.env` + `PLAYER_KEY_PASSWORD` support, `gameUrl` resolution, immutable `trickcal-mahjong-v<code >-<sha8>.apk` + `player-app.json` swap, old-APK pruning, secret-free errors) + unit tests.
  - Wire non-blocking post-bind startup check and late-Tailscale retry in `main.rs` / `deploy::watch`.
  - Add `tools/build_player_apk.py` + `tools/build-player-apk.ps1` (with `--game-url`, `--download-dir`, `--admin-dir`, `--release-copy` to emit `trickcal-player-<versionName>.apk` for GitHub Releases, MSIX `\Packages\Claude_` guard, and `git log -1 --format=%H -- player-app` commit stamp), unit tests in `tools/test_build_player_apk.py`, and add `tools.test_build_player_apk` to `tools/check.py`.
- **Acceptance**: `cargo test -p admin-daemon`, `python -m unittest tools.test_build_player_apk`, and `python -m unittest tools.test_check` pass with zero `Cargo.lock` changes.

### Task 3 — Server `/download/*` Streaming/Range Routes & Vite Proxy
- **Files**: `server/Cargo.toml`, `server/src/config.rs`, `server/src/download.rs`, `server/src/lib.rs`, `server/tests/download.rs`, `client/vite.config.ts`, `tools/test-tunnel-config.mjs`, `.superpowers/sdd/29_web-app-download/task-3-report.md`
- **Work**:
  - Enable `tokio` `"fs"`, `"io-util"` and move `futures-util = { version = "0.3", features = ["sink"] }` to `[dependencies]` in `server/Cargo.toml` (using `axum::body::Bytes`; zero `Cargo.lock` diff).
  - Add `Config.download_dir` (`TRICKCAL_DOWNLOAD_DIR` or `secrets::admin_dir().join("downloads")`).
  - Implement `GET /download/meta.json` and `GET /download/trickcal-mahjong.apk` (64 KiB streaming from open `File` handle, `Range`/`If-Range` `206`/`416`, `Semaphore(4)` `503` guard, quoted `ETag`) in `server/src/download.rs`, merge in `server/src/lib.rs`, and update `lib.rs:90-91` doc comment.
  - Add `"^/download(/|$)": { target: httpTarget, timeout: 120_000, proxyTimeout: 120_000 }` to `client/vite.config.ts` and update `tools/test-tunnel-config.mjs`.
  - Add `server/tests/download.rs` (using `Config { download_dir: temp_dir, ..Default::default() }`, never mutating process env): missing APK, versioned `apk_file` + manifest `200`/`HEAD`, `Range` `206` & invalid `Range` `416`, `Semaphore` `503` cap, manual `trickcal-mahjong.apk` fallback without manifest, path-traversal `apk_file` rejection, and `/admin/stats` isolation.
- **Acceptance**: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test -p server`, and `node tools/test-tunnel-config.mjs` pass.

### Task 4 — Client WebView Detection, Lobby/Settings Buttons & Install Guide Modal
- **Files**: `client/src/appEnv.ts`, `client/src/appEnv.test.ts`, `client/src/ui/appDownload.ts`, `client/src/ui/appDownload.test.ts`, `client/src/ui/lobby.ts`, `client/src/ui/lobby.test.ts`, `client/src/ui/options.ts`, `client/src/ui/options.test.ts`, `client/src/styles/lobby.css`, `client/src/styles/hud.css`, `.superpowers/sdd/29_web-app-download/task-4-report.md`
- **Work**:
  - Implement `appEnv.ts` (`credentials: "same-origin"` in `fetchDownloadMeta`, `resetDownloadMetaCache`, `isPlayerAppWebView`, `isIosBrowser`, `formatBytesMb`) + `appEnv.test.ts`.
  - Implement `openAppDownloadDialog` (`document.body` modal, Escape propagation stop, exact Korean strings, null-safe `version_name`) and CSS in `lobby.css`/`hud.css` (`.home-options > button`, `max-width: 560px` static portrait layout, `a.btn-primary.app-download-button` 6-color styling).
  - Mount `[data-open-app-download]` in `lobby.ts` (`.home-options`) and in `options.ts` (`기타`, **after `reset`/`confirm`/`status` and before `privacy`**); add tests in `appDownload.test.ts`, `lobby.test.ts`, `options.test.ts`.
- **Acceptance**: `cd client && npm run typecheck && npm test && npm run build` pass (including unmodified `client/src/ui/account.test.ts` and `client/src/touchTargets.test.ts`).

### Task 5 — Isolated E2E Verification, Rollout Docs & Final Report
- **Files**: `README.md`, `player-app/README.ko.md`, `.superpowers/sdd/29_web-app-download/task-5-report.md`
- **Work**:
  - Document in `README.md` and `player-app/README.ko.md`:
    1. Backing up `%LOCALAPPDATA%\trickcal-admin\keys\player-release.jks` & `player-keystore.pass` alongside `hmac.key` & `backup.key`.
    2. Automatic `admin-daemon` background APK builds into `%LOCALAPPDATA%\trickcal-admin\downloads\` and manual `tools/build_player_apk.py` usage.
    3. One-time rollout cutover when `tools/admin-daemon/` changes on `main`: re-running `powershell -ExecutionPolicy Bypass -File .\tools\install-always-on.ps1` from a normal (non-MSIX) PowerShell in the live checkout.
  - Run `python tools/check.py`.
  - Run fully isolated E2E verification (never touching `:8787`, `:5173`, `:8790`, `:3001`, or live `%LOCALAPPDATA%\trickcal-admin`), then stop all spawned processes:
    - Server env: `LOCALAPPDATA=<temp_admin_parent> TRICKCAL_BIND=127.0.0.1:8899 TRICKCAL_BOT_MS=0 TRICKCAL_DOWNLOAD_DIR=<temp_dl_dir>` (staged with a dummy APK + `player-app.json`).
    - Vite env/args: `TRICKCAL_WS=ws://127.0.0.1:8899 npm run dev -- --host 127.0.0.1 --port 5199 --strictPort`.
    1. `cd client && SCROLL_SCREENSHOTS=../.superpowers/sdd/29_web-app-download/scratch/scroll BASE_URL=http://127.0.0.1:5199 npm run check:no-scroll` -> 0 failures across all 5 viewports (`FS=0/1`).
    2. `node tools/phone-smoke/smoke.mjs http://127.0.0.1:5199 --out .superpowers/sdd/29_web-app-download/scratch/smoke` -> all 5 devices pass (`>= 44px` in landscape & `320×658` portrait, `A3` 0 overlap).
    3. Playwright check verifying `[data-open-app-download]` + modal + `200`/`206` `/download/trickcal-mahjong.apk` proxy response on standard browser UA, and hidden UI under `TrickcalPlayerApp/0.1.11-alpha` UA.
- **Acceptance**: All checks pass; `git status` shows zero untracked artifacts outside `.superpowers/sdd/**/scratch/`, zero `Cargo.lock` diff, and zero files > 5 MB.
