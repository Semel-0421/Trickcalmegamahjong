import { expect, test, vi } from "vitest";
import { dealtView, winEvent } from "../scene/fixtures";
import { initialState } from "../state";
import * as progression from "../progression";
import { hand_waits } from "../wasm/engine_wasm.js";
import { render } from "./render";
import { resetStage } from "./table";

vi.mock("../wasm/engine_wasm.js", () => ({ hand_waits: vi.fn(() => new Uint8Array()) }));

vi.mock("../scene/table3d", () => ({
  createTableScene: () => ({
    setCosmetics: vi.fn(), setLatestDiscard: vi.fn(), setPanel: vi.fn(),
    snap: vi.fn(), setSpeed: vi.fn(), flush: vi.fn(),
    highlightKind: vi.fn(), highlightTiles: vi.fn(),
  }),
}));

test("idle paints retain successful wait kinds and local cards while counts, titles and seats change", () => {
  vi.stubGlobal("matchMedia", () => ({ matches: true }));
  const root = document.createElement("div");
  document.body.append(root);
  const view = dealtView({ my_draw: null });
  const paint = () => render({ ...initialState, screen: "table", view }, root, () => true, "test", () => {});
  const local = () => root.querySelector<HTMLElement>(".seat-card.me")!;
  const left = () => {
    root.querySelector<HTMLButtonElement>(".wait-hint-toggle")!.click();
    return root.querySelector(".wait-hint-left")!.textContent;
  };
  const cosmetics = vi.spyOn(progression, "getEquippedCosmetics");
  const waits = vi.mocked(hand_waits).mockReset()
    .mockImplementationOnce(() => { throw new Error("engine not ready"); })
    .mockReturnValueOnce(Uint8Array.of(7));
  try {
    paint();
    const card = local();
    expect(root.querySelector(".wait-hint")).toBeNull();
    paint();
    expect(left()).toBe("4");
    view.rivers[1].push({ tile: 28, called_by: null, tsumogiri: true, riichi_declare: false });
    paint();
    expect(left()).toBe("3");
    expect(local()).toBe(card);
    expect(waits).toHaveBeenCalledTimes(2);
    cosmetics.mockReturnValue({ title: "대국왕", tileBack: null, tableMat: null });
    view.my_hand[0] = 60;
    paint();
    expect(local()).not.toBe(card);
    expect(local().querySelector(".seat-title")?.textContent).toBe("«대국왕»");
    expect(root.querySelector(".wait-hint")).toBeNull();
    view.seat = 1;
    paint();
    expect(local().dataset.seat).toBe("1");
    expect(local().dataset.slot).toBe("bottom");
    expect(root.querySelectorAll(".seat-title")).toHaveLength(1);
    expect(waits).toHaveBeenCalledTimes(3);
  } finally {
    cosmetics.mockRestore();
    waits.mockReset();
    vi.unstubAllGlobals();
    resetStage();
    root.remove();
  }
});

test("opponent updates preserve the board but use current rivers, indicators and actions", () => {
  vi.stubGlobal("matchMedia", () => ({ matches: true }));
  const root = document.createElement("div");
  document.body.append(root);
  const view = dealtView({ my_draw: null });
  const send = vi.fn(() => true);
  const paint = (next = view) => render({ ...initialState, screen: "table", view: next },
    root, send, "test", () => {});
  const find = (selector: string) => root.querySelector<HTMLElement>(selector)!;
  try {
    paint();
    const stage = find(".table-stage");
    const canvas = find(".table-canvas");
    const menu = find(".stage-menu");
    menu.setAttribute("open", "");
    const panel = find(".hud-info");
    const left = find(".seat-pos-left");
    const tile = find('.hand-tile[data-tile="0"]');
    expect(tile).toBeTruthy();
    const next = structuredClone(view);
    next.rivers[1].push({ tile: 1, called_by: null, tsumogiri: true, riichi_declare: false });
    paint(next);
    expect(find(".table-stage")).toBe(stage);
    expect(find(".table-canvas")).toBe(canvas);
    expect(find(".stage-menu[open]")).toBe(menu);
    expect(find(".hud-info")).toBe(panel);
    expect(find(".seat-pos-left")).toBe(left);
    expect(find('.hand-tile[data-tile="0"]')).toBe(tile);
    tile.click();
    expect(find(".river-count").textContent).toContain("강 1장");
    paint({ ...next, riichi: [false, false, false, true], dora_indicators: [100, 104], legal_actions: ["Ron"] });
    expect(find(".hud-info")).not.toBe(panel);
    expect(find(".seat-pos-left.riichi")).not.toBe(left);
    expect(find(".seat-pos-left.riichi")).toBeTruthy();
    expect(root.querySelectorAll(".hud-dora .tile-back")).toHaveLength(3);
    expect(root.querySelectorAll(".seat-card")).toHaveLength(4);
    expect(root.querySelectorAll(".own-actions")).toHaveLength(1);
    find('[data-action="Ron"]').click();
    expect(send).toHaveBeenCalledWith({ type: "act", action: "Ron" });
    paint({ ...next, legal_actions: [{ Discard: 0 }] });
    expect(find('.hand-tile[data-tile="0"]')).not.toBe(tile);

    const event = winEvent(0);
    if (!("Win" in event)) throw new Error("expected win fixture");
    paint();
    const actions = find(".own-actions");
    const ready = vi.fn();
    const handResult = { event, after: event.Win.scores_after };
    render({ ...initialState, screen: "table", view, handResult }, root, send, "test", () => {}, undefined, ready);
    expect(find(".table-stage")).toBe(stage);
    expect(find("main").inert).toBe(true);
    expect(find(".own-actions")).toBe(actions);
    expect(document.activeElement).toBe(find(".hand-result button"));
    find(".hand-result button").click();
    expect(ready).toHaveBeenCalledOnce();
    paint();
    expect(find(".result-layer")).toBeNull();
    expect(find("main").inert).toBe(false);
    expect(find(".table-stage")).toBe(stage);
  } finally {
    vi.unstubAllGlobals();
    resetStage();
    root.remove();
  }
});
