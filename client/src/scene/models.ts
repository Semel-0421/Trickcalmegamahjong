import type { BufferGeometry, Object3D } from "three";
import { Mesh } from "three";
import { mergeGeometries } from "three/examples/jsm/utils/BufferGeometryUtils.js";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";

/** Blender-made assets (tools/blender/build_assets.py). Each one is optional: a failed load keeps the procedural stand-in. */
export type Models = {
  /** One geometry with groups 0 = print face, 1 = ivory, 2 = back. Origin at the center, 1 x 1.4 x 0.7. */
  tile?: BufferGeometry;
  table?: Object3D;
  /** 1000-point riichi stick, 4.0 long, lying along x. Used by the riichi stick animation. */
  stick?: BufferGeometry;
};

export type ModelLoader = () => Promise<Models>;

const TILE_MATERIALS = ["tile_face", "tile_ivory", "tile_back"];

function meshes(root: Object3D): Mesh[] {
  const out: Mesh[] = [];
  root.traverse(o => {
    if ((o as Mesh).isMesh) out.push(o as Mesh);
  });
  return out;
}

/** Merge a glTF's primitives into one geometry with a group per material, in `order`. */
function mergeByMaterial(root: Object3D, order: string[]): BufferGeometry {
  const parts = order.map(name => {
    const mesh = meshes(root).find(m => (m.material as { name: string }).name === name);
    if (!mesh) throw new Error(`model is missing material ${name}`);
    return mesh.geometry;
  });
  const merged = mergeGeometries(parts, true);
  if (!merged) throw new Error("could not merge model geometry");
  return merged;
}

/** glTF uv has v pointing down; the atlas textures are v-up (flipY), so flip once here. */
function flipV(geometry: BufferGeometry): void {
  const uv = geometry.getAttribute("uv");
  for (let i = 0; i < uv.count; i++) uv.setY(i, 1 - uv.getY(i));
  // The Blender back has placeholder UVs. Project its flat surface from the outside.
  const back = geometry.groups[2];
  const index = geometry.getIndex();
  const position = geometry.getAttribute("position");
  geometry.computeBoundingBox();
  const bounds = geometry.boundingBox!;
  const width = bounds.max.x - bounds.min.x;
  const height = bounds.max.y - bounds.min.y;
  for (let i = back.start; i < back.start + back.count; i++) {
    const vertex = index ? index.getX(i) : i;
    uv.setXY(vertex, (bounds.max.x - position.getX(vertex)) / width,
      (position.getY(vertex) - bounds.min.y) / height);
  }
  uv.needsUpdate = true;
}

export function loadModels(base = `${import.meta.env.BASE_URL}models/`): Promise<Models> {
  const loader = new GLTFLoader();
  const load = (file: string) => loader.loadAsync(base + file).then(g => g.scene).catch(() => undefined);
  return Promise.all([load("tile.glb"), load("table.glb"), load("riichi_stick.glb")]).then(([tile, table, stick]) => {
    const models: Models = {};
    try {
      if (tile) {
        models.tile = mergeByMaterial(tile, TILE_MATERIALS);
        flipV(models.tile);
      }
      if (stick) models.stick = mergeByMaterial(stick, ["stick_body", "stick_gold", "stick_red"]);
    } catch {
      // keep whatever loaded cleanly; the rest stays procedural
    }
    if (table) models.table = table;
    return models;
  });
}
