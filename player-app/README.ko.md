# 트릭컬 메가 마작 안드로이드 테스트 앱

게임 화면은 기존 웹 클라이언트를 그대로 사용한다. 안드로이드 앱에서 같은 주소의 웹페이지와 WebSocket을 사용하므로 서버 구성과 계정 DB는 기존 게임과 공유할 수 있다. 초기 앱에서는 손님 대국을 제공한다. Google·카카오 로그인에서 앱으로 세션을 돌려주는 기능은 별도 작업이다.

## 에뮬레이터 실행

Android SDK 35와 JDK 17을 준비한다. 저장소 루트에서 테스트용 게임 서버를 빈 포트에 띄운다. 운영 서버가 사용하는 포트와 데이터 경로는 사용하지 않는다. 예를 들어 PowerShell에서 각각 다른 터미널로 실행한다.

```powershell
$env:TRICKCAL_BIND = '127.0.0.1:8899'
$env:LOCALAPPDATA = Join-Path $env:TEMP 'trickcal-android-test'
cargo run --locked --release -p server
```

```powershell
$env:TRICKCAL_WS = 'ws://127.0.0.1:8899'
Set-Location client
npm run dev -- --host 127.0.0.1 --port 5199 --strictPort
```

에뮬레이터는 앱에서 `10.0.2.2:5199`로 호스트의 테스트 웹에 접속한다. 웹 클라이언트용 WASM이 없다면 저장소 루트에서 `python tools/build_wasm.py`를 먼저 실행한다.

```powershell
Set-Location player-app
.\gradlew.bat assembleDebug
adb install -r app/build/outputs/apk/debug/app-debug.apk
adb shell am start -n dev.trickcal.player.debug/dev.trickcal.player.MainActivity
```

실제 기기나 공개 서버에 연결하는 빌드는 `-PgameUrl=https://실제-게임-주소/`를 붙인다. 지정한 배포 주소에서 웹과 WebSocket이 모두 서비스되어야 한다. 컴파일되는 공개 서버 주소에는 계정이나 비밀 값을 넣지 않는다. Play 스토어 배포와 OAuth 앱 복귀는 이 앱에서 아직 제공하지 않는다.

## 웹 다운로드 배포 및 서명 키 관리

웹 플레이 주소로 접속한 브라우저 사용자에게 로비 우측 상단과 **설정 → 기타**에서 `trickcal-mahjong.apk`(`dev.trickcal.player`, `assembleRelease`) 다운로드를 제공한다. 이미 `player-app` 안드로이드 앱 WebView 안에서 실행 중일 때는 `TrickcalPlayerApp/<versionName> (code=<versionCode>)` User-Agent 접미사와 읽기 전용 `window.TrickcalPlayerApp` 버전 브릿지로 판별해 웹 다운로드 버튼을 숨긴다(카카오톡 등 일반 인앱 브라우저에서는 그대로 표시된다).

### 1. 릴리스 서명 키 보관 (필수 백업)

- 첫 릴리스 APK 빌드 시 `%LOCALAPPDATA%\trickcal-admin\keys\` 아래에 전용 서명 키스토어 `player-release.jks`(PKCS12, 별칭 `player`)와 비밀번호 파일 `player-keystore.pass`가 배타 잠금으로 한 번 자동 생성된다(`%LOCALAPPDATA%\trickcal-admin\secrets.env` 또는 `TRICKCAL_KEYSTORE_*` 환경변수로 덮어쓸 수 있다).
- 웹 `/download/trickcal-mahjong.apk`와 GitHub Releases 자체 업데이트용 `trickcal-player-<versionName>.apk`는 **반드시 이 동일한 키**로 서명해야 상호 덮어 설치가 가능하다.
- **`player-release.jks`와 `player-keystore.pass`를 분실하면 기존 앱 설치자가 앱을 지우고 다시 설치하기 전까지 어떤 업데이트도 설치할 수 없으므로**, 같은 폴더의 `hmac.key`·`backup.key`와 함께 1Password 등 외부 안전 저장소에 반드시 백업한다.

### 2. `admin-daemon` 자동 빌드 및 데몬 갱신 절차

- 상시 가동 관리 데몬(`tools/admin-daemon`)은 기동 직후(또는 Tailscale Funnel 주소가 늦게 연결된 직후)와 `origin/main`에 `player-app/` 변경이 배포될 때마다 백그라운드에서 릴리스 APK를 자동 빌드해 `%LOCALAPPDATA%\trickcal-admin\downloads\`(`TRICKCAL_DOWNLOAD_DIR`로 변경 가능)에 버전별 불변 파일(`trickcal-mahjong-v<versionCode>-<sha8>.apk`)과 `player-app.json` 매니페스트로 기록한다.
- 실행 중인 `admin-daemon`은 자기 자신을 자동 교체하지 않는다. `tools/admin-daemon/` 코드가 `main`에 반영되면 **일반(비-MSIX) PowerShell**에서 라이브 체크아웃 루트로 이동해 아래 명령을 1회 다시 실행해 데몬을 재빌드·재등록한다(Claude 데스크톱 앱 등 MSIX 쉘에서는 `%LOCALAPPDATA%`가 가상화되므로 실행하지 않는다).

```powershell
powershell -ExecutionPolicy Bypass -File .\tools\install-always-on.ps1
```

### 3. 수동 빌드 스크립트

관리 데몬 없이 수동으로 웹 다운로드 폴더를 채우거나 GitHub Releases 첨부 파일(`trickcal-player-<versionName>.apk`)을 함께 뽑으려면 일반(비-MSIX) PowerShell에서 아래 스크립트를 실행한다.

```powershell
# 기본 다운로드 폴더(%LOCALAPPDATA%\trickcal-admin\downloads)에 빌드 및 매니페스트 갱신
powershell -ExecutionPolicy Bypass -File .\tools\build-player-apk.ps1 -GameUrl https://usermic-5aoinhp.tail53203b.ts.net/

# GitHub Releases 업로드용 trickcal-player-<versionName>.apk 사본까지 함께 생성
python tools/build_player_apk.py --game-url https://usermic-5aoinhp.tail53203b.ts.net/ --release-copy .
```

## 앱 자체 업데이트

release 빌드는 앱을 열 때 하루 최대 한 번 GitHub 최신 릴리스(`Semel-0421/Trickcalmegamahjong`)를 조회한다. 첨부 파일 `trickcal-player-*.apk`의 태그 버전(숫자 3개)이 설치 버전보다 높으면 "새 버전" 대화상자를 띄우고, 업데이트를 누르면 내려받아 asset의 `digest`(SHA-256)와 크기를 확인한 뒤 안드로이드 설치 화면을 연다. digest가 없거나 해시가 다르면 설치하지 않는다. 처음 한 번은 "이 출처의 앱 설치 허용"이 필요하다. 네트워크 실패나 같은 버전이면 아무것도 표시하지 않으며, debug 빌드는 확인하지 않는다.

릴리스마다 `versionCode`를 올리고 기존 APK와 같은 키로 서명해야 덮어 설치된다. 서명이나 `versionCode`가 다르면 안드로이드가 설치를 거부한다.

## 확인 결과

Android 15 가상 기기에 공개 서버용 APK를 설치해 가로 화면의 첫 실행, 손님 닉네임 입력, 로비 표시를 확인했다. 별도의 로컬 서버에서는 방을 만들고 봇 3명과 대국 화면까지 진입했다. 공개 서버의 WebSocket 로비 구독 응답을 점검했다. 실기기, 앱 전환 후 재접속, 소셜 로그인은 확인 범위에 포함되지 않았다.
