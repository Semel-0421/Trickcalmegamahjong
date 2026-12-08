# 프로필 31b — 조회 API와 계정 요약

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 필터별 합산 API `GET /me/profile/stats`를 만들고, 「내 계정」 요약 숫자를 `match_records` 기준으로 바꾼다.

**Architecture:** `server/src/profile.rs`가 `match_records` 줄을 Rust에서 접어 지표를 계산한다. 31a가 먼저 배포되어 있어야 한다.

**Tech Stack:** Rust (axum, rusqlite, serde_json), TypeScript + Vite, vitest.

**Spec:** [docs/design/30_프로필_전적분석.md](../design/30_프로필_전적분석.md) — 지표 정의(§7)와 경계 사례(§9a)는 반드시 함께 읽는다. 전체 단계: [31 개요](31_profile-stats.ko.md).

## Global Constraints

- 저장 대상: 로그인한 사람 자리만. 게스트·봇은 저장하지 않는다. `GameOver`로 끝난 판만.
- 중도 이탈 줄: `left_early = 1`, `place = 4`. 판 단위 지표에는 포함, 국 단위 지표 합산에서는 제외.
- 비율 = 합산 분자 ÷ 합산 분모. 분모 0이면 `null`(화면에 「—」).
- 화료점 = `deltas[winner] − deposits`. 방총점 = `−deltas[from]`. 다중 론은 방총 국 1회, 점수 합산.
- 판수 구간 키(고정): `"1" "2" "3" "4" "mangan" "haneman" "baiman" "sanbaiman" "han13" "yakuman" "double_yakuman"`. 역만 역 없는 13판 이상은 `han13`(헤아림 역만 아님). 역만 배수 2 이상은 `double_yakuman`.
- 13판 이상 비역만 화료는 `high_han_wins` 로그 테이블에도 남긴다(31a Task 2·3), `GET /admin/high-han-wins`로 조회(31a Task 3).
- 역 카운터 키 = 엔진 `Yaku`의 serde 이름. 도라·뒷도라·적도라 키는 `"dora" "ura" "red"`, 값은 장수 합계.
- 필터 값: `opponents=all|human`, `length=all|tonpuu|hanchan`, `recent` 기본 10, 5~50으로 clamp.
- 새 차트 라이브러리 금지. 초록색은 테이블 펠트 외 금지(DESIGN.md).
- 사용자에게 보이는 문구는 한국어.
- 기록 이용: 플레이어에게는 본인 기록만 노출. 나머지는 운영자 수집·이용(spec §13). 개인정보 안내 갱신은 31a Task 3에 포함(수집 시작과 같은 배포).


## Review Focus

1. 기록 0판 계정 — 모든 비율 `null`, 오류 없음. (`profile_stats_empty_user`)
2. 「사람 대국만」 0판, 전체엔 있음 — `games=0`. (`profile_stats_human_filter_excludes_bot_games`)
3. 중도 이탈 줄만 — 대국 수·4위는 늘고 국 지표 분모 0. (`left_early_rows_skip_round_metrics`)
4. 비로그인 — 401. (`profile_stats_requires_login`)

---

### Task 1: 합산 API와 계정 요약 교체

**Files:**
- Create: `server/src/profile.rs` (합산 + 라우트)
- Modify: `server/src/lib.rs` (`.merge(profile::routes())`), `server/src/auth.rs:567-575` (`/me`의 `stats`를 `match_records` 기준으로)
- Test: `server/tests/progression.rs` 또는 새 `server/tests/profile.rs`

**Interfaces:**
- Consumes: 31a Task 2 `match_records`·`StoredRecord`·`RecordFilter`.
- Produces — `GET /me/profile/stats` JSON (camelCase 아님, 기존 API처럼 snake_case):
  ```
  { "nickname", "title", "rank": <full_progress의 랭크 필드 그대로>,
    "games", "places": [n1,n2,n3,n4], "avg_place", "top2_rate", "tobi_rate",
    "rounds", "rates": { "win","deal_in","riichi","call","tsumo","ron",
       "win_riichi","win_dama","win_open","ron_riichi","ron_dama","ron_open",
       "tsumo_riichi","tsumo_dama","tsumo_open","riichi_success","ippatsu","draw","dama" },
    "avg_win_points", "avg_deal_in_points", "max_deal_in", "max_renchan", "avg_win_turn",
    "han_buckets": {..}, "yaku": {..}, "recent_places": [..], "top_apostle" }
  ```
  비율·평균은 분모 0이면 `null`. `top_apostle` = 필터 결과에서 가장 많이 쓴 사도(동률이면 최근에 쓴 쪽), 없으면 `null`.
- `/me`의 `stats` 필드 형태(`games, firsts, rank_sum`)는 유지하고 값만 `match_records`(left_early 포함)에서 계산.

- [ ] **Step 1: 실패하는 테스트**
  - `profile_stats_requires_login` → 401.
  - `profile_stats_empty_user` → `games=0`, 모든 `rates.*`가 `null`, `recent_places=[]`.
  - `profile_stats_aggregates_ratios`: 줄 2개(국 4·화료 1 / 국 6·화료 2) → `rates.win = 0.3`(평균 0.29 아님).
  - `profile_stats_human_filter_excludes_bot_games`: 봇 판만 있는 계정에 `opponents=human` → `games=0`.
  - `left_early_rows_skip_round_metrics`: 이탈 줄 1개만 → `games=1, places=[0,0,0,1], rounds=0, rates.win=null`.
  - `recent_clamped`: `recent=500` → 최대 50개, 오래된→최신 순.
  - `me_stats_come_from_match_records`: 기록 2줄 후 `/me`의 `stats.games=2`.
- [ ] **Step 2: 실패 확인** — `cargo test -p server profile` → FAIL.
- [ ] **Step 3: 구현** — 합산은 Rust에서 `StoredRecord` 목록을 접어서. `left_early` 줄은 판 단위 항목에만 넣는다.
- [ ] **Step 4: 통과 확인** — `cargo test -p server` PASS, `cargo clippy -p server -- -D warnings` 통과.
- [ ] **Step 5: 커밋** — `git commit -m "Serve aggregated profile stats and source account totals from match records"`


## 완료 기준

- `cargo test --workspace` 통과, clippy 통과.
- 「내 계정」 요약 판 수 = 프로필 API `games`(필터 전체).
