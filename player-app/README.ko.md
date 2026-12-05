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

실제 기기나 공개 서버에 연결하는 테스트 빌드는 `-PgameUrl=https://실제-게임-주소/`를 붙인다. 지정한 배포 주소에서 웹과 WebSocket이 모두 서비스되어야 한다. 컴파일되는 공개 서버 주소에는 계정이나 비밀 값을 넣지 않는다. 스토어용 서명과 OAuth 복귀는 이 테스트 앱에서 아직 제공하지 않는다.

## 확인 결과

Android 15 가상 기기에 공개 서버용 APK를 설치해 가로 화면의 첫 실행, 손님 닉네임 입력, 로비 표시를 확인했다. 별도의 로컬 서버에서는 방을 만들고 봇 3명과 대국 화면까지 진입했다. 공개 서버의 WebSocket 로비 구독 응답을 점검했다. 실기기, 앱 전환 후 재접속, 소셜 로그인은 확인 범위에 포함되지 않았다.
