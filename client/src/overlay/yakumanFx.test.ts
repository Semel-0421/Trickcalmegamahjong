import { readFileSync, statSync } from "node:fs";
import { afterEach, describe, expect, it, onTestFinished, vi } from "vitest";
import type { WinResult } from "../protocol/WinResult";
import type { Yaku } from "../protocol/Yaku";
import { daichiseiWin, daisangenWin, daisharinWin, doubleYakumanWin, kokushiWin, yakumanWin } from "../scene/fixtures";
import * as settings from "../ui/settings";
import * as tierFx from "./winTierFx";
import { makeWinScreen, yakuName } from "./winScreen";
import {
  CLIP_WAIT_MS, LEAD_MS, loadThemeClip, playYakuman, resolveYakuman, SKIP_AFTER_MS, THEMES, TITLE_MS,
  type ThemeClip, type YakumanPlan,
} from "./yakumanFx";

afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
  document.body.replaceChildren();
});

const result = (...yaku: [Yaku, number][]): WinResult => ({
  yaku, dora: 0, red: 0, ura: 0, honba_han: 0, han: yaku.reduce((s, [, h]) => s + h, 0), fu: 30, base: 0,
});
const resolve = (...yaku: [Yaku, number][]) => resolveYakuman(result(...yaku), yakuName);
const clip: ThemeClip = { webm: "a.webm", mp4: "a.mp4", poster: "a.png", ms: 6000 };
const plan = (id = "T01", withClip = true): YakumanPlan => {
  const theme = THEMES.find(t => t.id === id)!;
  return { theme: { ...theme, clip: withClip ? clip : null }, names: ["국사무쌍"], multiple: 1 };
};
const hand = () => {
  const row = document.createElement("div");
  row.className = "presentation-hand";
  row.innerHTML = '<span class="tile"></span><span class="tile"></span>';
  return row;
};
const video = () => {
  const v = document.createElement("video");
  v.play = vi.fn(async () => {});
  return v;
};
const fx = () => document.querySelector<HTMLElement>(".yakuman-fx")!;
const options = (clipReady: Promise<HTMLVideoElement | null>, reducedMotion = false) =>
  ({ clip: clipReady, art: () => document.createElement("div"), hand, reducedMotion });

describe("resolveYakuman", () => {
  it("looks a yakuman up by its theme", () => {
    expect(resolve(["Kokushi", 13])?.theme.id).toBe("T01");
    expect(resolve(["Daisangen", 13])?.theme.id).toBe("T03");
    expect(resolve(["Tenhou", 13])?.theme.id).toBe("T10");
  });
  it("gives excluded yakuman no layer", () => {
    expect(resolve(["Daisharin", 13])).toBeNull();
    expect(resolve(["Bolttagu", 13])).toBeNull();
    expect(resolve(["SevenSisters", 13])).toBeNull();
    expect(resolve(["Riichi", 1])).toBeNull();
  });
  it("maps 대칠성 to T05 with its own title and a double stamp", () => {
    const plan = resolve(["Daichisei", 26])!;
    expect(plan.theme.id).toBe("T05");
    expect(plan.names).toEqual(["대칠성"]);
    expect(plan.multiple).toBe(2);
  });
  it("picks the presented theme but names the excluded yakuman too, as a double", () => {
    const plan = resolve(["Daisharin", 13], ["Kokushi", 13])!;
    expect(plan.theme.id).toBe("T01");
    expect(plan.names).toEqual(["국사무쌍", "대차륜"]);
    expect(plan.multiple).toBe(2);
  });
  it("points a variant at its base theme with its own title", () => {
    expect(resolve(["Kokushi13", 13])).toMatchObject({ names: ["국사무쌍 13면"], theme: { id: "T01" } });
    expect(resolve(["SuuankouTanki", 13])).toMatchObject({ names: ["스안커 단기"], theme: { id: "T02" } });
    expect(resolve(["Daisuushii", 13])).toMatchObject({ names: ["대사희"], theme: { id: "T04" } });
    expect(resolve(["JunseiRyuuiisou", 26])).toMatchObject({ names: ["순정녹일색"], theme: { id: "T06" }, multiple: 2 });
    expect(resolve(["JunseiChuuren", 13])).toMatchObject({ names: ["순정구련보등"], theme: { id: "T08" } });
  });
  it("takes the higher theme and lists every name for two yakuman, as a double", () => {
    const plan = resolve(["Tsuuiisou", 13], ["Daisangen", 13])!;
    expect(plan.theme.id).toBe("T03");
    expect(plan.names).toEqual(["대삼원", "자일색"]);
    expect(plan.multiple).toBe(2);
  });
  it("registers ten themes with both video formats and a poster within the asset limit", () => {
    expect(THEMES.map(t => t.id)).toHaveLength(10);
    for (const { clip } of THEMES) {
      expect(clip).not.toBeNull();
      expect(clip!.ms).toBe(10_000);
      for (const url of [clip!.webm, clip!.mp4, clip!.poster]) {
        const { size } = statSync(`public/${url.replace(import.meta.env.BASE_URL, "")}`);
        expect(size).toBeGreaterThan(0);
        expect(size).toBeLessThan(5_000_000);
      }
    }
  });
});

describe("loadThemeClip", () => {
  it("releases sources on timeout and cancels the deadline on success", async () => {
    vi.useFakeTimers();
    const load = vi.spyOn(HTMLMediaElement.prototype, "load").mockImplementation(() => {});
    const pause = vi.spyOn(HTMLMediaElement.prototype, "pause").mockImplementation(() => {});
    const schedule = vi.spyOn(globalThis, "setTimeout");
    const cancel = vi.spyOn(globalThis, "clearTimeout");
    try {
      const pending = loadThemeClip(clip);
      const deadline = schedule.mock.calls.findIndex(([, ms]) => ms === CLIP_WAIT_MS);
      expect(deadline).toBeGreaterThanOrEqual(0);
      const v = load.mock.contexts[0] as HTMLVideoElement;
      expect(v.querySelectorAll("source")).toHaveLength(2);
      v.dispatchEvent(new Event("canplay"));
      expect(await pending).toBe(v);
      expect(cancel).toHaveBeenCalledWith(schedule.mock.results[deadline].value);
      const late = loadThemeClip(clip);
      const abandoned = load.mock.contexts[1] as HTMLVideoElement;
      await vi.advanceTimersByTimeAsync(CLIP_WAIT_MS);
      expect(await late).toBeNull();
      expect(abandoned.querySelectorAll("source")).toHaveLength(0);
      expect(pause).toHaveBeenCalledOnce();
    } finally {
      schedule.mockRestore();
      cancel.mockRestore();
      load.mockRestore();
      pause.mockRestore();
    }
  });

  it("is null without a clip and when the clip is not ready within 1 s", async () => {
    vi.useFakeTimers();
    expect(await loadThemeClip(null)).toBeNull();
    const late = loadThemeClip(clip);
    await vi.advanceTimersByTimeAsync(CLIP_WAIT_MS);
    expect(await late).toBeNull();
  });
});

describe("playYakuman", () => {
  it("falls back to the generic presentation when the clip is late", async () => {
    vi.useFakeTimers();
    const done = playYakuman(document.body, plan(), options(Promise.resolve(null)));
    await vi.advanceTimersByTimeAsync(0);
    expect(fx().querySelector(".yakuman-stage")?.getAttribute("data-mode")).toBe("generic");
    expect(fx().querySelector("video")).toBeNull();
    await vi.advanceTimersByTimeAsync(10000);
    await done;
  });

  it("plays the clip and allows no skip before 3 s", async () => {
    vi.useFakeTimers();
    const done = playYakuman(document.body, plan(), options(Promise.resolve(video())));
    await vi.advanceTimersByTimeAsync(SKIP_AFTER_MS - 100);
    expect(fx().querySelector(".yakuman-stage")?.getAttribute("data-mode")).toBe("clip");
    fx().click();
    document.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter" }));
    await vi.advanceTimersByTimeAsync(0);
    expect(fx().dataset.phase).toBeUndefined();
    expect(fx().querySelector(".yakuman-clip")).not.toBeNull();
    await vi.advanceTimersByTimeAsync(20000);
    await done;
  });

  it("skips to the title card, with the hand, from 3 s on (tap or Enter), never past it", async () => {
    for (const how of ["click", "enter"]) {
      vi.useFakeTimers();
      const done = playYakuman(document.body, plan(), options(Promise.resolve(video())));
      await vi.advanceTimersByTimeAsync(SKIP_AFTER_MS);
      if (how === "click") fx().click();
      else document.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter" }));
      await vi.advanceTimersByTimeAsync(0);
      expect(fx().dataset.phase).toBe("title");
      expect(fx().querySelector(".yakuman-name")?.textContent).toBe("국사무쌍");
      expect(fx().querySelector(".yakuman-stamp")?.textContent).toBe("역만");
      expect(fx().querySelectorAll(".presentation-hand .tile")).toHaveLength(2);
      await vi.advanceTimersByTimeAsync(TITLE_MS);
      await done;
      expect(document.querySelector(".yakuman-fx")).toBeNull();
      vi.useRealTimers();
    }
  });

  it("cannot dismiss the title card early", async () => {
    vi.useFakeTimers();
    const done = playYakuman(document.body, plan(), options(Promise.resolve(video())));
    await vi.advanceTimersByTimeAsync(SKIP_AFTER_MS);
    fx().click();
    await vi.advanceTimersByTimeAsync(0);
    await vi.advanceTimersByTimeAsync(TITLE_MS - 1);
    fx().click();
    fx().dispatchEvent(new PointerEvent("pointerdown", { bubbles: true }));
    document.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter" }));
    expect(fx().dataset.phase).toBe("title");
    await vi.advanceTimersByTimeAsync(1);
    await done;
    expect(document.querySelector(".yakuman-fx")).toBeNull();
  });

  it("with reduced motion shows the poster for 2 s, then a static title card", async () => {
    vi.useFakeTimers();
    const done = playYakuman(document.body, plan(), options(Promise.resolve(video()), true));
    await vi.advanceTimersByTimeAsync(1900);
    expect(fx().querySelector(".yakuman-poster")).not.toBeNull();
    expect(fx().querySelector("video")).toBeNull();
    await vi.advanceTimersByTimeAsync(100);
    expect(fx().dataset.phase).toBe("title");
    const css = readFileSync("src/styles/table.css", "utf8");
    expect(css).toMatch(/prefers-reduced-motion[\s\S]*\.yakuman-title \{ animation: none; \}/);
    await vi.advanceTimersByTimeAsync(TITLE_MS);
    await done;
  });

  it("stamps a dealer's thirteen-sided kokushi as triple yakuman", async () => {
    vi.useFakeTimers();
    const triple = resolve(["Tenhou", 13], ["Kokushi13", 26])!;
    const done = playYakuman(document.body, triple, options(Promise.resolve(null)));
    await vi.advanceTimersByTimeAsync(LEAD_MS + 3600);
    expect(fx().querySelector(".yakuman-stamp")?.textContent).toBe("3배 역만");
    await vi.advanceTimersByTimeAsync(TITLE_MS);
    await done;
  });

  it("stamps 더블 역만 and lists both names", async () => {
    vi.useFakeTimers();
    const double = { ...plan("T03", false), names: ["대삼원", "자일색"], multiple: 2 };
    const done = playYakuman(document.body, double, options(Promise.resolve(null)));
    await vi.advanceTimersByTimeAsync(4000);
    expect(fx().querySelector(".yakuman-stamp")?.textContent).toBe("더블 역만");
    expect([...fx().querySelectorAll(".yakuman-name")].map(n => n.textContent)).toEqual(["대삼원", "자일색"]);
    await vi.advanceTimersByTimeAsync(TITLE_MS);
    await done;
  });

  it("sizes the title-card hand tiles at ~9.5% (PC) and 13% (phone) of the viewport height", () => {
    const css = readFileSync("src/styles/table.css", "utf8");
    expect(css).toMatch(/\.yakuman-title \.presentation-hand \.tile \{ width: min\(7\.2vh, 5\.2vw\)/);
    expect(css).toMatch(/max-height: 520px\)[\s\S]*width: min\(9\.8vh, 5\.2vw\)/);
    expect(css).toMatch(/\.yakuman-title \.presentation-hand \{[^}]*max-width: 90vw/);
  });

  it.each([false, true])("shows winner art in the generic band with low spec %s", async compact => {
    const mode = vi.spyOn(settings, "lowSpecOn").mockReturnValue(compact);
    onTestFinished(() => { mode.mockRestore(); });
    vi.useFakeTimers();
    const screen = makeWinScreen(() => document.body, async () => {}, () => 0, undefined, () => "디아나(왕년)");
    const done = screen(daisangenWin, 5, 0);
    await vi.advanceTimersByTimeAsync(LEAD_MS + 100);
    if (compact) {
      expect(document.querySelector(".compact-yakuman .yakuman-art img")?.getAttribute("src")).toContain("portraits/diana-prime.webp");
      expect(document.querySelector(".yakuman-pose")).toBeNull();
    } else {
      expect(document.querySelector<HTMLElement>(".yakuman-pose")?.style.backgroundImage).toContain("poses/diana-prime.webp");
    }
    await vi.advanceTimersByTimeAsync(7000);
    await done;
  });

  it("puts the gold band below the face and the winning hand under it", async () => {
    const css = readFileSync("src/styles/table.css", "utf8");
    expect(css.split("}").find(b => b.includes(".yakuman-band {"))).toMatch(/top: 66%/);
    expect(css).toMatch(/\.yakuman-band-hand \.presentation-hand \.tile \{ width: min\(5\.3vh/);
    vi.useFakeTimers();
    const done = playYakuman(document.body, plan("T03", false), options(Promise.resolve(null)));
    await vi.advanceTimersByTimeAsync(10);
    const stage = fx().querySelector(".yakuman-stage")!;
    const kids = [...stage.children].map(c => c.className);
    expect(kids).toEqual(["", "yakuman-band", "yakuman-band-hand"]);
    expect(stage.querySelectorAll(".yakuman-band-hand .tile")).toHaveLength(2);
    await vi.advanceTimersByTimeAsync(10000);
    await done;
  });

  it("sets the yakuman name to at least 10% of the viewport height", () => {
    const css = readFileSync("src/styles/table.css", "utf8");
    const rule = css.split("}").find(block => block.includes(".yakuman-name {"))!;
    expect(rule).toMatch(/min\(12vh, 14vw\)/);
  });
});

describe("win screen wiring", () => {
  const run = (event: ReturnType<typeof yakumanWin>, cutIn = vi.fn(async () => {})) => {
    const screen = makeWinScreen(() => document.body, cutIn, () => 0);
    return { cutIn, done: screen(event, 5, 0) };
  };

  it("starts the scene as the tier fade ends without repeating the cut-in delay", async () => {
    vi.useFakeTimers();
    const loaded = vi.spyOn(tierFx, "resolveWinFx").mockReturnValue({
      def: { duration: 2.4, layers: [] }, images: new Map(),
    });
    try {
      const screen = makeWinScreen(() => document.body, async () => {}, () => 0);
      const done = screen(daisangenWin, 5, 0, { tier: "t4" });
      await vi.advanceTimersByTimeAsync(2690);
      expect(fx()).toBeNull();
      await vi.advanceTimersByTimeAsync(32);
      expect(fx()).not.toBeNull();
      expect(document.querySelector(".win-tier-fx")).toBeNull();
      await vi.advanceTimersByTimeAsync(7000);
      await done;
    } finally {
      loaded.mockRestore();
    }
  });

  it("plays the generic layer for a yakuman without a clip: band, then the 3 s title card, 8 s total", async () => {
    vi.useFakeTimers();
    const { cutIn, done } = run(daisangenWin);
    const layer = document.querySelector<HTMLElement>(".round-presentation")!;
    expect(layer.dataset.yakuman).toBe("T03");
    await vi.advanceTimersByTimeAsync(LEAD_MS + 100);
    expect(cutIn).toHaveBeenCalledExactlyOnceWith(0, "win", 5, "tsumo_win", undefined, true);
    expect(layer.querySelector(".yakuman-stage")?.getAttribute("data-mode")).toBe("generic");
    await vi.advanceTimersByTimeAsync(5000 - LEAD_MS - 100);
    expect(layer.querySelector<HTMLElement>(".yakuman-fx")?.dataset.phase).toBe("title");
    expect(layer.querySelectorAll(".yakuman-title .tile").length).toBeGreaterThan(10);
    await vi.advanceTimersByTimeAsync(2999);
    expect(layer.isConnected).toBe(true);
    await vi.advanceTimersByTimeAsync(1);
    await done;
    expect(layer.isConnected).toBe(false);
  });

  it("shows 대칠성 with the double stamp and the 국사무쌍 13면 variant title", async () => {
    vi.useFakeTimers();
    // jsdom never loads images; force the video path so T01 does not wait out the hybrid preload.
    history.replaceState(null, "", "/?yakumanMode=video");
    const first = run(daichiseiWin);
    await vi.advanceTimersByTimeAsync(5000);
    expect(document.querySelector(".yakuman-name")?.textContent).toBe("대칠성");
    expect(document.querySelector(".yakuman-stamp")?.textContent).toBe("더블 역만");
    expect(document.querySelector(".round-presentation")?.getAttribute("data-yakuman")).toBe("T05");
    await vi.advanceTimersByTimeAsync(3000);
    await first.done;
    const second = run(kokushiWin);
    await vi.advanceTimersByTimeAsync(5000);
    expect(document.querySelector(".yakuman-name")?.textContent).toBe("국사무쌍 13면");
    await vi.advanceTimersByTimeAsync(3000);
    await second.done;
    history.replaceState(null, "", "/");
  });

  it("shows both names for a double yakuman", async () => {
    vi.useFakeTimers();
    const { done } = run(doubleYakumanWin);
    await vi.advanceTimersByTimeAsync(5000);
    expect(document.querySelectorAll(".yakuman-name")).toHaveLength(2);
    expect(document.querySelector(".yakuman-stamp")?.textContent).toBe("더블 역만");
    await vi.advanceTimersByTimeAsync(3000);
    await done;
  });

  it("keeps today's presentation for an excluded yakuman (대차륜): no layer, old cut-in call, 8 s", async () => {
    vi.useFakeTimers();
    const { cutIn, done } = run(daisharinWin);
    const layer = document.querySelector<HTMLElement>(".round-presentation")!;
    expect(layer.dataset.yakuman).toBeUndefined();
    await vi.advanceTimersByTimeAsync(7999);
    expect(document.querySelector(".yakuman-fx")).toBeNull();
    expect(cutIn).toHaveBeenCalledExactlyOnceWith(0, "win", 5, "tsumo_win");
    expect(layer.isConnected).toBe(true);
    await vi.advanceTimersByTimeAsync(1);
    await done;
    expect(layer.isConnected).toBe(false);
  });

  it("plays the T01 clip for kokushi, allows skip from 3 s, then the 3 s title card with the real hand", async () => {
    vi.useFakeTimers();
    vi.spyOn(HTMLMediaElement.prototype, "load").mockImplementation(function (this: HTMLMediaElement) {
      queueMicrotask(() => this.dispatchEvent(new Event("canplay")));
    });
    const play = vi.spyOn(HTMLMediaElement.prototype, "play").mockResolvedValue();
    const { done } = run(kokushiWin);
    const layer = document.querySelector<HTMLElement>(".round-presentation")!;
    await vi.advanceTimersByTimeAsync(LEAD_MS + 100);
    expect(layer.querySelector(".yakuman-stage")?.getAttribute("data-mode")).toBe("clip");
    expect(play).toHaveBeenCalled();
    const video = layer.querySelector("video")!;
    expect(video.poster).toContain("fx/yakuman/T01-poster.webp");
    expect([...video.querySelectorAll("source")].map(x => x.type)).toEqual(["video/webm", "video/mp4"]);
    await vi.advanceTimersByTimeAsync(SKIP_AFTER_MS - 100);
    layer.querySelector<HTMLElement>(".yakuman-fx")!.click();
    expect(layer.querySelector<HTMLElement>(".yakuman-fx")?.dataset.phase).toBeUndefined();
    await vi.advanceTimersByTimeAsync(100);
    layer.querySelector<HTMLElement>(".yakuman-fx")!.click();
    await vi.advanceTimersByTimeAsync(0);
    expect(layer.querySelector<HTMLElement>(".yakuman-fx")?.dataset.phase).toBe("title");
    expect(layer.querySelectorAll(".yakuman-title .tile").length).toBeGreaterThan(10);
    await vi.advanceTimersByTimeAsync(TITLE_MS);
    await done;
    vi.restoreAllMocks();
  });

  it("uses the final frame and the clip panel after a skip", async () => {
    vi.useFakeTimers();
    const v = video();
    v.pause = vi.fn();
    const done = playYakuman(document.body, plan("T01", true), options(Promise.resolve(v)));
    await vi.advanceTimersByTimeAsync(SKIP_AFTER_MS);
    fx().click();
    await vi.advanceTimersByTimeAsync(0);
    expect(v.pause).toHaveBeenCalled();
    const stage = fx().querySelector(".yakuman-stage")!;
    expect(stage.querySelector("video")).toBeNull();
    expect(stage.querySelector("img")?.getAttribute("src")).toBe(clip.poster);
    const card = stage.querySelector<HTMLElement>(".yakuman-title")!;
    expect(card.dataset.overlay).toBe("clip-panel");
    expect(card.style.getPropertyValue("--panel-y")).toBe("53%");
    expect(card.querySelector(".yakuman-name")?.textContent).toBe("국사무쌍");
    await vi.advanceTimersByTimeAsync(TITLE_MS);
    await done;
  });

  it("places the four-kans clip result above the character without a second row", async () => {
    vi.useFakeTimers();
    const t09 = THEMES.find(t => t.id === "T09")!;

    const p09: YakumanPlan = { theme: { ...t09, clip }, names: ["사깡쯔"], multiple: 1 };
    const done = playYakuman(document.body, p09, options(Promise.resolve(video())));
    await vi.advanceTimersByTimeAsync(SKIP_AFTER_MS);
    fx().click();
    await vi.advanceTimersByTimeAsync(0);
    const card = fx().querySelector<HTMLElement>(".yakuman-title")!;
    expect(card.style.getPropertyValue("--panel-y")).toBe("21%");
    expect(card.style.getPropertyValue("--panel-width")).toBe("64cqw");
    expect(fx().querySelector(".yakuman-tile-reflect")).toBeNull();
    expect(fx().querySelectorAll(".presentation-hand .tile")).toHaveLength(2);
    await vi.advanceTimersByTimeAsync(TITLE_MS);
    await done;
  });

});
