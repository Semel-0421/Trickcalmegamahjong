# 2026-11-27 통합 알파 릴리스 검증

브랜치 `cursor/integrated-alpha-release-4750`. 기준 HEAD는 `main` `af501c3` (PR #11 Nov26 버전 병합 + PR #13 HUD/플랜 상태).  
Codex 전용 **플랜 17 작업 4(공개 편곡 BGM)** 은 포함하지 않음.

## 범위에 넣은 버전

| 출처 | 상태 |
|---|---|
| `cursor/version-merge-release-a7f6` (PR #11) | 이미 `main` |
| `cursor/sync-completed-plan-status-4750` (PR #13) | 이미 `main`/`master` `af501c3` |
| 원격에만 1커밋 앞선 `Semel-0421/nov26-cursor-validation` | WASM `CARGO_TARGET_DIR` 수정은 이미 `main`의 `tools/build_wasm.py`에 있음 |
| `epid-p17-bgm` 등 BGM | **제외** (Codex T4) |

## `python3 tools/check.py`

로그: `scratch/check-release.log` (gitignore). **exit 0**, 마지막 줄 `OK`.

| 단계 | 결과 |
|---|---|
| 에피드 단위 테스트 / `check_epid_assets.py` | 7 tests OK · 팬 초상 21, 포즈 21, 리핑 아이콘 0 |
| cargo fmt / clippy `-D warnings` / workspace test | 실패 0 (엔진 577 passed 포함) |
| protocol TS drift · wasm · `build_wasm.py` | 통과 |
| 클라이언트 typecheck · Vitest · production build | 34 files, **322 tests** passed · 빌드 OK |

경고(실패 아님): private-atlas 런타임 해석, Vite 청크 >500kB (js ~777kB).

## phone-smoke (5기기)

`node tools/phone-smoke/smoke.mjs http://127.0.0.1:5174` · 서버 `TRICKCAL_BIND=127.0.0.1:18790` · Vite `:5174`.  
보고서: `phone-smoke/auto-report.md` · `results.json` · 핵심 샷 `phone-smoke/shots/`.

| 항목 | SE | 14 | Pixel 7 | S9+ | iPad Mini |
|---|---|---|---|---|---|
| B6 손패 | PASS | PASS | PASS | PASS | PASS |
| B7 겹침 | **FAIL** | PASS | PASS | PASS | PASS |
| B9 원탭 | PASS | PASS | PASS | PASS | PASS |
| B10 44px | PASS | PASS | PASS | **FAIL** | PASS |
| B12 결과 | PASS | PASS | PASS | PASS | PASS |
| P1 | FAIL* | FAIL* | FAIL* | FAIL* | FAIL* |
| C16 fps | PASS | PASS | FAIL† | FAIL† | FAIL† |

\* P1은 주로 패산 타일↔DOM 초상 히트(벽 겹침 샘플). DOM 좌석/도라 겹침(B7)과 별개.  
† Chromium 4× CPU 스로틀 환경. WebKit(SE/14)은 PASS.

### 릴리스에 남긴 알려진 잔여

1. **iPhone SE 568×320**: B7 seat/dora·seat/seat 잔여 겹침.
2. **Galaxy S9+**: B10 — `치` 탭이 `SUMMARY`(메뉴)에 가려짐 1건.
3. **P1 wallHits / SP topmost**: 측정·투영 이슈로 전 기기 FAIL (플레이 차단으로 보지 않음).
4. **C16**: 스로틀 에뮬 성능. 실기기 사인은 별도.
5. **플랜 17 T4 BGM**: Codex 잔여. 공개 번들 없음.

## Bugbot (PR #13)

`b5184bf`/`10406dc` 지적( clearOf 방향, stage-menu 쿼리, tryOneTap, clamp-flip )은 `f38a531`까지 반영. 최종 HEAD 재검토에서 신규 이슈 없음.

## 태그

`v0.1.0-alpha` — 워크스페이스 `0.1.0` 기준 첫 통합 알파 태그.
