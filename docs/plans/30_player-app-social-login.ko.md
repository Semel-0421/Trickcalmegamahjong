# 계획 30 — 플레이어 앱 소셜 로그인

- Builder: 서브에이전트(Sonnet)
- Branch: `feat/app-social-login` (main 기준)
- May touch: `server/src/auth.rs`, `server/tests/`, `server/src/download.rs`, `player-app/`, `client/src/appEnv.ts`, `client/src/ui/appDownload.ts`, `client/src/account.ts`, 관련 테스트, 이 문서
- Must not touch: 라이브 체크아웃, 예약 포트, 서명 키

## 문제
- 앱(WebView)에서 `/auth/*/start`를 누르면 "손님만 가능" 토스트만 뜬다.
- Google은 WebView 안 OAuth를 막는다(`disallowed_useragent`).
- 앱 쿠키 저장소와 브라우저 쿠키 저장소가 달라서 브라우저에서 로그인해도 앱은 손님으로 남는다.

## 흐름
```
앱 WebView에서 로그인 버튼
  → 앱이 가로채서 nonce(32바이트) 생성·보관
  → Custom Tab으로 /auth/{p}/start?app=<sha256(nonce) b64url> 열기
  → 서버: app 해시를 oauth 쿠키에 함께 저장(state.verifier.apphash)
  → 콜백 성공 시 앱 요청이면 세션 쿠키 대신 1회용 handoff 코드(60초, 1회) 발급
     → 302 trickcal://auth?code=<code>
  → 앱 딥링크 수신 → WebView에서 POST 아닌 GET /auth/app/complete?code=..&nonce=..
  → 서버: sha256(nonce)==저장된 해시이고 코드 미사용·미만료면 세션 쿠키 설정 후 / 로 302
```
- 다른 앱이 `trickcal://` 스킴을 가로채도 nonce가 없어 코드를 못 쓴다.
- handoff 코드는 메모리 맵(서버 재시작 시 사라져도 됨), 저장은 해시로.

## 편의성
- 로그인 버튼 한 번 → 계정 선택 → 자동으로 앱 복귀, 바로 로그인 상태.
- Custom Tab은 브라우저의 Google·카카오 로그인 상태를 재사용한다(재입력 없음).
- 마지막에 쓴 제공자를 기억해 로그인 버튼 위쪽에 먼저 보여 준다(`localStorage`).
- 실패·취소 시 앱으로 돌아와 짧은 토스트("로그인이 취소되었습니다") 후 손님 상태 유지.

## 정리
- `guest_only`를 `false`로, 다운로드 안내의 "손님 전용" 문구 삭제.
- `R.string.guest_login` 토스트 경로 제거.

## 작업
1. 서버: `start`의 `app` 파라미터, 콜백 분기, `/auth/app/complete`, 1회용 코드 저장소 + 테스트(정상, 재사용, 만료, nonce 불일치, app 없는 기존 흐름 불변)
2. 앱: `androidx.browser` Custom Tab, nonce 보관, `trickcal://auth` 인텐트 필터(`singleTask`), 딥링크 처리 + 단위 테스트
3. 웹: 마지막 제공자 기억, 손님 전용 문구 제거, `guest_only` false
4. 서버·클라이언트·앱 테스트 통과

## 완료 기준
1. 앱에서 Google·카카오 로그인 후 자동으로 앱에 돌아와 로그인 상태가 된다.
2. 웹 브라우저 로그인 흐름은 바뀌지 않는다.
3. nonce 없이 코드만으로는 세션을 얻을 수 없다.
