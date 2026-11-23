import { afterEach, describe, expect, it, vi } from "vitest";
import { BgmDirector, clampVolume, createBgm, FADE_RIICHI_RESTART, FADE_SCENE } from "./bgm";
import type { Event } from "../protocol/Event";
import type { PlayerView } from "../protocol/PlayerView";

const manifest = { title: "title", base: ["furry_forest", "candyfloss"], riichi: ["r1", "r2", "r3", "r4"] };
const view = (wind: number, riichi = [false, false, false, false]) =>
  ({ round: [wind, 1], riichi } as unknown as PlayerView);
const dealt = { Dealt: {} } as unknown as Event;
const riichi = (seat: number) => ({ RiichiAccepted: { seat } }) as unknown as Event;

describe("BgmDirector", () => {
  it("plays the title on the lobby and only once", () => {
    const d = new BgmDirector(manifest);
    expect(d.screen("lobby")).toEqual({ track: "title", fade: FADE_SCENE, restart: false });
    expect(d.screen("room")).toBeNull();
  });

  it("picks the base track by round wind: east furry_forest, south candyfloss, west candyfloss", () => {
    const d = new BgmDirector(manifest);
    d.screen("lobby");
    expect(d.update(view(27), [dealt])?.track).toBe("furry_forest");
    expect(d.update(view(27), [dealt])).toBeNull(); // same wind: keeps looping, no restart
    expect(d.update(view(28), [dealt])).toEqual({ track: "candyfloss", fade: FADE_SCENE, restart: false });
    expect(d.update(view(29), [dealt])?.track ?? d.current).toBe("candyfloss");
  });

  it("first riichi crossfades from base, a later riichi restarts with a different track", () => {
    let r = 0;
    const d = new BgmDirector(manifest, () => (r++ % 4) / 4);
    d.update(view(27), [dealt]);
    const first = d.update(view(27), [riichi(1)])!;
    expect(manifest.riichi).toContain(first.track);
    expect(first).toMatchObject({ fade: FADE_SCENE, restart: true });
    for (let i = 0; i < 8; i++) {
      const prev = d.current;
      const next = d.update(view(27), [riichi(2)])!;
      expect(next.track).not.toBe(prev);
      expect(next).toMatchObject({ fade: FADE_RIICHI_RESTART, restart: true });
    }
  });

  it("next hand returns to the base track", () => {
    const d = new BgmDirector(manifest);
    d.update(view(27), [dealt]);
    d.update(view(27), [riichi(0)]);
    expect(d.update(view(27), [dealt])).toEqual({ track: "furry_forest", fade: FADE_SCENE, restart: false });
  });

  it("joining mid-hand after a riichi goes straight to a riichi track", () => {
    const d = new BgmDirector(manifest);
    d.update(view(27, [false, true, false, false]), []);
    expect(d.mode).toBe("riichi");
  });

  it("back to the lobby after a game plays the title again", () => {
    const d = new BgmDirector(manifest);
    d.update(view(28), [dealt]);
    expect(d.screen("gameover")?.track).toBe("title");
  });
});

describe("volume and production", () => {
  afterEach(() => vi.restoreAllMocks());

  it("clamps the master volume to 0..1", () => {
    expect(clampVolume(-1)).toBe(0);
    expect(clampVolume(2)).toBe(1);
    expect(clampVolume(0.4)).toBe(0.4);
    expect(clampVolume(Number.NaN)).toBe(1);
  });

  it("production build makes no fetch", () => {
    const f = vi.spyOn(globalThis, "fetch");
    const bgm = createBgm(false);
    bgm.screen("lobby");
    bgm.update(view(27), [dealt]);
    bgm.setMasterVolume(0.5);
    expect(f).not.toHaveBeenCalled();
  });
});
