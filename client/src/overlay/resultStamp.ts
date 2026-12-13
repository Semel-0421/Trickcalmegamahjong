import "../styles/yakuman-stamp.css";
import { winFxLabel, type WinFxPlan } from "../scene/winFxTier";
import { loadedWinFx, loadWinFx, visibleLayers, type LoadedFxTier } from "./winTierFx";

const STAMP_CROP = { x: 60, y: 0, w: 392, h: 200 };

/** The tier stamp: text label always (accessible and the fallback), the sheet's final frame drawn on a canvas once loaded. */
export function resultStamp(plan: WinFxPlan): HTMLElement {
  const stamp = document.createElement("span");
  stamp.className = "result-stamp";
  stamp.setAttribute("role", "img");
  const label = winFxLabel(plan);
  stamp.setAttribute("aria-label", label);
  stamp.textContent = label;
  if ((plan.yakumanMultiple ?? 0) > 1) {
    stamp.classList.add("result-stamp-multiple");
    return stamp;
  }
  const draw = (tiers: LoadedFxTier | null) => {
    const layer = tiers && visibleLayers(tiers.def, plan.variant, false).find(l => l.id.startsWith("stamp"));
    const image = layer && tiers.images.get(layer.sheet);
    if (!layer || !image) return;
    const canvas = document.createElement("canvas");
    const scale = layer.w / 512;
    canvas.width = STAMP_CROP.w * scale;
    canvas.height = STAMP_CROP.h * scale;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;
    const frame = layer.frames - 1;
    ctx.drawImage(
      image, (frame % layer.cols) * layer.w + STAMP_CROP.x * scale, Math.floor(frame / layer.cols) * layer.h + STAMP_CROP.y * scale,
      canvas.width, canvas.height, 0, 0, canvas.width, canvas.height,
    );
    stamp.replaceChildren(canvas);
  };
  // Avoid laying out the fallback label and then replacing it in the next microtask.
  const ready = loadedWinFx(plan.tier);
  if (ready) draw(ready);
  else void loadWinFx(plan.tier).then(draw);
  return stamp;
}
