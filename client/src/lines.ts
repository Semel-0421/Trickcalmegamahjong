import type { ApostleInfo } from "./protocol/ApostleInfo";
import apostleLines from "./apostle-lines.json";

/** Situations in docs/design/16_사도_대사_초안.md (built by tools/lines/build_lines.py). */
export type LineSituation = "home" | "riichi" | "tsumo" | "ron" | "dealin" | "ability" | "draw";
const LINES = apostleLines as Record<string, Partial<Record<LineSituation, string[]>>>;

/** One of the apostle's lines for a situation, or null when it has none. */
export function apostleLine(name: string | undefined, situation: LineSituation, pick = Math.random): string | null {
  const list = name ? LINES[name]?.[situation] : undefined;
  if (!list?.length) return null;
  return list[Math.floor(pick() * list.length) % list.length];
}

/**
 * Home speech-bubble lines (public test: per-character lines, changing on click).
 * Original fan-written lines only; nothing is quoted from the game.
 */
const COMMON = [
  "교주님, 오늘도 한 판 해요!",
  "패가 잘 들어오는 날이에요. 느낌이 와요!",
  "리치 걸 때는 숨 한 번 고르고요.",
  "버림패도 잘 보세요. 상대 대기가 보일지도 몰라요.",
  "도라는 몇 장이에요? 저도 세어 볼게요.",
  "지더라도 즐겁게! 다음 국이 또 있으니까요.",
];

const BY_PERSONALITY: Record<string, string[]> = {
  pure: ["같이 하면 더 재밌어요!", "오늘은 깨끗한 패로 이겨 볼래요."],
  cool: ["침착하게 갑시다. 서두르면 지는 법이에요.", "점수 계산은 제게 맡기세요."],
  mad: ["크게 가요, 크게! 역만 아니면 재미없잖아요?", "후후, 판을 뒤집어 볼까요?"],
  cheerful: ["가자가자! 첫 화료는 제 거예요!", "와, 오늘 패 좋다! 교주님도 그렇죠?"],
  gloomy: ["…이번 국은 조용히 갈게요.", "…쯔모기리만 하다 끝나는 건 아니겠죠?"],
  resonance: ["오늘은 어떤 마음으로 칠까요?", "교주님 기분에 맞춰 볼게요."],
};

/** Lines for an apostle: its ability, its personality, then the common pool. Without one, the common pool. */
export function linesFor(apostle: ApostleInfo | undefined): string[] {
  if (!apostle) return COMMON;
  // Written lines (doc 16) first: the apostle's own home greetings.
  const own = LINES[apostle.name]?.home;
  if (own?.length) return own;
  return [
    `${apostle.name}, 준비됐어요! 오늘은 ‘${apostle.ability_name}’ 보여 드릴게요.`,
    `‘${apostle.ability_name}’ 쓸 타이밍, 같이 노려 봐요.`,
    ...(BY_PERSONALITY[apostle.personality] ?? []),
    // The default greeting is left out so the first click moves to this apostle's own lines.
    ...COMMON.slice(1),
  ];
}

/** The next line after `current` (wraps around); the first line when `current` is not in the list. */
export function nextLine(lines: string[], current: string): string {
  const index = lines.indexOf(current);
  return lines[(index + 1) % lines.length];
}
