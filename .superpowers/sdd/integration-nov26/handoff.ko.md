# 2026-11-26 통합 인계

브랜치 `integration-nov26`. 로컬 커밋만 했다. master 병합, 푸시, 배포는 하지 않았다.

인계 전 HEAD는 `7e83548` (`style(client): brighten table and ivory surfaces`). 중단된 세션의 미커밋 수정 7개는 내용 그대로 아래 세 커밋에 넣었다.

| 커밋 | 경로 |
|---|---|
| `3ad06a9` | `client/src/table-sidebar.css`, `.superpowers/sdd/hud-sidebar/check.mjs`, `open-568x320.png`, `open-667x375.png` |
| `547971d` | `tools/check_epid_assets.py`, `tools/test_check_epid_assets.py` |
| `6cffbc5` | `docs/plans/15_ui-tooling.ko.md` |

추적되지 않은 `.serena/`는 로컬 도구 설정이라 커밋하지 않았다.

## 검사

장시간 검사(`python tools/check.py`, `check:no-scroll`, phone-smoke)는 다시 실행하지 않았다. 아래는 기존 로그와, 이번 세션에서 돌린 짧은 검사다.

### `python tools/check.py` — 이후 수정 이전

- 로그: `.superpowers/sdd/integration-nov26/scratch/check.log` (gitignore)
- 터미널 `757050`: exit 0, 약 179초. 시작 2026-11-26 05:06:35Z, 종료 05:09:34Z
- 13단계 클라이언트 빌드까지 진행하고 마지막 줄은 `OK`
- 그 시점의 에피드 단위 테스트는 **5개** OK. 클라이언트 Vitest는 34파일 318테스트 통과. jsdom canvas 경고와 private atlas 런타임 해석, Vite 청크 크기 경고가 로그에 있다
- 이 OK는 `7e83548`까지의 통합 코드 기준이다. 그 다음의 사이드바 CSS, HUD 검사 스크립트, 공개 트리 확장자 금지, 도구 문서 한 줄은 이 로그에 없다

### 이번 세션에서 실행

`547971d`의 새 테스트 2개를 확인했다.

- `python -m unittest tools.test_check_epid_assets` → 7 tests, OK
- `python tools/check_epid_assets.py` → `OK: 21 fan portraits, 21 fan poses, 0 ripped icons under client/public`

전체 `tools/check.py`는 다시 돌리지 않았다.

### HUD 사이드바 (568×320, 667×375)

검사 대상 뷰포트는 이 두 크기뿐이다 (`.superpowers/sdd/hud-sidebar/check.mjs`).

- `scratch/hud-check-after2.log`: `568x320 ok`, `667x375 ok`. problems 배열은 비어 있다
- `scratch/hud-check-final.log`: 같은 두 줄. 터미널 `757054` EXIT 0 (약 49초, 종료 05:24:43Z)
- 높이 520px 이하 가로 화면에서는 가운데 점수·오른쪽 패산 남은 수와 겹치지 않게, 위 자리 닉네임은 초상 **오른쪽**, 오른쪽 자리 닉네임은 초상 **위**에 둔다. 아래 자리 닉네임은 초상 아래다. 공간 때문에 위·오른쪽 이름을 초상 아래에 두지 않은 상태다
- 이번 세션에서 브라우저 HUD 검사는 다시 실행하지 않았다

### phone-smoke — 실패

터미널 `757053`, exit 1, 약 2초 (05:13:51Z–05:13:53Z).

`tools/phone-smoke/smoke.mjs`가 `playwright` 패키지를 찾지 못했다 (`ERR_MODULE_NOT_FOUND`). 기기 화면까지 가지 못했다. **기기 통과 수는 없다.** 5기기 통과로 적지 말 것.

Codex의 단축 재시도는 시간 때문에 중단되었다는 인계를 받았다. 이 세션은 재시도하지 않았다. `scratch/independent-phone/` 캡처가 있어도 phone-smoke 통과 기록이 아니다.

### no-scroll — 미완료

터미널 `757052`. 명령은 `client`에서 `BASE_URL=http://127.0.0.1:15231`, 스크린샷은 `scratch/no-scroll`. 시작 05:13:51Z. 이 문서를 쓸 때도 **status: running** 이었고, 같은 검사를 새로 시작하지 않았다.

스크립트 크기: 1280×720, 1366×768, 1920×1080, 812×375, 667×375. 일반 화면 다음 전체화면. 각 크기에서 게임종료를 기다리는 상한은 테이블 진입 후 240초(`WAIT_MS * 2`)다.

기록에 찍힌 결과:

- 일반 5크기: 로비, 방(피커 닫힘/열림), 대국, 국결과(`hand-result`)는 `scrollH`와 `innerH`가 같고 PASS. 다섯 크기 모두 `gameover`는 `not reached` FAIL
- 전체화면 1280, 1366, 1920, 812: 같은 패턴(국결과 PASS, `gameover+fs` `not reached` FAIL)
- 전체화면 667×375: 로비, 방(피커 닫힘/열림), 대국, 국결과 PASS까지 로그에 있다. `gameover+fs` 줄은 이 스냅샷에 없다

게임종료 미도달이 남아 있으므로 no-scroll 전체 통과가 아니다. 프로세스가 아직 살아 있으면 667 전체화면의 게임종료 대기이거나, 그 실패 줄을 찍는 중이다. 두 번째 no-scroll을 띄우지 말 것.

## AI BGM (별도)

워크트리 `epid-p17-bgm` (`C:/Users/Administrator/orca/workspaces/Trickcalmegamahjong/epid-p17-bgm`), 커밋 `c57188b` (`Publish the seven prompt-based AI remixes under the size cap.`). 커밋 본문은 에피드 편곡 허락이 미해결이라고 적혀 있다.

허용 범위, 청취, 인게임 크레딧은 끝나지 않았다. 이번 통합 커밋에 넣지 않았다. `docs/plans/15_ui-tooling.ko.md`는 원작 그림·폰트·음원 규칙을 `docs/design/08_에피드_회신_요약.md`로 가리키고, 편곡 BGM의 허용 범위·청취·인게임 크레딧이 아직 확정되지 않았다고 적는다. 공개 트리에서는 `.otf` `.ttf` `.flac`을 거부한다. 리믹스 ogg와 크레딧 문구는 이 검사가 결정하지 않는다.

## 다음에 할 일

1. `757052`가 아직 돌고 있으면 그 프로세스만 끝내거나 멈추고, no-scroll을 새로 길게 돌리지 않는다. 이미 찍힌 `gameover` / `gameover+fs` `not reached`는 실패로 남긴다. 스냅샷 이후 667 전체화면이 더 진행돼도, 게임종료에 도달하기 전에는 완료로 적지 않는다.
2. phone-smoke는 `playwright`를 `tools/phone-smoke/smoke.mjs`에서 불러오지 못한 실패로 남긴다. 기기 통과로 바꾸지 않는다.
3. BGM은 허용 범위·청취·크레딧을 사용자와 정한 뒤에 다룬다.
4. master 병합, 푸시, 배포는 사용자의 승인이 있기 전에는 하지 않는다.
