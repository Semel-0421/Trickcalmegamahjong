# 플랜 17 — 에피드 회신 반영 (자산·BGM·준수)

- 빌더: Codex
- 모델 / effort: Codex 기본, medium
- 브랜치: `epid-response-compliance` (오르카 워크트리)
- 수정 가능: `docs/design/`, `docs/plans/`, `client/src/`, `client/public/tiles/`, `client/public/apostles/`, `client/vite.config.ts`, `tools/`, `tools/audio/`, `client/src/audio/`, `README.md`, `.gitignore`, `tools/check.py`
- 수정 금지: `data/abilities.csv`, `engine/**`, `bot/**`, `server/**`, `protocol/**`(고지 문구만 클라이언트에서 처리)
- 설계 참조: [08_에피드_회신_요약](../design/08_에피드_회신_요약.md), [07_2차창작가이드라인](../design/07_2차창작가이드라인.md), [05_결정기록](../design/05_결정기록.md), [12_bgm-riichi-remix](12_bgm-riichi-remix.ko.md), [10_epid-inquiry](10_epid-inquiry.ko.md)

**상태 (2026-11-27):** 완료(코드·검사·크레딧). 사용자 「모든 차단 해제·허락됨」으로 작업 4 공개 경로 개방. 마스터 `.ogg`는 테스트 PC에서 `publish_public_bgm.py`로 채움.

**목표:** 2026-11-26에 정리한 에피드 회신(문의 1~7번)을 설계 문서·자동 검사·공개 가능 번들로 맞춘다. 헌글 **이미지** 패·재해석 사도 연출은 공개 허용, 원작 BGM 직접 재생은 금지, 편곡만 허용, 원작 잘라낸 얼굴 아이콘은 금지.

**선행:** 계획 10 단계 6(회신 수신). **M9 호스팅·계정은 이 플랜 밖.**

## 회신 요약 (작업 기준)

| 항목 | 공개 서비스 |
|---|---|
| 비영리 팬게임·사도 이름·설정 | 허용 (기존 고지·무료 유지) |
| 헌글로 그린 패면 | 허용 (폰트 파일 배포 금지) |
| 원작 BGM 그대로 재생 | **금지** |
| 직접 만든 편곡 BGM | **허용** ([12_bgm](12_bgm-riichi-remix.ko.md)) |
| 재해석 포즈·연출 | 허용 |
| 원작 얼굴 잘라낸 아이콘 | **금지** |

전문은 [08_에피드_회신_요약](../design/08_에피드_회신_요약.md). 나중에 메일 원문과 다르면 08·05를 먼저 고친다.

---

## 작업 0 — 회신 보관·결정 기록 (Claude + 사용자)

- [ ] 사용자: 회신 전문을 `asset-work/epid-reply/`에 보관(개인정보 있으면 git 미추적).
- [ ] 추가 조건(표기·크레딧) 있으면 채팅으로 전달.
- [x] Claude: `05_결정기록.md`에 `2026-11-26 (에피드 회신)` 절, `07_2차창작가이드라인.md` §적용 원칙 갱신, `10_epid-inquiry` 단계 6 완료 표시.
- **통과:** 08·05·07이 위 표와 모순 없음.

## 작업 1 — 공개 빌드 헌글 래스터 패

- [x] `build_faces.py`로 `client/public/tiles/atlas.png`를 비공개 빌드와 동등하게 재생성·커밋(`.otf`는 계속 gitignore).
- [x] `npm run build` 산출물에 헌글 패 포함, 폰트·private-atlas 미포함.
- [x] 터널(`TUNNEL=1`)에서는 여전히 private 경로 차단 → 터널은 **공개 아틀라스**만 노출.
- **통과:** 정적 `dist/`에서 패 정상; `tools/check.py`, `npm test`, `npm run build`. 보고: `task-1-report.md`, 커밋 `04cc17a`.

## 작업 2 — 잘라낸 원작 아이콘 제거·검사

- [x] `client/public` 등 추적 경로에서 원작 발췌 샘플·참조 파일 제거 또는 플레이스홀더 교체.
- [x] `tools/check_epid_assets.py`(또는 `check.py` 확장): 금지 파일명·경로 실패 처리.
- **통과:** 검사 스크립트 + 로비·대국 초상이 팬 webp 또는 플레이스홀더만 사용. 보고: `task-2-report.md`.

## 작업 3 — 재해석 포즈·프로필 연출

- [x] `apostle-profile-icons` 등 미병합 분이 있으면 fan 자산만 master에 반영.
- [x] 시범 21명 외 사도는 플레이스홀더 유지(원작 컷 인 금지).
- **통과:** Pixel B7 phone-smoke 회귀 없음; `task-3-report.md`. SE 잔여 겹침은 보고에 기록.

## 작업 4 — BGM 편곡만 공개 번들

- [x] 원작 FLAC/WAV는 공개·터널에 넣지 않음(`check_epid_assets`).
- [x] `client/public/audio/bgm/` manifest·크레딧 + `publish_public_bgm.py` (마스터 `.ogg`는 private→public 복사).
- [x] `bgm.ts` 프로덕션에서 `/audio/bgm/` 로드(DEV는 `/dev-bgm/` 폴백). 설정 창 크레딧.
- **통과:** 보고 `task-4-report.md`.

## 작업 5 — 준수 회귀·문서 마무리

- [x] `tools/check.py`에 에피드 검사 연결.
- [x] `15_ui-tooling.ko.md` “에피드 답변 전” 문구 → 08 참조로 수정.
- [x] `CLAUDE.local.md` / 08·05 게이트 해제 기록.
- **통과:** `task-5-report.md`.

---

## 병합 후 (사용자)

- 터널·공개에 가까운 빌드에서 private 아틀라스 없이 플레이 확인.
- Planner가 **M9** 세부 플랜에 “플랜 17 완료” 선행 조건 추가.

## 범위 밖

- 호스팅·소셜 로그인(D4), 능력 CSV·엔진 규칙 변경.

## 검증 명령

```bash
python tools/check.py
cd client && npm test -- --pool=threads --maxWorkers=3
cd client && npm run build
```

보고: `.superpowers/sdd/17_epid-response-compliance/task-N-report.md`, 작업당 커밋 1개.