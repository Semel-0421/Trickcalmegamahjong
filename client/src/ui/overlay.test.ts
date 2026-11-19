import { afterEach, expect, test, vi } from "vitest";
import { domOverlay } from "./overlay";

afterEach(() => {
  vi.useRealTimers();
  document.body.replaceChildren();
});

test("call popup lives on body, survives the stage being rebuilt and removes itself", async () => {
  vi.useFakeTimers();
  const stage = document.createElement("div");
  stage.className = "table-stage";
  document.body.append(stage);
  const overlay = domOverlay(() => document.querySelector<HTMLElement>(".table-stage"));
  const done = overlay.callPopup(1, "깡");
  const popup = document.body.querySelector<HTMLElement>(".table-popup")!;
  expect(popup.textContent).toBe("깡");
  expect(popup.style.getPropertyValue("--popup-scale")).toBe("1.3");
  stage.remove(); // a re-render drops the old screen
  expect(popup.isConnected).toBe(true);
  await vi.advanceTimersByTimeAsync(700);
  await done;
  expect(document.querySelector(".table-popup")).toBeNull();
});

test("riichi cut-in lasts 900 ms and other cut-ins are placeholders", async () => {
  vi.useFakeTimers();
  const overlay = domOverlay(() => null);
  let riichiDone = false;
  void overlay.cutIn(0, "riichi").then(() => { riichiDone = true; });
  await vi.advanceTimersByTimeAsync(899);
  expect(riichiDone).toBe(false);
  await vi.advanceTimersByTimeAsync(2);
  expect(riichiDone).toBe(true);
  const win = overlay.winScreen({ DoraRevealed: 1 }, 1, 0);
  await vi.advanceTimersByTimeAsync(1);
  await win;
});
