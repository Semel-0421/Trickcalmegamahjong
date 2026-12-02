import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { BoxGeometry, Color, Group, Mesh, MeshStandardMaterial, Scene, Texture } from "three";
import { setAccount } from "../account";
import { getEquippedCosmetics, setProgress, type FullProgress } from "../progression";
import { initialState } from "../state";
import { accountPanel } from "../ui/account";
import { hud3d } from "../ui/hud3d";
import { dealtView } from "./fixtures";
import { layout } from "./layout";
import { createTableScene, DEFAULT_TABLE_MAT_COLOR, type RendererLike } from "./table3d";
import { DEFAULT_TILE_BACK_COLOR, TileFactory } from "./tileMesh";

function capturingRenderer(): RendererLike & { scene: Scene | null } {
  return {
    scene: null,
    setSize() {},
    render(scene) { this.scene = scene; },
    dispose() {},
  };
}

const flush = () => new Promise(resolve => setTimeout(resolve, 0));

const sampleProgress = (equipped: FullProgress["equipped"]): FullProgress => ({
  rank_stage: 0,
  rank_name: "사도",
  rank_points: 10,
  next_promo_points: 100,
  gold: 100,
  stickers: 1,
  day_kst: "2026-12-02",
  bot_games_rewarded_today: 0,
  bot_daily_game_cap: 10,
  daily_missions: [],
  daily_bonus_claimed: false,
  unlocked_apostles: [],
  quests: [],
  inventory: [],
  equipped,
});

beforeEach(() => {
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(null);
});

afterEach(() => {
  setAccount(null);
  setProgress(null);
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
  document.body.replaceChildren();
});

describe("3D table & HUD cosmetics", () => {
  it("resolves equipped shop IDs via static fallback before /shop loads", () => {
    expect(getEquippedCosmetics()).toEqual({ tileBack: null, tableMat: null, title: null });

    setProgress(sampleProgress({
      tile_back: "back_gold_coin",
      table_mat: "mat_midnight",
      title: "title_cheek_pinch",
    }));
    expect(getEquippedCosmetics()).toEqual({
      tileBack: "#c9962c",
      tableMat: "#1b2b4a",
      title: "볼따구 수집가",
    });

    setProgress(sampleProgress({ tile_back: null, table_mat: null, title: null }));
    expect(getEquippedCosmetics()).toEqual({ tileBack: null, tableMat: null, title: null });
  });

  it("updates and resets TileFactory shared back material color", () => {
    const factory = new TileFactory(new Texture());
    const mesh = factory.create(null, false);
    const back = (mesh.material as MeshStandardMaterial[])[5];
    expect(back.color.getHexString()).toBe(new Color(DEFAULT_TILE_BACK_COLOR).getHexString());

    factory.setBackColor("#c9962c");
    expect(back.color.getHexString()).toBe(new Color("#c9962c").getHexString());

    factory.setBackColor(null);
    expect(back.color.getHexString()).toBe(new Color(DEFAULT_TILE_BACK_COLOR).getHexString());
    factory.dispose();
  });

  it("updates procedural felt and tile back in TableScene and resets on null", () => {
    const canvas = document.createElement("canvas");
    vi.spyOn(canvas, "clientWidth", "get").mockReturnValue(800);
    vi.spyOn(canvas, "clientHeight", "get").mockReturnValue(450);
    document.body.append(canvas);
    const renderer = capturingRenderer();
    const scene = createTableScene(canvas, {
      renderer,
      lowSpec: true,
      autoRun: false,
      models: () => new Promise(() => undefined),
      faces: () => new Promise(() => undefined),
    })!;
    try {
      scene.snap(layout(dealtView()));
      scene.tick(0);
      scene.tick(16);

      const meshes = renderer.scene!.children.filter((c): c is Mesh => (c as Mesh).isMesh);
      const feltMat = meshes.find(m => Array.isArray(m.material) === false
        && (m.material as MeshStandardMaterial).roughness === 0.95)!.material as MeshStandardMaterial;
      const tileMesh = meshes.find(m => Array.isArray(m.material) && m.material.length === 6)!;
      const tileBackMat = (tileMesh.material as MeshStandardMaterial[])[5];

      scene.setCosmetics({ tileBack: "#6b3a6e", tableMat: "#59202b" });
      expect(tileBackMat.color.getHexString()).toBe(new Color("#6b3a6e").getHexString());
      expect(feltMat.color.getHexString()).toBe(new Color("#59202b").getHexString());

      scene.setCosmetics({ tileBack: null, tableMat: null });
      expect(tileBackMat.color.getHexString()).toBe(new Color(DEFAULT_TILE_BACK_COLOR).getHexString());
      expect(feltMat.color.getHexString()).toBe(new Color(DEFAULT_TABLE_MAT_COLOR).getHexString());
    } finally {
      scene.dispose();
    }
  });

  it("updates and resets GLB table_felt materials and preserves tileBack across late asset loads", async () => {
    const table = new Group();
    const felt = new MeshStandardMaterial({ color: "#204a3d" });
    felt.name = "table_felt";
    const feltDark = new MeshStandardMaterial({ color: "#122b23" });
    feltDark.name = "table_felt_dark";
    table.add(new Mesh(new BoxGeometry(1, 1, 1), felt), new Mesh(new BoxGeometry(1, 1, 1), feltDark));

    const canvas = document.createElement("canvas");
    vi.spyOn(canvas, "clientWidth", "get").mockReturnValue(800);
    vi.spyOn(canvas, "clientHeight", "get").mockReturnValue(450);
    document.body.append(canvas);
    const renderer = capturingRenderer();
    const painted = new Texture();
    const scene = createTableScene(canvas, {
      renderer,
      lowSpec: true,
      autoRun: false,
      models: async () => ({ table }),
      faces: async () => painted,
    })!;
    try {
      scene.setCosmetics({ tileBack: "#c85b7a", tableMat: "#1b4d3a" });
      await flush();
      scene.snap(layout(dealtView()));
      scene.tick(0);
      scene.tick(16);

      expect(felt.color.getHexString()).toBe(new Color("#1b4d3a").getHexString());
      expect(feltDark.color.getHexString()).not.toBe(new Color("#122b23").getHexString());

      const tileMesh = renderer.scene!.children.find((c): c is Mesh => (c as Mesh).isMesh && Array.isArray((c as Mesh).material))!;
      expect((tileMesh.material as MeshStandardMaterial[])[5].color.getHexString()).toBe(new Color("#c85b7a").getHexString());

      scene.setCosmetics({ tileBack: null, tableMat: null });
      const expectedDefault = new Color("#204a3d").multiplyScalar(1.35);
      expect(felt.color.getHexString()).toBe(expectedDefault.getHexString());
      expect((tileMesh.material as MeshStandardMaterial[])[5].color.getHexString()).toBe(new Color(DEFAULT_TILE_BACK_COLOR).getHexString());
    } finally {
      scene.dispose();
    }
  });

  it("displays equipped title badge on local seat HUD and lobby account summary", () => {
    const prog = sampleProgress({ tile_back: null, table_mat: null, title: "title_cheek_pinch" });
    vi.stubGlobal("fetch", vi.fn(async (url: string) => {
      if (url === "/me/progress") return new Response(JSON.stringify(prog), { status: 200 });
      if (url === "/shop") return new Response(JSON.stringify({ items: [] }), { status: 200 });
      return new Response(JSON.stringify({ google: false, kakao: false }), { status: 200 });
    }));
    setProgress(prog);
    setAccount({ nickname: "교주님", stats: { games: 1, firsts: 1, rank_sum: 1 } });

    const panel = accountPanel();
    expect(panel.querySelector(".account-summary")?.textContent).toContain("«볼따구 수집가»");

    const clock = () => document.createElement("div");
    const cards = hud3d(dealtView(), { ...initialState, room: {
      code: "ABCD",
      host: 0,
      length: "Tonpuu",
      started: true,
      public: false,
      locked: false,
      settings: null,
      seats: [
        { nickname: "교주님", kind: "human", apostle: null, personality: null },
        { nickname: "봇1", kind: "bot", apostle: null, personality: null },
        { nickname: "봇2", kind: "bot", apostle: null, personality: null },
        { nickname: "봇3", kind: "bot", apostle: null, personality: null },
      ],
    } }, clock).filter(n => n.classList.contains("seat-card"));

    expect(cards[0].classList.contains("me")).toBe(true);
    expect(cards[0].querySelector(".seat-title")?.textContent).toBe("«볼따구 수집가»");
    expect(cards[1].querySelector(".seat-title")).toBeNull();
  });
});
