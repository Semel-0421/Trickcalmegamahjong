# Cloudflare 테스트 서버 자동 배포

## 동작 방식

기존 Windows 테스트 서버를 유지하며 GitHub의 main 브랜치를 **60초마다** 확인합니다.

1. 실행 중인 게임 서버와 Cloudflare Tunnel은 그대로 유지합니다.
2. git fetch origin main으로 새 커밋을 확인합니다. 사용자 작업 폴더의 git pull, reset, checkout은 실행하지 않습니다.
3. 업데이트를 발견하면 .autodeploy/slot-a 또는 slot-b라는 **별도 Git worktree**에 체크아웃합니다.
4. 이 별도 폴더에서 python tools/check.py로 Rust/TypeScript 검사, 테스트, WASM 빌드, 프런트엔드 빌드를 완료합니다.
5. 검증에 성공한 버전만 게임 서버와 Vite 프로세스를 재시작해 반영합니다. **Cloudflare Tunnel 자체는 재시작하지 않습니다.**
6. 새 서버의 /health와 Vite 홈페이지가 정상 응답하지 않으면 이전 버전으로 되돌립니다.
7. 검증 실패 시 기존 서버는 건드리지 않습니다. 실패한 커밋은 현재 실행에서 재시도하지 않고 새 커밋이 생기거나 런처를 재시작할 때 다시 검사합니다.

**주의:** PC가 켜져 있고 자동 배포 런처가 실행 중이어야 자동 배포됩니다. 첫 업데이트에서는 별도 worktree와 의존성 빌드로 시간이 걸릴 수 있습니다.

## 최초 1회 설치

게임을 실행하는 Windows PC의 프로젝트 루트에서 PowerShell을 엽니다.

기존 트레이 서버가 실행 중이면 먼저 종료합니다(작업 표시줄의 **Trickcal test server → Quit**). 아직 커밋하지 않은 작업이 있다면 별도로 보존하고, Git 브랜치를 전환할 수 있는 상태인지 확인합니다.

~~~powershell
git status -sb
git fetch origin
git switch main
git pull --ff-only origin main
~~~

최초 동기화 후 기존 방식으로 트레이 런처를 실행합니다.

~~~powershell
powershell -ExecutionPolicy Bypass -File tools/dev-tunnel-tray.ps1
~~~

또는 tools/dev-tunnel-tray.cmd를 실행합니다. 이후에는 main에 새 커밋이 올라올 때 자동으로 검사하고 반영하므로 **매번 수동으로 git pull을 실행할 필요가 없습니다**.

### 상시 가동 (Windows 로그인 자동 시작)

테스트 PC에 한 번만 설치하면, 로그인할 때마다 트레이·관리 데몬·플레이 스택이 올라갑니다. 프로세스 크래시 시 데몬이 keep-alive로 재시작합니다(연속 실패 상한 있음).

**반드시 저장소 루트**에서 실행합니다(`C:\Windows\System32` 등에서 상대 경로로 실행하면 스크립트를 못 찾습니다).

~~~powershell
cd <이 PC의 Trickcalmegamahjong 폴더>
git fetch origin
git switch main
git pull --ff-only origin main
powershell -ExecutionPolicy Bypass -File .\tools\install-always-on.ps1
~~~

해제(같은 폴더에서):

~~~powershell
powershell -ExecutionPolicy Bypass -File .\tools\uninstall-always-on.ps1
~~~

설치 스크립트가 하는 일: release `admin-daemon` 빌드, `%LOCALAPPDATA%\trickcal-admin\auto-start` 마커, 로그인 시 기동(예약 작업 `TrickcalPlayServer`, 권한 거부 시 현재 사용자 시작 프로그램 바로가기), 지금 트레이 기동.

Rust, Node.js 24, npm, Python 3.10+, 프로젝트에 맞는 wasm-bindgen, cloudflared가 PC에 설치되어 있어야 합니다. Git이 비공개 저장소 origin에 접근 가능한 상태여야 합니다.

## 버전 및 로그 확인

- 트레이 메뉴 **Copy URL**: 현재 공개 주소 복사
- https://현재-공개-주소/deploy-version.json : 마지막으로 자동 배포에 성공한 main 커밋의 전체 SHA 확인 (최초 배포 전에는 없을 수 있음)
- .superpowers/sdd/12_dev-tunnel/logs/auto-deploy.log : 업데이트 감지, 성공, 오류
- .superpowers/sdd/12_dev-tunnel/logs/deploy-check.log : 빌드와 테스트 출력
- .superpowers/sdd/12_dev-tunnel/logs/server.err.log : Rust 서버 오류
- .superpowers/sdd/12_dev-tunnel/logs/client.err.log : Vite 오류
- .superpowers/sdd/12_dev-tunnel/logs/tunnel.err.log : Cloudflare 연결 및 URL

git rev-parse origin/main에서 보이는 SHA와 공개 주소의 deploy-version.json에 있는 commit 값이 같으면 자동 배포 버전이 GitHub 최신 커밋과 일치합니다.

## 한계 및 보안

- 공개 주소는 Tailscale이 로그인된 PC에서 **Funnel** `https://<PC이름>.<tailnet>.ts.net` 입니다. 서버를 끄고 다시 켜도 이 주소는 같습니다. 트레이의 "접속 링크 복사"가 그 주소입니다.
- Tailscale이 없거나 `TRICKCAL_TUNNEL_MODE=quick`이면 Cloudflare Quick Tunnel을 쓰며, 그때는 터널 프로세스가 완전히 다시 뜨면 주소가 바뀝니다.
- PC가 꺼지거나 Windows에서 로그아웃되면 공개 서비스가 중지됩니다. `tools/install-always-on.ps1`은 **로그인 후** 자동 기동·크래시 재시작만 담당합니다. PC 전원/클라우드 상시 호스팅은 D4 결정 후입니다.
- 온라인 대국 중 새 버전으로 전환되면 WebSocket 연결과 현재 대국이 끊길 수 있습니다. 공개 서비스로 운영하기 전에는 대국이 없을 때만 전환하는 기능 또는 유지보수 시간을 추가하는 것이 좋습니다.
- 로컬 비공개 리소스(client/assets-private/)는 GitHub에 없고 별도 배포 폴더에도 복사되지 않습니다. Tunnel은 기존대로 해당 리소스 공개를 막습니다.
- .autodeploy는 Git에서 제외됩니다. 해당 폴더는 자동 배포 전용이므로 임의로 파일을 수정하거나 삭제하지 마세요.
- 공개 사이트의 deploy-version.json에는 배포된 커밋 SHA만 노출됩니다. GitHub 접근 자격 증명은 사이트에 제공하지 않습니다.

## 알파 테스터 전체 에셋 (2026-11-24 결정)

사용자 결정(비공개 알파 한정, 라이선스 위험은 사용자가 감수): 터널로 접속하는 알파 테스터에게도 리믹스 BGM과 비공개 타일 아틀라스를 포함한 전체 개발 버전을 제공합니다. 해당 파일은 gitignore 대상이라 배포 worktree에는 없으므로, 런처가 `TRICKCAL_PRIVATE_CLIENT_DIR`을 메인 체크아웃의 client 폴더로 설정합니다. `/assets-private/`, `/dev-assets/` 원본 경로는 계속 404로 막고 `/tiles/private-atlas.png`, `/dev-bgm/...` 두 경로로만 제공합니다. 운영 빌드(`npm run build`)에는 두 파일이 포함되지 않습니다.
