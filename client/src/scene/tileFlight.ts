import { Matrix4, Vector3, type Mesh, type MeshStandardMaterial, type PerspectiveCamera } from "three";
import { TILE_H, TILE_T, TILE_W } from "./tileMesh";

// Clockwise in screen space when visible. The printed face points along local +Z.
const faces = [
  [0, 1, 2, 3], [5, 4, 7, 6], [4, 0, 3, 7],
  [1, 5, 6, 2], [4, 5, 1, 0], [3, 2, 6, 7],
];

/** Project one moving tile over the stationary WebGL board using its own mesh and camera. */
export function tileFlight(canvas: HTMLCanvasElement, mesh: Mesh) {
  const layer = canvas.ownerDocument.createElement("canvas");
  const ctx = layer.getContext("2d");
  if (!ctx) return;
  layer.className = "flight-tile";
  layer.setAttribute("aria-hidden", "true");
  layer.style.cssText = "position:absolute;left:0;top:0;pointer-events:none";
  const transform = new Matrix4();
  const points = Array.from({ length: 8 }, () => new Vector3());
  const materials = mesh.material as MeshStandardMaterial[];
  const front = materials.length === 3 ? materials[0] : materials[4];
  const back = materials[materials.length - 1];
  return {
    mesh,
    update(camera: PerspectiveCamera, width: number, height: number) {
      // A state update can replace the HUD wrapper while retaining the same WebGL canvas.
      if (layer.parentNode !== canvas.parentNode) canvas.after(layer);
      camera.updateMatrixWorld();
      mesh.updateMatrix();
      transform.multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse).multiply(mesh.matrix);
      const size = Math.ceil(height / 5);
      const ratio = Math.min(2, globalThis.devicePixelRatio || 1);
      const pixels = Math.ceil(size * ratio);
      if (layer.width !== pixels || layer.height !== pixels) {
        layer.width = layer.height = pixels;
        layer.style.width = layer.style.height = `${size}px`;
      }
      const x = (1 + transform.elements[12] / transform.elements[15]) * width / 2 - size / 2;
      const y = (1 - transform.elements[13] / transform.elements[15]) * height / 2 - size / 2;
      layer.style.transform = `translate(${x}px,${y}px)`;
      for (let i = 0; i < 8; i++) {
        const p = points[i].set((i % 4 === 1 || i % 4 === 2 ? .5 : -.5) * TILE_W,
          (i & 2 ? -.5 : .5) * TILE_H, (i < 4 ? .5 : -.5) * TILE_T).applyMatrix4(transform);
        p.x = (1 + p.x) * width / 2 - x;
        p.y = (1 - p.y) * height / 2 - y;
      }
      ctx.setTransform(ratio, 0, 0, ratio, 0, 0);
      ctx.clearRect(0, 0, size, size);
      for (let i = 0; i < faces.length; i++) {
        const [a, b, c, d] = faces[i];
        const p = points[a], q = points[b], r = points[c], s = points[d];
        const ux = q.x - p.x, uy = q.y - p.y, vx = s.x - p.x, vy = s.y - p.y;
        if (ux * vy <= uy * vx) continue;
        ctx.beginPath();
        ctx.moveTo(p.x, p.y);
        ctx.lineTo(q.x, q.y);
        ctx.lineTo(r.x, r.y);
        ctx.lineTo(s.x, s.y);
        ctx.closePath();
        const mat = i === 0 ? front : i === 1 ? back : materials[1];
        ctx.fillStyle = i < 2 ? "#" + mat.color.getHexString() : i < 4 ? "#dfcfae" : "#efe2c8";
        ctx.fill();
        const map = mat.map;
        if (!map?.image) continue;
        const img = map.image as HTMLImageElement;
        const w = img.width * map.repeat.x, h = img.height * map.repeat.y;
        ctx.save();
        ctx.clip();
        ctx.transform(ux, uy, vx, vy, p.x, p.y);
        ctx.drawImage(img, img.width * map.offset.x, img.height * (1 - map.offset.y) - h, w, h, 0, 0, 1, 1);
        ctx.restore();
      }
    },
    remove: () => layer.remove(),
  };
}
