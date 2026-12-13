import { expect, test, vi } from "vitest";
import { dealtView, winEvent } from "../scene/fixtures";
import { initialState } from "../state";
import { render } from "./render";
import { resetStage } from "./table";

vi.mock("../scene/table3d", () => ({
  createTableScene: () => ({
    setCosmetics: vi.fn(), setLatestDiscard: vi.fn(), setPanel: vi.fn(),
    snap: vi.fn(), setSpeed: vi.fn(), flush: vi.fn(),
    highlightKind: vi.fn(), highlightTiles: vi.fn(),
  }),
}));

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
    const ready = vi.fn();
    const handResult = { event, after: event.Win.scores_after };
    render({ ...initialState, screen: "table", view, handResult }, root, send, "test", () => {}, undefined, ready);
    expect(find(".table-stage")).toBe(stage);
    expect(find("main").inert).toBe(true);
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
