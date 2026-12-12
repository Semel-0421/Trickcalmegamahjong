import { afterEach, expect, test, vi } from "vitest";
import { setAccount } from "../account";
import { setProgress } from "../progression";
import { initialState } from "../state";
import type { AppState } from "../state";
import { render } from "./render";

// jsdom has no View Transitions; tests install a stand-in.
const doc = document as unknown as { startViewTransition?: (update: () => void) => unknown };
afterEach(() => { doc.startViewTransition = undefined; });

const loading = (screen: AppState["screen"]): AppState => ({ ...initialState, screen });

test("changing screens fades through a view transition", () => {
  const root = document.createElement("div");
  render(loading("room"), root, () => true, "t", () => {});
  const start = vi.fn((update: () => void) => { update(); return { ready: Promise.resolve() }; });
  doc.startViewTransition = start;
  render(loading("table"), root, () => true, "t", () => {});
  expect(start).toHaveBeenCalledTimes(1);
  expect(root.dataset.screen).toBe("table");
});

test("re-rendering the same screen does not fade", () => {
  const root = document.createElement("div");
  render(loading("table"), root, () => true, "t", () => {});
  const start = vi.fn((update: () => void) => { update(); return { ready: Promise.resolve() }; });
  doc.startViewTransition = start;
  render(loading("table"), root, () => true, "t", () => {});
  expect(start).not.toHaveBeenCalled();
});

test("a stale swap from an earlier fade is dropped", () => {
  const root = document.createElement("div");
  render(loading("room"), root, () => true, "t", () => {});
  let pending: (() => void) | undefined;
  doc.startViewTransition = update => { pending = update; return { ready: Promise.resolve() }; };
  render(loading("table"), root, () => true, "t", () => {});
  doc.startViewTransition = undefined;
  render(loading("table"), root, () => true, "t", () => {});
  const latest = root.querySelector("main");
  pending!();
  expect(root.querySelector("main")).toBe(latest);
});

test("repeated lobby visits release nickname and account panel subscriptions on exit", () => {
  const root = document.createElement("div");
  document.body.append(root);
  const show = (screen: AppState["screen"]) => render(loading(screen), root, () => true, "t", () => {});
  const stale = vi.fn();
  try {
    for (let i = 0; i < 10; i++) {
      show("lobby");
      root.querySelector("#nickname")!.addEventListener("input", stale);
      vi.spyOn(root.querySelector(".home-account")!, "replaceChildren").mockImplementation(stale);
      show("room");
    }
    show("lobby");
    const current = vi.fn();
    root.querySelector("#nickname")!.addEventListener("input", current);
    setAccount(null);
    setProgress(null);
    expect(current).toHaveBeenCalledTimes(1);
    expect(stale).not.toHaveBeenCalled();
  } finally {
    show("room");
    root.remove();
  }
});
