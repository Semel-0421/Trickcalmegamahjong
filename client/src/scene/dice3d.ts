import {
  CanvasTexture, Group, Mesh, MeshStandardMaterial, Quaternion, SRGBColorSpace, Sprite, SpriteMaterial, Vector3,
} from "three";
import { RoundedBoxGeometry } from "three/examples/jsm/geometries/RoundedBoxGeometry.js";

/** BoxGeometry material order is +x, -x, +y, -y, +z, -z; opposite faces add up to 7. */
export const FACE_VALUES = [3, 4, 1, 6, 2, 5] as const;
const FACE_NORMALS = [
  new Vector3(1, 0, 0), new Vector3(-1, 0, 0), new Vector3(0, 1, 0),
  new Vector3(0, -1, 0), new Vector3(0, 0, 1), new Vector3(0, 0, -1),
];
const UP = new Vector3(0, 1, 0);
const yawQ = new Quaternion();
const faceQ = new Quaternion();

export const DICE_SIZE = 1.9;
/** Resting height of a die's center above the center plate. */
export const DICE_REST_Y = 0.1 + DICE_SIZE / 2;

/** Orientation with `value` on top, turned by `yaw` about the vertical axis. Exact, no randomness. */
export function restingQuaternion(value: number, yaw: number, out = new Quaternion()): Quaternion {
  const index = FACE_VALUES.indexOf(value as (typeof FACE_VALUES)[number]);
  faceQ.setFromUnitVectors(FACE_NORMALS[index < 0 ? 2 : index], UP);
  yawQ.setFromAxisAngle(UP, yaw);
  return out.copy(yawQ).multiply(faceQ).normalize();
}

const probe = new Vector3();
/** The face value pointing up for this orientation. */
export function topFaceValue(q: Quaternion): number {
  let best = 1, bestY = -2;
  FACE_NORMALS.forEach((n, i) => {
    const y = probe.copy(n).applyQuaternion(q).y;
    if (y > bestY) { bestY = y; best = FACE_VALUES[i]; }
  });
  return best;
}

const PIPS: Record<number, [number, number][]> = {
  1: [[0.5, 0.5]],
  2: [[0.28, 0.28], [0.72, 0.72]],
  3: [[0.25, 0.25], [0.5, 0.5], [0.75, 0.75]],
  4: [[0.28, 0.28], [0.72, 0.28], [0.28, 0.72], [0.72, 0.72]],
  5: [[0.25, 0.25], [0.75, 0.25], [0.5, 0.5], [0.25, 0.75], [0.75, 0.75]],
  6: [[0.3, 0.25], [0.7, 0.25], [0.3, 0.5], [0.7, 0.5], [0.3, 0.75], [0.7, 0.75]],
};

function pipTexture(doc: Document, value: number): CanvasTexture {
  const canvas = doc.createElement("canvas");
  canvas.width = canvas.height = 128;
  const ctx = canvas.getContext("2d");
  if (ctx) {
    ctx.fillStyle = "#f6f2e8";
    ctx.fillRect(0, 0, 128, 128);
    for (const [x, y] of PIPS[value]) {
      ctx.fillStyle = value === 1 ? "#c8202a" : "#1b1b1b"; // red 1-pip, like Japanese mahjong dice
      ctx.beginPath();
      ctx.arc(x * 128, y * 128, value === 1 ? 24 : 12, 0, Math.PI * 2);
      ctx.fill();
    }
  }
  const texture = new CanvasTexture(canvas);
  texture.colorSpace = SRGBColorSpace;
  return texture;
}

/** Two dice and a result label, built once and reused for every roll. */
export class DiceRig {
  readonly group = new Group();
  readonly dice: Mesh[];
  readonly label: Sprite;
  labelText = "";
  private textures: CanvasTexture[];
  private labelTexture: CanvasTexture;
  private labelCanvas: HTMLCanvasElement;

  constructor(doc: Document) {
    this.textures = FACE_VALUES.map(v => pipTexture(doc, v));
    const materials = this.textures.map(map => new MeshStandardMaterial({ map, roughness: 0.35 }));
    const geometry = new RoundedBoxGeometry(DICE_SIZE, DICE_SIZE, DICE_SIZE, 3, 0.26);
    this.dice = [0, 1].map(() => {
      const mesh = new Mesh(geometry, materials);
      mesh.castShadow = true;
      this.group.add(mesh);
      return mesh;
    });
    this.labelCanvas = doc.createElement("canvas");
    this.labelCanvas.width = 512;
    this.labelCanvas.height = 128;
    this.labelTexture = new CanvasTexture(this.labelCanvas);
    this.labelTexture.colorSpace = SRGBColorSpace;
    this.label = new Sprite(new SpriteMaterial({ map: this.labelTexture, transparent: true, depthTest: false }));
    this.label.scale.set(7.2, 1.8, 1);
    this.label.renderOrder = 10;
    this.group.add(this.label);
    this.group.visible = false;
  }

  setLabel(text: string): void {
    this.labelText = text;
    const ctx = this.labelCanvas.getContext("2d");
    if (ctx) {
      ctx.clearRect(0, 0, 512, 128);
      ctx.fillStyle = "rgba(10, 26, 23, 0.78)";
      ctx.beginPath();
      ctx.roundRect(8, 16, 496, 96, 40);
      ctx.fill();
      ctx.fillStyle = "#fff6d8";
      ctx.font = "800 60px system-ui, sans-serif";
      ctx.textAlign = "center";
      ctx.textBaseline = "middle";
      ctx.fillText(text, 256, 66);
    }
    this.labelTexture.needsUpdate = true;
  }

  dispose(): void {
    this.dice[0].geometry.dispose();
    (this.dice[0].material as MeshStandardMaterial[]).forEach(m => m.dispose());
    this.textures.forEach(t => t.dispose());
    this.labelTexture.dispose();
    (this.label.material as SpriteMaterial).dispose();
  }
}
