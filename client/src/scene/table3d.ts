import {
  AmbientLight, BoxGeometry, BufferGeometry, EdgesGeometry, LineBasicMaterial, LineSegments, Camera, CanvasTexture, Color, DirectionalLight, Material, Mesh, MeshBasicMaterial,
  MeshStandardMaterial, Object3D, PerspectiveCamera, PlaneGeometry, Points, PointsMaterial, Quaternion, Raycaster, Scene, SRGBColorSpace, Texture,
  InstancedMesh, Vector2, Vector3, WebGLRenderer,
} from "three";
import { RoundedBoxGeometry } from "three/examples/jsm/geometries/RoundedBoxGeometry.js";
import type { TileId } from "../protocol/TileId";
import { WIN_TILE_IMPACT_MS, type SceneSink, type Step } from "./director";
import { cameraFor, lerp, slotPose, TABLE_CAMERA, type Pose, type Slot } from "./layout";
import { BASE, drawPanel, panelTextureSize, plateBoxes, type PanelInfo } from "./panel";
import { loadModels, type ModelLoader, type Models } from "./models";
import { Sfx, type SfxKind } from "./sfx";
import { tileFlight } from "./tileFlight";
import { tileKind } from "../tiles";
import { createAtlas, loadFaceAtlas, TILE_H, TILE_T, TileFactory } from "./tileMesh";
import { DICE_REST_Y, DiceRig, restingQuaternion, topFaceValue } from "./dice3d";
import { easeInOutQuad, easeOutCubic, Tweens, type Ease } from "./tween";
import { PRESENTATION_MS, type WinTier } from "./winTier";
import { reducedMotionOn } from "../ui/settings"; // options window: 움직임 줄이기 (default: device setting)

// Keep small river and meld markings sharper on dense phone screens within a fixed fill budget.
const LOW_SPEC_PHONE_MAX_RATIO = 1.5;
const LOW_SPEC_PHONE_PIXEL_BUDGET = 560_000;

/**
 * Call-target highlight: one setting for the pale yellow outline and soft light on the newest
 * discard and on tiles matching the pre-selected hand tile. Kept low so the face stays readable.
 */
export const CALL_HIGHLIGHT = {
  /** Outline color, pale yellow; reads against the green felt. */
  outline: 0xfff2a8,
  /** Soft emissive tint on the tile face. */
  light: 0xfff6d6,
  /** Emissive strength for a steady highlight. */
  intensity: 0.18,
  /** Extra emissive strength at the top of the newest-discard pulse. */
  pulse: 0.12,
  /** Lift in world units. */
  lift: 0.3,
};

/** River tile tints: tsumogiri pale grey, riichi declaration blue. */
export const RIVER_TINT = { tsumogiri: "#dfdfdf", riichi: "#b9d4ff" } as const;

/** Toggles a pale outline box around a tile mesh, built once from its bounding box. */
function setCallOutline(mesh: Mesh, on: boolean): void {
  let line = mesh.children.find(c => c.name === "callOutline") as LineSegments | undefined;
  if (!line) {
    if (!on) return;
    const geometry = mesh.geometry as BufferGeometry;
    geometry.computeBoundingBox?.();
    const box = geometry.boundingBox;
    if (!box) return;
    const size = new Vector3();
    box.getSize(size);
    const center = new Vector3();
    box.getCenter(center);
    const edges = new EdgesGeometry(new BoxGeometry(size.x * 1.04, size.y * 1.04, size.z * 1.04));
    line = new LineSegments(edges, new LineBasicMaterial({ color: CALL_HIGHLIGHT.outline, transparent: true, opacity: 0.9 }));
    line.name = "callOutline";
    line.position.copy(center);
    mesh.add(line);
  }
  line.visible = on;
}

/** The part of `WebGLRenderer` the scene uses; tests inject a fake. */
export interface RendererLike {
  setSize(width: number, height: number, updateStyle?: boolean): void;
  setPixelRatio?(ratio: number): void;
  render(scene: Scene, camera: Camera): void;
  dispose(): void;
  shadowMap?: { enabled: boolean };
}

export interface TableScene {
  readonly backdrop: string;
  /** Tile under a point given in CSS pixels relative to the canvas, or null. */
  pick(x: number, y: number): TileId | null;
  /** Supplied by the canvas ResizeObserver when available. */
  observedVisible?: boolean;
  resize(width: number, height: number): void;
  setLowSpec(lowSpec: boolean): void;
  /** Redraws the table's center score panel (round, wall count, honba, sticks, scores per seat). */
  setPanel(info: PanelInfo): void;
  /** Lifts river and open-meld tiles of this kind. Null clears the mark. */
  highlightKind(kind: number | null): void;
  /** Lifts these tile ids (ability targets). Null clears them. */
  highlightTiles(ids: readonly number[] | null): void;
  /** The newest discard still in a river. Null clears the glow. */
  setLatestDiscard(id: number | null): void;
  /** Which Blender assets replaced the procedural stand-ins (for tests and debugging). */
  usingModels(): { tile: boolean; table: boolean };
  /** Atlas currently printed on tile faces (procedural stand-in until the painted one loads). */
  faceAtlas(): Texture | null;
  /** Number of meshes currently on the table (for tests and debugging). */
  meshCount(): number;
  /** World position of the mesh with this layout key, or null (for tests and debugging). */
  meshPosition(key: string): { x: number; y: number; z: number } | null;
  /** Whether the mesh with this layout key is drawn (my own hand is hidden under the DOM hand row). */
  meshVisible(key: string): boolean;
  /** Riichi light-burst particles currently in the scene (low-spec uses fewer). */
  burstCount(): number;
  /** Win sparks currently in the scene. Low-spec mode keeps this at 0. */
  particleCount(): number;
  /** Canvas pixel position of a world point (for tests and debugging). */
  project(world: Vector3): { x: number; y: number };
  /** Canvas-pixel bounding boxes of every tile with its zone and seat (layout checks). */
  tileRects(): { zone: string; seat: number; tile: TileId | null; x: number; y: number; width: number; height: number }[];
  /** Rolls the dice in the table's center, one entry per roll (see Table3D.rollDice). */
  rollDice(rolls: [number, number][]): Promise<void>;
  /** The dice and result label currently on the table (for tests and debugging). */
  diceState(): { visible: boolean; tops: number[]; label: string };
  /** Advances tweens and draws one frame; the rAF loop calls it (tests call it with a fake clock). */
  tick(nowMs: number): void;
  /** Applies cosmetic colors (tile back & table mat). Passing null resets that slot to default. */
  setCosmetics(c: { tileBack?: string | null; tableMat?: string | null }): void;
  dispose(): void;
}

/** Duration of each step at speed 1 (ms), from the plan. `drawMine` is a draw of my own tile (adds the hop). */
export const STEP_MS = {
  /** Riichi light burst after the stick lands (plan 12 task 8). */
  riichiBurst: 1000,
  /** The two stacks at the wall break slide apart and settle, just before the deal. */
  wallBreak: 400,
  /** Dice: first hand rolls twice (a short second roll), later hands once. Tumble, then the result label. */
  diceFirst: 650, diceSecond: 450, diceOnce: 800, diceHoldTwo: 400, diceHoldOne: 550, diceFade: 200, diceCalm: 500,
  deal: 1200, draw: 250, drawMine: 330, discard: 280, tsumogiri: 200, riichi: 280, riichiStick: 300, call: 300, dora: 300,
} as const;

type Options = {
  renderer?: RendererLike;
  lowSpec: boolean;
  models?: ModelLoader;
  /** Painted face atlas. Default loads the private build, then the public atlas. */
  faces?: () => Promise<Texture | null>;
  sfx?: Pick<Sfx, "play">;
  /** Tests drive `tick` themselves. Default true: run on requestAnimationFrame. */
  autoRun?: boolean;
  /** Sample frame time in 3s windows until the quality is chosen. */
  watchPerf?: boolean;
  /** Fired once when that measurement turns low-spec on. */
  onAutoLowSpec?: () => void;
};

/** Desktop frame budget. Landscape phones target 30 fps. */
export const LOW_SPEC_FRAME_MS = 40;
export const LOW_SPEC_WINDOW_MS = 3000;

function makeRenderer(canvas: HTMLCanvasElement, opts: Options): RendererLike | null {
  try {
    // MSAA cannot be turned off when auto quality drops after context creation.
    const autoPhone = opts.watchPerf && globalThis.matchMedia?.("(max-height: 520px) and (orientation: landscape)").matches;
    return new WebGLRenderer({ canvas, alpha: true, antialias: !opts.lowSpec && !autoPhone });
  } catch {
    return null;
  }
}

export function createTableScene(
  canvas: HTMLCanvasElement, opts: Options,
): (TableScene & SceneSink) | null {
  const renderer = opts.renderer ?? makeRenderer(canvas, opts);
  if (!renderer) return null;
  return new Table3D(
    canvas, renderer, opts.lowSpec, opts.models ?? loadModels, opts.faces ?? loadFaceAtlas,
    opts.sfx ?? new Sfx(), opts.autoRun ?? true, opts.watchPerf ?? false, opts.onAutoLowSpec,
  );
}

type Move = { key: string; mesh: Mesh; from: Pose; to: Pose; delay: number };

export const DEFAULT_TABLE_MAT_COLOR = "#194a3f";

class Table3D implements TableScene, SceneSink {
  private scene = new Scene();
  private camera = new PerspectiveCamera(38, 16 / 9, 1, 200);
  private tweens = new Tweens();
  private panelTexture: CanvasTexture;
  private panelMesh: Mesh;
  private turnGlow: Mesh<PlaneGeometry, MeshBasicMaterial>;
  private backs?: InstancedMesh;
  private atlas: Texture | null;
  private tiles: TileFactory;
  private models: Models = {};
  private lastLayout: Map<string, Slot> = new Map();
  private markedKind: number | null = null;
  private markedIds: Set<number> | null = null;
  private panelInfo: PanelInfo | null = null;
  private panelPending = false;
  private haloPending = false;
  private resizeRatio = 0;
  private latestDiscard: number | null = null;
  private tableModel: Object3D | null = null;
  private meshes = new Map<string, Mesh>();
  private stickGeometry: BufferGeometry | null = null;
  private stickMaterials: Material | Material[] | null = null;
  private light = new DirectionalLight();
  private receptionPeriod: "morning" | "noon" | "evening" = "noon";
  private raycaster = new Raycaster();
  private feltMaterial: MeshStandardMaterial;
  private felt: Mesh;
  private tableFeltMaterials: { material: MeshStandardMaterial; defaultColor: Color; dark: boolean }[] = [];
  private cosmeticTileBack: string | null = null;
  private cosmeticTableMat: string | null = null;
  private width: number;
  private height: number;
  private frame = 0;
  private drawFrame = 0;
  observedVisible?: boolean;
  private wasHidden = false;
  private dirty = true;
  private groupMotion = false;
  private diceBacksReady = false;
  private diceHolding = false;
  private winHolding = false;
  private compositeWin = false;
  private motionResolution = false;
  private flight?: ReturnType<typeof tileFlight>;
  private landed?: ReturnType<typeof tileFlight>;
  private handDraw = false;
  private readonly invalidate = () => { this.dirty = true; };
  private disposed = false;
  private sparks: Points<BufferGeometry, PointsMaterial> | null = null;
  private burst: Points<BufferGeometry, PointsMaterial> | null = null;
  private allowSettle = false;
  private perfSettled = false;
  private perfOrigin: number | null = null;
  private lastFrame: number | null = null;
  private perfSum = 0;
  private perfFrames = 0;
  /** Bumped by flush() and snap(): an animation that sees a newer epoch stops without touching the scene. */
  private epoch = 0;
  private diceRig: DiceRig | null = null;
  /** Dice run on their own clock and epoch: a late asset load re-lays the table but must not cut a roll short. */
  private diceTweens = new Tweens();
  private diceEpoch = 0;

  constructor(
    private canvas: HTMLCanvasElement, private renderer: RendererLike, private lowSpec: boolean,
    loader: ModelLoader, faces: () => Promise<Texture | null>, private sfx: Pick<Sfx, "play">, private autoRun: boolean,
    private watchPerf: boolean, private onAutoLowSpec?: () => void,
  ) {
    this.width = canvas.clientWidth || canvas.width || 640;
    this.height = canvas.clientHeight || canvas.height || 360;
    this.atlas = createAtlas(canvas.ownerDocument);
    this.tiles = new TileFactory(this.atlas);
    faces().then(atlas => {
      if (!atlas || this.disposed) {
        atlas?.dispose();
        return;
      }
      this.useAtlas(atlas);
    }).catch(() => undefined);
    canvas.setAttribute("aria-label", "마작 탁");
    canvas.addEventListener("webglcontextrestored", this.invalidate);
    const hour = new Date().getHours();
    this.receptionPeriod = hour < 11 ? "morning" : hour < 17 ? "noon" : "evening";
    const daylight = {
      morning: { ambient: 0xf3f6ff, fill: 1.65, sun: 0xffe7bf, strength: 1.2, height: 26 },
      noon: { ambient: 0xfffaf0, fill: 1.7, sun: 0xffedcf, strength: 1.3, height: 38 },
      evening: { ambient: 0xf3f2ff, fill: 1.65, sun: 0xffdbad, strength: 1.1, height: 23 },
    }[this.receptionPeriod];
    this.scene.add(new AmbientLight(daylight.ambient, daylight.fill));
    this.light.color.setHex(daylight.sun);
    this.light.intensity = daylight.strength;
    this.light.position.set(-20, daylight.height, -15);
    Object.assign(this.light.shadow.camera, { left: -37, right: 37, top: 37, bottom: -37, far: 100 });
    this.light.shadow.camera.updateProjectionMatrix();
    this.light.shadow.mapSize.set(1024, 1024);
    this.light.shadow.normalBias = 0.035;
    this.scene.add(this.light);
    this.feltMaterial = new MeshStandardMaterial({ color: DEFAULT_TABLE_MAT_COLOR, roughness: 0.95 });
    this.felt = new Mesh(
      new PlaneGeometry(40, 40),
      this.feltMaterial,
    );
    this.felt.rotation.x = -Math.PI / 2;
    this.felt.receiveShadow = true;
    this.scene.add(this.felt);
    this.panelTexture = new CanvasTexture(canvas.ownerDocument.createElement("canvas"));
    this.panelTexture.colorSpace = SRGBColorSpace;
    this.panelMesh = new Mesh(
      new PlaneGeometry(9.6, 9.6),
      new MeshBasicMaterial({ map: this.panelTexture, transparent: true }),
    );
    this.panelMesh.rotation.x = -Math.PI / 2;
    this.panelMesh.position.y = 0.1;
    this.scene.add(this.panelMesh);
    const glow = new CanvasTexture(canvas.ownerDocument.createElement("canvas"));
    glow.colorSpace = SRGBColorSpace;
    // The halo contains only a soft gradient. Keep the text plate at full resolution.
    glow.image.width = glow.image.height = lowSpec ? BASE / 4 : BASE;
    this.turnGlow = new Mesh(this.panelMesh.geometry as PlaneGeometry,
      new MeshBasicMaterial({ map: glow, transparent: true, depthWrite: false }));
    this.turnGlow.visible = false;
    this.turnGlow.renderOrder = 1;
    this.panelMesh.add(this.turnGlow);
    // steep, tight view like Mahjong Soul / Tenhou: walls fill the screen, my hand is large at the bottom
    // Closer and steeper than before so rivers and melds read larger (public test).
    this.camera.position.set(...TABLE_CAMERA.position);
    this.camera.lookAt(...TABLE_CAMERA.lookAt);
    this.setLowSpec(lowSpec);
    // dev server only: tools/phone-smoke reads wall tile rectangles from here
    if (import.meta.env.DEV) (globalThis as { __scene3d?: unknown }).__scene3d = this;
    this.allowSettle = true;
    this.resize(this.width, this.height);
    canvas.ownerDocument.addEventListener("visibilitychange", this.onVisibilityChange);
    if (autoRun && !canvas.ownerDocument.hidden) this.loop();
    // Blender assets arrive later; if they fail the procedural table and tiles stay
    loader().then(models => this.useModels(models), () => undefined);
  }

  private useAtlas(atlas: Texture): void {
    this.clearWinReveal?.();
    this.clearBacks();
    this.clearTiles();
    const keepModel = this.models.tile !== undefined;
    this.tiles.dispose(!keepModel);
    this.atlas?.dispose();
    this.atlas = atlas;
    this.tiles = new TileFactory(atlas, this.models.tile, this.cosmeticTileBack);
    if (this.lastLayout.size) this.snapLayout(this.lastLayout);
  }

  private useModels(models: Models): void {
    if (this.disposed) return;
    this.invalidate();
    this.models = models;
    if (models.table) {
      this.scene.remove(this.felt);
      this.tableModel = models.table;
      const seen = new Set<MeshStandardMaterial>();
      this.tableFeltMaterials = [];
      models.table.traverse(o => {
        if (!(o as Mesh).isMesh) return;
        const mesh = o as Mesh;
        mesh.receiveShadow = true;
        const materials = Array.isArray(mesh.material) ? mesh.material : [mesh.material];
        for (const material of materials) {
          if (material instanceof MeshStandardMaterial &&
              (material.name === "table_felt" || material.name === "table_felt_dark") &&
              !seen.has(material)) {
            seen.add(material);
            material.color.set(material.name === "table_felt_dark" ? "#416863" : "#527975");
            this.tableFeltMaterials.push({
              material,
              defaultColor: material.color.clone(),
              dark: material.name === "table_felt_dark",
            });
          }
        }
      });
      if (this.cosmeticTableMat !== null) this.applyTableMat();
      this.scene.add(models.table);
    }
    if (models.tile) {
      this.clearWinReveal?.();
      this.clearTiles();
      this.tiles.dispose();
      this.clearBacks();
      this.tiles = new TileFactory(this.atlas, models.tile, this.cosmeticTileBack);
      this.stickGeometry = null;
      this.applyLayout(this.lastLayout);
    }
  }

  setCosmetics(c: { tileBack?: string | null; tableMat?: string | null }): void {
    this.invalidate();
    if (c.tileBack !== undefined) {
      this.cosmeticTileBack = c.tileBack;
      this.tiles.setBackColor(c.tileBack);
    }
    if (c.tableMat !== undefined) {
      this.cosmeticTableMat = c.tableMat;
      this.applyTableMat();
    }
  }

  private applyTableMat(): void {
    this.feltMaterial.color.set(this.cosmeticTableMat ?? DEFAULT_TABLE_MAT_COLOR);
    for (const entry of this.tableFeltMaterials) {
      if (this.cosmeticTableMat !== null) {
        entry.material.color.set(this.cosmeticTableMat);
        if (entry.dark) entry.material.color.multiplyScalar(0.75);
      } else {
        entry.material.color.copy(entry.defaultColor);
      }
    }
  }

  setPanel(info: PanelInfo): void {
    const prev = this.panelInfo;
    const sameHalo = prev && prev.me === info.me && prev.dealer === info.dealer
      && String(prev.acting) === String(info.acting)
      && prev.riichi.every((v, i) => v === info.riichi[i] && prev.winds[i] === info.winds[i]);
    if (sameHalo && prev.round === info.round && prev.honba === info.honba
        && prev.wallRemaining === info.wallRemaining && prev.sticks === info.sticks
        && prev.scores.every((v, i) => v === info.scores[i])) return;
    // Server updates may arrive in bursts. Paint only the state submitted to WebGL.
    this.panelInfo = info;
    this.panelPending = true;
    if (!sameHalo) this.haloPending = true;
    this.invalidate();
  }

  private paintHalo(info: PanelInfo): void {
    this.haloPending = false;
    // Only the halo pulses. Scores, winds and text stay on the static plate texture.
    this.turnGlow.visible = !!info.acting?.length;
    if (!this.turnGlow.visible) return;
    const map = this.turnGlow.material.map!;
    const ctx = (map.image as HTMLCanvasElement).getContext("2d");
    if (!ctx) return;
    const scale = ctx.canvas.width / BASE;
    ctx.setTransform(scale, 0, 0, scale, 0, 0);
    ctx.clearRect(0, 0, BASE, BASE);
    const boxes = plateBoxes(info);
    for (const seat of info.acting!) {
      const box = boxes.find(b => b.id === `wind${seat}`);
      if (!box) continue;
      const x = box.x + box.w / 2, y = box.y + box.h / 2;
      const ring = ctx.createRadialGradient(x, y, box.w / 2 - 2, x, y, box.w);
      ring.addColorStop(0, "transparent");
      ring.addColorStop(.15, "#fff1a88c");
      ring.addColorStop(1, "transparent");
      ctx.fillStyle = ring;
      ctx.fillRect(x - box.w, y - box.w, 2 * box.w, 2 * box.w);
    }
    map.needsUpdate = true;
  }

  private paintPanel(): void {
    this.panelPending = false;
    this.invalidate();
    if (!this.panelInfo) return;
    const panelRatio = this.lowSpec ? 1 : Math.min(2, globalThis.devicePixelRatio || 1);
    const { size } = panelTextureSize(this.panelScreenPx(), panelRatio, this.lowSpec);
    drawPanel(this.panelTexture.image as HTMLCanvasElement, { ...this.panelInfo, glow: .45, size });
    this.panelTexture.needsUpdate = true;
  }

  private isPhoneLandscape(): boolean {
    return this.height < TABLE_CAMERA.phone.maxHeight && this.width / this.height >= TABLE_CAMERA.narrowBelow;
  }

  private renderPixelRatio(): number {
    const native = globalThis.devicePixelRatio || 1;
    if (!this.lowSpec) return Math.min(2, Math.max(native, this.clearWinReveal ? 1.5 : 1));
    if (!this.isPhoneLandscape() || this.motionResolution) return 1;
    const budgetRatio = Math.sqrt(LOW_SPEC_PHONE_PIXEL_BUDGET / (this.width * this.height));
    return Math.max(1, Math.min(native, LOW_SPEC_PHONE_MAX_RATIO, budgetRatio));
  }

  /** Longest projected edge of the score plate, in CSS px (sets the plate texture resolution). */
  panelScreenPx(): number {
    const half = 4.8;
    const corners = [[-half, -half], [half, -half], [half, half], [-half, half]]
      .map(([x, z]) => this.project(new Vector3(x, 0.1, z)));
    let longest = 0;
    for (let i = 0; i < 4; i++) {
      const a = corners[i], b = corners[(i + 1) % 4];
      longest = Math.max(longest, Math.hypot(a.x - b.x, a.y - b.y));
    }
    return longest;
  }

  highlightKind(kind: number | null): void {
    this.markedKind = kind;
    this.applyMark();
    this.applyLatest(1);
  }

  highlightTiles(ids: readonly number[] | null): void {
    this.markedIds = ids && ids.length ? new Set(ids) : null;
    this.applyMark();
    this.applyLatest(1);
  }

  setLatestDiscard(id: number | null): void {
    if (id === this.latestDiscard) return;
    this.latestDiscard = id;
    this.applyMark();
    this.applyLatest(1);
  }

  usingModels(): { tile: boolean; table: boolean } {
    return { tile: this.models.tile !== undefined, table: this.tableModel !== null };
  }

  faceAtlas(): Texture | null {
    return this.atlas;
  }

  setLowSpec(lowSpec: boolean): void {
    this.lowSpec = lowSpec;
    if (this.allowSettle) this.perfSettled = true;
    if (this.renderer.shadowMap) this.renderer.shadowMap.enabled = !lowSpec;
    this.light.castShadow = !lowSpec;
    for (const mesh of this.meshes.values()) mesh.castShadow = !lowSpec;
    this.applyPixelRatio();
    if (lowSpec) this.clearSparks();
    this.paintPanel();
  }

  private applyPixelRatio(): void {
    this.renderer.setPixelRatio?.(this.renderPixelRatio());
  }

  get backdrop(): string {
    const name = `${this.isPhoneLandscape() ? "mobile" : "desktop"}-${this.receptionPeriod}`;
    return `#e6dfd0 url("${import.meta.env.BASE_URL}art/reception/${name}.webp") center / 100% 100% no-repeat`;
  }

  resize(width: number, height: number): void {
    // Reattaching the same canvas on a state update also fires ResizeObserver.
    const ratio = globalThis.devicePixelRatio || 1;
    if (width === this.width && height === this.height && ratio === this.resizeRatio) return;
    this.resizeRatio = ratio;
    this.width = Math.max(1, width);
    this.height = Math.max(1, height);
    this.applyPixelRatio();
    this.renderer.setSize(this.width, this.height, false);
    this.camera.aspect = this.width / this.height;
    // keep the whole table in view on narrow canvases
    const view = cameraFor(this.width, this.height);
    this.camera.fov = view.fov;
    this.camera.position.set(...view.position);
    this.camera.lookAt(...view.lookAt);
    this.camera.updateProjectionMatrix();
    this.paintPanel();
  }

  // ---- layout ----------------------------------------------------------------------------

  /** Jump to a layout. Any animation still running is abandoned so it cannot overwrite this. */
  snap(layout: Map<string, Slot>): void {
    this.diceEpoch++;
    this.diceTweens.finishAll();
    this.snapLayout(layout);
  }

  /** Re-lays the table without touching the dice: late asset loads call this too. */
  private snapLayout(layout: Map<string, Slot>): void {
    this.clearWinReveal?.();
    this.epoch++;
    this.groupMotion = false;
    this.tweens.finishAll();
    this.applyLayout(layout);
  }

  private applyLayout(layout: Map<string, Slot>, landed = false): void {
    this.diceBacksReady = false;
    this.endFlight(landed);
    this.lastLayout = layout;
    for (const key of this.meshes.keys()) {
      if (!layout.has(key)) this.removeTile(key);
    }
    for (const [key, slot] of layout) {
      const mesh = this.meshes.get(key) ?? this.addMesh(key, slot);
      this.setPose(mesh, this.pose(slot));
      if (slot.tile !== null) this.styleFace(mesh, slot);
    }
    this.applyOwnHandVisibility(layout);
    this.applyMark();
    this.applyLatest(1);
  }

  private ownHandHidden = true;

  /**
   * My concealed hand and drawn tile are shown by the DOM hand row once the deal has landed, so the 3D copies
   * are hidden then (they still move, so a discard flies out of the hidden hand). Opponents, melds, rivers and
   * walls are untouched; the deal itself shows the tiles arriving.
   */
  private applyOwnHandVisibility(layout: Map<string, Slot>): void {
    for (const [key, slot] of layout) {
      const mesh = this.meshes.get(key);
      // Only my own standing tiles carry a known face; opponents' hand tiles are face-down (tile === null).
      const own = slot.tile !== null && (slot.zone === "hand" || slot.zone === "draw");
      if (mesh) mesh.visible = !(this.ownHandHidden && own);
    }
  }

  /**
   * River hints from the public test: a tsumogiri tile is pale grey and matte (no shine);
   * the riichi tile is tinted blue but keeps its face readable. Other tiles are plain.
   */
  private styleFace(mesh: Mesh, slot: Slot): void {
    const material = this.tiles.printedFace(mesh);
    if (material?.map) {
      material.color.set(slot.riichiMark ? RIVER_TINT.riichi : slot.dim ? RIVER_TINT.tsumogiri : "#ffffff");
      material.roughness = slot.dim && !slot.riichiMark ? 1 : 0.5;
    }
  }

  private makeStick(): Mesh {
    if (!this.stickGeometry) {
      this.stickGeometry = this.models.stick ?? new RoundedBoxGeometry(4, 0.42, 0.42, 1, 0.06);
      this.stickMaterials = this.models.stick
        ? [
          new MeshStandardMaterial({ color: "#f5e6c2", roughness: 0.4 }),
          new MeshStandardMaterial({ color: "#d9a93a", roughness: 0.4, metalness: 0.3 }),
          new MeshStandardMaterial({ color: "#c81f28", roughness: 0.4 }),
        ]
        : new MeshStandardMaterial({ color: "#f5e6c2", roughness: 0.4 });
    }
    const mesh = new Mesh(this.stickGeometry, this.stickMaterials!);
    mesh.userData.tile = null;
    return mesh;
  }

  private addMesh(key: string, slot: Slot): Mesh {
    const mesh = key.startsWith("s") ? this.makeStick() : this.tiles.create(slot.tile, slot.dim);
    mesh.castShadow = !this.lowSpec;
    this.meshes.set(key, mesh);
    if (slot.tile === null && slot.zone !== "stick") {
      // Keep individual poses for the director, but submit identical face-down tiles together.
      if (!this.backs) {
        this.backs = new InstancedMesh(mesh.geometry, mesh.material, 136);
        this.backs.frustumCulled = false;
        this.scene.add(this.backs);
      }
    } else this.scene.add(mesh);
    return mesh;
  }

  private removeTile(key: string): void {
    const mesh = this.meshes.get(key);
    if (!mesh) return;
    this.meshes.delete(key);
    this.scene.remove(mesh);
    const line = mesh.children.find(child => child.name === "callOutline") as LineSegments | undefined;
    if (line) {
      line.geometry.dispose();
      (line.material as LineBasicMaterial).dispose();
    }
    this.tiles.release(mesh);
  }

  private clearTiles(): void {
    for (const key of this.meshes.keys()) this.removeTile(key);
  }

  private clearBacks(): void {
    this.backs?.removeFromParent();
    this.backs?.dispose();
    this.backs = undefined;
  }

  private syncBacks(): void {
    const batch = this.backs;
    if (!batch) return;
    batch.castShadow = !this.lowSpec;
    batch.count = 0;
    for (const mesh of this.meshes.values()) {
      if (mesh.parent || !mesh.visible) continue;
      mesh.updateMatrix();
      batch.setMatrixAt(batch.count++, mesh.matrix);
    }
    batch.instanceMatrix.needsUpdate = true;
  }

  private pose(slot: Slot): Pose {
    return slotPose(slot);
  }

  private setPose(mesh: Mesh, p: Pose): void {
    mesh.position.set(p.x, p.y, p.z);
    mesh.scale.setScalar(p.s);
    if (mesh.rotation.x !== p.rx || mesh.rotation.y !== p.ry || mesh.rotation.z !== 0 || mesh.rotation.order !== "YXZ") {
      mesh.rotation.set(p.rx, p.ry, 0, "YXZ");
    }
  }

  private readPose(mesh: Mesh): Pose {
    return {
      x: mesh.position.x, y: mesh.position.y, z: mesh.position.z,
      rx: mesh.rotation.x, ry: mesh.rotation.y, s: mesh.scale.x,
    };
  }

  // ---- animation -------------------------------------------------------------------------

  private endFlight(landed = false): void {
    this.landed?.remove();
    // After normal completion the cached board still lacks this tile until the next paint.
    this.landed = landed ? this.flight : undefined;
    if (!landed) this.flight?.remove();
    this.flight = undefined;
    this.handDraw = false;
    this.invalidate();
  }

  async animate(step: Step): Promise<void> {
    if (this.canvas.ownerDocument.hidden) {
      if ("to" in step) {
        this.ownHandHidden = true;
        this.applyLayout(step.to);
      }
      return;
    }
    if (step.kind === "win") return this.animateWin(step.tier);
    if (!("to" in step)) return;
    const epoch = this.epoch;
    const alive = () => !this.disposed && epoch === this.epoch;
    const { kind } = step;
    this.ownHandHidden = kind !== "deal";
    this.groupMotion = kind === "deal" || kind === "call";
    if (kind === "deal" && step.from !== this.lastLayout) this.applyLayout(step.from);
    const moves = this.plan(step.from, step.to);
    this.applyOwnHandVisibility(step.to);
    const myDraw = "Drew" in step.event && step.to.get(`t${step.event.Drew.tile}`)?.zone === "draw"
      ? `t${step.event.Drew.tile}` : null;
    const calm = reducedMotionOn();
    if (this.lowSpec && this.isPhoneLandscape() && !calm && this.canvas.isConnected &&
        (kind === "draw" || kind === "discard" || kind === "tsumogiri" || kind === "riichi") &&
        !this.tweens.active && !this.diceTweens.active && !this.clearWinReveal) {
      // The latest discard may also be lifted by an outline. Its river slot hasn't moved.
      const visible = moves.filter(m => m.mesh.visible &&
        !(step.from.get(m.key)?.zone === "river" && step.to.get(m.key)?.zone === "river"));
      if (visible.length === 1) {
        this.flight = tileFlight(this.canvas, visible[0].mesh);
        this.invalidate();
      } else if (!visible.length && myDraw) {
        // The local hand already animates in the HUD. Only the wall changes in WebGL.
        this.handDraw = true;
        this.invalidate();
      }
    }
    const discard = "Discarded" in step.event ? `t${step.event.Discarded.tile}` : null;
    const stick = "RiichiAccepted" in step.event ? `s${step.event.RiichiAccepted.seat}` : null;

    // Frames stop in a background tab. A watchdog finishes the tween anyway, so the Director's queue
    // never stalls behind an animation that nobody is drawing.
    const run = (ms: number, apply: (k: number) => void, ease: Ease = easeOutCubic) => {
      // A multi-stage move may have gone into the background between awaits.
      if (this.canvas.ownerDocument.hidden) {
        apply(1);
        return Promise.resolve();
      }
      const guard = setTimeout(() => this.tweens.finishAll(), ms * 2 + 500);
      return this.tweens.add(ms, apply, ease).finally(() => clearTimeout(guard));
    };
    const fly = (ms: number, arc: number, perTile: number, ease: Ease = easeOutCubic) => run(ms, k => {
      for (const m of moves) {
        const elapsed = k * ms - m.delay;
        if (elapsed < 0) continue;
        const span = Math.max(1, ms - m.delay);
        const kk = Math.min(1, elapsed / Math.min(perTile, span));
        const e = ease(kk);
        // Only the played piece leaves the felt. Sorting the rest of a hand is a slide.
        const lifted = discard ? m.key === discard : stick ? m.key === stick
          : kind !== "draw" || step.to.get(m.key)?.zone === "draw";
        const height = !lifted || calm ? 0 : (discard || stick || kind === "draw"
          ? 4 * kk * (1 - kk) : Math.sin(Math.PI * kk)) * arc;
        this.setPose(m.mesh, {
          x: lerp(m.from.x, m.to.x, e), y: lerp(m.from.y, m.to.y, e) + height,
          z: lerp(m.from.z, m.to.z, e), rx: lerp(m.from.rx, m.to.rx, e), ry: lerp(m.from.ry, m.to.ry, e),
          s: lerp(m.from.s, m.to.s, e),
        });
        if (m.key === stick) m.mesh.rotation.y += height * .26;
      }
    }, (t) => t);

    const play = (name: SfxKind) => { if (alive()) this.sfx.play(name); };
    switch (kind) {
      case "deal": {
        await this.breakWall(step.from, run, alive);
        if (!alive()) break;
        play("deal");
        const n = moves.length;
        moves.forEach((m, i) => { m.delay = n > 1 ? (i / (n - 1)) * (STEP_MS.deal - 400) : 0; });
        await fly(STEP_MS.deal, 0.8, 400);
        break;
      }
      case "draw": {
        if (myDraw && !calm && this.canvas.isConnected) this.drawFrame = requestAnimationFrame(() => {
          if (!alive()) return;
          // The local 3D copy is hidden. Move only the face, keeping its touch target fixed.
          this.canvas.closest(".table-screen")?.querySelector(`.drawn-tile[data-tile="${myDraw.slice(1)}"] .tile-face`)
            ?.animate?.([
              { transform: "translate(8%, -13%) rotate(4deg)" },
              { transform: "none", offset: STEP_MS.draw / STEP_MS.drawMine },
              { transform: "translateY(-3%)", offset: .86 },
              { transform: "none" },
            ], { duration: STEP_MS.drawMine / this.tweens.speed });
        });
        await fly(STEP_MS.draw, 1.05, STEP_MS.draw, easeInOutQuad);
        play("draw");
        if (myDraw && alive() && !calm) await run(STEP_MS.drawMine - STEP_MS.draw, () => {});
        break;
      }
      case "discard":
      case "riichi":
        await fly(220, kind === "riichi" ? 1.55 : 1.15, 220, easeInOutQuad);
        if (alive()) {
          play(kind === "riichi" ? "riichi" : "discard");
          const landed = moves.find(m => m.key === discard);
          if (landed && !calm) await run(STEP_MS.discard - 220, k => {
            landed.mesh.position.y = landed.to.y + .085 * 4 * k * (1 - k);
          }, t => t);
        }
        break;
      case "tsumogiri":
        await fly(STEP_MS.tsumogiri, .48, STEP_MS.tsumogiri);
        play("tsumogiri");
        break;
      case "riichiStick":
        await fly(STEP_MS.riichiStick, 1.3, STEP_MS.riichiStick, easeInOutQuad);
        play("stick");
        // The stick has reached the center panel: a 1 s light burst there, not awaited so the queue keeps going.
        {
          const tray = stick && step.to.get(stick);
          if (alive() && tray && !calm && !this.canvas.ownerDocument.hidden) {
            void this.riichiBurst({ x: tray.pos[0], y: tray.pos[1], z: tray.pos[2] }, epoch);
          }
        }
        break;
      case "call":
        await fly(STEP_MS.call, 1.2, STEP_MS.call, easeInOutQuad);
        if ("Called" in step.event) {
          const { meld } = step.event.Called;
          play("Chi" in meld ? "chi" : "Pon" in meld ? "pon" : "kan");
        }
        break;
      case "dora":
        await fly(STEP_MS.dora, 1.4, STEP_MS.dora, easeInOutQuad);
        play("dora");
        break;
    }
    if (alive()) {
      this.groupMotion = false;
      this.ownHandHidden = true;
      this.applyLayout(step.to, true);
    }
  }

  /**
   * The wall is broken where the dice said: the stack that is dealt first (w0, w1) and the stack
   * before it (the last two dead-wall tiles) slide apart along the wall and settle back. Skipped for
   * reduced motion.
   */
  private async breakWall(
    from: Map<string, Slot>,
    run: (ms: number, apply: (k: number) => void, ease?: Ease) => Promise<void>,
    alive: () => boolean,
  ): Promise<void> {
    // Four meshes move: cheap enough for low-spec too. Only reduced motion skips it.
    if (reducedMotionOn()) return;
    const near = ["d12", "d13"].map(k => this.meshes.get(k));
    const far = ["w0", "w1"].map(k => this.meshes.get(k));
    const a = from.get("d13"), b = from.get("w0");
    if (!a || !b || near.some(m => !m) || far.some(m => !m)) return;
    let dx = b.pos[0] - a.pos[0], dz = b.pos[2] - a.pos[2];
    const len = Math.hypot(dx, dz);
    if (len < 1e-6) return;
    dx /= len; dz /= len;
    const gap = 0.9; // about one tile width, so the opening reads clearly
    const base = [...near, ...far].map(m => ({ mesh: m!, x: m!.position.x, z: m!.position.z }));
    await run(STEP_MS.wallBreak, k => {
      if (!alive()) return;
      // slide apart, hold, settle back: ends exactly on the layout, so the deal never starts displaced
      const ramp = k < 0.3 ? k / 0.3 : k > 0.7 ? (1 - k) / 0.3 : 1;
      const o = easeInOutQuad(ramp) * gap;
      base.forEach((t, i) => {
        const sign = i < 2 ? -1 : 1;
        t.mesh.position.x = t.x + sign * dx * o;
        t.mesh.position.z = t.z + sign * dz * o;
      });
    }, t => t);
    if (!alive()) return;
    base.forEach(t => { t.mesh.position.x = t.x; t.mesh.position.z = t.z; });
  }

  /**
   * Pair the keys that appear with the ones that vanish (a hidden hand tile becomes a river tile,
   * a wall tile becomes a hand tile, a dead-wall tile flips into a dora) and return every mesh that has to move.
   */
  private plan(from: Map<string, Slot>, to: Map<string, Slot>): Move[] {
    const removed = [...from.keys()].filter(k => !to.has(k));
    const added = [...to.keys()].filter(k => !from.has(k));
    // Order each source group once. Wall slots advance, concealed hands lose the last slot first.
    const index = (key: string) => Number(key.slice(key.startsWith("h") ? 3 : 1));
    removed.sort((a, b) => a[0] === b[0] ? (index(a) - index(b)) * (a[0] === "h" ? -1 : 1) : a[0] < b[0] ? -1 : 1);
    const takeSource = (seat: number, key: string): Mesh | null => {
      const prefixes = key.startsWith("s") ? [] : [`h${seat}-`, "w", "d"];
      for (const prefix of prefixes) {
        const at = removed.findIndex(k => k.startsWith(prefix));
        if (at >= 0) return this.meshes.get(removed.splice(at, 1)[0]) ?? null;
      }
      return null;
    };
    const moves: Move[] = [];
    const sources = new Map<string, Mesh | null>();
    for (const key of added) sources.set(key, takeSource(to.get(key)!.seat, key));
    for (const key of removed) this.removeTile(key);
    for (const [key, source] of sources) {
      const slot = to.get(key)!;
      const mesh = this.addMesh(key, slot);
      const target = this.pose(slot);
      if (source) {
        this.setPose(mesh, this.readPose(source));
        source.visible = false;
        this.scene.remove(source);
      } else if (key.startsWith("s")) {
        this.setPose(mesh, { ...target, x: target.x * 2.6, z: target.z * 2.6 });
      } else {
        this.setPose(mesh, target);
      }
    }
    for (const [key, slot] of to) {
      const mesh = this.meshes.get(key);
      if (!mesh) continue;
      const target = this.pose(slot);
      const { position, rotation } = mesh;
      if (Math.abs(position.x - target.x) + Math.abs(position.y - target.y) + Math.abs(position.z - target.z)
        + Math.abs(rotation.x - target.rx) + Math.abs(rotation.y - target.ry) > 1e-4) {
        moves.push({ key, mesh, from: this.readPose(mesh), to: target, delay: 0 });
      }
    }
    return moves;
  }

  // ---- win presentation effects ---------------------------------------------------------

  private clearWinReveal?: () => void;

  revealWin(win: Parameters<NonNullable<SceneSink["revealWin"]>>[0]): (() => void) | undefined {
    const slots = [...this.lastLayout.entries()].filter(([, slot]) =>
      slot.seat === win.winner && (slot.zone === "hand" || slot.zone === "draw"));
    const concealed = win.hand.filter(id => id !== win.win_tile);
    const standing = slots.filter(([, slot]) => slot.zone === "hand");
    if (standing.length !== concealed.length || !standing.length) return;

    const [firstKey, first] = standing[0];
    const mine = firstKey.startsWith("t");
    const draw = slots.find(([, slot]) => slot.zone === "draw")?.[1];
    const offset = first.scale * (standing.length + 0.5);
    const winSlot: Slot = draw ?? { ...first, pos: [
      first.pos[0] + offset * Math.cos(first.rotY),
      first.pos[1],
      first.pos[2] - offset * Math.sin(first.rotY),
    ] };
    const tiles = [...standing.map(([key, slot], i) => ({
      slot, id: slot.tile ?? concealed[i], original: this.meshes.get(key), visibleAtStart: mine,
    })), {
      slot: winSlot, id: win.win_tile, original: this.meshes.get(slots.find(([, slot]) => slot === draw)?.[0] ?? ""),
      visibleAtStart: mine && win.from === null,
    }];
    return this.presentHands(tiles);
  }

  revealDraw(draw: Parameters<NonNullable<SceneSink["revealDraw"]>>[0]): (() => void) | undefined {
    const tiles = [];
    for (let seat = 0; seat < draw.tenpai.length; seat++) {
      if (!draw.tenpai[seat]) continue;
      const hand = draw.hands[seat];
      const slots = [...this.lastLayout.entries()].filter(([, slot]) =>
        slot.seat === seat && (slot.zone === "hand" || slot.zone === "draw"));
      if (slots.length !== hand.length || !slots.length) return;
      tiles.push(...slots.map(([key, slot], i) => ({
        slot, id: slot.tile ?? hand[i], original: this.meshes.get(key), visibleAtStart: slot.tile !== null,
      })));
    }
    if (tiles.length) return this.presentHands(tiles);
  }

  private presentHands(tiles: { slot: Slot; id: TileId; original?: Mesh; visibleAtStart: boolean }[]): () => void {
    this.clearWinReveal?.();
    const replaced = new Set(tiles.map(tile => tile.original));
    const own = [...this.lastLayout.entries()].flatMap(([key, slot]) => {
      if (slot.tile === null || (slot.zone !== "hand" && slot.zone !== "draw")) return [];
      const mesh = this.meshes.get(key);
      if (!mesh || replaced.has(mesh)) return [];
      const visible = mesh.visible;
      mesh.visible = true;
      return [{ mesh, visible }];
    });
    const rowBounds = new Map<number, { first: Slot; last: Slot }>();
    for (const { slot } of tiles) {
      const row = rowBounds.get(slot.seat);
      if (row) row.last = slot;
      else rowBounds.set(slot.seat, { first: slot, last: slot });
    }
    const meshes = tiles.map(({ slot, id, original, visibleAtStart }) => {
      const mesh = this.tiles.create(id, false);
      const pose = this.pose(slot);
      mesh.name = "win-reveal-tile";
      mesh.castShadow = !this.lowSpec;
      this.setPose(mesh, pose);
      mesh.visible = visibleAtStart;
      const visible = original?.visible ?? false;
      if (mesh.visible && original) original.visible = false;
      this.scene.add(mesh);
      const row = rowBounds.get(slot.seat)!;
      const centerX = (row.first.pos[0] + row.last.pos[0]) / 2;
      const centerZ = (row.first.pos[2] + row.last.pos[2]) / 2;
      return { mesh, pose, centerX, centerZ, original, visible };
    });
    let active = true;
    const start = setTimeout(() => {
      for (const { mesh, original } of meshes) {
        if (original) original.visible = false;
        mesh.visible = true;
      }
      const flop = (k: number) => {
        if (!active || this.disposed) return;
        this.invalidate();
        const grow = 0.1 * k;
        const tilt = k * Math.PI / 2;
        for (const { mesh, pose, centerX, centerZ } of meshes) {
          const scale = pose.s * (1 + grow);
          const forward = Math.sin(tilt) * TILE_H * scale / 2;
          this.setPose(mesh, {
            ...pose, rx: -tilt, s: scale,
            x: pose.x + (pose.x - centerX) * grow - forward * Math.sin(pose.ry),
            z: pose.z + (pose.z - centerZ) * grow - forward * Math.cos(pose.ry),
            y: (Math.cos(tilt) * TILE_H + Math.sin(tilt) * TILE_T) * scale / 2,
          });
        }
      };
      if (this.canvas.ownerDocument.hidden || reducedMotionOn()) flop(1);
      else void this.tweens.add(280, flop, easeOutCubic);
    }, WIN_TILE_IMPACT_MS);
    const cleanup = () => {
      if (!active) return;
      active = false;
      this.clearWinReveal = undefined;
      this.invalidate();
      if (!this.lowSpec) this.applyPixelRatio();
      clearTimeout(start);
      for (const { mesh, visible } of own) mesh.visible = visible;
      for (const { mesh, original, visible } of meshes) {
        this.scene.remove(mesh);
        this.tiles.release(mesh);
        if (original) original.visible = visible;
      }
    };
    this.clearWinReveal = cleanup;
    this.invalidate();
    if (!this.lowSpec) this.applyPixelRatio();
    return cleanup;
  }

  private async animateWin(tier: WinTier): Promise<void> {
    this.sfx.play("win", tier);
    if (tier < 2 || reducedMotionOn()) return;
    const epoch = this.epoch;
    const duration = PRESENTATION_MS[tier];
    const slowMs = tier >= 3 ? 500 : 0;
    const cameraX = this.camera.position.x;
    const zoom = this.camera.zoom;
    const filter = this.canvas.style.filter;
    // Composite phone shake and zoom on the cached board. The tile flip
    // still invalidates each of its frames.
    const scale = this.canvas.style.scale;
    const translate = this.canvas.style.translate;
    const composite = this.lowSpec && this.isPhoneLandscape() && !!this.clearWinReveal;
    this.compositeWin = composite;
    const speed = this.tweens.speed;
    if (tier >= 3 && !this.lowSpec) this.winSparks(tier);
    const effect = (ms: number) => {
      if (this.disposed || epoch !== this.epoch) return;
      const holding = this.lowSpec && ms >= 650 && (tier < 4 || ms <= duration - 350);
      if (holding && this.winHolding) return;
      this.winHolding = holding;
      const shake = (tier >= 4 ? 0.9 : 0.3) * Math.max(0, 1 - ms / 650);
      const offset = shake * Math.sin(ms / 24);
      if (composite) this.canvas.style.translate = offset ? `${-offset * this.width / 40}px` : translate;
      else this.camera.position.x = cameraX + offset;
      if (tier >= 4) {
        const emphasis = Math.min(ms / 350, 1, Math.max(0, (duration - ms) / 350));
        const factor = 1 + 0.14 * emphasis;
        if (composite) this.canvas.style.scale = String(factor);
        else {
          this.camera.zoom = zoom * factor;
          this.camera.updateProjectionMatrix();
        }
        this.canvas.style.filter = `brightness(${1 - 0.32 * emphasis})`;
      }
      if (tier >= 3 && ms <= 500) {
        this.canvas.style.filter = `brightness(${1 + 0.42 * Math.sin(Math.PI * ms / 500)})`;
      } else if (tier === 3) {
        this.canvas.style.filter = filter;
      }
      if (this.sparks) {
        this.sparks.scale.setScalar(0.24 + Math.min(1.8, ms / 750));
        this.sparks.rotation.y = ms * 0.0007;
        this.sparks.material.opacity = Math.max(0, Math.min(ms / 80, 1 - ms / 1300));
      }
    };
    const play = async (start: number, len: number, rate: number) => {
      this.tweens.speed = rate;
      const watchdog = setTimeout(() => this.tweens.finishAll(), len);
      try {
        await this.tweens.add(len * rate, progress => effect(start + progress * len));
      } finally {
        clearTimeout(watchdog);
      }
    };
    try {
      if (slowMs) await play(0, slowMs, 0.5);
      if (epoch === this.epoch && !this.disposed && !this.canvas.ownerDocument.hidden) {
        await play(slowMs, duration - slowMs, 1);
      }
    } finally {
      this.winHolding = false;
      this.compositeWin = false;
      if (composite) {
        this.canvas.style.translate = translate;
        this.canvas.style.scale = scale;
      }
      this.invalidate();
      this.tweens.speed = speed;
      this.camera.position.x = cameraX;
      this.camera.zoom = zoom;
      this.camera.updateProjectionMatrix();
      this.canvas.style.filter = filter;
      this.clearSparks();
    }
  }

  /** Expanding ring of light around the landed riichi stick. Low-spec: 8 points instead of 32. */
  private async riichiBurst(at: { x: number; y: number; z: number }, epoch: number): Promise<void> {
    this.clearBurst();
    const count = this.lowSpec ? 8 : 32;
    const points = Array.from({ length: count }, (_, i) => {
      const angle = (i / count) * Math.PI * 2;
      return new Vector3(Math.cos(angle), 0.2 + (i % 3) * 0.15, Math.sin(angle));
    });
    const geometry = new BufferGeometry().setFromPoints(points);
    const material = new PointsMaterial({
      color: 0xfff1b8, size: this.lowSpec ? 0.35 : 0.5, transparent: true, opacity: 0, depthWrite: false,
    });
    const burst = new Points(geometry, material);
    burst.position.set(at.x, at.y + 0.2, at.z);
    this.burst = burst;
    this.scene.add(burst);
    const guard = setTimeout(() => this.tweens.finishAll(), STEP_MS.riichiBurst * 2 + 500);
    try {
      await this.tweens.add(STEP_MS.riichiBurst, k => {
        if (this.disposed || epoch !== this.epoch || this.burst !== burst) return;
        burst.scale.setScalar(0.4 + 3.2 * k);
        material.opacity = Math.min(1, k * 6) * (1 - k);
      }, easeOutCubic);
    } finally {
      clearTimeout(guard);
      if (this.burst === burst) this.clearBurst();
    }
  }

  private clearBurst(): void {
    if (!this.burst) return;
    this.scene.remove(this.burst);
    this.burst.geometry.dispose();
    this.burst.material.dispose();
    this.burst = null;
  }

  burstCount(): number {
    return this.burst?.geometry.getAttribute("position")?.count ?? 0;
  }

  private clearSparks(): void {
    if (!this.sparks) return;
    this.scene.remove(this.sparks);
    this.sparks.geometry.dispose();
    this.sparks.material.dispose();
    this.sparks = null;
  }

  private winSparks(tier: WinTier): Points<BufferGeometry, PointsMaterial> {
    const points = Array.from({ length: tier === 5 ? 48 : 24 }, (_, i) => {
      const angle = i * 2.4;
      const radius = 3 + (i % 7) * 1.9;
      return new Vector3(Math.cos(angle) * radius, 1 + (i % 5), Math.sin(angle) * radius);
    });
    const geometry = new BufferGeometry().setFromPoints(points);
    const material = new PointsMaterial({ color: 0xffdf8c, size: 0.55, transparent: true, opacity: 0, depthWrite: false });
    const sparks = new Points(geometry, material);
    this.sparks = sparks;
    this.scene.add(sparks);
    return sparks;
  }

  setSpeed(speed: number): void {
    this.tweens.speed = speed;
  }

  flush(): void {
    this.endFlight();
    this.diceEpoch++;
    this.diceTweens.finishAll();
    this.epoch++;
    this.groupMotion = false;
    this.tweens.finishAll();
  }

  /**
   * Rolls the two dice in the middle of the table once per entry of `rolls` (first hand: roller's then
   * dealer's), shows "a + b = sum" after each, then sinks them and takes them off the table. The final
   * orientation is exact: the rolled values end on top. Reduced motion skips the tumble.
   */
  async rollDice(rolls: [number, number][]): Promise<void> {
    if (!rolls.length || this.disposed || this.canvas.ownerDocument.hidden) return;
    this.diceBacksReady = false;
    const epoch = this.diceEpoch;
    const alive = () => !this.disposed && epoch === this.diceEpoch && !this.canvas.ownerDocument.hidden;
    const calm = reducedMotionOn();
    const rig = (this.diceRig ??= new DiceRig(this.canvas.ownerDocument));
    const run = (ms: number, apply: (k: number) => void, ease: Ease = t => t) => {
      const guard = setTimeout(() => this.diceTweens.finishAll(), ms * 2 + 500);
      return this.diceTweens.add(ms, apply, ease).finally(() => clearTimeout(guard));
    };
    rig.dice.forEach(d => { d.castShadow = !this.lowSpec; });
    rig.group.scale.setScalar(1);
    (rig.label.material as { opacity: number }).opacity = 1;
    rig.label.visible = false;
    rig.label.position.set(0, 1.2, 4.2);
    rig.group.visible = true;
    this.scene.add(rig.group);
    const q = new Quaternion(), spin = new Quaternion(), axis = new Vector3();
    try {
      for (let i = 0; i < rolls.length; i++) {
        if (!alive()) return;
        const roll = rolls[i];
        const pose = (k: number) => {
          const e = easeOutCubic(k);
          rig.dice.forEach((die, d) => {
            const side = d === 0 ? -1 : 1;
            const endX = side * 1.7 + i * 0.4, endZ = -0.4 + side * 0.3 - i * 0.3;
            die.position.set(
              lerp(side * -4 - 1, endX, e),
              DICE_REST_Y + 6 * (1 - k) * (1 - k) * Math.abs(Math.cos(k * Math.PI * 2.5)),
              lerp(7 + d, endZ, e),
            );
            restingQuaternion(roll[d], side * (0.35 + i * 0.5), q);
            axis.set(1, 0.4 * side, 0.7).normalize();
            die.quaternion.copy(spin.setFromAxisAngle(axis, (1 - e) * (3 + d) * Math.PI * 2)).multiply(q);
          });
        };
        rig.label.visible = false;
        if (calm) pose(1);
        else await run(rolls.length > 1 ? (i === 0 ? STEP_MS.diceFirst : STEP_MS.diceSecond) : STEP_MS.diceOnce, pose, t => t);
        if (!alive()) return;
        pose(1);
        rig.setLabel(`${roll[0]} + ${roll[1]} = ${roll[0] + roll[1]}`);
        rig.label.visible = true;
        this.diceHolding = true;
        this.invalidate();
        await run(calm ? STEP_MS.diceCalm : rolls.length > 1 ? STEP_MS.diceHoldTwo : STEP_MS.diceHoldOne, () => undefined);
        this.diceHolding = false;
      }
      if (alive() && !calm) {
        await run(STEP_MS.diceFade, k => {
          rig.group.scale.setScalar(1 - k);
          (rig.label.material as { opacity: number }).opacity = 1 - k;
        });
      }
    } finally {
      this.diceHolding = false;
      this.invalidate();
      rig.group.visible = false;
      this.scene.remove(rig.group);
    }
  }

  diceState(): { visible: boolean; tops: number[]; label: string } {
    const rig = this.diceRig;
    if (!rig) return { visible: false, tops: [], label: "" };
    return {
      visible: rig.group.visible && rig.group.parent === this.scene,
      tops: rig.dice.map(d => topFaceValue(d.quaternion)),
      label: rig.label.visible ? rig.labelText : "",
    };
  }

  // ---- picking and frame loop ------------------------------------------------------------

  /** Pale lift and outline on discarded and called tiles that match the pre-selected hand tile. */
  private applyMark(): void {
    this.invalidate();
    for (const [key, mesh] of this.meshes) {
      const slot = this.lastLayout.get(key);
      if (!slot) continue;
      const id = mesh.userData.tile as number | null;
      if (id === null) continue;
      const kindMatch = this.markedKind !== null
        && (slot.zone === "river" || slot.zone === "meld")
        && tileKind(id) === this.markedKind;
      const match = kindMatch || this.markedIds?.has(id) === true;
      mesh.position.y = slot.pos[1] + (match ? CALL_HIGHLIGHT.lift : 0);
      setCallOutline(mesh, match);
      const material = this.tiles.printedFace(mesh);
      if (material?.map) {
        material.emissive.set(match ? CALL_HIGHLIGHT.light : 0x000000);
        material.emissiveIntensity = match ? CALL_HIGHLIGHT.intensity : 0;
      }
    }
  }

  /** Soft pulse and outline on the newest river tile, drawn after the kind highlight. */
  private applyLatest(pulse: number): void {
    if (this.latestDiscard === null) return;
    const key = `t${this.latestDiscard}`;
    const slot = this.lastLayout.get(key);
    const mesh = this.meshes.get(key);
    if (slot?.zone !== "river" || !mesh || mesh.userData.tile !== this.latestDiscard) return;
    mesh.position.y = slot.pos[1] + CALL_HIGHLIGHT.lift;
    setCallOutline(mesh, true);
    const material = this.tiles.printedFace(mesh);
    if (material?.map) {
      material.emissive.set(CALL_HIGHLIGHT.light);
      material.emissiveIntensity = CALL_HIGHLIGHT.intensity + CALL_HIGHLIGHT.pulse * pulse;
    }
  }

  meshCount(): number {
    return this.meshes.size;
  }

  meshPosition(key: string): { x: number; y: number; z: number } | null {
    const mesh = this.meshes.get(key);
    return mesh ? { x: mesh.position.x, y: mesh.position.y, z: mesh.position.z } : null;
  }

  meshVisible(key: string): boolean {
    return this.meshes.get(key)?.visible ?? false;
  }

  particleCount(): number {
    return this.sparks?.geometry.getAttribute("position")?.count ?? 0;
  }

  tileRects(): { zone: string; seat: number; tile: TileId | null; x: number; y: number; width: number; height: number }[] {
    const out: { zone: string; seat: number; tile: TileId | null; x: number; y: number; width: number; height: number }[] = [];
    this.camera.updateMatrixWorld();
    const corner = new Vector3();
    for (const [key, mesh] of this.meshes) {
      const slot = this.lastLayout.get(key);
      if (!slot) continue;
      mesh.updateMatrixWorld();
      const geometry = mesh.geometry as BufferGeometry;
      if (!geometry.boundingBox) geometry.computeBoundingBox();
      const box = geometry.boundingBox;
      if (!box) continue;
      let x0 = Infinity, y0 = Infinity, x1 = -Infinity, y1 = -Infinity;
      for (const cx of [box.min.x, box.max.x]) for (const cy of [box.min.y, box.max.y]) for (const cz of [box.min.z, box.max.z]) {
        corner.set(cx, cy, cz).applyMatrix4(mesh.matrixWorld).project(this.camera);
        const x = (corner.x + 1) * this.width / 2, y = (1 - corner.y) * this.height / 2;
        x0 = Math.min(x0, x); y0 = Math.min(y0, y); x1 = Math.max(x1, x); y1 = Math.max(y1, y);
      }
      out.push({ zone: slot.zone, seat: slot.seat, tile: slot.tile, x: x0, y: y0, width: x1 - x0, height: y1 - y0 });
    }
    return out;
  }

  project(world: Vector3): { x: number; y: number } {
    this.camera.updateMatrixWorld();
    const p = world.clone().project(this.camera);
    return { x: ((p.x + 1) / 2) * this.width, y: ((1 - p.y) / 2) * this.height };
  }

  pick(x: number, y: number): TileId | null {
    this.camera.updateMatrixWorld();
    this.scene.updateMatrixWorld(true);
    const ndc = new Vector2((x / this.width) * 2 - 1, -(y / this.height) * 2 + 1);
    this.raycaster.setFromCamera(ndc, this.camera);
    const hit = this.raycaster.intersectObjects([...this.meshes.values()].filter(m => m.visible), false)
      .find(h => h.object.userData.tile !== null);
    return hit ? (hit.object.userData.tile as TileId) : null;
  }

  tick(nowMs: number): void {
    if (this.canvas.ownerDocument.hidden) return;
    // Include the final tween frame even when update() completes the motion.
    const diceOnly = this.diceTweens.active && !this.tweens.active && !this.clearWinReveal && !this.groupMotion;
    const moving = (this.tweens.active && !this.winHolding && !this.compositeWin) || (this.diceTweens.active && !this.diceHolding);
    this.tweens.update(nowMs);
    this.diceTweens.update(nowMs);
    if (!this.canvas.isConnected || !(this.observedVisible ?? (this.canvas.clientWidth > 0))) {
      this.wasHidden = true;
      return;
    }
    // Let the hand and HUD paint before resuming WebGL after the rotate gate.
    if (this.wasHidden) {
      this.wasHidden = false;
      this.invalidate();
      return;
    }
    this.sampleFrame(nowMs);
    // Keep the last frame on budget phones. The DOM portrait still animates while waiting.
    const cache = this.lowSpec && this.isPhoneLandscape();
    if ((this.flight || this.handDraw) && (!cache || this.diceTweens.active || this.clearWinReveal)) this.endFlight();
    this.flight?.update(this.camera, this.width, this.height);
    // Reduce fill only for full-board motion. Restore sharp faces during holds and at rest.
    const motion = cache && (this.groupMotion || (this.diceTweens.active && !this.diceHolding)
      || (!!this.clearWinReveal && this.tweens.active && !this.winHolding && !this.compositeWin));
    if (motion !== this.motionResolution) {
      this.motionResolution = motion;
      this.applyPixelRatio();
      this.invalidate();
    }
    const animating = moving && !this.flight && !this.handDraw;
    if (cache && !animating && !this.dirty) return;
    if (this.panelPending) this.paintPanel();
    if (this.haloPending && this.panelInfo) this.paintHalo(this.panelInfo);
    this.dirty = animating; // One extra frame for cleanup after the tween resolves.
    const pulse = cache ? 0.75 : 0.5 + 0.5 * Math.sin(nowMs / 180);
    if (this.turnGlow.visible) this.turnGlow.material.opacity = pulse;
    if (this.latestDiscard !== null) this.applyLatest(pulse);
    const flying = this.flight?.mesh;
    if (flying) flying.visible = false;
    try {
      // The preview wall is stationary throughout a roll, including the result hold.
      if (!diceOnly || !this.diceBacksReady) this.syncBacks();
      this.diceBacksReady = diceOnly;
      this.renderer.render(this.scene, this.camera);
      this.landed?.remove();
      this.landed = undefined;
    } finally {
      if (flying) flying.visible = true;
    }
  }

  /** Recheck phones after startup: the first window may precede model loading. */
  private sampleFrame(nowMs: number): void {
    if (!this.watchPerf || this.perfSettled || this.lowSpec) return;
    if (this.perfOrigin === null) {
      this.perfOrigin = nowMs;
      this.lastFrame = nowMs;
      return;
    }
    const dt = nowMs - (this.lastFrame ?? nowMs);
    this.lastFrame = nowMs;
    if (dt > 0 && dt < 250) {
      this.perfSum += dt;
      this.perfFrames += 1;
    }
    if (nowMs - this.perfOrigin < LOW_SPEC_WINDOW_MS) return;
    const phone = this.isPhoneLandscape();
    const limit = phone ? 1000 / 30 : LOW_SPEC_FRAME_MS;
    if (this.perfFrames > 0 && this.perfSum / this.perfFrames > limit) {
      this.setLowSpec(true);
      this.onAutoLowSpec?.();
    } else if (phone) {
      this.perfOrigin = nowMs;
      this.perfFrames = this.perfSum = 0;
    } else {
      this.perfSettled = true;
    }
  }

  private onVisibilityChange = (): void => {
    cancelAnimationFrame(this.frame);
    cancelAnimationFrame(this.drawFrame);
    this.invalidate();
    this.diceBacksReady = false;
    this.perfOrigin = this.lastFrame = null;
    this.perfFrames = this.perfSum = 0;
    if (this.canvas.ownerDocument.hidden) {
      // Finish the current step without cancelling the Director's target layout.
      this.endFlight();
      this.tweens.finishAll();
      this.diceTweens.finishAll();
    } else if (this.autoRun) this.loop();
  };

  private loop = (): void => {
    if (this.disposed) return;
    this.frame = requestAnimationFrame(now => {
      this.tick(now);
      this.loop();
    });
  };

  dispose(): void {
    this.clearWinReveal?.();
    this.disposed = true;
    this.endFlight();
    this.canvas.removeEventListener("webglcontextrestored", this.invalidate);
    this.canvas.ownerDocument.removeEventListener("visibilitychange", this.onVisibilityChange);
    cancelAnimationFrame(this.drawFrame);
    cancelAnimationFrame(this.frame);
    this.light.shadow.dispose();
    this.clearTiles();
    this.tiles.dispose();
    this.atlas?.dispose();
    this.panelTexture.dispose();
    this.turnGlow.material.map?.dispose();
    this.turnGlow.material.dispose();
    this.clearBacks();
    this.panelMesh.geometry.dispose();
    (this.panelMesh.material as MeshBasicMaterial).dispose();
    this.felt.geometry.dispose();
    (this.felt.material as MeshStandardMaterial).dispose();
    this.diceRig?.dispose();
    this.renderer.dispose();
  }
}
