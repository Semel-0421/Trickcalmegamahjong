# 계획 28 — 플레이어 앱 자체 업데이트

수정 범위: `player-app/`, `docs/`. 계획 23(관리자 앱 자체 업데이트)의 설치 방식을 따른다.

## 목표
새 플레이어 앱이 GitHub 릴리스에 올라오면 앱이 알려 주고, 앱 안에서 내려받아 설치한다. 게임 화면(웹)은 서버에서 바로 갱신되므로 대상은 APK 껍데기뿐이다.

## 흐름
```
GitHub 릴리스에 trickcal-player-<버전>.apk 첨부 (기존 릴리스 절차)
  → 앱 시작 시 https://api.github.com/repos/Semel-0421/Trickcalmegamahjong/releases?per_page=10 조회 (latest는 사전 릴리스를 빼므로 목록에서 초안이 아닌 첫 플레이어 APK 릴리스)
  → 첨부 파일 중 trickcal-player-*.apk 찾기, 릴리스 버전이 설치 버전보다 높으면
  → "새 버전 X" 대화상자 (업데이트 / 나중에)
  → 다운로드 → SHA-256 확인(asset의 digest) → 안드로이드 설치 확인 창
```

## 주요 결정
- **출처:** 공개 저장소의 GitHub Releases. 서버·데몬 변경 없음. 토큰 없음.
- **버전 비교:** 태그 `vMAJOR.MINOR.PATCH[-접미사]`의 숫자 세 개를 `BuildConfig.VERSION_NAME`과 비교. 접미사는 무시. 파싱 실패 시 업데이트 안내 안 함.
- **검증:** asset의 `digest`(`sha256:...`) 와 내려받은 파일 해시가 다르거나 digest가 없으면 설치하지 않는다.
- **설치:** FileProvider + `ACTION_VIEW` 설치 화면, `REQUEST_INSTALL_PACKAGES` 권한. 처음 한 번 "이 출처 허용" 필요.
- **확인 시점:** 앱을 열 때 하루 최대 1회(SharedPreferences), 실패는 조용히 무시. 대국 화면을 막지 않는다.
- **debug 빌드:** 업데이트 확인 안 함(에뮬레이터 테스트 방해 방지).
- **서명 주의:** 업데이트가 되려면 새 APK가 기존과 **같은 키**로 서명되고 `versionCode`가 커야 한다. 릴리스마다 `versionCode`를 올린다.

## 작업
1. 버전 비교·릴리스 JSON 파싱 순수 함수 + 단위 테스트
2. 확인·대화상자·다운로드·해시·설치 (MainActivity 연결, Manifest, FileProvider)
3. README 안내, `assembleRelease -PgameUrl=...` 와 테스트 통과

## 완료 기준
1. 단위 테스트와 release 빌드가 통과한다.
2. 낮은 버전 앱이 최신 릴리스를 발견하면 대화상자가 뜨고, 해시가 맞을 때만 설치 화면이 열린다.
3. 네트워크 실패나 같은 버전이면 아무것도 표시하지 않는다.
