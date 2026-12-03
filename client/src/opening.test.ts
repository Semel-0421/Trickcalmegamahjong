import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { playOpening } from "./opening";

const head = (ok: boolean, type = "video/mp4") =>
  vi.fn().mockResolvedValue({ ok, headers: new Headers({ "content-type": type }) });
const tick = () => new Promise((r) => setTimeout(r, 0));

describe("playOpening", () => {
  beforeEach(() => {
    vi.spyOn(HTMLMediaElement.prototype, "play").mockResolvedValue(undefined);
  });
  afterEach(() => {
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
    document.body.innerHTML = "";
  });

  it("skips on HEAD 404", async () => {
    vi.stubGlobal("fetch", head(false));
    await playOpening();
    expect(document.querySelector(".opening")).toBeNull();
  });

  it("skips when fetch throws", async () => {
    vi.stubGlobal("fetch", vi.fn().mockRejectedValue(new Error("x")));
    await playOpening();
    expect(document.querySelector(".opening")).toBeNull();
  });

  it("plays after tap, ignores keys, ends on ended", async () => {
    vi.stubGlobal("fetch", head(true));
    let done = false;
    const p = playOpening().then(() => { done = true; });
    await tick();
    const btn = document.querySelector<HTMLButtonElement>(".opening-start")!;
    expect(btn).not.toBeNull();
    expect(done).toBe(false);
    btn.click();
    const video = document.querySelector<HTMLVideoElement>("video.opening-video")!;
    expect(video).not.toBeNull();
    expect(video.hasAttribute("controls")).toBe(false);
    document.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true }));
    await tick();
    expect(done).toBe(false);
    video.dispatchEvent(new Event("ended"));
    await p;
    expect(done).toBe(true);
    expect(document.querySelector(".opening")).toBeNull();
  });

  it("starts on the background and skips on the next background click", async () => {
    vi.stubGlobal("fetch", head(true));
    const done = playOpening();
    await tick();
    const overlay = document.querySelector<HTMLElement>(".opening")!;
    overlay.click();
    expect(overlay.querySelector("video")).not.toBeNull();
    overlay.click();
    await done;
    expect(overlay.isConnected).toBe(false);
  });

  it("ends on error", async () => {
    vi.stubGlobal("fetch", head(true));
    const p = playOpening();
    await tick();
    document.querySelector<HTMLButtonElement>(".opening-start")!.click();
    document.querySelector("video")!.dispatchEvent(new Event("error"));
    await p;
    expect(document.querySelector(".opening")).toBeNull();
  });
});
