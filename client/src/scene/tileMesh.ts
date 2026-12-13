import {
  BufferGeometry, CanvasTexture, Color, Material, Mesh, MeshStandardMaterial, SRGBColorSpace, Texture,
  TextureLoader,
} from "three";
import { RoundedBoxGeometry } from "three/examples/jsm/geometries/RoundedBoxGeometry.js";
import { isRed, tileKind, tileLabel } from "../tiles";

/** Tile size in table units: 1.0 = one tile width. A standing tile is 1.4 tall. */
export const TILE_W = 1;
export const TILE_H = 1.4;
export const TILE_T = 0.7;

const CELL_W = 128;
const CELL_H = 172;
const COLS = 8;
const BACK_CELL = 37; // After the 34 kinds and 3 red fives.
const CELLS = BACK_CELL + 1;
const SUIT_COLOR = ["#8d3b28", "#245384", "#24623b"];
const RED_FIVE_CELL: Record<number, number> = { 16: 34, 52: 35, 88: 36 };

/** Atlas cell of a tile id: kind 0..33, red fives 34..36. */
export function atlasCell(id: number): number {
  return RED_FIVE_CELL[id] ?? tileKind(id);
}

/** Procedural stand-in used until the painted atlas image loads. */
export function createAtlas(doc: Document = document): CanvasTexture {
  const canvas = doc.createElement("canvas");
  canvas.width = CELL_W * COLS;
  canvas.height = CELL_H * Math.ceil(CELLS / COLS);
  let ctx: CanvasRenderingContext2D | null = null;
  try {
    ctx = canvas.getContext("2d");
  } catch {
    ctx = null;
  }
  if (ctx) {
    ctx.textAlign = "center";
    ctx.textBaseline = "middle";
    for (let cell = 0; cell < CELLS; cell++) {
      const x = (cell % COLS) * CELL_W;
      const y = Math.floor(cell / COLS) * CELL_H;
      ctx.fillStyle = "#fff8e7";
      ctx.fillRect(x, y, CELL_W, CELL_H);
      if (cell >= 34 + 3) continue;
      const red = cell >= 34;
      const kind = red ? [4, 13, 22][cell - 34] : cell;
      const label = tileLabel(kind);
      const color = red ? "#c22d38" : kind < 27 ? SUIT_COLOR[Math.floor(kind / 9)] : "#222";
      ctx.fillStyle = color;
      if (kind < 27) {
        ctx.font = "700 88px system-ui, sans-serif";
        ctx.fillText(String(kind % 9 + 1), x + CELL_W / 2, y + 66);
        ctx.font = "700 44px system-ui, sans-serif";
        ctx.fillText(label.slice(-1), x + CELL_W / 2, y + 128);
      } else {
        ctx.font = "700 96px system-ui, sans-serif";
        ctx.fillText(label, x + CELL_W / 2, y + CELL_H / 2);
      }
      if (red) {
        ctx.strokeStyle = "#c22d38";
        ctx.lineWidth = 6;
        ctx.strokeRect(x + 4, y + 4, CELL_W - 8, CELL_H - 8);
      }
    }
  }
  const texture = new CanvasTexture(canvas);
  texture.colorSpace = SRGBColorSpace;
  return texture;
}

/** Painted atlas. The dev server exposes the Hungeul build first; the public build is the fallback. */
export function loadFaceAtlas(
  base = import.meta.env.BASE_URL,
  load: (url: string) => Promise<Texture> = url => new TextureLoader().loadAsync(url),
): Promise<Texture | null> {
  const urls = [`${base}tiles/private-atlas.png`, `${base}tiles/atlas.png`];
  const tryAt = (index: number): Promise<Texture | null> => {
    if (index >= urls.length) return Promise.resolve(null);
    return load(urls[index]).then(texture => {
      texture.colorSpace = SRGBColorSpace;
      return texture;
    }).catch(() => tryAt(index + 1));
  };
  return tryAt(0);
}

export const DEFAULT_TILE_BACK_COLOR = "#1a6b4c";

/** Shared resources for all tile meshes. Disposed once with the scene. */
export class TileFactory {
  readonly geometry: BufferGeometry;
  private fromModel: boolean;
  private side = new MeshStandardMaterial({ color: "#f5e6c2", roughness: 0.5 });
  private back = new MeshStandardMaterial({ color: DEFAULT_TILE_BACK_COLOR, roughness: 0.4 });
  private blank = new MeshStandardMaterial({ color: "#f1e6c8", roughness: 0.6 });
  private faces = new Map<number, Texture>();
  private owned = new Set<Material>();

  /** `model` is the Blender tile (groups: face, ivory, back); without it a rounded box stands in. The atlas is owned by the caller. */
  constructor(private atlas: Texture | null, model?: BufferGeometry, backColor: string | null = null) {
    this.fromModel = model !== undefined;
    this.geometry = model ?? new RoundedBoxGeometry(TILE_W, TILE_H, TILE_T, 1, 0.08);
    // Cloning a texture marks its shared source dirty. Build all UV views before
    // the first upload so a newly drawn face never re-uploads the entire atlas.
    if (atlas) for (let cell = 0; cell < CELLS; cell++) this.cellTexture(cell);
    this.setBackColor(backColor);
  }

  /** Sets the shared tile-back material color, or restores the default design when `null`. */
  setBackColor(hex: string | null): void {
    const map = hex === null && this.atlas?.image && !(this.atlas instanceof CanvasTexture)
      ? this.cellTexture(BACK_CELL)
      : null;
    if (this.back.map !== map) {
      this.back.map = map;
      this.back.needsUpdate = true;
    }
    this.back.color.set(map ? "#ffffff" : hex ?? DEFAULT_TILE_BACK_COLOR);
  }

  private cellTexture(cell: number): Texture | null {
    if (!this.atlas) return null;
    let texture = this.faces.get(cell);
    if (!texture) {
      texture = this.atlas.clone();
      texture.colorSpace = SRGBColorSpace;
      // Sharper faces at the table's grazing angle (public test: discards were hard to read).
      texture.anisotropy = 16;
      const rows = Math.ceil(CELLS / COLS);
      texture.repeat.set(1 / COLS, 1 / rows);
      texture.offset.set((cell % COLS) / COLS, 1 - (Math.floor(cell / COLS) + 1) / rows);
      texture.needsUpdate = true;
      this.faces.set(cell, texture);
    }
    return texture;
  }

  /** Print on +z, shared back on -z, ivory sides. `tile` is null for hidden tiles. */
  create(tile: number | null, dim: boolean): Mesh {
    let face: Material = this.blank;
    if (tile !== null) {
      const map = this.cellTexture(atlasCell(tile));
      const own = new MeshStandardMaterial({ map, color: new Color(dim ? "#a8a8a8" : "#ffffff"), roughness: 0.5 });
      this.owned.add(own);
      face = own;
    }
    const materials = this.fromModel
      ? [face, this.side, this.back]
      : [this.side, this.side, this.side, this.side, face, this.back];
    const mesh = new Mesh(this.geometry, materials);
    mesh.userData.tile = tile;
    mesh.userData.red = tile !== null && isRed(tile);
    return mesh;
  }

  /** Tint only the individual print, never the textured back shared by all tiles. */
  printedFace(mesh: Mesh): MeshStandardMaterial | undefined {
    if (mesh.userData.tile == null || !Array.isArray(mesh.material)) return;
    return mesh.material[this.fromModel ? 0 : 4] as MeshStandardMaterial;
  }

  /** Only the mutable printed face belongs to this mesh. Atlas cells and backs stay shared. */
  release(mesh: Mesh): void {
    if (!Array.isArray(mesh.material)) return;
    for (const material of mesh.material) {
      if (this.owned.delete(material)) material.dispose();
    }
  }

  dispose(disposeGeometry = true): void {
    if (disposeGeometry) this.geometry.dispose();
    for (const m of [this.side, this.back, this.blank, ...this.owned]) m.dispose();
    this.owned.clear();
    for (const t of this.faces.values()) t.dispose();
  }
}
