import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { expect, test } from "vitest";
import { readStyleCss } from "./styleSource";

const css = readStyleCss().replaceAll("\r\n", "\n");

test("every control except hand tiles has a 44x44 CSS px minimum", () => {
  const rule = css.slice(css.lastIndexOf("button:not(.hand-tile), summary, select"));
  const body = rule.slice(rule.indexOf("{") + 1, rule.indexOf("}"));
  expect(rule.split("{")[0]).toContain("summary");
  expect(rule.split("{")[0]).toContain("select");
  expect(rule.split("{")[0]).toContain('input:not([type="checkbox"])');
  expect(body).toMatch(/min-height:\s*44px/);
  expect(body).toMatch(/min-width:\s*44px/);
  const label = css.slice(css.lastIndexOf('label:has(> input[type="checkbox"])'));
  expect(label.slice(0, label.indexOf("}"))).toMatch(/min-height:\s*44px/);
});

test("quick toggles and table action buttons are at least 44px high", () => {
  expect(css).toMatch(/\.quick-settings \.quick-toggle \{ min-height: 44px; \}/);
  const small = css.slice(css.lastIndexOf("@media (max-height: 520px) and (orientation: landscape) {\n  .is3d .own-actions"));
  expect(small).toMatch(/\.is3d \.action-bar button \{[^}]*min-height: max\(44px, 15vh\)/);
});

test("ability button sits left of the hand and is at least 44px", () => {
  const rule = css.slice(css.indexOf(".is3d .ability-slot button {"));
  const body = rule.slice(0, rule.indexOf("}"));
  expect(body).toMatch(/min-width:\s*44px/);
  expect(body).toMatch(/min-height:\s*44px/);
  expect(css).toMatch(/\.is3d \.ability-slot \{[^}]*right: 100%/);
});

test("the ability button never narrows the hand row", () => {
  // Small landscape: the hand margins stay the original gutter; narrow phones put the button above the hand instead.
  expect(css).toContain("left: max(var(--hand-gutter), env(safe-area-inset-left, 0px));");
  expect(css).toContain("right: max(var(--hand-gutter), env(safe-area-inset-right, 0px));");
  const narrow = css.slice(css.indexOf("(max-width: 780px) {"));
  expect(narrow.slice(0, narrow.indexOf("\n}"))).toMatch(/\.is3d \.ability-slot \{[^}]*bottom: 100%/);
});

test("hand tiles keep at least 36x50 and the hand row is wide enough for 14 of them", () => {
  expect(css).toMatch(/\.is3d \.hand-tile \{[^}]*min-width: 36px; min-height: 50px;/);
  // 14 tiles at 36px + 13 gaps of 1px + the .42rem drawn-tile gap, plus slack: 540px.
  const tiles = 14 * 36 + 13 * 1 + 0.42 * 16;
  expect(tiles).toBeLessThanOrEqual(540);
  const small = css.slice(css.lastIndexOf("@media (max-height: 520px) and (orientation: landscape) {\n  .is3d .own-actions"));
  expect(small).toContain("calc((100% - 540px) / 2)");
});
