# UI 검사에서 범위 밖으로 뺀 항목
- Builder: Cursor
- Model / effort: inherit, low
- Branch: handoff-private-tile-sync (`D:/Trickcalmegamahjong`)
- May touch: `client/src/style.css`
- Must not touch: 계획 18의 다른 파일과, 여기 적지 않은 `style.css` 규칙(좌석 배치, 44px, footer 여백). `--clay-*` 블록의 나머지는 되돌리지 않음.
- Design refs: `DESIGN.md` (버튼은 누를 때 3px 아래로 이동, 포커스 링 유지), `docs/plans/18_ui-audit-fixes.ko.md`

**상태:** 완료 (사도 카드 왼쪽 줄 제거, clay 이징, `.home-create` 대비 — `style.css`에 반영).

## 목표

계획 18이 빼 둔 세 가지를 닫는다. 사도 카드 옆 줄, 통통 튀는 이징, 실제로 대비가 부족한 로비 제목.

## 결함이 아닌 것

검출기가 `빠른 시작`·`공개 방` 제목을 대비 1:1로 잡은 것은 표본 오류다. 글자는 `#fff`이고 배경은 `#2f7a52` / `#2f5f8f`이다. 이 두 카드 색은 바꾸지 않는다.

## 태스크

### 1. 사도 카드 왼쪽 줄을 없앤다

`style.css` 110행 `.apostle-grid button`의 `border-left: 4px solid var(--green)`, 372행의 `border-left-width: 4px`를 지운다.

- 카드 전체 테두리, 종이색 배경, 잉크 글자는 유지해 선택 목록과 구분되게 둔다.
- 다른 강조 막대를 넣지 않는다.

### 2. 튕기는 이징을 바꾼다

`--clay-transition`(57행)이 `cubic-bezier(.34, 1.56, .64, 1)`이라 끝이 넘어간다. 이미 커밋된 눌림은 `translateY(3px)`와 `ease-in`이며 3px 아래 이동은 유지한다.

- `--clay-transition`의 그 cubic-bezier만 `cubic-bezier(.22, 1, .36, 1)`로 바꾼다.
- 시간과 그림자, 3px 눌림 규칙은 그대로 둔다.
- `prefers-reduced-motion`의 `transition: none`은 지우지 않는다.

### 3. 방 만들기 제목을 4.5:1 이상으로

`.home-create`는 `linear-gradient(135deg, #b06a1c, #8f5212)`이고 `.home-card`가 `color: #fff`이다. 흰색 대 `#b06a1c`는 약 4.3:1이다.

- 밝은 끝만 `#8a4e10`으로 어둡게 한다. 어두운 끝 `#8f5212`는 유지한다.
- 빠른 시작, 참가, 공개 방 그라디언트는 바꾸지 않는다.
- 그 카드의 제목과 흰 라벨이 양쪽 끝에서 읽히는지 확인한다.

## 끝

- `.apostle-grid button`에 `border-left: 4px`가 없다.
- `--clay-transition`에 `1.56` 제어점이 없다.
- `.home-create`의 밝은 끝은 `#8a4e10`이다.
- `cd client && npm run check:no-scroll`가 통과한다.
- 경로를 한정한 커밋 하나. 푸시하지 않는다. 이 커밋에서 계획 18 태스크를 시작하지 않는다.
