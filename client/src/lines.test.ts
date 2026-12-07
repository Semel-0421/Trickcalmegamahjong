import { expect, test } from "vitest";
import writtenLines from "./apostle-lines.json";
import portraits from "./apostle-portraits.json";
import { apostleLine, linesFor } from "./lines";

test("every playable apostle has written lines for each situation", () => {
  expect(Object.keys(writtenLines).sort()).toEqual(Object.keys(portraits).sort());
  for (const name of Object.keys(portraits)) {
    for (const situation of ["home", "riichi", "tsumo", "ron", "dealin", "ability", "draw"] as const) {
      const line = apostleLine(name, situation, () => 0);
      expect(line, `${name} ${situation}`).toBeTruthy();
      expect(line).not.toContain("사용자 작성 예정");
    }
  }
});

test("죠안 uses the user's own lines and 나타 is labelled", () => {
  expect(apostleLine("죠안", "home", () => 0)).toBe("오늘도 교주님의 은혜가 지상까지 닿습니다.");
  expect(apostleLine("이드", "riichi", () => 0.99)).toMatch(/^나타: /);
  expect(apostleLine("없는 사도", "home")).toBeNull();
  const joan = { name: "죠안", ability_name: "제가 목도한 것을", personality: "gloomy" } as Parameters<typeof linesFor>[0];
  expect(linesFor(joan)).toHaveLength(3);
});

test("no fixed greeting is left in the home pool", () => {
  expect(linesFor(undefined)).not.toContain("교주님, 오늘도 한 판 해요!");
});
