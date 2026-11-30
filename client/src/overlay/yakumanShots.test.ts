import { afterEach, describe, expect, it, vi } from "vitest";
import { playYakuman, THEMES, TITLE_MS, SKIP_AFTER_MS, type YakumanPlan } from "./yakumanFx";
import { loadShots, SHOT_WAIT_MS, shotTimeline, yakumanMode, type Shot } from "./yakumanShots";

afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
  document.body.replaceChildren();
});

const t01 = THEMES.find(t => t.id === "T01")!;
const plan = (): YakumanPlan => ({ theme: t01, names: ["코쿠시무소"], double: false });
const hand = () => document.createElement("div");
const fx = () => document.querySelector<HTMLElement>(".yakuman-fx")!;
const images = () => t01.shots!.map(() => new Image());

describe("shot timeline", () => {
  it("T01 hybrid is three shots of about 5 s", () => {
    const { starts, total } = shotTimeline(t01.shots!);
    expect(t01.shots!.map(s => s.img)).toEqual(["T01-A", "T01-B", "T01-C"]);
    expect(starts).toEqual([0, 2000, 3600]);
    expect(total).toBe(5000);
  });
  it("sums durations", () => {
    const shots: Shot[] = [{ img: "a", ms: 100 }, { img: "b", ms: 250 }];
    expect(shotTimeline(shots)).toEqual({ starts: [0, 100], total: 350 });
  });
});

describe("yakumanMode", () => {
  it("defaults to hybrid and switches with the query", () => {
    expect(yakumanMode("")).toBe("hybrid");
    expect(yakumanMode("?yakumanMode=video")).toBe("video");
    expect(yakumanMode("?yakumanMode=hybrid")).toBe("hybrid");
    expect(yakumanMode("?yakumanMode=bogus")).toBe("hybrid");
  });
});

describe("loadShots", () => {
  it("is null without shots", async () => {
    expect(await loadShots(undefined, "/")).toBeNull();
  });
  it("is null when an image fails", async () => {
    class Fail { onload: () => void = () => {}; onerror: () => void = () => {}; set src(_: string) { queueMicrotask(() => this.onerror()); } }
    vi.stubGlobal("Image", Fail);
    expect(await loadShots(t01.shots, "/")).toBeNull();
  });
  it("is null when images are not ready within 1 s", async () => {
    vi.useFakeTimers();
    class Never { onload: () => void = () => {}; onerror: () => void = () => {}; set src(_: string) {} }
    vi.stubGlobal("Image", Never);
    const result = loadShots(t01.shots, "/");
    await vi.advanceTimersByTimeAsync(SHOT_WAIT_MS);
    expect(await result).toBeNull();
  });
  it("resolves with all images when they load", async () => {
    class Ok { onload: () => void = () => {}; onerror: () => void = () => {}; set src(_: string) { queueMicrotask(() => this.onload()); } }
    vi.stubGlobal("Image", Ok);
    expect((await loadShots(t01.shots, "/"))?.images).toHaveLength(3);
  });
});

describe("playYakuman hybrid", () => {
  const options = (hybrid: ReturnType<typeof images> | null, clip: HTMLVideoElement | null = null) => ({
    clip: Promise.resolve(clip), hybrid: Promise.resolve(hybrid ? { images: hybrid } : null),
    art: () => document.createElement("div"), hand, reducedMotion: false,
  });

  it("steps through the shots for 5 s, then the 3 s title card", async () => {
    vi.useFakeTimers();
    const done = playYakuman(document.body, plan(), options(images()));
    await vi.advanceTimersByTimeAsync(10);
    expect(fx().querySelector(".yakuman-stage")?.getAttribute("data-mode")).toBe("hybrid");
    expect(fx().querySelector<HTMLElement>(".yakuman-shot")?.dataset.shot).toBe("T01-A");
    await vi.advanceTimersByTimeAsync(2000);
    expect(fx().querySelector<HTMLElement>(".yakuman-shot")?.dataset.shot).toBe("T01-B");
    await vi.advanceTimersByTimeAsync(1600);
    expect(fx().querySelector<HTMLElement>(".yakuman-shot")?.dataset.shot).toBe("T01-C");
    await vi.advanceTimersByTimeAsync(1400);
    expect(fx().dataset.phase).toBe("title");
    await vi.advanceTimersByTimeAsync(TITLE_MS);
    await done;
    expect(fx()).toBeNull();
  });

  it("can be skipped from 3 s", async () => {
    vi.useFakeTimers();
    const done = playYakuman(document.body, plan(), options(images()));
    await vi.advanceTimersByTimeAsync(SKIP_AFTER_MS - 100);
    fx().click();
    await vi.advanceTimersByTimeAsync(0);
    expect(fx().dataset.phase).toBeUndefined();
    await vi.advanceTimersByTimeAsync(200);
    fx().click();
    await vi.advanceTimersByTimeAsync(0);
    expect(fx().dataset.phase).toBe("title");
    await vi.advanceTimersByTimeAsync(TITLE_MS);
    await done;
  });

  it("falls back to the video clip when images failed, then to generic", async () => {
    vi.useFakeTimers();
    const v = document.createElement("video");
    v.play = vi.fn(async () => {});
    let done = playYakuman(document.body, plan(), options(null, v));
    await vi.advanceTimersByTimeAsync(0);
    expect(fx().querySelector(".yakuman-stage")?.getAttribute("data-mode")).toBe("clip");
    await vi.advanceTimersByTimeAsync(20000);
    await done;
    done = playYakuman(document.body, plan(), options(null));
    await vi.advanceTimersByTimeAsync(0);
    expect(fx().querySelector(".yakuman-stage")?.getAttribute("data-mode")).toBe("generic");
    await vi.advanceTimersByTimeAsync(20000);
    await done;
  });

  it("video mode (no hybrid promise) keeps the clip", async () => {
    vi.useFakeTimers();
    const v = document.createElement("video");
    v.play = vi.fn(async () => {});
    const done = playYakuman(document.body, plan(), { clip: Promise.resolve(v), art: () => document.createElement("div"), hand, reducedMotion: false });
    await vi.advanceTimersByTimeAsync(0);
    expect(fx().querySelector(".yakuman-stage")?.getAttribute("data-mode")).toBe("clip");
    await vi.advanceTimersByTimeAsync(20000);
    await done;
  });
});
