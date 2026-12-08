import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { ProfileStats } from "../../profile/api";

const fetchProfileStats = vi.fn();
vi.mock("../../profile/api", () => ({ fetchProfileStats: (...args: unknown[]) => fetchProfileStats(...args) }));

import { barSvg, donutSvg, lineSvg } from "./charts";
import { openProfileScreen } from "./profileScreen";

const NULL_RATES = {
  win: null, deal_in: null, riichi: null, call: null, tsumo: null, ron: null,
  win_riichi: null, win_dama: null, win_open: null, ron_riichi: null, ron_dama: null, ron_open: null,
  tsumo_riichi: null, tsumo_dama: null, tsumo_open: null, riichi_success: null, ippatsu: null, draw: null, dama: null,
};

const empty = (): ProfileStats => ({
  nickname: "하늘", title: null,
  rank: { rank_stage: 0, rank_name: "사도", rank_points: 0, next_promo_points: 100 },
  games: 0, places: [0, 0, 0, 0], avg_place: null, top2_rate: null, tobi_rate: null, rounds: 0,
  rates: { ...NULL_RATES }, avg_win_points: null, avg_deal_in_points: null, max_deal_in: null, max_renchan: null,
  avg_win_turn: null, han_buckets: {}, yaku: {}, recent_places: [], top_apostle: null,
});

const filled = (): ProfileStats => ({
  ...empty(),
  title: "꼬마 사도",
  games: 20, places: [6, 5, 5, 4], avg_place: 2.55, top2_rate: 0.55, tobi_rate: 0.05, rounds: 100,
  rates: { ...NULL_RATES, win: 0.2344, deal_in: 0.1, riichi: 0.15 },
  avg_win_points: 5200, max_deal_in: 12000, max_renchan: 3,
  han_buckets: { "1": 4, mangan: 2 }, yaku: { Riichi: 9, Tanyao: 3 },
  recent_places: [1, 2, 4, 3, 1], top_apostle: "알레",
});

const flush = async () => { for (let i = 0; i < 6; i++) await Promise.resolve(); };

beforeEach(() => fetchProfileStats.mockReset());
afterEach(() => document.body.replaceChildren());

describe("profile screen", () => {
  it("shows an empty state with dashes for a fresh account", async () => {
    fetchProfileStats.mockResolvedValue(empty());
    const screen = openProfileScreen();
    document.body.append(screen);
    await flush();
    expect(screen.textContent).toContain("아직 기록이 없습니다");
    expect(screen.querySelector("[data-stat=win]")!.textContent).toBe("—");
  });

  it("shows the career tab with average place and a donut", async () => {
    fetchProfileStats.mockResolvedValue(filled());
    const screen = openProfileScreen();
    document.body.append(screen);
    await flush();
    expect(screen.querySelector("[data-stat=avg_place]")!.textContent).toBe("2.55");
    expect(screen.querySelector("[data-stat=win]")!.textContent).toBe("23.44%");
    expect(screen.querySelector("svg.donut")).not.toBeNull();
    expect(screen.querySelector("svg.line-chart")).not.toBeNull();
    expect(screen.textContent).toContain("꼬마 사도");
  });

  it("refetches with opponents=human when the filter is clicked", async () => {
    fetchProfileStats.mockResolvedValue(filled());
    const screen = openProfileScreen();
    document.body.append(screen);
    await flush();
    expect(fetchProfileStats).toHaveBeenLastCalledWith({ opponents: "all", length: "all", recent: 10 });
    screen.querySelector<HTMLButtonElement>("[data-opponents=human]")!.click();
    await flush();
    expect(fetchProfileStats).toHaveBeenLastCalledWith({ opponents: "human", length: "all", recent: 10 });
    screen.querySelector<HTMLButtonElement>("[data-length=hanchan]")!.click();
    await flush();
    expect(fetchProfileStats).toHaveBeenLastCalledWith({ opponents: "human", length: "hanchan", recent: 10 });
  });

  it("moves and activates the vertical tabs with arrow keys, including wraparound", async () => {
    fetchProfileStats.mockResolvedValue(filled());
    const screen = openProfileScreen();
    await flush();
    const career = screen.querySelector<HTMLButtonElement>("[data-tab=career]")!;
    career.dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowDown", bubbles: true }));
    expect(document.activeElement).toBe(screen.querySelector("[data-tab=data]"));
    expect(document.activeElement!.getAttribute("aria-selected")).toBe("true");
    expect(screen.querySelector("[data-stat=games]")!.textContent).toBe("20");
    document.activeElement!.dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowUp", bubbles: true }));
    document.activeElement!.dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowUp", bubbles: true }));
    expect(document.activeElement).toBe(screen.querySelector("[data-tab=achievements]"));
    expect(screen.querySelector<HTMLButtonElement>("[data-tab=career]")!.tabIndex).toBe(-1);
    screen.querySelector<HTMLButtonElement>("[data-profile-close]")!.click();
  });

  it("hides stale results while a filter loads and keeps the filter focused", async () => {
    let resolve!: (value: ProfileStats) => void;
    fetchProfileStats.mockResolvedValueOnce(filled()).mockReturnValueOnce(new Promise<ProfileStats>(done => { resolve = done; }));
    const screen = openProfileScreen();
    await flush();
    const human = screen.querySelector<HTMLButtonElement>("[data-opponents=human]")!;
    human.focus();
    human.click();
    expect(screen.querySelector("[role=status]")!.textContent).toBe("불러오는 중…");
    expect(screen.querySelector("[data-stat=avg_place]")).toBeNull();
    resolve(empty());
    await flush();
    expect(screen.textContent).toContain("아직 기록이 없습니다");
    expect(screen.querySelector("[role=status]")).toBeNull();
    expect(document.activeElement).toBe(screen.querySelector("[data-opponents=human]"));
    screen.querySelector<HTMLButtonElement>("[data-profile-close]")!.click();
  });

  it("adjusts the recent-game count within 5..50", async () => {
    fetchProfileStats.mockResolvedValue(filled());
    const screen = openProfileScreen();
    document.body.append(screen);
    await flush();
    screen.querySelector<HTMLButtonElement>("[data-recent=plus]")!.click();
    await flush();
    expect(fetchProfileStats).toHaveBeenLastCalledWith({ opponents: "all", length: "all", recent: 15 });
    for (let i = 0; i < 4; i++) { screen.querySelector<HTMLButtonElement>("[data-recent=minus]")!.click(); await flush(); }
    expect(fetchProfileStats).toHaveBeenLastCalledWith({ opponents: "all", length: "all", recent: 5 });
    expect(screen.querySelector<HTMLButtonElement>("[data-recent=minus]")!.disabled).toBe(true);
  });

  it("shows detailed stats, han buckets and yaku on the data tab", async () => {
    fetchProfileStats.mockResolvedValue(filled());
    const screen = openProfileScreen();
    document.body.append(screen);
    await flush();
    screen.querySelector<HTMLButtonElement>("[data-tab=data]")!.click();
    await flush();
    expect(screen.querySelector("[data-stat=max_deal_in]")!.textContent).toBe("12,000");
    expect(screen.querySelector("[data-stat=avg_win_turn]")!.textContent).toBe("—");
    expect(screen.querySelector("svg.bar-chart")).not.toBeNull();
    expect(screen.textContent).toContain("리치");
  });

  it("labels the lowercase dora/ura/red keys in Korean", async () => {
    fetchProfileStats.mockResolvedValue({ ...filled(), yaku: { dora: 3, ura: 1, red: 2 } });
    const screen = openProfileScreen();
    document.body.append(screen);
    await flush();
    screen.querySelector<HTMLButtonElement>("[data-tab=data]")!.click();
    await flush();
    const text = screen.textContent!;
    for (const label of ["도라", "뒷도라", "적도라"]) expect(text).toContain(label);
    expect(text).not.toMatch(/(dora|ura|red)/);
  });

  it("falls back to the initial letter when the portrait image fails", async () => {
    fetchProfileStats.mockResolvedValue({ ...filled(), top_apostle: "가비아" });
    const screen = openProfileScreen();
    document.body.append(screen);
    await flush();
    const image = screen.querySelector(".profile-portrait img")!;
    expect(image).not.toBeNull();
    image.dispatchEvent(new Event("error"));
    expect(screen.querySelector(".profile-portrait img")).toBeNull();
    expect(screen.querySelector(".profile-portrait")!.textContent).toBe("가");
  });

  it("shows the nickname initial when there is no apostle at all", async () => {
    fetchProfileStats.mockResolvedValue(empty());
    const screen = openProfileScreen();
    document.body.append(screen);
    await flush();
    expect(screen.querySelector(".profile-portrait")!.textContent).toBe("하");
  });

  it("moves focus into the screen and restores it on close", async () => {
    fetchProfileStats.mockResolvedValue(empty());
    const opener = document.createElement("button");
    document.body.append(opener);
    opener.focus();
    const screen = openProfileScreen();
    await flush();
    expect(screen.getAttribute("aria-modal")).toBe("true");
    expect(document.activeElement).toBe(screen.querySelector("[data-tab=career]"));
    screen.querySelector<HTMLButtonElement>("[data-tab=data]")!.click();
    expect(document.activeElement).toBe(screen.querySelector("[data-tab=data]"));
    screen.querySelector<HTMLButtonElement>("[data-profile-close]")!.click();
    expect(document.activeElement).toBe(opener);
  });

  it("hides the filter row when login is required", async () => {
    fetchProfileStats.mockResolvedValue("login-required");
    const screen = openProfileScreen();
    await flush();
    expect(screen.querySelector<HTMLElement>(".profile-filters")!.hidden).toBe(true);
    expect(screen.querySelector("[data-profile-close]")!.getAttribute("aria-label")).toBe("프로필 닫기");
  });

  it("asks for login when the API says login-required", async () => {
    fetchProfileStats.mockResolvedValue("login-required");
    const screen = openProfileScreen();
    document.body.append(screen);
    await flush();
    expect(screen.textContent).toContain("로그인");
  });

  it("shows an error with retry when the request throws", async () => {
    fetchProfileStats.mockRejectedValueOnce(new Error("boom")).mockResolvedValue(filled());
    const screen = openProfileScreen();
    document.body.append(screen);
    await flush();
    expect(screen.textContent).toContain("불러오지 못했습니다");
    screen.querySelector<HTMLButtonElement>("[data-retry]")!.click();
    await flush();
    expect(screen.querySelector("[data-stat=avg_place]")!.textContent).toBe("2.55");
  });

  it("closes back to the lobby", async () => {
    fetchProfileStats.mockResolvedValue(empty());
    const screen = openProfileScreen();
    document.body.append(screen);
    screen.querySelector<HTMLButtonElement>("[data-profile-close]")!.click();
    expect(screen.isConnected).toBe(false);
  });
});

describe("charts", () => {
  it("draws an empty donut without error", () => {
    const svg = donutSvg([0, 0, 0, 0]);
    expect(svg).toContain("<svg");
    expect(svg).not.toContain("NaN");
  });
  it("draws donut segments for places", () => {
    expect(donutSvg([6, 5, 5, 4])).toContain("donut-p1");
  });
  it("puts 1st place at the top of the line chart", () => {
    const svg = lineSvg([1, 4]);
    const ys = [...svg.matchAll(/<circle[^>]* cy="([\d.]+)"/g)].map(m => Number(m[1]));
    expect(ys[0]).toBeLessThan(ys[1]);
    expect(lineSvg([])).not.toContain("NaN");
    expect(lineSvg([2])).not.toContain("NaN");
  });
  it("draws bars and survives all-zero data", () => {
    expect(barSvg([["1판", 4], ["만관", 2]])).toContain("1판");
    expect(barSvg([["1판", 0]])).not.toContain("NaN");
    expect(barSvg([])).toContain("<svg");
  });
});
