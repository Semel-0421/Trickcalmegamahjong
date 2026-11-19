import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { expect, test } from "vitest";

const html = readFileSync(resolve(__dirname, "../index.html"), "utf8");
const css = readFileSync(resolve(__dirname, "style.css"), "utf8");

test("index has the landscape-only gate with Korean guidance", () => {
  expect(html).toContain('id="rotate-gate"');
  expect(html).toContain("휴대폰을 가로로 돌려 주세요");
});

test("touch devices in portrait hide the app and show the gate", () => {
  const block = css.slice(css.indexOf("@media (orientation: portrait) and (pointer: coarse)"));
  expect(block).toMatch(/body > :not\(#rotate-gate\)\s*\{\s*display:\s*none !important;/);
  expect(block).toMatch(/#rotate-gate\s*\{[^}]*display:\s*flex/);
});
