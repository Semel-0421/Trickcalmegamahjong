import { afterEach, describe, expect, it, vi } from "vitest";
import {
  currentMe, deleteAccount, fetchMe, fetchProviders, loginUrl, onAccountChange, postLogout, postNickname, setMe,
  statsSummary, validAccountNickname,
} from "./account";

const reply = (status: number, body?: unknown) =>
  vi.fn(async (..._args: unknown[]) => new Response(body === undefined ? null : JSON.stringify(body), { status }));

afterEach(() => { vi.unstubAllGlobals(); setMe(null); });

describe("validAccountNickname", () => {
  it("accepts 1-12 characters after trimming", () => {
    expect(validAccountNickname("트릭컬")).toBe(true);
    expect(validAccountNickname("  a  ")).toBe(true);
    expect(validAccountNickname("가".repeat(12))).toBe(true);
  });
  it("rejects empty, too long, control characters and html characters", () => {
    expect(validAccountNickname("   ")).toBe(false);
    expect(validAccountNickname("가".repeat(13))).toBe(false);
    expect(validAccountNickname("a\u0007b")).toBe(false);
    for (const bad of ["<", ">", "&", '"', "'"]) expect(validAccountNickname(`a${bad}b`)).toBe(false);
  });
});

describe("statsSummary", () => {
  it("shows a dash before the first game and a 2-decimal average after", () => {
    expect(statsSummary({ games: 0, firsts: 0, rank_sum: 0 })).toBe("대국 0 · 1등 0 · 평균 순위 -");
    expect(statsSummary({ games: 3, firsts: 1, rank_sum: 7 })).toBe("대국 3 · 1등 1 · 평균 순위 2.33");
  });
});

describe("api helpers", () => {
  it("providers fall back to both off when auth is disabled (404)", async () => {
    vi.stubGlobal("fetch", reply(404));
    expect(await fetchProviders()).toEqual({ google: false, kakao: false });
    vi.stubGlobal("fetch", reply(200, { google: true, kakao: false }));
    expect(await fetchProviders()).toEqual({ google: true, kakao: false });
  });
  it("me is null for 401 and parsed for 200", async () => {
    vi.stubGlobal("fetch", reply(401));
    expect(await fetchMe()).toBeNull();
    vi.stubGlobal("fetch", reply(200, { id: "a", nickname: null, stats: { games: 2, firsts: 1, rank_sum: 3 } }));
    expect(await fetchMe()).toEqual({ id: "a", nickname: null, stats: { games: 2, firsts: 1, rank_sum: 3 } });
  });
  it("nickname, logout and delete use the right verbs and report success", async () => {
    const f = reply(200, { nickname: "민" });
    vi.stubGlobal("fetch", f);
    expect(await postNickname("민")).toBe("민");
    expect(f.mock.calls[0]![0]).toBe("/me/nickname");
    expect(f.mock.calls[0]![1]).toMatchObject({ method: "POST", credentials: "same-origin" });
    vi.stubGlobal("fetch", reply(400));
    expect(await postNickname("<")).toBeNull();
    const g = reply(204);
    vi.stubGlobal("fetch", g);
    expect(await postLogout()).toBe(true);
    expect(await deleteAccount()).toBe(true);
    expect(g.mock.calls.map(c => (c[1] as RequestInit).method)).toEqual(["POST", "DELETE"]);
    vi.stubGlobal("fetch", vi.fn(async () => { throw new Error("offline"); }));
    expect(await deleteAccount()).toBe(false);
  });
  it("builds provider start urls", () => {
    expect(loginUrl("google")).toBe("/auth/google/start");
    expect(loginUrl("kakao")).toBe("/auth/kakao/start");
  });
});

describe("store", () => {
  it("notifies live listeners and drops dead ones", () => {
    let alive = true;
    const fn = vi.fn();
    onAccountChange(fn, () => alive);
    setMe({ id: "a", nickname: "x", stats: { games: 0, firsts: 0, rank_sum: 0 } });
    expect(fn).toHaveBeenCalledTimes(1);
    expect(currentMe()?.id).toBe("a");
    alive = false;
    setMe(null);
    setMe(null);
    expect(fn).toHaveBeenCalledTimes(1);
  });
});
