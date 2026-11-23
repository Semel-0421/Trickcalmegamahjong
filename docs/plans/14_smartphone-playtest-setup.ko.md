# 스마트폰 플레이 테스트 준비 안내서

상태: 안내서 (2026-11-23). 계획은 `docs/plans/14_smartphone-playtest.ko.md`를 봅니다. 이 문서는 방법 2(안드로이드 USB), 방법 3(같은 와이파이), 방법 4(안드로이드 에뮬레이터)를 Windows 10 PowerShell로 따라 하는 순서입니다.

## 공통 준비

- 모든 명령은 프로젝트 폴더(`D:\Trickcalmegamahjong`)에서 실행합니다.
- 서버는 항상 `127.0.0.1`에만 열립니다. 바꾸지 않습니다.
- 폰 테스트도 `TUNNEL=1`로 띄웁니다. 개인 패 그림(`assets-private`)이 빠진 상태로 테스트하게 됩니다.
- 명령 창을 두 개 씁니다. 창 1은 서버, 창 2는 클라이언트입니다.

### 창 1: 서버 켜기

```powershell
cd D:\Trickcalmegamahjong
cargo run -p server
```

서버가 `8787`에서 대기할 때까지 둡니다. 끄지 마십시오.

## 1. 안드로이드 USB 연결 (방법 2)

목적: 실제 안드로이드 폰에서 PC의 개발 서버를 엽니다. 폰은 PC의 `localhost:5173`을 그대로 씁니다. 와이파이가 필요 없습니다.

### 1-1. adb 설치 (처음 한 번)

```powershell
winget install Google.PlatformTools
```

설치 뒤 새 PowerShell 창을 여십시오. `adb`가 잡히는지 봅니다.

```powershell
adb version
```

### 1-2. 폰 설정 (처음 한 번)

1. 설정 > 휴대전화 정보 > 소프트웨어 정보에서 **빌드 번호**를 일곱 번 누릅니다.
2. 설정 > 개발자 옵션 > **USB 디버깅**을 켭니다.
3. USB 케이블로 PC에 연결합니다. 폰에 "USB 디버깅을 허용하시겠습니까?" 창이 뜨면 **허용**을 누릅니다. "이 컴퓨터에서 항상 허용"을 체크하면 다음부터 묻지 않습니다.

### 1-3. 연결 확인

```powershell
adb devices
```

목록에 기기 번호와 `device`가 보여야 합니다. `unauthorized`라면 폰 화면에서 허용을 다시 누르십시오. 아무것도 안 보이면 케이블을 바꾸거나 다른 USB 포트를 씁니다. 충전 전용 케이블은 안 됩니다.

### 1-4. 클라이언트 켜기 (창 2)

```powershell
cd D:\Trickcalmegamahjong\client
$env:TUNNEL = '1'
npx vite --strictPort
```

`--host`는 붙이지 않습니다. 이 방법은 PC 안에서만 연결하면 됩니다.

### 1-5. 포트 연결

창 3에서 실행합니다.

```powershell
adb reverse tcp:5173 tcp:5173
adb reverse --list
```

`--list`에 `tcp:5173 tcp:5173`이 보이면 됩니다.

### 1-6. 폰에서 열기

1. 폰의 **크롬**을 엽니다.
2. 주소창에 `http://localhost:5173`을 입력합니다.
3. 게임 화면이 뜨는지 봅니다.

### 1-7. PC에서 폰 콘솔 보기

1. PC의 크롬을 엽니다. 주소창에 `chrome://inspect`를 입력합니다.
2. **Discover USB devices**를 켭니다.
3. 목록에 폰의 크롬 탭이 보이면 **inspect**를 누릅니다.
4. 콘솔 오류와 성능 기록(Performance 탭)을 여기서 봅니다.

### 1-8. 정리 (테스트 뒤)

```powershell
adb reverse --remove-all
```

USB 케이블을 뽑기 전에 실행합니다. 창 1, 창 2의 서버와 클라이언트는 `Ctrl+C`로 끕니다.

## 2. 같은 와이파이 (방법 3)

목적: 아이폰이나 다른 안드로이드 폰이 PC의 주소로 접속합니다. 여러 폰이 같은 방에 들어갈 때 씁니다.

> **경고**
> - **공공 와이파이(카페, 호텔, 학교 손님망 등)에서는 하지 마십시오.** 같은 망의 다른 사람이 PC의 게임 서버에 닿을 수 있습니다.
> - 서버는 계속 `127.0.0.1`에만 엽니다. 방화벽 규칙은 **5173 포트 하나**만 엽니다.
> - 테스트가 끝나면 방화벽 규칙을 지웁니다(아래 2-6).

### 2-1. 클라이언트 켜기 (창 2)

```powershell
cd D:\Trickcalmegamahjong\client
$env:TUNNEL = '1'
npx vite --host --strictPort
```

`--host`로 같은 망에서 접속할 수 있게 합니다. `TUNNEL=1`이므로 개인 그림은 나가지 않습니다.

터미널에 `Network: http://192.168.x.x:5173` 같은 줄이 나오는지 봅니다.

### 2-2. PC의 내부 IP 찾기

```powershell
Get-NetIPAddress -AddressFamily IPv4 |
    Where-Object { $_.IPAddress -notlike '127.*' -and $_.IPAddress -notlike '169.254.*' } |
    Select-Object IPAddress, InterfaceAlias
```

`192.168.x.x` 또는 `10.x.x.x` 같은 주소를 고릅니다. 이 주소를 `<PC IP>`로 씁니다. 가상 어댑터(`vEthernet`, `WSL`, `Hyper-V` 이름이 붙은 것)가 아니라 실제 와이파이 또는 이더넷 어댑터의 주소를 고르십시오.

### 2-3. 네트워크 종류 확인

```powershell
Get-NetConnectionProfile
```

`NetworkCategory`가 `Private`여야 합니다. `Public`이면 방화벽 규칙을 만들지 마십시오. 설정 > 네트워크 및 인터넷 > Wi-Fi > 연결된 네트워크 속성에서 **개인 네트워크**로 바꿀 수 있습니다. 공공 네트워크라면 이 방법을 쓰지 않습니다.

### 2-4. 방화벽 규칙 추가 (관리자 PowerShell)

PowerShell을 **관리자 권한**으로 여십시오. 다음을 실행합니다.

```powershell
New-NetFirewallRule -DisplayName 'Trickcal phone test 5173' -Direction Inbound -Protocol TCP -LocalPort 5173 -Action Allow -Profile Private -RemoteAddress LocalSubnet
```

- `-Profile Private`: 개인 네트워크에서만 허용합니다.
- `-RemoteAddress LocalSubnet`: 같은 대역(같은 공유기 아래)의 기기만 허용합니다.

### 2-5. 폰에서 열기

1. 폰이 PC와 **같은 와이파이**에 연결돼 있는지 확인합니다.
2. 아이폰은 사파리, 안드로이드는 크롬을 엽니다.
3. 주소창에 `http://<PC IP>:5173`을 입력합니다. 예: `http://192.168.0.12:5173`
4. 게임 화면이 뜨는지 봅니다.

멀티플레이 테스트는 폰 두 대와 PC 한 대를 같은 방에 넣습니다.

### 2-6. 정리 (테스트 뒤, 관리자 PowerShell)

```powershell
Remove-NetFirewallRule -DisplayName 'Trickcal phone test 5173'
```

확인:

```powershell
Get-NetFirewallRule -DisplayName 'Trickcal phone test 5173' -ErrorAction SilentlyContinue
```

아무것도 나오지 않으면 삭제된 것입니다. 창 2의 `Ctrl+C`로 클라이언트를 끕니다.

### 2-7. 한 번에 켜기 (선택)

`tools/phone-lan.ps1`이 서버와 클라이언트를 `TUNNEL=1`로 함께 켜고, 폰에 넣을 주소를 출력합니다. 방화벽 규칙은 만들지 않습니다. 2-4는 직접 해야 합니다.

```powershell
cd D:\Trickcalmegamahjong
powershell -ExecutionPolicy Bypass -File tools\phone-lan.ps1
```

공공 네트워크로 잡히면 스크립트가 멈추고 이유를 씁니다. 끝낼 때는 `Ctrl+C`를 누릅니다. 로그는 `.superpowers\sdd\14_phone\logs\`에 남습니다.

## 3. 안드로이드 에뮬레이터 (방법 4)

목적: 실기기가 없을 때 안드로이드 크롬을 흉내 냅니다. 성능은 실기기와 다릅니다.

### 3-1. Android Studio 설치 (처음 한 번)

1. Android Studio를 설치합니다(공식 사이트 또는 `winget install Google.AndroidStudio`).
2. 처음 실행할 때 기본 설정으로 SDK를 받습니다.
3. More Actions > **Virtual Device Manager**를 엽니다.
4. **Create Device**에서 Pixel 7 같은 기기를 고르고, 시스템 이미지(API 34 이상)를 받아 만듭니다.

### 3-2. 클라이언트 켜기 (창 2)

```powershell
cd D:\Trickcalmegamahjong\client
$env:TUNNEL = '1'
npx vite --strictPort
```

### 3-3. 에뮬레이터 열기

1. Virtual Device Manager에서 에뮬레이터를 **Play**(▶)로 켭니다.
2. 에뮬레이터 안의 **크롬**을 엽니다.
3. 주소창에 `http://10.0.2.2:5173`을 입력합니다.

`10.0.2.2`는 에뮬레이터에서 PC의 `localhost`를 뜻합니다. 폰용 `adb reverse`는 필요 없습니다.

## 4. 문제 해결

| 증상 | 확인할 것 |
|---|---|
| 흰 화면, 아무것도 안 뜸 | 창 2에 `Local: http://localhost:5173`이 나왔는지 봅니다. 나오지 않으면 5173 포트를 다른 프로그램이 쓰는 것입니다. `Get-NetTCPConnection -LocalPort 5173`으로 확인합니다. `--strictPort`라서 자동으로 다른 포트를 쓰지 않습니다. 방법 2는 `adb reverse --list`를, 방법 3은 방화벽 규칙과 IP를 다시 봅니다. |
| 연결은 되는데 대국 연결이 안 됨 (`/ws`) | 서버(창 1)가 켜져 있는지 봅니다. `Get-NetTCPConnection -LocalPort 8787`로 8787이 열려 있어야 합니다. 서버를 끄고 켰다면 클라이언트도 한 번 다시 켭니다. vite는 `/ws`를 `ws://127.0.0.1:8787`로 넘깁니다. 주소를 바꿨다면 `TRICKCAL_WS` 환경변수를 확인합니다. |
| 아이폰에서 소리가 안 남 | 사파리의 소리 잠금 때문에 **화면을 한 번 터치한 뒤**에 효과음이 납니다. 첫 터치 전에는 정상입니다. 무음 스위치가 켜져 있는지도 봅니다. |
| 세로로 들면 화면이 안 맞음 | 대국 화면은 가로 전용입니다. "가로로 돌려 주세요" 안내가 뜨면 정상입니다. 폰을 가로로 돌리면 바로 복귀합니다. 화면 회전이 잠겨 있으면 빠른 설정에서 회전 잠금을 끕니다. |
| 폰에서만 소스가 안 바뀜 | 브라우저 캐시 문제일 수 있습니다. 안드로이드는 크롬 메뉴 > 설정 > 사이트 설정에서 이 주소 데이터를 지우고, 아이폰은 설정 > 사파리 > 기록 및 웹사이트 데이터 지우기를 씁니다. |
| 방법 3에서 폰이 접속을 못 함 | 방화벽 규칙(2-4), 네트워크 종류(Private), 같은 와이파이인지, 공유기의 "기기 간 통신 차단(AP 격리)" 옵션이 꺼져 있는지 확인합니다. |

## 정리 체크리스트

- [ ] 창 1(서버), 창 2(클라이언트) `Ctrl+C`로 끔
- [ ] `adb reverse --remove-all` 실행 (방법 2)
- [ ] `Remove-NetFirewallRule -DisplayName 'Trickcal phone test 5173'` 실행 (방법 3)
- [ ] 외부 공개 주소(터널) 없음 확인: `cloudflared`를 켜지 않았는지 확인
