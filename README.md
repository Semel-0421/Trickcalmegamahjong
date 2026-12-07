# 트릭컬 메가 마작

트릭컬 리바이브 세계관을 배경으로 한 **비상업 팬게임**입니다. 온라인 웹 리치 마작으로 개발합니다.

## 문서

| 문서 | 내용 |
|---|---|
| [00_개요](docs/design/00_개요.md) | 게임 한 줄 소개, 핵심 규칙 요약 |
| [01_대국규칙](docs/design/01_대국규칙.md) | 점수(아오텐조), 본장, 리치, 역만, 판 계산 순서, 성격 상성 |
| [02_능력시스템](docs/design/02_능력시스템.md) | SP, 발동 시점, 제한, 종족 컨셉, 엘다인 |
| [03_종족과설정](docs/design/03_종족과설정.md) | 트릭컬 종족, 성격, 엘다인 설정 요약 |
| [04_사도능력](docs/design/04_사도능력.md) | 사도 전원의 능력 (자동 생성) |
| [05_결정기록](docs/design/05_결정기록.md) | 지금까지 확정한 결정 |
| [06_미결사항](docs/design/06_미결사항.md) | 아직 정하지 않은 것 |
| [07_2차창작가이드라인](docs/design/07_2차창작가이드라인.md) | 에피드게임즈 가이드라인 요약과 이 프로젝트의 원칙 |
| [08_기술설계](docs/design/08_기술설계.md) | 서버 권위, 규칙 엔진, 능력 훅, 플레이어별 시야, 개발 순서 |
| [09_구현규칙](docs/design/09_구현규칙.md) | 엔진이 구현할 규칙 전체 (M리그 원안 + 변경) |
| [10_참고분석](docs/design/10_참고분석.md) | 다른 마작 게임의 패산 난수와 봇 분석, 봇의 능력 사용 판단 |
| [M2 시뮬레이션 보고서](docs/reports/m2-sim.ko.md) | 봇 10,000판 시뮬레이션 결과 (오류 0건), 표준 봇 대 약한 봇 |
| [마스터 계획](docs/plans/00_master-plan.ko.md) | M0~M9 개발 단계와 완료 기준 |
| [에피드 문의 초안](docs/에피드_문의_초안.md) | 공개 전에 사용자가 보낼 메일 |
| [질문지 (답변 완료)](docs/질문지_답변완료_2026-11-18.md) | 2026-11-18 답변 기록 |

## 작업 방식

- Claude Code가 기획과 검토, Codex가 구현을 맡습니다. 자세한 역할은 [AGENTS.md](AGENTS.md)에 있습니다.
- 사도 능력은 `data/abilities.csv` 한 곳에서 관리합니다. 고친 뒤 `python tools/gen_ability_doc.py`를 실행하면 04_사도능력 문서가 다시 만들어집니다.

## 개발 환경

필요한 도구:

- Rust: [rustup](https://rustup.rs)으로 설치합니다. `rust-toolchain.toml`이 버전 1.99.1과 필요한 타깃을 자동으로 맞춥니다.
- wasm-bindgen CLI (crate와 같은 버전 0.2.130): `cargo install wasm-bindgen-cli --version 0.2.130 --locked`
- Node.js 24 와 npm
- Python 3

명령:

```
python tools/check.py        # 포맷, 린트, 테스트, wasm 빌드, 클라이언트 검사와 빌드를 순서대로 실행
cd client && npm run dev     # 개발 서버 실행
```

`check.py`는 첫 실패 단계에서 멈추고 그 단계의 종료 코드로 끝납니다. 모든 단계가 통과하면 `OK`를 출력합니다.

## CI

푸시와 풀 리퀘스트마다 GitHub Actions가 Ubuntu와 Windows에서 `python tools/check.py`를 실행합니다.
실행 결과와 실패 로그는 저장소의 **Actions** 탭에서 확인할 수 있습니다.
**Check** 워크플로의 **Run workflow**에서 수동으로 실행할 수도 있습니다.

## 서버 실행

저장소 루트에서 다음 명령을 실행합니다.

```powershell
cargo run -p server --release
```

기본 주소는 `127.0.0.1:8787`입니다. 상태 확인은 `GET /health`, 게임 연결은 `ws://127.0.0.1:8787/ws`를 사용합니다. 다른 주소에 바인딩하려면 실행 전에 `TRICKCAL_BIND`를 설정합니다.

```powershell
$env:TRICKCAL_BIND = '127.0.0.1:9000'
cargo run -p server --release
```

## 브라우저에서 해보기

저장소 루트에서 처음 한 번 `python tools/check.py`를 실행해 WASM과 클라이언트 의존성을 준비합니다. 그다음 아래 명령으로 게임 서버와 Vite를 함께 실행합니다.

```powershell
python tools/dev.py
```

터미널에 표시된 Vite 주소(기본 `http://localhost:5173`)를 브라우저에서 엽니다. 첫 방문에는 비공식 팬게임 고지를 읽고 **확인**을 누릅니다.

- **다른 사람과 대국:** 닉네임을 입력하고 공개 방을 만들거나 공개 방 목록에서 **참가**를 누릅니다. 비공개 방은 공유받은 코드로 참가합니다. 각자 사도를 고르고 공명 사도의 경우 성격도 고릅니다. 방장이 **시작**을 누르면 선택이 잠기고 빈 좌석을 봇이 채웁니다.
- **봇과 대국:** 닉네임과 대국 길이를 정하고 **봇과 바로 대국**을 누릅니다. 사도를 확정하면 비공개 방에서 봇 세 명과 대국이 시작됩니다.

터미널에서 Ctrl+C를 누르면 두 서버가 함께 종료됩니다.

## 공개 배포 패면 (Public release tiles)

공개 빌드는 `client/public/tiles/atlas.png`의 헌글 래스터 패면을 사용합니다(에피드 회신 요약: `docs/design/08_에피드_회신_요약.md`). 폰트 파일은 저장소·배포 번들에 포함하지 않습니다. 재생성은 로컬 폰트가 있는 PC에서 `python tools/tiles/build_faces.py <MPLUSRounded1c-ExtraBold.ttf> --hungeul-font <로컬 Hungeul.otf 경로>`로 실행합니다. `TUNNEL=1`도 공개 래스터를 사용하며 비공개 아틀라스·폰트 경로는 차단합니다.

## 테스트 서버 열기 (비공개 베타)

PC에서 서버를 켜고 Cloudflare Quick Tunnel로 테스터에게 공유합니다. 비용은 들지 않습니다.

1. cloudflared를 설치합니다: `winget install --id Cloudflare.cloudflared`
2. `tools/dev-tunnel-tray.cmd`를 더블클릭합니다. 창은 뜨지 않고, 작업표시줄 오른쪽 아래(^ 안)에 동그라미 아이콘이 생깁니다.
3. 아이콘을 우클릭해 **서버 켜기**를 누르고, 초록색이 되면 **접속 링크 복사**로 링크를 테스터에게 보냅니다.

- 아이콘 색: 회색 꺼짐 · 주황 시작 중 · 초록 실행 중 · 빨강 오류 · 검정 관리 프로그램 시작 중
- 링크는 켤 때마다 바뀝니다. 공개된 곳에 올리지 말고 테스터에게만 보내세요.
- PC가 켜져 있어야 접속할 수 있습니다.
- 테스트 모드에서는 동시 접속 32명, 방 8개까지만 허용합니다.
- 로그는 `%LOCALAPPDATA%\trickcal-admin\logs`에 쌓입니다.

트레이 앱은 관리 프로그램(`tools/admin-daemon`, AI를 쓰지 않는 일반 프로그램)을 자동으로 띄우고, 서버 켜기·끄기는 관리 프로그램이 맡습니다.

### GitHub 자동 반영

관리 프로그램은 **라이브 폴더**(GitHub `main`을 따라가는 별도 체크아웃)를 30초마다 확인합니다. `origin/main`에 새 커밋이 올라오면 자동으로 받아서 반영합니다.

- 클라이언트 코드: 정적 번들을 다시 빌드하고 클라이언트 프로세스를 재시작해 새 화면을 반영합니다.
- 게임 서버·엔진 코드: 서버만 재시작합니다. 링크는 그대로이고, **진행 중인 대국은 끊깁니다.**
- 패키지 변경: `npm ci` 후 클라이언트를 재시작합니다.
- 플레이어 안드로이드 앱(`player-app/`) 코드: 관리 프로그램이 백그라운드에서 릴리스 서명된 APK를 빌드해 `%LOCALAPPDATA%\trickcal-admin\downloads\`(`player-app.json` + 버전별 APK)에 갱신하고, 웹 로비·설정의 **안드로이드 앱 다운로드**(`/download/trickcal-mahjong.apk`)로 즉시 제공합니다.
- 관리 프로그램(`tools/admin-daemon/`) 코드: 실행 중인 데몬은 자기 자신을 자동 교체하지 않고 최근 이벤트(`daemon-changed`)만 기록합니다. 해당 변경이 `main`에 올라가면 일반(비-MSIX) PowerShell에서 라이브 체크아웃의 `powershell -ExecutionPolicy Bypass -File .\tools\install-always-on.ps1`를 한 번 다시 실행해 데몬을 재빌드·재기동하세요.
- 라이브 폴더에 손으로 고친 내용이 있거나, 새 코드에 터널 보안 설정이 빠져 있으면 반영을 멈추고 앱의 "최근 이벤트"에 이유를 표시합니다.

라이브 폴더 설정(최초 1회):

```powershell
git worktree add --detach D:\Trickcalmegamahjong-live origin/main
Set-Content "$env:LOCALAPPDATA\trickcal-admin\live-root" "D:\Trickcalmegamahjong-live"
```

설정한 뒤 트레이 앱을 종료했다가 다시 실행하면 적용됩니다. 첫 실행 때는 `npm ci`와 wasm 빌드 때문에 몇 분 걸립니다.

서버가 안 켜질 때: 트레이 아이콘이 검정이면 관리 프로그램(cargo) 기동 중입니다. 빨강이면 풍선 알림·툴팁에 이유가 나옵니다. `%LOCALAPPDATA%\trickcal-admin\logs`의 `tray.log`, `server.log`, `client.log`, `tunnel.log`를 확인하세요. 이미 트레이가 켜져 있으면 중복 실행되지 않습니다.

## 휴대폰 리모콘 (로컬 PC에서 서버 실행)

게임 서버는 **항상 PC**에서 돌아갑니다. 공개 플레이 주소는 Tailscale Funnel의 `https://<PC이름>.<tailnet>.ts.net` 으로 고정됩니다. 휴대폰 앱은 Tailscale로 켜기/끄기/상태만 조작합니다(리모콘). 서버가 꺼져 있으면 공개 링크로는 닿을 수 없습니다.

### 한 번에 설정

PC에서 (최신 `main` pull 후):

```powershell
powershell -ExecutionPolicy Bypass -File tools/setup-phone-remote.ps1
```

스크립트가 Tailscale 로그인·(선택) 라이브 폴더·트레이 기동을 안내합니다.

### 수동 순서

1. PC·휴대폰에 [Tailscale](https://tailscale.com/download) 설치 후 **같은 계정**으로 로그인(개인 무료 플랜).
2. 휴대폰에 관리자 APK 설치(아래 빌드). "출처를 알 수 없는 앱" 허용이 필요할 수 있습니다.
3. PC에서 `tools/dev-tunnel-tray.cmd` 실행(또는 위 설정 스크립트).
4. 트레이 → **휴대폰 연결 (QR)** → 앱 **설정 → QR 스캔**.
5. 휴대폰 대시보드의 **켜기** = PC에서 게임 서버·Vite·터널 기동. **끄기** = 전부 종료.

휴대폰 앱에 "PC에 연결할 수 없습니다"가 계속 뜨는데 PC는 정상이면, 휴대폰 Tailscale 앱에서 연결을 껐다 켜세요. Tailscale 앱 안의 Ping은 되는데 다른 앱 통신이 나가지 않는 상태가 있었습니다(2026-12-01).

Tailscale을 트레이보다 늦게 켜도 관리 프로그램이 주소를 다시 잡습니다. QR 페이지를 새로고침하면 됩니다.

QR에는 접속 토큰이 들어 있으니 다른 사람에게 보여 주지 마세요. 토큰은 `%LOCALAPPDATA%\trickcal-admin\token`에 있고, 이 파일을 지우고 관리 프로그램을 다시 켜면 새 토큰이 만들어집니다(기존 휴대폰 연결은 끊김).

APK 빌드 (JDK 17과 Android SDK 35 필요):

```powershell
cd admin-app; .\gradlew.bat assembleDebug
```

결과물: `admin-app/app/build/outputs/apk/debug/app-debug.apk`

### 앱 업데이트

- 버전 번호는 `admin-app/`을 바꾼 커밋 수로 자동으로 정해집니다(손으로 올리지 않음).
- `admin-app/`이 바뀐 커밋이 `main`에 올라가면, 관리 프로그램이 자동 배포 뒤 APK를 이 PC에서 빌드합니다. 관리 프로그램을 켤 때 최신 APK가 없어도 빌드합니다. 결과는 `%LOCALAPPDATA%\trickcal-admin\apk\`에 있습니다.
- 휴대폰 앱은 열 때 새 버전을 확인하고 대시보드에 배너를 띄웁니다. **업데이트** → 안드로이드 설치 확인을 누르면 끝납니다. 처음 한 번은 "이 출처의 앱 설치 허용"을 켜야 합니다. 설정 화면의 **업데이트 확인**으로 다시 확인할 수 있습니다.
- 업데이트 기능이 처음 들어간 버전만 손으로 설치합니다. 이후로는 앱 안에서 업데이트됩니다.
- APK는 이 PC의 디버그 키로 서명됩니다. 다른 PC에서 빌드하거나 키가 바뀌면 앱을 한 번 지우고 다시 설치해야 합니다(연결도 다시 해야 함).
- 빌드 실패는 앱의 업데이트 카드와 대시보드 최근 이벤트(`app-build-error`)에 표시되고, 이전 APK를 계속 제공합니다.

## 테스트 서버 자동 배포

라이브 폴더를 설정해 두면 관리 프로그램이 GitHub `main`을 따라 받아 서버·클라이언트를 필요한 만큼만 재시작합니다. 자세한 내용은 위 **GitHub 자동 반영**과 [자동 배포 안내](docs/auto-deploy.md)를 참고하세요.

### 플레이어 안드로이드 앱(`player-app`) 웹 다운로드

- 관리 프로그램(`admin-daemon`)은 기동 시(또는 Tailscale Funnel 공개 주소가 늦게 준비된 직후)와 `origin/main`의 `player-app/` 변경 배포 시 백그라운드에서 서명된 릴리스 APK를 자동 빌드해 `%LOCALAPPDATA%\trickcal-admin\downloads\`(`TRICKCAL_DOWNLOAD_DIR`로 경로 변경 가능)에 저장합니다.
- 게임 서버는 `/download/meta.json`과 `Range` 이어받기를 지원하는 `/download/trickcal-mahjong.apk`를 제공하며, 일반 웹 브라우저(모바일·데스크톱·카카오톡 인앱 브라우저 등) 접속자에게만 로비 우측 상단과 **설정 → 기타**에 **안드로이드 앱 다운로드** 버튼 및 설치 안내 모달을 노출합니다. 이미 `player-app` 안드로이드 앱 WebView 안에서 실행 중일 때는 중복 다운로드 버튼을 숨깁니다.
- 수동으로 APK를 빌드하거나 GitHub Releases 첨부용 파일(`trickcal-player-<버전>.apk`)까지 함께 만들려면 일반(비-MSIX) PowerShell에서 아래 스크립트를 실행합니다(상세 안내: [player-app/README.ko.md](player-app/README.ko.md)).

```powershell
python tools/build_player_apk.py --game-url https://<공개-주소>/ --release-copy .
```

## 소셜 로그인과 암호화 백업 (M9)

손님 플레이(닉네임 + 방 코드)는 설정 없이 바로 동작합니다. 소셜 로그인과 암호화 백업을 켜려면 아래 순서로 준비합니다(자세한 계획은 [계획 21](docs/plans/21_m9-login.ko.md)).

1. **Google Cloud Console**: 웹 애플리케이션용 OAuth 클라이언트를 만들고, 승인된 리디렉션 URI에 `https://<공개 주소>/auth/google/callback`을 등록합니다(범위 `openid`만 사용).
2. **카카오 디벨로퍼스**: 앱을 생성하고 카카오 로그인을 켠 뒤 Redirect URI에 `https://<공개 주소>/auth/kakao/callback`을 등록합니다(회원번호만 쓰므로 동의 항목 불필요).
3. **Cloudflare R2**: 버킷 `trickcal-backup`과 해당 버킷 전용 읽기·쓰기 API 토큰을 발급합니다.
4. **비밀값 파일 작성**: `%LOCALAPPDATA%\trickcal-admin\secrets.env`에 아래 키를 채웁니다(저장소에 절대 커밋하지 않음).
   - `TRICKCAL_PUBLIC_URL`
   - `GOOGLE_CLIENT_ID`, `GOOGLE_CLIENT_SECRET`
   - `KAKAO_REST_KEY`, `KAKAO_CLIENT_SECRET`
   - `R2_ENDPOINT`, `R2_ACCESS_KEY`, `R2_SECRET_KEY`
5. **생성 키 별도 보관(필수)**: 서버/관리 데몬 첫 실행 및 첫 플레이어 APK 빌드 시 `%LOCALAPPDATA%\trickcal-admin\keys\`에 HMAC 비밀키(`hmac.key`), age 백업 암호화 키(`backup.key`), 그리고 안드로이드 플레이어 앱 서명 키(`player-release.jks`, `player-keystore.pass`)가 자동 생성됩니다. **키를 분실하면 R2 백업을 복원할 수 없고, 기존 안드로이드 앱 설치자가 앱을 삭제하지 않고는 새 버전을 덮어 설치(웹 다운로드·앱 자체 업데이트 모두)할 수 없으므로** 1Password 등 안전한 별도 저장소에 반드시 함께 백업해 두세요.
6. **백업 복원**: 서버를 멈춘 상태에서 `powershell -File tools/restore-db.ps1`로 최신(또는 지정한) 암호화 백업을 내려받아 복호화·교체할 수 있습니다.
