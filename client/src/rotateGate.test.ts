import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { expect, test } from "vitest";
import { readStyleCss } from "./styleSource";
import { shouldShowRotateGate, watchRotateGate } from "./rotateGate";

const html = readFileSync(resolve(__dirname, "../index.html"), "utf8");
const css = readStyleCss();

test("index has the landscape-only gate with Korean guidance", () => {
  expect(html).toContain('id="rotate-gate"');
  expect(html).toContain("휴대폰을 가로로 돌려 주세요");
});

test("gate is shown on every screen in portrait on a coarse pointer", () => {
  const screens = ["lobby", "room", "table", "gameover"];
  for (const screen of screens) {
    for (const portrait of [true, false]) {
      for (const coarse of [true, false]) {
        expect(shouldShowRotateGate(screen, portrait, coarse)).toBe(portrait && coarse);
      }
    }
  }
});

function fakeQuery(initial: Record<string, boolean>) {
  const state = { ...initial };
  const listeners = new Map<string, Array<() => void>>();
  const query = (media: string) => ({
    get matches() { return state[media]; },
    addEventListener: (_: string, fn: () => void) => listeners.set(media, [...(listeners.get(media) ?? []), fn]),
  }) as unknown as MediaQueryList;
  const set = (media: string, value: boolean) => {
    state[media] = value;
    listeners.get(media)?.forEach(fn => fn());
  };
  return { query, set };
}

test("rotating updates the attribute at once and every screen is gated", () => {
  const media = fakeQuery({ "(orientation: portrait)": true, "(pointer: coarse)": true });
  const body = document.createElement("body");
  const update = watchRotateGate(body, media.query);
  expect(body.dataset.rotateGate).toBe("on");
  update("lobby");
  expect(body.dataset.rotateGate).toBe("on");
  update("room");
  expect(body.dataset.rotateGate).toBe("on");
  update("table");
  expect(body.dataset.rotateGate).toBe("on");
  media.set("(orientation: portrait)", false);
  expect(body.dataset.rotateGate).toBe("off");
  media.set("(orientation: portrait)", true);
  expect(body.dataset.rotateGate).toBe("on");
  update("lobby");
  expect(body.dataset.rotateGate).toBe("on");
  media.set("(orientation: portrait)", false);
  expect(body.dataset.rotateGate).toBe("off");
});

test("a mouse desktop in a tall window never shows the gate", () => {
  const media = fakeQuery({ "(orientation: portrait)": true, "(pointer: coarse)": false });
  const body = document.createElement("body");
  watchRotateGate(body, media.query)("table");
  expect(body.dataset.rotateGate).toBe("off");
});

test("css hides the app only while the gate attribute is on, not by media query alone", () => {
  expect(css).toMatch(/body\[data-rotate-gate="on"\] > :not\(#rotate-gate\)\s*\{\s*display:\s*none !important;/);
  expect(css).toMatch(/body\[data-rotate-gate="on"\] #rotate-gate\s*\{[^}]*display:\s*flex/);
  expect(css).not.toMatch(/@media \(orientation: portrait\) and \(pointer: coarse\)\s*\{\s*[^}]*body > :not\(#rotate-gate\)/);
});
