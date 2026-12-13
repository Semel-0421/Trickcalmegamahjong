import { afterEach, describe, expect, it, vi } from "vitest";
import {
  BgmDirector, BgmPlayer, BGM_CREDIT_KO, clampVolume, createBgm, creditLine, FADE_RIICHI_RESTART, FADE_SCENE,
} from "./bgm";
import type { Event } from "../protocol/Event";
import type { PlayerView } from "../protocol/PlayerView";

const manifest = { title: "title", base: ["game_a", "game_b"], riichi: ["r1", "r2", "r3", "r4"] };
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

  it("picks a random game track per hand start, never the same twice in a row", () => {
    let r = 0;
    const d = new BgmDirector(manifest, () => (r++ % 2) / 2);
    d.screen("lobby");
    const first = d.update(view(27), [dealt])!;
    expect(manifest.base).toContain(first.track);
    expect(first).toEqual({ track: first.track, fade: FADE_SCENE, restart: false });
    for (let i = 0; i < 6; i++) {
      const prev = d.current;
      expect(d.update(view(27), [dealt])!.track).not.toBe(prev);
    }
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
    const next = d.update(view(27), [dealt])!;
    expect(manifest.base).toContain(next.track);
    expect(d.mode).toBe("base");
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

  it("disabled createBgm makes no fetch", () => {
    const f = vi.spyOn(globalThis, "fetch");
    const bgm = createBgm(false);
    bgm.screen("lobby");
    bgm.update(view(27), [dealt]);
    bgm.setMasterVolume(0.5);
    expect(f).not.toHaveBeenCalled();
  });

  it("creditLine prefers the manifest Korean credit", () => {
    expect(creditLine(null)).toBe(BGM_CREDIT_KO);
    expect(creditLine({ title: "t", base: [], riichi: [], credits: { ko: "팬 편곡" } })).toBe("팬 편곡");
  });
});

it("loads only the latest suspended or muted track and bounds the decoded cache", async () => {
  const start = vi.fn();
  const decode = vi.fn(async () => ({ duration: 60 }));
  const gain = { value: 1, cancelScheduledValues: vi.fn(), setValueAtTime: vi.fn(), linearRampToValueAtTime: vi.fn() };
  const ctx = {
    state: "suspended", onstatechange: () => {}, decodeAudioData: decode,
    createGain: () => ({ gain, connect: vi.fn() }),
    createBufferSource: () => ({ start, stop: vi.fn(), connect: (node: unknown) => node }),
  };
  const fetch = vi.fn(async () => ({ ok: true, arrayBuffer: async () => new ArrayBuffer(1),
    json: async () => ({ loopStart: 0, loopEnd: 30 }) }));
  vi.stubGlobal("fetch", fetch);
  vi.stubGlobal("AudioContext", class { constructor() { return ctx; } });
  const track = (name: string) => ({ track: name, restart: false, fade: 1 });
  try {
    const player = new BgmPlayer("/test/");
    await player.play(track("title"));
    player.setVolume(0);
    ctx.state = "running";
    ctx.onstatechange();
    await player.play(track("game"));
    expect(fetch).not.toHaveBeenCalled();
    player.setVolume(1);
    await vi.waitFor(() => expect(start).toHaveBeenCalledOnce());
    expect(fetch).toHaveBeenCalledWith("/test/game.ogg");
    await player.play(track("second"));
    await player.play(track("third"));
    await player.play(track("second"));
    expect(decode).toHaveBeenCalledTimes(3);
    await player.play(track("game"));
    expect(decode).toHaveBeenCalledTimes(4);
  } finally {
    vi.unstubAllGlobals();
  }
});
