/** Static fu guide, mirroring engine/src/fu.rs. */

export interface GuideTable {
  title: string;
  head: string[];
  rows: string[][];
}

export interface WorkedExample {
  title: string;
  steps: string[];
  total: string;
}

export const FU_STEPS = [
  "기본 20부에서 시작합니다. 치또이츠와 국사무쌍은 25부로 고정입니다.",
  "론/쯔모, 몸통, 머리, 대기 부수를 모두 더합니다.",
  "10부 단위로 올립니다. 후로한 손에 부수가 20부뿐이면 30부로 칩니다(핑후 쯔모 20부 제외).",
];

export const FU_TABLES: GuideTable[] = [
  {
    title: "화료 방식",
    head: ["상황", "부"],
    rows: [
      ["멘젠 론", "+10"],
      ["쯔모 (핑후 쯔모 제외)", "+2"],
      ["영상개화 쯔모", "+2 (핑후여도 붙음)"],
    ],
  },
  {
    title: "몸통 (슌쯔는 0부)",
    head: ["종류", "중장패 (2~8)", "요구패 (1·9·자패)"],
    rows: [
      ["밝은 커쯔 (퐁)", "2", "4"],
      ["안커 (숨은 커쯔)", "4", "8"],
      ["밝은 깡", "8", "16"],
      ["안깡", "16", "32"],
    ],
  },
  {
    title: "머리",
    head: ["패", "부"],
    rows: [
      ["삼원패 (백·발·중)", "+2"],
      ["자풍", "+2"],
      ["장풍", "+2"],
      ["자풍과 장풍이 같은 풍패 (연풍)", "+4 (2+2)"],
    ],
  },
  {
    title: "대기",
    head: ["대기", "부"],
    rows: [
      ["간짱 (가운데)", "+2"],
      ["펜짱 (변)", "+2"],
      ["단기 (머리)", "+2"],
      ["양면·샤보", "0"],
    ],
  },
];

export const FU_EXAMPLES: WorkedExample[] = [
  {
    title: "예 1: 멘젠 론, 백 안커, 간짱",
    steps: ["기본 20", "멘젠 론 +10", "백 안커 +8", "간짱 +2"],
    total: "합계 40부",
  },
  {
    title: "예 2: 안깡과 연풍 머리, 쯔모",
    steps: ["기본 20", "쯔모 +2", "요구패 안깡 +32", "연풍 머리 +4"],
    total: "합계 58부 → 60부",
  },
];

export const FU_POINT_NOTE =
  "이 게임의 점수는 일반 마작의 1,000배입니다(예: 1,000점 → 1,000,000점). 본장은 점수 대신 1본장당 +1판(최대 +3판)을 더합니다.";
