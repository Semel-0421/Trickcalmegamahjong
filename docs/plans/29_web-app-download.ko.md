# 계획 29 — 웹 접속 시 안드로이드 앱(`player-app` APK) 다운로드 지원
- Builder: Codex
- Model / effort: Codex 기본, medium
- Branch: `feat/web-app-download`
- May touch: `player-app/`, `tools/admin-daemon/src/apk.rs`, `tools/admin-daemon/src/deploy.rs`, `tools/admin-daemon/src/main.rs`, `tools/build_player_apk.py`, `tools/build-player-apk.ps1`, `tools/test_build_player_apk.py`, `tools/check.py`, `tools/test-tunnel-config.mjs`, `server/Cargo.toml`, `server/src/config.rs`, `server/src/download.rs`, `server/src/lib.rs`, `server/tests/download.rs`, `client/vite.config.ts`, `client/src/appEnv.ts`, `client/src/appEnv.test.ts`, `client/src/ui/appDownload.ts`, `client/src/ui/appDownload.test.ts`, `client/src/ui/lobby.ts`, `client/src/ui/lobby.test.ts`, `client/src/ui/options.ts`, `client/src/ui/options.test.ts`, `client/src/styles/lobby.css`, `client/src/styles/hud.css`, `README.md`, `player-app/README.ko.md`, `.superpowers/sdd/29_web-app-download/`
- Must not touch: `engine/`, `engine-wasm/`, `bot/`, `protocol/`, `Cargo.lock`, `data/abilities.csv`, `docs/design/`, `admin-app/`, `client/src/styles/base.css`, `client/src/ui/account.test.ts`, `client/src/touchTargets.test.ts`, `client/public/tiles/`, `client/assets-private/`, `client/dev-assets/`, 라이브 체크아웃(`D:\Trickcalmegamahjong`), 라이브 `%LOCALAPPDATA%\trickcal-admin`, 예약 포트(`8787`, `5173`, `8790`, `3001`)
- Design refs: `docs/design/05_결정기록.md` (2026-12-07), `docs/design/07_2차창작가이드라인.md`, `docs/design/08_기술설계.md`, `docs/design/28_로비_배경과_버튼.md`, `DESIGN.md`, `player-app/README.ko.md`, `docs/plans/23_admin-app-self-update.md`, `docs/plans/27_ui-deslop.ko.md`, `docs/plans/28_player-app-self-update.ko.md`

**상태:** 설계 확정 및 커밋 전 정밀 감사 반영 완료 (2026-12-07 사용자 결정 `D1=A, D2=B, D3=A-1, D4=A, D5=A`) — `feat/web-app-download` 브랜치 구현 대기.

---

## 목표

공개 플레이 URL(`https://usermic-5aoinhp.tail53203b.ts.net`)에 웹 브라우저로 접속한 이용자가 릴리즈 서명된 안드로이드 `player-app` APK(`dev.trickcal.player`)를 내려받아 설치할 수 있게 하고, `main` 브랜치의 `player-app/`이 변경되면 `admin-daemon`이 백그라운드에서 새 APK를 자동으로 빌드·갱신하도록 구현한다.

1. 다운로드 전에 설치 방법(3단계)과 현재 **손님 대국 전용 지원 범위**(Google·카카오 소셜 로그인 및 계정 전적·랭크·상점 연동 미지원)를 명확히 고지한다.
2. 이미 `player-app` 안드로이드 앱 WebView 안에서 실행 중일 때는 명시적 식별자(커스텀 UA 토큰 + 읽기 전용 `@JavascriptInterface` 브릿지)로 판별해 다운로드 UI를 숨긴다. 단, 카카오톡 등 서드파티 인앱 브라우저(`; wv)`)는 앱으로 오인하지 않는다.
3. 5MB 초과 바이너리·비밀값 Git 커밋 금지 규칙(`AGENTS.md`)에 따라 서명 키는 `%LOCALAPPDATA%\trickcal-admin\keys\`에, 빌드된 버전별 불변 APK·메타데이터는 `%LOCALAPPDATA%\trickcal-admin\downloads\`(`TRICKCAL_DOWNLOAD_DIR` 재정의 가능)에 보관한다.
4. 모바일 노스크롤(`npm run check:no-scroll`), 가로·세로(`320×658` 포함) `44×44 CSS px` 터치 타겟(`tools/phone-smoke/smoke.mjs`), 6색 팔레트·화면당 주 버튼 1개 원칙(`docs/plans/27_ui-deslop.ko.md`)을 준수한다.

---

## 확정된 사용자 결정 사항 (2026-12-07)

| ID | 확정 선택 | 반영 사양 |
|---|---|---|
| **D1** | **A — 전용 릴리즈 키스토어 + `assembleRelease`** | `%LOCALAPPDATA%\trickcal-admin\keys\player-release.jks`(PKCS12, 별칭 `trickcal-player`)와 `player-keystore.pass`로 서명한 `assembleRelease` APK(`dev.trickcal.player`, `.debug` 접미사 없음, WebView 디버깅 비활성화, `isMinifyEnabled = false`)를 생성한다. 키가 없으면 잠금 파일 확보 후 배타 생성·`keytool`로 최초 1회 자동 생성하며, `TRICKCAL_SECRETS`/`secrets.env` 또는 환경변수로 외부 키스토어를 지정할 수 있다. **계획 28(`Updater.java`) 서명 키 일치**: GitHub Releases에 올리는 `trickcal-player-<versionName>.apk`(`tools/build_player_apk.py --release-copy <폴더>` 지원)도 반드시 동일한 `player-release.jks`로 서명해 웹 설치본이 인앱 GitHub 업데이트를 그대로 받을 수 있게 하며, `hmac.key`·`backup.key`와 함께 백업 대상에 포함한다. |
| **D2** | **B — `admin-daemon` 자동 빌드 통합 (+ 수동 스크립트 병행)** | `tools/admin-daemon`(`deploy.rs` + `apk.rs` + `main.rs`)이 기동 후 비동기 점검(및 Tailscale Funnel 늦은 연결 시 재시도)과 `origin/main`의 `player-app/` 변경 배포 시 백그라운드에서 APK를 자동 빌드해 `%LOCALAPPDATA%\trickcal-admin\downloads\`에 배치한다. 데몬 실행 파일 최초 갱신은 일반(비-MSIX) PowerShell에서 `tools/install-always-on.ps1` 1회 실행으로 반영하며, 수동 점검용 `tools/build_player_apk.py`(`.ps1`)를 함께 제공한다. |
| **D3** | **A-1 — 로비 `.home-options` + 설정 `기타`, 앱 외 전체 웹 브라우저 노출** | `player-app` WebView가 아니면서 `/download/meta.json`이 `available: true`인 **모든 웹 브라우저**(안드로이드·PC·iOS, iOS는 모달 내 안드로이드 전용 안내 표시)에서 로비 우상단 `.home-options` 컴팩트 버튼(`44×44px`)과 설정(`기타`, `설정 초기화` 뒤쪽) 항목을 함께 표시한다. |
| **D4** | **A — 자동 `versionCode` + 숫자 정렬 릴리즈 `versionName`** | `rootDir`(`player-app/`, 현재 `master` 커밋 수 `4`) 기준 `git rev-list --count HEAD -- .`로 `versionCode = maxOf(3, count + 1)`(Task 1 이후 `>= 6`, `-PappVersionCode` 재정의 가능, `preReleaseBuild`에서 git 실패·shallow clone 시 즉시 실패)을 자동 계산한다. `versionName`은 `rootDir.resolve("../docs/releases")`에서 숫자 `(major, minor, patch)` 비교로 가장 높은 버전(예: `0.1.11-alpha` > `0.1.9-alpha`, `ReleaseUpdate.parseVersion`과 호환, 없을 시 `"0.1.$appVersionCode"`, `-PappVersionName` 재정의 가능)을 사용한다. |
| **D5** | **A — 웹 다운로드 + 앱 내 버튼 숨김까지만 포함** | 계획 29는 웹 다운로드 제공 및 앱 WebView 내 중복 버튼 숨김을 담당하며, 앱 내부 자체 업데이트는 이미 병합된 계획 28(`Updater.java` / GitHub Releases)과 동일한 `player-release.jks` 서명 키·`MAJOR.MINOR.PATCH` 버전 체계를 공유한다. |

---

## 상세 아키텍처 및 데이터 계약

### 1. 경합 없는 키스토어 부트스트랩 및 불변 APK 보관 (`%LOCALAPPDATA%\trickcal-admin\`)
- **서명 자격 증명 우선순위**:
  1. 프로세스 환경변수: `TRICKCAL_KEYSTORE_PATH`, `TRICKCAL_KEYSTORE_PASSWORD`, `TRICKCAL_KEY_ALIAS`(기본 `"trickcal-player"`), `TRICKCAL_KEY_PASSWORD`(기본 `TRICKCAL_KEYSTORE_PASSWORD`).
  2. 비밀값 파일(`TRICKCAL_SECRETS` 환경변수 경로 우선, 미설정 시 `<admin_dir>/secrets.env`): `PLAYER_KEYSTORE_PATH`, `PLAYER_KEYSTORE_PASSWORD`, `PLAYER_KEY_ALIAS`, `PLAYER_KEY_PASSWORD`(기본 `PLAYER_KEYSTORE_PASSWORD`).
  3. 자동 관리 `<admin_dir>/keys/player-release.jks` + `<admin_dir>/keys/player-keystore.pass`:
     - 점검·생성 전 `<admin_dir>/keys/player-keystore.lock` 잠금 파일을 먼저 획득한다.
     - **키 손상 방지 불변식**: `player-release.jks`가 이미 존재하는데 `player-keystore.pass`가 없거나 UTF-8 BOM(`\u{feff}`)·공백 제거 후 비어 있으면 **절대 비밀번호나 `.jks`를 재생성하지 않고 즉시 오류로 중단한다**.
     - `player-keystore.pass`가 없을 때만 배타 모드(`OpenOptions::create_new(true)` / Python `"x"`)로 64자리 소문자 hex(32바이트 난수)를 생성하고, 이미 있으면 읽어서 재사용한다.
     - `player-release.jks`가 없으면 `JAVA_HOME/bin`, `PATH`, Android Studio 내장 JBR(`C:\Program Files\Android\Android Studio\jbr\bin`, `%LOCALAPPDATA%\Programs\Android Studio\jbr\bin`)에서 `keytool`(Windows는 `keytool.exe`)을 찾고, 이전 중단 잔여물 `player-release.<pid>.jks.tmp`를 먼저 삭제한 뒤 `keytool -genkeypair -noprompt -storetype PKCS12 -keyalg RSA -keysize 2048 -validity 10000 -alias trickcal-player -dname "CN=Trickcal Player, O=Unofficial Fan Work" -storepass:env TRICKCAL_KEYSTORE_PASSWORD -keypass:env TRICKCAL_KEYSTORE_PASSWORD -keystore <tmp>`를 실행해 `player-release.jks`가 아직 없을 때만 이동한다. 최초 생성 시 `"player-app-key-created"` 이벤트를 남겨 `keys/` 백업을 안내한다.
  - **보안 및 MSIX 가드**: 비밀번호는 자식 프로세스 환경변수로만 전달하며 명령줄 인자·로그·`/status`·`/events`에 노출하지 않는다. `tools/build_player_apk.py`는 `--admin-dir` / `TRICKCAL_ADMIN_DIR`을 지원하며 `\Packages\Claude_`가 포함된 가상화 경로는 즉시 거부한다(`AGENTS.md` MSIX 규칙).

- **불변 버전 파일명 기반 다운로드 보관 (`TRICKCAL_DOWNLOAD_DIR` 또는 `<admin_dir>/downloads/`)**:
  - Windows에서 `server.exe`가 APK를 스트리밍 중일 때 동일 파일 덮어쓰기(`MoveFileExW`)로 발생하는 `ERROR_SHARING_VIOLATION (32)` / `ERROR_ACCESS_DENIED (5)` 및 `(APK 바이트, ETag)` 불일치 경합을 막기 위해, 빌드마다 **불변 버전 파일명** `trickcal-mahjong-v<version_code>-<commit8>.apk`(`.tmp` → rename)를 **먼저** 기록한 뒤 `player-app.json.tmp` → `player-app.json`을 **두 번째로** 원자적 교체한다(Windows Defender 잠금 대비 짧은 재시도 포함):
    ```json
    {
      "apk_file": "trickcal-mahjong-v4-56e9e240.apk",
      "version_code": 4,
      "version_name": "0.1.11-alpha",
      "size_bytes": 3145728,
      "sha256": "<64-char-hex>",
      "built_at": 1796580000,
      "commit": "<git-log-player-app-40자리-sha>",
      "game_url": "https://usermic-5aoinhp.tail53203b.ts.net/",
      "min_sdk": 26,
      "guest_only": true
    }
    ```
  - **주의**: `PlayerBuilder`(`apk.rs`)와 `tools/build_player_apk.py` **양쪽 모두** `"commit"` 필드에 `git log -1 --format=%H -- player-app` 값을 기록해야 수동 빌드 직후 데몬이 구버전으로 오인하지 않는다.
  - `apk.rs`에서 관리자 앱용 `apk::Meta`(`size` 필드, `:8790/app/version`)는 그대로 두고, 플레이어 앱은 별도 `PlayerMeta`(`size_bytes` 필드) 구조체를 쓴다.
  - 교체 후 이전 `trickcal-mahjong-v*.apk`는 현재 버전 + 직전 1개만 남기고 최선 노력(`best-effort`, 열려 있는 파일 오류는 무시)으로 정리한다.

### 2. `admin-daemon` 자동 빌드 및 정적 클라이언트 갱신 (`tools/admin-daemon/`)
- **`deploy.rs`**:
  - `Plan` 확장:
    - `pub build_player_apk: bool`: `f.starts_with("player-app/")`일 때 `true`.
    - `pub daemon_changed: bool`: `f.starts_with("tools/admin-daemon/")`일 때 `true` (`"daemon-update-needed"` 이벤트로 `"관리 프로그램 코드가 변경되었습니다. 일반 PowerShell에서 tools/install-always-on.ps1을 다시 실행하세요"` 기록).
  - `f.starts_with("client/")`인 모든 변경에 대해 `p.restart_client = true`로 설정한다(`procs.rs`가 HMR 없는 정적 `npm run serve` = `npm run build && vite preview`로 실행 중이므로 기존 `deploy.rs` 주석 및 `client_source_needs_nothing` 테스트도 이에 맞게 갱신).
- **`apk.rs` & `main.rs`**:
  - `resolve_game_url(&admin_dir)` 순서: `TRICKCAL_PUBLIC_URL` 환경변수 → `TRICKCAL_SECRETS`/`<admin_dir>/secrets.env`의 `TRICKCAL_PUBLIC_URL` → `tunnel::tailscale_status_json()`의 `funnel_url_from_status_json()`, 끝에 `/` 정규화.
  - **논블로킹 기동 및 늦은 Tailscale 재시도**: `:8790` 바인딩 전에 `player_apk.is_stale()`를 동기로 호출하지 않고 바인딩과 분리된 `spawn_blocking` 태스크에서 실행한다. 또한 부팅 직후 Tailscale이 늦게 올라오는 경우를 위해 `deploy::watch` 루프에서도 유효 APK가 없고 `resolve_game_url`이 확보되면 빌드를 재시도하되, 직전 실패한 `(commit, game_url)` 쌍을 기억해 Gradle 오류 시 30초마다 무한 재시도하지 않게 하고, 현재 `player-app/` 커밋의 APK가 이미 디스크에 있을 때는 오프라인(`resolve_game_url == None`)을 구버전으로 취급하지 않는다.

### 3. 서버 공개 엔드포인트 및 Vite 프록시 (`server/src/download.rs`, `client/vite.config.ts`)
- **`client/vite.config.ts` & `tools/test-tunnel-config.mjs`**:
  - `gameProxy`에 `"^/download(/|$)": { target: httpTarget, timeout: 120_000, proxyTimeout: 120_000 }` 추가(`Range`, `If-Range`, `Content-Range`, `ETag` 통과 보장). `/admin/*` 비프록시 원칙을 유지하고 `tools/test-tunnel-config.mjs`를 현재 `allowedHosts`(`['.trycloudflare.com', '.ts.net']`) 및 `gameProxy` 키 목록에 맞게 갱신한다.
- **`server/src/download.rs` (`server/src/lib.rs`에 병합)**:
  - `Config.download_dir: PathBuf` (`TRICKCAL_DOWNLOAD_DIR` 또는 `secrets::admin_dir().join("downloads")`). `server/src/lib.rs:90-91`의 오래된 주석도 함께 정리한다.
  - `server/Cargo.toml`에서 `tokio` `["fs", "io-util"]`을 켜고 `futures-util = { version = "0.3", features = ["sink"] }`를 `[dev-dependencies]`에서 `[dependencies]`로 이동하며 청크 타입은 `axum::body::Bytes`를 사용한다(**`Cargo.lock` 변경 0건 보장**).
  - `GET /download/meta.json` (항상 `200 OK`, `Cache-Control: no-store`, 404 없음):
    - `player-app.json`의 `apk_file`(`/`·`\`·`..` 없는 단일 파일명만 허용)을 우선 확인하고, 메타 파일이 없으면 `trickcal-mahjong.apk`를 폴백으로 확인한다.
    - APK 미존재/0바이트 시 `available: false` 반환; 존재 시 `available: true`, `download_url: "/download/trickcal-mahjong.apk"`, 실제 파일 크기 `size_bytes`, 메타 정보(`meta.size_bytes == actual_file_len`일 때만 `sha256` 포함, 메타 파일 없을 시 null-safe 폴백)를 반환한다.
  - `GET /download/trickcal-mahjong.apk` (`HEAD` 자동 지원):
    - `tokio::sync::Semaphore`(`4`개 동시 스트림 제한, 초과 시 `503 Service Unavailable` + `Retry-After: 5`)로 가정용 업로드 대역폭 포화로 인한 대국 WebSocket 턴 타이머 지연을 방지한다.
    - 열린 `tokio::fs::File` 핸들에서 직접 `file.metadata().await`로 길이를 읽고 64KiB 단위로 스트리밍한다.
    - 모바일 다운로드 재개용 단일 구간 `Range: bytes=start-[end]`(`If-Range` 및 쌍따옴표 `ETag: "<sha256>"` 대조 포함)를 지원해 `206 Partial Content` + `Content-Range` (범위 오류 시 `416 Range Not Satisfiable`) 및 `Accept-Ranges: bytes`, `Content-Type: application/vnd.android.package-archive`, `Content-Disposition: attachment; filename="trickcal-mahjong.apk"`, `Content-Length`, `Cache-Control: no-cache`, `X-Content-Type-Options: nosniff` 헤더를 반환한다. 파일 미존재 시 `404 Not Found`.

### 4. WebView 보안 가드 및 웹 클라이언트 UI (`player-app/` + `client/`)
- **`player-app/.../MainActivity.java`**:
  1. `UserAgentString` 끝에 `" TrickcalPlayerApp/" + BuildConfig.VERSION_NAME + " (code=" + BuildConfig.VERSION_CODE + ")"` 추가.
  2. `public static final class PlayerBridge`와 `public` `@JavascriptInterface` 메서드 `getVersionName()`, `getVersionCode()` 등록(`addJavascriptInterface`는 모든 프레임/출처에 노출되므로 `WebViewCompat.addWebMessageListener` 출처 고정 없이 권한 있는 메서드를 절대 추가하지 말라는 경고 주석 명시).
  3. `shouldOverrideUrlLoading`에서 `sameOrigin(game, uri)`의 `"/download/"` 하위 경로 이동을 가로채(`return true;`) WebView 메인 프레임 다운로드 중단으로 `showConnectionError()`가 뜨지 않게 방어한다.
- **`client/src/appEnv.ts`**:
  - `isPlayerAppWebView()`: `window.TrickcalPlayerApp` 존재 **또는** `navigator.userAgent`의 `/\bTrickcalPlayerApp\//` 일치 시에만 `true`(`; wv)` 단독 매칭 금지).
  - `isIosBrowser()`: iPhone/iPad/iPod 및 iPadOS(`Macintosh` + `maxTouchPoints > 1`) 감지.
  - `fetchDownloadMeta()`: `try { return await fetch("/download/meta.json", { credentials: "same-origin", signal: AbortSignal.timeout(4000) }) ... } catch { return null }` (**`account.test.ts:21`이 모든 `fetch`의 `credentials: "same-origin"`을 강제 단언하므로 필수!**), 세션 캐시 및 테스트 초기화용 `resetDownloadMetaCache()` 제공.
  - `DownloadMeta`의 `version_name`은 `string | null`로 정의(`null`일 때 `"수동 배포"` 표시).
- **버튼 배치·반응형 레이아웃 및 확정 한국어 문구 (`appDownload.ts`, `lobby.ts`, `options.ts`, `lobby.css`, `hud.css`)**:
  - `!isPlayerAppWebView()`이고 `meta?.available === true`일 때만 노출(비동기 응답 후 `if (!screen.isConnected) return;` 가드 필수):
    1. **로비 `.home-options`**: `[data-open-options]` 왼쪽에 `44×44px` 보조 버튼 `[data-open-app-download]`(`aria-label="안드로이드 앱 다운로드"`, `title="안드로이드 앱 다운로드"`, `<svg viewBox="0 0 24 24">`) 배치.
       - `lobby.css`에서 `.home-options > button`에 `width: 44px; height: 44px; padding: 0; border-radius: .75rem; border: 1.5px solid var(--bronze); background: var(--paper); color: var(--ink); --btn-edge: var(--bronze);` 및 `.lobby .home-options { flex-wrap: nowrap; }` 적용.
       - 데스크톱·가로 화면: `.lobby .home-top:has([data-open-app-download]) { padding-right: 6.25rem; }`.
       - 세로 폰(`@media (max-width: 560px)`, `smoke.mjs` `P1.1`/`A4`가 검사하는 Galaxy S9+ `320×658` 포함): `.lobby .home-options`를 `position: static; margin-left: auto;`(`.lobby .home-top { padding-right: 0; }`)로 전환해 `width: 100%`인 `.home-profile`·`#nickname`과 절대 겹치지 않게 한다.
    2. **설정 창(`options.ts` `기타` 섹션)**: `"안드로이드 앱 다운로드"`(`class="opt-action"`, `data-open-app-download`, `min-height: 44px`)를 **`reset`·`confirm`·`status` 뒤, `privacy`("개인정보 처리 안내") 바로 앞**에 추가해 `options.test.ts:190`(`control(".opt-action:not(.opt-danger)")` → `설정 초기화`)과 충돌하지 않게 한다. (`.lobby-options-dialog`에서는 `.opt-help`가 숨겨지므로 핵심 문구에 `.opt-help` 미사용.)
  - **설치 안내 모달 (`<dialog class="panel app-download-dialog">`, `document.body`에 직접 추가)**:
    - `cancel`/`Escape` 이벤트 전파를 막아 `options-dialog` 위에서 열렸을 때 안내 모달만 닫히고 트리거 버튼으로 포커스가 복귀되게 한다.
    - `base.css`(`Must not touch`)의 `.btn-primary`·`--font-display`가 `button`에만 걸려 있으므로 `a.btn-primary.app-download-button`에 `display: inline-flex; align-items: center; justify-content: center; min-height: 44px; min-width: 5.5rem; padding: .62rem 1.05rem; border: 2px solid var(--gold-deep); border-radius: var(--r-sm); background: var(--gold); color: var(--ink); box-shadow: 0 3px 0 var(--gold-deep); font-family: var(--font-display); font-weight: 400; text-decoration: none;`을 명시한다(`hud.css:160`의 `button:not(.hand-tile), summary, select` 선택자 접두사는 `client/src/touchTargets.test.ts:9`이 `lastIndexOf`로 검사하므로 중복 작성 금지).
    - **확정 한국어 문구 (영문·국문 플랜 동일)**:
      - 제목: `"안드로이드 앱 다운로드"`
      - 메타 줄: `"버전 ${meta.version_name ?? "수동 배포"} · ${formatBytesMb(meta.size_bytes)} · Android 8.0 이상"`
      - 손님 전용 안내 상자: `"안내: 현재 안드로이드 앱은 손님 대국 전용입니다. Google·카카오 소셜 로그인 및 랭크·재화·상점·전적 연동은 웹 브라우저에서 이용해 주세요."`
      - 웹 로그인 상태 추가 줄(`getAccount() !== null`): `"지금 웹에서 로그인한 계정 기록은 앱으로 이어지지 않습니다."`
      - iOS 안내(`isIosBrowser()`): `"안드로이드 기기 전용 APK 파일입니다."`
      - 3단계 설치 목록:
        1. `"아래 'APK 다운로드' 버튼을 눌러 trickcal-mahjong.apk 파일을 받습니다."`
        2. `"다운로드 알림 또는 파일 앱에서 APK를 엽니다. ('출처를 알 수 없는 앱 설치 허용' 안내가 나오면 허용해 주세요.)"`
        3. `"설치 후 앱을 실행하면 바로 손님 대국을 플레이할 수 있습니다."`
      - 인앱 브라우저 팁: `"카카오톡 등 인앱 브라우저에서 다운로드가 시작되지 않으면 Chrome 등 기본 브라우저로 열어 주세요."`
      - 버튼: `"APK 다운로드"`(`data-apk-download`, `href="/download/trickcal-mahjong.apk"`, `download="trickcal-mahjong.apk"`) 및 `"닫기"`(`data-app-download-close`).

---

## 작업 목록 (작업별 경로 지정 1커밋 + 보고서 동시 커밋)

모든 작업 `N`(`1..5`)은 코드 변경 경로와 함께 `.superpowers/sdd/29_web-app-download/task-N-report.md`를 같은 커밋에 포함한다(`git commit -- <paths>`, `git add -A` 금지).

### Task 1 — `player-app` 릴리즈 서명, 자동 버전 및 WebView 가드 추가
- **대상 파일**: `player-app/app/build.gradle.kts`, `player-app/app/src/main/java/dev/trickcal/player/MainActivity.java`, `player-app/.gitignore`, `.superpowers/sdd/29_web-app-download/task-1-report.md`
- **내용**:
  - `rootDir` 기준 `gitVersionCode()`(`maxOf(3, count + 1)`, `-PappVersionCode` 지원, `preReleaseBuild`에서 git 실패·shallow clone 시 즉시 실패) 및 `rootDir.resolve("../docs/releases")` 숫자 버전 비교 `defaultVersionName()`(`-PappVersionName` 지원) 구현.
  - `TRICKCAL_KEYSTORE_*`·Gradle 프로퍼티·gitignored `keystore.properties` 기반 `release` 서명 설정 연결(자격 증명 미제공 시에도 `./gradlew assembleDebug`는 정상 동작 유지, `isMinifyEnabled = false`, `preReleaseBuild`에서 서명 값·`-PgameUrl` 검증).
  - `player-app/.gitignore`에 `keystore.properties`, `*.jks`, `*.keystore`, `*.p12`, `*.apk`, `*.pass` 추가.
  - `MainActivity.java`에 `TrickcalPlayerApp/...` UA 접미사, `public` `PlayerBridge` `@JavascriptInterface`, `sameOrigin` `/download/*` 메인 프레임 차단 가드 추가.
- **통과 기준**: OS 임시 폴더에 테스트용 PKCS12 키스토어를 만들어 `TRICKCAL_KEYSTORE_*` 환경변수로 주입한 뒤 `gradlew :app:testDebugUnitTest :app:assembleDebug :app:assembleRelease -PgameUrl=https://usermic-5aoinhp.tail53203b.ts.net/` 실행 성공, `ReleaseUpdateTest` 통과 및 `app/build/outputs/apk/release/app-release.apk`·`output-metadata.json`(`versionCode >= 6`, `versionName == "0.1.11-alpha"`) 확인 후 임시 키스토어 삭제.

### Task 2 — `admin-daemon` 플레이어 APK 자동 빌더, 정적 클라이언트 재시작 및 수동 빌드 스크립트
- **대상 파일**: `tools/admin-daemon/src/deploy.rs`, `tools/admin-daemon/src/apk.rs`, `tools/admin-daemon/src/main.rs`, `tools/build_player_apk.py`, `tools/build-player-apk.ps1`, `tools/test_build_player_apk.py`, `tools/check.py`, `.superpowers/sdd/29_web-app-download/task-2-report.md`
- **내용**:
  - `deploy::plan` 확장(`player-app/` → `build_player_apk`, `client/` → `restart_client = true`, `tools/admin-daemon/` → `daemon_changed` 알림 이벤트) 및 `deploy.rs` 단위 테스트 갱신.
  - `tools/admin-daemon/src/apk.rs`에 `PlayerMeta` + `PlayerBuilder` 구현(잠금·배타 키스토어 부트스트랩 및 손상 방지 가드, `TRICKCAL_SECRETS`/`secrets.env` + `PLAYER_KEY_PASSWORD` 지원, 불변 버전 APK + `player-app.json` 원자적 교체, 이전 APK 정리, 비밀값 비노출 오류 처리) 및 단위 테스트 작성.
  - `main.rs` 바인딩 이후 비동기 `is_stale()` 점검 및 `deploy::watch` 늦은 Tailscale 연결 재시도 연동.
  - 동일 규약을 따르는 `tools/build_player_apk.py` + `tools/build-player-apk.ps1`(`--game-url`, `--download-dir`, `--admin-dir`, GitHub Releases 첨부용 `trickcal-player-<versionName>.apk` 복사 옵션 `--release-copy`, MSIX `\Packages\Claude_` 거부 가드, `git log -1 --format=%H -- player-app` 기록), `tools/test_build_player_apk.py` 작성 및 `tools/check.py`에 `tools.test_build_player_apk` 추가.
- **통과 기준**: `cargo test -p admin-daemon`, `python -m unittest tools.test_build_player_apk`, `python -m unittest tools.test_check` 통과(`Cargo.lock` 변경 0건).

### Task 3 — 서버 `/download/*` 스트리밍·Range 서빙 및 Vite 프록시 연결
- **대상 파일**: `server/Cargo.toml`, `server/src/config.rs`, `server/src/download.rs`, `server/src/lib.rs`, `server/tests/download.rs`, `client/vite.config.ts`, `tools/test-tunnel-config.mjs`, `.superpowers/sdd/29_web-app-download/task-3-report.md`
- **내용**:
  - `server/Cargo.toml`에서 `tokio` `"fs"`, `"io-util"` 활성화 및 `futures-util = { version = "0.3", features = ["sink"] }`를 `[dependencies]`로 이동(`axum::body::Bytes` 사용, `Cargo.lock` 무변경).
  - `Config.download_dir` 추가 및 `server/src/download.rs`에 `GET /download/meta.json`, `GET /download/trickcal-mahjong.apk`(열린 파일 핸들 기준 64KiB 스트리밍, `Range`/`If-Range` `206`/`416`, `Semaphore(4)` `503` 제한, 쌍따옴표 `ETag`) 구현 후 `lib.rs` 병합 및 `lib.rs:90-91` 주석 정리.
  - `client/vite.config.ts`에 `"^/download(/|$)": { target: httpTarget, timeout: 120_000, proxyTimeout: 120_000 }` 추가 및 `tools/test-tunnel-config.mjs` 갱신.
  - `server/tests/download.rs` 통합 테스트 작성(전역 환경변수 변경 없이 `Config { download_dir: temp_dir, ..Default::default() }` 사용: APK 미존재, `apk_file`+매니페스트 `200`/`HEAD`, `Range` `206`·범위 초과 `416`, `Semaphore` `503` 상한, 매니페스트 없는 `trickcal-mahjong.apk` 폴백, 경로 탐색 `apk_file` 거부, `/admin/stats` 분리).
- **통과 기준**: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test -p server`, `node tools/test-tunnel-config.mjs` 통과.

### Task 4 — 웹 클라이언트 판별, 로비·설정 버튼 및 설치 안내 모달
- **대상 파일**: `client/src/appEnv.ts`, `client/src/appEnv.test.ts`, `client/src/ui/appDownload.ts`, `client/src/ui/appDownload.test.ts`, `client/src/ui/lobby.ts`, `client/src/ui/lobby.test.ts`, `client/src/ui/options.ts`, `client/src/ui/options.test.ts`, `client/src/styles/lobby.css`, `client/src/styles/hud.css`, `.superpowers/sdd/29_web-app-download/task-4-report.md`
- **내용**:
  - `appEnv.ts` 구현(`fetchDownloadMeta`의 `credentials: "same-origin"` 필수, `resetDownloadMetaCache`, `isPlayerAppWebView`, `isIosBrowser`, `formatBytesMb`) 및 `appEnv.test.ts` 작성.
  - `openAppDownloadDialog`(`document.body` 마운트, `Escape` 전파 차단, 확정 한국어 문구, null-safe `version_name`) 및 `lobby.css`/`hud.css` 스타일(`.home-options > button`, `max-width: 560px` 세로 폰 겹침 방지 배치, `a.btn-primary.app-download-button` 6색 스타일) 작성.
  - `lobby.ts`(`.home-options`) 및 `options.ts`(`기타`, **`reset`·`confirm`·`status` 뒤, `privacy` 앞**)에 조건부 버튼 연결, `appDownload.test.ts`·`lobby.test.ts`·`options.test.ts` 테스트 추가.
- **통과 기준**: `cd client && npm run typecheck && npm test && npm run build` 통과(미수정 `client/src/ui/account.test.ts` 및 `client/src/touchTargets.test.ts` 무회귀 포함).

### Task 5 — 격리 E2E 스모크 검증, 운영 전환 문서화 및 최종 보고서
- **대상 파일**: `README.md`, `player-app/README.ko.md`, `.superpowers/sdd/29_web-app-download/task-5-report.md`
- **내용**:
  - `README.md` 및 `player-app/README.ko.md` 문서화:
    1. `%LOCALAPPDATA%\trickcal-admin\keys\player-release.jks`·`player-keystore.pass` 백업 안내(`hmac.key`·`backup.key`와 동일).
    2. `admin-daemon` 백그라운드 자동 빌드(`%LOCALAPPDATA%\trickcal-admin\downloads\`) 및 수동 `tools/build_player_apk.py` 사용법.
    3. `tools/admin-daemon/` 변경이 `main`에 릴리즈된 직후 일반(비-MSIX) PowerShell에서 `powershell -ExecutionPolicy Bypass -File .\tools\install-always-on.ps1`을 1회 재실행하는 운영 전환 절차.
  - `python tools/check.py` 전체 통과.
  - 라이브 포트(`8787`, `5173`, `8790`, `3001`) 및 라이브 `%LOCALAPPDATA%\trickcal-admin`과 완전히 격리된 환경에서 검증 후 프로세스 정리:
    - 서버 환경변수: `LOCALAPPDATA=<임시_폴더> TRICKCAL_BIND=127.0.0.1:8899 TRICKCAL_BOT_MS=0 TRICKCAL_DOWNLOAD_DIR=<임시_dl_폴더>`(더미 APK + `player-app.json` 배치).
    - Vite 실행: `TRICKCAL_WS=ws://127.0.0.1:8899 npm run dev -- --host 127.0.0.1 --port 5199 --strictPort`.
    1. `cd client && SCROLL_SCREENSHOTS=../.superpowers/sdd/29_web-app-download/scratch/scroll BASE_URL=http://127.0.0.1:5199 npm run check:no-scroll` (5개 해상도 × `FS=0/1` 실패 0건).
    2. `node tools/phone-smoke/smoke.mjs http://127.0.0.1:5199 --out .superpowers/sdd/29_web-app-download/scratch/smoke` (5개 기기 가로·`320×658` 세로 전부 `>= 44px`, 로비 `A3` 겹침 0건).
    3. Playwright로 일반 브라우저 UA에서 버튼·모달 노출 및 `/download/trickcal-mahjong.apk` 프록시 `200`/`206` 응답 확인, `TrickcalPlayerApp/0.1.11-alpha` UA에서 버튼 미노출 확인.
- **통과 기준**: 모든 검증 통과, `.superpowers/sdd/**/scratch/` 외 추적되지 않은 산출물 0건, `Cargo.lock` 변경 0건, 5MB 초과 파일 0건.
