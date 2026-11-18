import {
  AmbientLight, Camera, Color, DirectionalLight, Mesh, MeshStandardMaterial, Object3D, PerspectiveCamera,
  PlaneGeometry, Raycaster, Scene, Texture, Vector2, Vector3, WebGLRenderer,
} from "three";
import type { TileId } from "../protocol/TileId";
import type { SceneSink, Step } from "./director";
import type { Slot } from "./layout";
import { loadModels, type ModelLoader, type Models } from "./models";
import { createAtlas, TileFactory } from "./tileMesh";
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
  private atlas: Texture | null;
  private tiles: TileFactory;
  private models: Models = {};
  private lastLayout: Map<string, Slot> = new Map();
  private tableModel: Object3D | null = null;
  private meshes = new Map<string, Mesh>();
  private light = new DirectionalLight(0xffffff, 2.2);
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
    this.scene.background = new Color("#10251f");
    this.scene.add(new AmbientLight(0xffffff, 1.1));
    this.light.position.set(6, 30, 10);
    this.scene.add(this.light);
    this.felt = new Mesh(
      new PlaneGeometry(90, 90),
      new MeshStandardMaterial({ color: "#245547", roughness: 0.95 }),
    );
    this.felt.rotation.x = -Math.PI / 2;
    this.felt.receiveShadow = true;
    this.scene.add(this.felt);
    // fixed camera behind my seat (+z), looking at the middle of the table
    this.camera.position.set(0, 24, 25);
    this.camera.lookAt(0, 0, 3);
    this.setLowSpec(lowSpec);
    this.resize(this.width, this.height);
    this.loop();
    // Blender assets arrive later; if they fail the procedural table and tiles stay
    loader().then(models => this.useModels(models), () => undefined);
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
    this.camera.fov = this.camera.aspect < 1.5 ? 52 : 38;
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
    mesh.rotation.order = "YXZ";
    const rx = standing ? 0 : slot.faceUp ? -Math.PI / 2 : Math.PI / 2;
    mesh.rotation.set(rx, slot.rotY + (slot.sideways ? Math.PI / 2 : 0), 0);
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
      if (this.canvas.isConnected) this.renderer.render(this.scene, this.camera);
      this.loop();
    });
  };

  dispose(): void {
    this.disposed = true;
    cancelAnimationFrame(this.frame);
    this.tiles.dispose();
    this.atlas?.dispose();
    this.felt.geometry.dispose();
    (this.felt.material as MeshStandardMaterial).dispose();
    this.meshes.clear();
    this.renderer.dispose();
  }
}
