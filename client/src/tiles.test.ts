import { expect, test } from "vitest";
import { isRed, tileKind, tileLabel, tileSvg } from "./tiles";

test.each([
  [0, 0, "1만"], [35, 8, "9만"], [36, 9, "1통"], [72, 18, "1삭"],
  [108, 27, "동"], [124, 31, "백"], [135, 33, "중"],
] as const)("labels physical tile %i", (id, kind, label) => {
  expect(tileKind(id)).toBe(kind);
  expect(tileLabel(kind)).toBe(label);
});

test("only the three specified IDs are red", () => {
  expect(Array.from({ length: 136 }, (_, id) => id).filter(isRed)).toEqual([16, 52, 88]);
});

test("red five has a border marker and a title", () => {
  const tile = tileSvg(16);
  expect(tile.classList.contains("tile-red")).toBe(true);
  expect(tile.querySelector("title")?.textContent).toBe("5만 (적)");
});

test("a tile back never reveals the face", () => {
  const tile = tileSvg(16, { back: true });
  expect(tile.querySelector("title, text")).toBeNull();
  expect(tile.classList.contains("tile-red")).toBe(false);
});
