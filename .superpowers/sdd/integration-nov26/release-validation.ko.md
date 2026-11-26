# 2026-11-26 릴리스 검증 (이 체크아웃)

브랜치 `Semel-0421/nov26-cursor-validation`. 검증한 HEAD는 `fc337c9fc340473723a2ea95dead719ccc208acf` (`docs: record five-device smoke results`). 병합, 푸시, 배포, 다른 에이전트 호출은 하지 않았다. 휴대폰 HUD·성능과 계획 16 제품 작업은 Codex에 남긴다.

아래 수정은 커밋하지 않았다.

- `tools/build_wasm.py`: `CARGO_TARGET_DIR`을 따른다.
- `.gitignore`: 헌글 폰트 파일은 계속 비공개라는 주석. 2026-11-26 결정은 래스터 패면만 공개한다.
- `docs/plans/15_ui-tooling.ko.md`: no-scroll “기존 실패 14건” 문구를 이 기록으로 바꾼다.

## `python tools/check.py`

C: 여유 공간이 약 3GB라 기본 `target/`에 디버그 빌드가 들어가지 않았다. 첫 실행(`.superpowers/sdd/integration-nov26/scratch/check-release.log`)은 `[4/13] cargo clippy`에서 `os error 112`(디스크 공간 부족)로 끝났다. 종료 시각 2026-11-26 06:55:25Z, exit 101. 그 앞의 에피드 단위 테스트 7개와 `check_epid_assets.py`는 통과했다.

이 체크아웃의 `target/`을 지우고 `CARGO_TARGET_DIR=D:\trickcal-cargo-target\nov26-cursor-validation`로 다시 돌렸다. 두 번째 실행(`check-release-2.log`)은 `[9/13] python tools/build_wasm.py`에서 실패했다. cargo는 D:에 `engine_wasm.wasm`을 만들었는데, 스크립트는 저장소의 `target/`만 읽었다. 경로를 환경 변수에 맞춘 뒤 세 번째로 통과했다.

세 번째 실행 `check-release-3.log`: 2026-11-26 07:17:09Z–07:19:31Z, 약 143초, **exit 0**, 마지막 줄 `OK`.

| 단계 | 결과 |
|---|---|
| 에피드 단위 테스트 | 7 tests, OK |
| `check_epid_assets.py` | 팬 초상 21, 팬 포즈 21, 잘라낸 아이콘 0 |
| cargo fmt / clippy `-D warnings` / `cargo test --workspace` | 실패 0. 엔진 테스트 571 passed |
| protocol TS drift, wasm, `build_wasm.py` | 통과 |
| 클라이언트 typecheck, Vitest, production build | 34 files, 318 tests passed. 빌드 완료 |

로그에 남은 경고(실패 아님): jsdom canvas `getContext` 미구현, `/tiles/private-atlas.png`는 런타임 해석, Vite 청크 500kB 초과(js 775kB).

## no-scroll 스탠딩 (무페이싱 봇)

서버는 이 체크아웃 바이너리 `D:\trickcal-cargo-target\nov26-cursor-validation\debug\server.exe`, `TRICKCAL_BOT_MS=0`, `TRICKCAL_BIND=127.0.0.1:18788`. Vite는 `http://127.0.0.1:15232`, `TRICKCAL_WS=ws://127.0.0.1:18788`. `/health`는 `ok`. 이미 떠 있던 15231·18787(다른 워크트리)은 건드리지 않았다. 검증이 끝난 뒤 18788과 15232만 종료했다.

`check-tools-followup.md`가 이미 적는 667×375는 다시 돌리지 않았다. 그 문서는 일반·전체화면 모두 스탠딩까지 PASS라고 하고, 전체 크기 행렬의 증거는 아니라고 한다. 이 체크아웃의 scratch에는 그 캡처가 없다.

이번 대상은 나머지 네 크기, 일반과 전체화면. 로그 `scratch/no-scroll-unpaced.log`. 시작 2026-11-26 16:22:10+09, 종료 16:36:40+09. 각 줄은 `scrollH == innerH`이고 잘림·푸터·결과 패널·전체화면 겹침 메모가 없었다.

| 크기 | 일반 gameover | 전체화면 gameover |
|---|---|---|
| 1280×720 | PASS | PASS |
| 1366×768 | PASS | PASS |
| 1920×1080 | PASS | 1회 미도달, 재시도 PASS |
| 812×375 | PASS | PASS |

1920×1080 전체화면 첫 실행은 국결과(`hand-result+fs`)까지 PASS한 뒤, 테이블 진입 후 240초 안에 `gameover`가 나오지 않았다. 레이아웃 실패 줄은 아니다. 같은 조건 재시도(`scratch/no-scroll-unpaced-retry.log`, 16:37:51–16:40:49+09, exit 0)는 `gameover+fs`까지 PASS, `scrollH=1080 innerH=1080`. 동풍전 연출이 길면 240초 공유 제한에 한 번 걸릴 수 있다. 다시 실패하면 제한을 국결과 이후로 나누고, 스크롤 실패로 적지 말 것.

667×375를 합치면, 기록된 무페이싱 결과에서 다섯 크기 모두 스탠딩에 도달했다. 667은 이 세션의 재실행이 아니다. 예전 페이싱 봇 로그의 “gameover 10건 미도달”을 현재 레이아웃 실패로 옮기지 말 것.

## 미결: BGM 허락·청취·크레딧, 회신 원문

공개 여부 결정은 여기서 바꾸지 않았다.

이미 적힌 범위: `docs/design/05_결정기록.md` 2026-11-26과 `docs/design/08_에피드_회신_요약.md`는 원곡 인게임 재생은 금지, 직접 만든 편곡은 허용이라고 한다. `docs/design/07_2차창작가이드라인.md`도 원작 BGM 직접 재생을 금지한다.

아직 닫히지 않은 결정:

- 회신 전문은 `asset-work/epid-reply/`에 없다. 그 폴더 자체가 없고, `asset-work/`에는 패 시안 그림만 있다. 플랜 17 작업 0과 `CLAUDE.local.md`도 보관이 사용자 쪽이라고 한다. 08이 비워 둔 회신일·참조 번호, 추가 표기, 헌글 출처 표기, 편곡 크레딧 형식은 원문 없이 채울 수 없다.
- `docs/plans/15_ui-tooling.ko.md`는 편곡 BGM의 허용 범위·청취·인게임 크레딧이 확정되지 않았다고 한다. 이 문장은 그대로 두었다.
- `docs/plans/12_bgm-riichi-remix.ko.md`는 서면 허락 전에는 리믹스 파일을 git과 `client/public/`에 넣지 않는다고 한다. `docs/handoff/2026-11-24-codex.md`는 로컬 7곡 HTTP 200만 확인하고 청취는 하지 않았다고 한다.
- 통합 인계(`handoff.ko.md`)의 AI 편곡은 다른 워크트리 `epid-p17-bgm` 커밋 `c57188b`에 있고, 이 통합 커밋에는 없다. 이 트리의 `client/public/audio/`는 비어 있다.

필요한 사용자 결정: 프롬프트 편곡 7곡을 공개 번들에 넣을지, 청취 후에 어떤 한 줄 크레딧을 넣을지. 요약본의 “편곡 허용”만으로 그 곡의 청취와 크레딧이 끝난 것은 아니다.

## Codex에 남기는 것

- 다섯 기기 phone-smoke의 겹침, 탭 크기, 가로 복귀, C16 fps (`check-tools-followup.md`). 이 세션은 phone-smoke를 다시 돌리지 않았고, 통과로 바꾸지 않는다.
- 계획 16 (삭수패 시인성, 봇 생각 시간, 모바일 두 번 탭, 클레이 토큰).

## 다음에 할 일

1. 사용자가 회신 원문(개인정보 있으면 git 밖)을 `asset-work/epid-reply/`에 두고, 편곡 청취와 인게임 크레딧 문장을 정한다. 그 전에 이 브랜치에 BGM을 넣지 않는다.
2. 1920×1080 전체화면 스탠딩이 또 240초에 걸리면, 하네스 제한을 첫 국결과 이후로 나눈다.
3. C:에 디버그 `target/`을 다시 만들 공간이 없다. 이 검증의 cargo 산출은 `D:\trickcal-cargo-target\nov26-cursor-validation`에 있다.
