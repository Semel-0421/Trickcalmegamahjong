import "../styles/yakuman-stamp.css";
import { winFxLabel, type WinFxPlan } from "../scene/winFxTier";
import { loadWinFx, visibleLayers } from "./winTierFx";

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
  void loadWinFx(plan.tier).then(tiers => {
    const layer = tiers && visibleLayers(tiers.def, plan.variant, false).find(l => l.id.startsWith("stamp"));
    const image = layer && tiers.images.get(layer.sheet);
    if (!layer || !image) return;
    const canvas = document.createElement("canvas");
    canvas.width = STAMP_CROP.w;
    canvas.height = STAMP_CROP.h;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;
    const frame = layer.frames - 1;
    ctx.drawImage(
      image, (frame % layer.cols) * layer.w + STAMP_CROP.x, Math.floor(frame / layer.cols) * layer.h + STAMP_CROP.y,
      STAMP_CROP.w, STAMP_CROP.h, 0, 0, canvas.width, canvas.height,
    );
    stamp.replaceChildren(canvas);
  });
  return stamp;
}
