# 2026-11-26 전체 대국 뒤 UI 검사 수정
- Builder: Cursor
- Model / effort: inherit, medium
- Branch: handoff-private-tile-sync (`D:/Trickcalmegamahjong` 라이브 체크아웃. 워크트리를 새로 만들지 않음)
- May touch: `client/src/style.css`, `client/src/table-sidebar.css`, `client/src/ui/table.ts`, `client/src/scene/layout.test.ts`, `client/src/ui/table.test.ts`
- Must not touch: `data/abilities.csv`, `docs/design/`, engine, server, bot. `style.css`의 진행 중인 `--clay-*` 토큰 블록은 되돌리거나 다시 꾸미지 않음. 태스크에 적힌 규칙만 수정.
- Design refs: `DESIGN.md` (터치 44px, 손패 36×50, 초록 `#245547` / 아이보리 `#f4efe3` / 잉크 `#20332b`), `docs/plans/15_ui-tooling.ko.md`

**상태:** 완료 (`dee0b90` 등, main에 반영).

## 목표

반장전(동1국~남4국)과 결과 화면을 667×375에서 끝까지 본 뒤 나온 결함을 없앤다.

## 통과 기준 (기본은 가로 667×375)

1. `.seat-card.me`와 `.own-hand`가 겹치지 않는다.
2. `.quick-sidebar > button`과 `.quick-sidebar .quick-toggle`은 44×44 CSS px 이상이다. 접힌 버튼은 왼쪽 가장자리 세로 중앙에 둔다.
3. `footer`가 `.game-over`의 버튼과 손패를 가리지 않는다. 팬게임 고지는 읽힌다.
4. 대국 오버레이(사이드바, 좌석 카드, 결과)는 새 팔레트 없이 기존 색만 쓴다.
5. `node tools/phone-smoke/smoke.mjs`, `cd client && npm run check:no-scroll`, `python tools/check.py`가 통과한다. `table.test.ts`와 `layout.test.ts` vitest가 통과한다.

## 태스크

### 1. 내 프로필이 손패를 가리지 않게

`client/src/ui/table.ts`의 `placeAcross`가 아래 프로필을 가까운 벽에 두고, 손패 위로 `size`만큼만 올린다. 667×375에서는 그래도 패와 겹친다.

- 프로필 아래 끝을 `.own-hand` 위쪽보다 4px 위에 두고, 오른쪽 끝은 스테이지 안에 둔다.
- 테이블 테스트는 3D 화면에서 프로필이 `.own-hand`의 자식이 아니라 `.table-stage`의 자식임을 확인한다. 픽셀 겹침은 태스크 5의 브라우저 확인이다.

### 2. 옵션 버튼을 44px로 되돌리되 슬라이드 위치는 유지

`client/src/table-sidebar.css`의 화살표는 28px, 항목은 26px이다. `DESIGN.md`는 44px이다.

- 둘 다 `min-width` / `min-height` 44px.
- 짧은 가로 화면에서도 `left: max(0px, safe-area)`, `top: 50%`, `translateY(-50%)`를 유지한다. `left: 18%` / `bottom: 42%`로 되돌리지 않는다.
- 열린 목록은 스테이지 안에서 스크롤한다. 도라 띠와 좌석 초상은 가리지 않는다.

### 3. 하단 고지가 결과와 손패를 덮지 않게

`footer`는 흐름 안에 있지만, 3D 탁과 `.game-over`가 667×375에서 로비로 버튼과 탁 하단 위로 고지를 겹쳐 그린다.

- `.table-main`과 `.game-over`에 `44px + 1rem` 이상 아래 여백을 준다. 전체화면 버튼이 이미 쓰는 여백과 같다.
- 팬게임 고지를 숨기지 않는다.

### 4. 대국 오버레이를 기존 색에 연결

사이드바, 좌석 카드, 결과가 `#102941`, `#fff9e7`를 직접 쓴다.

- 이 두 색을 기존 잉크·종이(`#20332b`, `#fffcf4`) 또는 이미 그 값인 변수로 바꾼다.
- 탁 녹색과 차례 금색 테두리는 그대로 둔다.
- 토큰을 새로 만들지 않고, clay 토큰 블록은 수정하지 않는다.

### 5. 휴대 화면에서 확인

- 667×375에서 봇 대국과 결과 화면을 열고 기준 1~3을 스크린샷으로 확인한다.
- 통과 기준의 명령 셋을 실행한다.
- 태스크마다 경로를 한정해 커밋 하나. 푸시하지 않는다.

## 범위 밖

역 카드와 능력 카드의 왼쪽 4px 테두리, 버튼이 통통 튀는 이징. 둘 다 현재 디자인 기준과 같다. 검출기가 로비 제목을 대비 1:1로 잡은 것은 그라디언트 표본 오류이므로 이 계획에서 제목을 다시 칠하지 않는다.
