import {
  AmbientLight, Camera, CanvasTexture, Color, DirectionalLight, Mesh, MeshBasicMaterial, MeshStandardMaterial, Object3D, PerspectiveCamera,
  PlaneGeometry, Raycaster, Scene, SRGBColorSpace, Texture, Vector2, Vector3, WebGLRenderer,
} from "three";
import type { TileId } from "../protocol/TileId";
import type { SceneSink, Step } from "./director";
import type { Slot } from "./layout";
import { drawPanel, type PanelInfo } from "./panel";
import { loadModels, type ModelLoader, type Models } from "./models";
import { tileKind } from "../tiles";
import { createAtlas, loadFaceAtlas, TileFactory } from "./tileMesh";
import { Tweens } from "./tween";

/** The part of `WebGLRenderer` the scene uses; tests inject a fake. */
export interface RendererLike {
  setSize(width: number, height: number, updateStyle?: boolean): void;
  setPixelRatio?(ratio: number): void;
  render(scene: Scene, camera: Camera): void;
  dispose(): void;
  shadowMap?: { enabled: boolean };
}

export interface TableScene {
  /** Tile under a point given in CSS pixels relative to the canvas, or null. */
  pick(x: number, y: number): TileId | null;
  resize(width: number, height: number): void;
  setLowSpec(lowSpec: boolean): void;
  /** Redraws the table's center score panel (round, wall count, honba, sticks, scores per seat). */
  setPanel(info: PanelInfo): void;
  /** Lifts river and open-meld tiles of this kind. Null clears the mark. */
  highlightKind(kind: number | null): void;
  /** The newest discard still in a river. Null clears the glow. */
  setLatestDiscard(id: number | null): void;
  /** Which Blender assets replaced the procedural stand-ins (for tests and debugging). */
  usingModels(): { tile: boolean; table: boolean };
  /** Number of tile meshes currently on the table (for tests and debugging). */
  meshCount(): number;
  /** Canvas pixel position of a world point (for tests and debugging). */
  project(world: Vector3): { x: number; y: number };
  dispose(): void;
}

type Options = { renderer?: RendererLike; lowSpec: boolean; models?: ModelLoader };

function makeRenderer(canvas: HTMLCanvasElement): RendererLike | null {
  try {
    return new WebGLRenderer({ canvas, antialias: true });
  } catch {
    return null;
  }
}

export function createTableScene(
  canvas: HTMLCanvasElement, opts: Options,
): (TableScene & SceneSink) | null {
  const renderer = opts.renderer ?? makeRenderer(canvas);
  if (!renderer) return null;
  return new Table3D(canvas, renderer, opts.lowSpec, opts.models ?? loadModels);
}

class Table3D implements TableScene, SceneSink {
  private scene = new Scene();
  private camera = new PerspectiveCamera(38, 16 / 9, 1, 200);
  private tweens = new Tweens();
  private panelTexture: CanvasTexture;
  private panelMesh: Mesh;
  private atlas: Texture | null;
  private tiles: TileFactory;
  private models: Models = {};
  private lastLayout: Map<string, Slot> = new Map();
  private markedKind: number | null = null;
  private panelInfo: PanelInfo | null = null;
  private latestDiscard: number | null = null;
  private tableModel: Object3D | null = null;
  private meshes = new Map<string, Mesh>();
  private light = new DirectionalLight(0xffffff, 2.0);
  private raycaster = new Raycaster();
  private felt: Mesh;
  private width: number;
  private height: number;
  private frame = 0;
  private disposed = false;

  constructor(
    private canvas: HTMLCanvasElement, private renderer: RendererLike, private lowSpec: boolean,
    loader: ModelLoader,
  ) {
    this.width = canvas.clientWidth || canvas.width || 640;
    this.height = canvas.clientHeight || canvas.height || 360;
    this.atlas = createAtlas(canvas.ownerDocument);
    this.tiles = new TileFactory(this.atlas);
    loadFaceAtlas().then(atlas => {
      if (!atlas || this.disposed) {
        atlas?.dispose();
        return;
      }
      this.useAtlas(atlas);
    }).catch(() => undefined);
    this.scene.background = new Color("#0a1a17");
    this.scene.add(new AmbientLight(0xffffff, 1.0));
    this.light.position.set(6, 30, 10);
    this.scene.add(this.light);
    this.felt = new Mesh(
      new PlaneGeometry(90, 90),
      new MeshStandardMaterial({ color: "#143d35", roughness: 0.95 }),
    );
    this.felt.rotation.x = -Math.PI / 2;
    this.felt.receiveShadow = true;
    this.scene.add(this.felt);
    // fixed camera behind my seat (+z), looking at the middle of the table
    this.panelTexture = new CanvasTexture(canvas.ownerDocument.createElement("canvas"));
    this.panelTexture.colorSpace = SRGBColorSpace;
    this.panelMesh = new Mesh(
      new PlaneGeometry(9.6, 9.6),
      new MeshBasicMaterial({ map: this.panelTexture, transparent: true }),
    );
    this.panelMesh.rotation.x = -Math.PI / 2;
    this.panelMesh.position.y = 0.1;
    this.scene.add(this.panelMesh);
    // steep, tight view like Mahjong Soul / Tenhou: walls fill the screen, my hand is large at the bottom
    this.camera.position.set(0, 42, 34);
    this.camera.lookAt(0, 0, 5);
    this.setLowSpec(lowSpec);
    this.resize(this.width, this.height);
    this.loop();
    // Blender assets arrive later; if they fail the procedural table and tiles stay
    loader().then(models => this.useModels(models), () => undefined);
  }

  private useAtlas(atlas: Texture): void {
    for (const mesh of this.meshes.values()) this.scene.remove(mesh);
    this.meshes.clear();
    const keepModel = this.models.tile !== undefined;
    this.tiles.dispose(!keepModel);
    this.atlas?.dispose();
    this.atlas = atlas;
    this.tiles = new TileFactory(atlas, this.models.tile);
    if (this.lastLayout.size) this.snap(this.lastLayout);
  }

  private useModels(models: Models): void {
    if (this.disposed) return;
    this.models = models;
    if (models.table) {
      this.scene.remove(this.felt);
      this.tableModel = models.table;
      models.table.traverse(o => {
        if ((o as Mesh).isMesh) (o as Mesh).receiveShadow = true;
      });
      this.scene.add(models.table);
    }
    if (models.tile) {
      for (const mesh of this.meshes.values()) this.scene.remove(mesh);
      this.meshes.clear();
      this.tiles.dispose();
      this.tiles = new TileFactory(this.atlas, models.tile);
      this.snap(this.lastLayout);
    }
  }

  setPanel(info: PanelInfo): void {
    this.panelInfo = info;
    this.paintPanel(info.acting?.length ? 1 : 0);
  }

  private paintPanel(glow: number): void {
    if (!this.panelInfo) return;
    drawPanel(this.panelTexture.image as HTMLCanvasElement, { ...this.panelInfo, glow });
    this.panelTexture.needsUpdate = true;
  }

  highlightKind(kind: number | null): void {
    this.markedKind = kind;
    this.applyMark();
    this.applyLatest(1);
  }

  setLatestDiscard(id: number | null): void {
    this.latestDiscard = id;
    this.applyMark();
    this.applyLatest(1);
  }

  usingModels(): { tile: boolean; table: boolean } {
    return { tile: this.models.tile !== undefined, table: this.tableModel !== null };
  }

  setLowSpec(lowSpec: boolean): void {
    this.lowSpec = lowSpec;
    if (this.renderer.shadowMap) this.renderer.shadowMap.enabled = !lowSpec;
    this.light.castShadow = !lowSpec;
    for (const mesh of this.meshes.values()) mesh.castShadow = !lowSpec;
  }

  resize(width: number, height: number): void {
    this.width = Math.max(1, width);
    this.height = Math.max(1, height);
    this.renderer.setPixelRatio?.(Math.min(2, globalThis.devicePixelRatio || 1));
    this.renderer.setSize(this.width, this.height, false);
    this.camera.aspect = this.width / this.height;
    // keep the whole table in view on narrow canvases
    this.camera.fov = this.camera.aspect < 1.5 ? 52 : 34;
    this.camera.updateProjectionMatrix();
  }

  snap(layout: Map<string, Slot>): void {
    this.lastLayout = layout;
    for (const [key, mesh] of this.meshes) {
      if (!layout.has(key)) {
        this.scene.remove(mesh);
        this.meshes.delete(key);
      }
    }
    for (const [key, slot] of layout) {
      let mesh = this.meshes.get(key);
      if (!mesh) {
        mesh = this.tiles.create(slot.tile, slot.dim);
        mesh.castShadow = !this.lowSpec;
        this.meshes.set(key, mesh);
        this.scene.add(mesh);
      }
      this.place(mesh, slot);
    }
    this.applyMark();
    this.applyLatest(1);
  }

  /** Task 4: no motion yet, jump to the end layout. Task 5 adds the per-kind animations. */
  animate(step: Step): Promise<void> {
    if ("to" in step) this.snap(step.to);
    return Promise.resolve();
  }

  setSpeed(speed: number): void {
    this.tweens.speed = speed;
  }

  flush(): void {
    this.tweens.finishAll();
  }

  private place(mesh: Mesh, slot: Slot): void {
    const standing = slot.zone === "hand" || slot.zone === "draw";
    mesh.position.set(...slot.pos);
    mesh.scale.setScalar(slot.scale);
    mesh.rotation.order = "YXZ";
    const rx = standing ? 0 : slot.faceUp ? -Math.PI / 2 : Math.PI / 2;
    mesh.rotation.set(rx, slot.rotY + (slot.sideways ? Math.PI / 2 : 0), 0);
  }

  /** Gold lift on discarded and called tiles that match the pre-selected hand tile. */
  private applyMark(): void {
    for (const [key, mesh] of this.meshes) {
      const slot = this.lastLayout.get(key);
      if (!slot) continue;
      const id = mesh.userData.tile as number | null;
      const match = this.markedKind !== null && id !== null
        && (slot.zone === "river" || slot.zone === "meld")
        && tileKind(id) === this.markedKind;
      mesh.position.y = slot.pos[1] + (match ? 0.45 : 0);
      mesh.userData.kindMatch = match;
      const list = Array.isArray(mesh.material) ? mesh.material : [mesh.material];
      for (const material of list) {
        if (!(material instanceof MeshStandardMaterial) || !material.map) continue;
        material.emissive.set(match ? 0xffd677 : 0x000000);
        material.emissiveIntensity = match ? 0.9 : 0;
      }
    }
  }

  /** White pulse on the newest river tile, drawn after the kind highlight. */
  private applyLatest(pulse: number): void {
    for (const [key, mesh] of this.meshes) {
      const slot = this.lastLayout.get(key);
      if (!slot || slot.zone !== "river") continue;
      const id = mesh.userData.tile as number | null;
      const on = id !== null && id === this.latestDiscard;
      if (!on && !mesh.userData.kindMatch) continue;
      if (!on) continue;
      mesh.position.y = slot.pos[1] + 0.35;
      const list = Array.isArray(mesh.material) ? mesh.material : [mesh.material];
      for (const material of list) {
        if (!(material instanceof MeshStandardMaterial) || !material.map) continue;
        material.emissive.set(0xfff6d0);
        material.emissiveIntensity = 0.45 + 0.9 * pulse;
      }
    }
  }

  meshCount(): number {
    return this.meshes.size;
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
    const hit = this.raycaster.intersectObjects([...this.meshes.values()], false)
      .find(h => h.object.userData.tile !== null);
    return hit ? (hit.object.userData.tile as TileId) : null;
  }

  private loop = (): void => {
    if (this.disposed) return;
    this.frame = requestAnimationFrame(now => {
      this.tweens.update(now);
      const pulse = 0.5 + 0.5 * Math.sin(now / 180);
      if (this.panelInfo?.acting?.length) this.paintPanel(0.45 + 0.55 * pulse);
      if (this.latestDiscard !== null) this.applyLatest(pulse);
      if (this.canvas.isConnected) this.renderer.render(this.scene, this.camera);
      this.loop();
    });
  };

  dispose(): void {
    this.disposed = true;
    cancelAnimationFrame(this.frame);
    this.tiles.dispose();
    this.atlas?.dispose();
    this.panelTexture.dispose();
    this.panelMesh.geometry.dispose();
    (this.panelMesh.material as MeshBasicMaterial).dispose();
    this.felt.geometry.dispose();
    (this.felt.material as MeshStandardMaterial).dispose();
    this.meshes.clear();
    this.renderer.dispose();
  }
}
