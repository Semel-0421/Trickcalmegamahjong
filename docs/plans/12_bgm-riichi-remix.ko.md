# BGM 리치마작풍 리믹스 (개발자 빌드 전용)
- Builder: Codex
- Model / effort: Codex 기본, medium
- Branch: bgm-riichi-remix
- May touch: `tools/audio/**`(신규), `client/src/audio/**`(신규), 클라이언트 진입 파일의 표시된 한 구역, `client/vite.config.*`(개발용 경로만), `.gitignore`
- Must not touch: `engine/**`, `bot/**`, `server/**`, `protocol/**`, `client/src/scene/**`, `client/src/overlay/**`, `asset-work/**`, `client/public/**`
- Design refs: 없음 (이 계획서가 기준)

**상태:** 개발 빌드 경로 **완료** (`.superpowers/sdd/12_bgm-riichi-remix/` task 1–3). 공개 번들·크레딧은 [17 작업 4](17_epid-response-compliance.ko.md).

**목표:** 원곡 두 개를 리치마작 게임풍으로 리믹스한다. 개발자 빌드에서만 게임이 시작되면 둘 중 하나를 골라 리치 전까지 반복 재생한다. 나중에 음량 조절을 붙일 때 다시 만들 필요가 없게 마스터 음량 구조를 미리 갖춘다.

## 원곡과 권리

| 원곡 (다운로드 폴더) | 길이 | 태그 |
|---|---|---|
| `30. Elias Candyfloss.flac` | 77.3초 | Warak, Trickcal Revive Soundtrack Collection (2024), 44.1kHz/16bit |
| `31. Furry Forest.flac` | 80.7초 | 같은 앨범 |

메인 화면 곡: `01. Trickal Main Title.flac` (135.1초, 같은 앨범)

리치 전용 곡 (같은 앨범, Warak 작곡):
| `39. Winner's Jwopaemteo.flac` | 110.2초 |
| `43. The Time Paradox.flac` | 85.3초 |
| `44. Brave New World.flac` | 109.7초 |
| `45. Alpha And Omega.flac` | 119.0초 |

**2026-11-26 회신 + 2026-11-27 사용자 차단 해제:** 원곡 인게임 재생은 계속 금지. **팬 편곡·창작**은 공개 번들 가능([17 작업 4](17_epid-response-compliance.ko.md)).
- 원곡 FLAC/WAV는 git·`client/public/`에 넣지 않는다.
- 편곡/창작 `.ogg`는 `client/public/audio/bgm/`(+ manifest·크레딧). 개발용은 계속 `client/dev-assets/bgm/`(gitignore) → `publish_public_bgm.py`로 복사.

## 공통 제약
- 리믹스는 원곡에서 언제든 다시 만들 수 있는 스크립트(`tools/audio/remix_bgm.py`)로만 한다. 결과물을 손으로 고치지 않는다.
- 이 PC에는 ffmpeg가 없으므로 Task 1에서 설치한다.
- 목표는 장르 느낌이다(가볍고 통통 튀는 테이블 게임 라운지 분위기, 부드러운 타악, 나무 딸깍 소리). 특정 마작 게임의 음악을 흉내 내지 않는다.
- 작업 하나당 커밋 하나, 보고서는 `.superpowers/sdd/12_bgm-riichi-remix/task-N-report.md`.

## 작업
**Task 1 – 도구와 제외 규칙:** `.gitignore`에 `client/dev-assets/`, `tools/audio/out/`, `tools/audio/models/`, `tools/audio/.venv/`를 추가하고, ffmpeg와 파이썬 라이브러리를 설치한다. 로컬 모델로 **Demucs**(Meta 공개 모델 `htdemucs`, 악기 분리)를 설치한다. 다른 모델은 Planner에게 묻지 않고 받지 않는다.

**Task 2 추가 단계 – 악기 분리:** Demucs로 드럼/베이스/기타/보컬로 나눈 뒤, 원곡 드럼을 6dB 낮춰 새 리듬 레이어가 앞에 오게 하고 다시 섞는다.

**Task 2 – 리믹스 스크립트:** 기본값은 모두 옵션으로 바꿀 수 있다.
1. BPM과 박자 위치를 검출하고 보고서에 적는다.
2. 음높이는 그대로 두고 템포를 6% 올린다.
3. 8kHz 이상을 2dB 줄이고 250Hz 부근을 1.5dB 올려 라운지 느낌의 음색을 만든다.
4. 합성으로 만든 리듬 레이어를 깐다. 셰이커는 8분음표마다, 나무 딸깍(패 소리 느낌)은 2·4박에 넣고, 음악보다 18dB 낮게 섞는다.
5. 마디선에서 루프 시작·끝을 잡고 이음새에 30ms 크로스페이드를 넣는다. 루프 지점은 json에 저장한다.
6. 음량을 -16 LUFS로 맞추고(true peak -1dBTP 이하) ogg로 내보낸다.
- 리치 곡 4개는 긴장감 있는 설정(`--preset riichi`)으로 만든다. 템포 +4%, 셰이커 없음, 나무 딸깍을 매 박 -20dB로 넣고, 저음 보강은 하지 않는다. 메인 화면 곡(`title`)은 기본 곡과 같은 설정으로 만든다. 곡 목록은 `manifest.json`(메인 / 기본 곡 / 리치 곡)에 적는다.
- 완료 기준: 결과 파일 7쌍이 있고, 이음새에서 클릭 잡음이 나지 않는다. 사용자가 귀로 듣고 확인하며, 피드백은 옵션 기본값을 바꾸는 식으로만 반영한다.

**Task 3 – 클라이언트 BGM 모듈(개발 전용):** Web Audio로 구성한다(트랙 음량 → **마스터 음량** → 출력). 제공 함수는 `start`, `stop`, `setMasterVolume(0..1)`, `onRiichi()`다.
- 메인 화면(2026-11-22 결정): 접속하면 메인 화면(로비)에서 `title` 곡을 반복 재생한다. 브라우저는 사용자 입력 전에는 소리를 막으므로, 접속 시 재생을 시도하고 막혔으면 화면 아무 데나 처음 클릭하거나 키를 누를 때 바로 튼다. 게임에 들어가면 1.5초 크로스페이드로 기본 곡으로 넘어가고, 게임이 끝나거나 방을 나가 로비로 돌아오면 다시 `title`로 돌아간다. 연결은 진입 파일의 표시된 구역에서만 하고 `lobby.ts` 로직은 건드리지 않는다.
- 기본 곡은 장풍에 따라 정한다(2026-11-22 결정). `PlayerView.round[0]`(바람 패)을 읽어 동풍전은 `furry_forest`, 남풍전은 `candyfloss`를 튼다. 서풍 연장처럼 다른 바람이면 `candyfloss`를 튼다. 이 대응은 `bgm.ts`의 표 하나로 두어 쉽게 바꿀 수 있게 한다. 국이 시작될 때 장풍이 바뀌었으면 1.5초 크로스페이드로 넘어가고, 같은 장풍 안에서는 국이 바뀌어도 곡을 처음부터 다시 틀지 않고 이어서 반복한다.
- 브라우저 자동재생 규칙 때문에 사용자 클릭 이후에 재생을 시작한다.
- 리치(2026-11-22 결정): 그 국에서 누구든 리치하기 전까지는 기본 곡을 반복 재생한다. 누구든 리치할 때마다 리치 곡 4개 중 하나를 무작위로 골라 처음부터 반복 재생한다.
  - 그 국의 첫 리치: 기본 곡에서 1.5초 크로스페이드로 넘어간다.
  - 이미 리치 곡이 나오는 중에 또 리치: 지금 리치 곡을 정지하고(0.3초 페이드), 새로 고른 곡을 처음부터 튼다. 바뀐 게 들리도록 가능하면 지금 곡을 뺀 나머지 3개 중에서 고른다.
  - 다음 국이 시작되면 기본 곡으로 돌아간다.
- 테스트 추가: 두 번째 리치에서 다른 곡으로 재시작, 첫 리치 크로스페이드, 국 시작 시 기본 곡 복귀.
- 배포 빌드에서는 아무 동작도 하지 않는 함수만 들어가고, 빌드 결과물에 `.ogg`가 없어야 한다.

## 나중에 (별도 계획서)
- 곡 편집이 더 끝나면 음량 조절 UI(BGM 슬라이더, 음소거, 설정 저장)를 붙인다. `setMasterVolume`만 호출하면 된다.

## 사용자에게 확인할 것
1. (2026-11-22 결정) 리치 곡 4개 중 무작위, 누구 리치든 전환, 추가 리치 시 새 곡으로 재시작.
2. (2026-11-22 결정) 기본 곡은 장풍별로 정한다. 동풍 = Furry Forest, 남풍 = Candyfloss (사용자 확인).
