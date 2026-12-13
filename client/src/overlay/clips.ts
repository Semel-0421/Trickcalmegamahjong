import { lowSpecOn } from "../ui/settings";

export const clipActions = [
  "idle", "draw", "discard", "chi", "pon", "kan", "riichi", "ron",
  "tsumo_win", "victory", "exhaustive", "loss", "ability",
] as const;
export type ClipAction = typeof clipActions[number];
type Clip = { url: string; ms: number; loop: boolean };

export const DAYA = "다야(퓨어샤인)";
const folders = new Map([[DAYA, "daya"]]);
const manifests = new Map<string, Promise<void>>();
const clips = new Map<string, Map<ClipAction, Clip>>();

export function clipFor(apostle: string | undefined, action: ClipAction): Clip | null {
  const folder = folders.get(apostle ?? "");
  return (folder && clips.get(folder)?.get(action)) || null;
}

async function loadClips(folder: string): Promise<void> {
  const base = `${import.meta.env.BASE_URL}art/apostles/${folder}/`;
  try {
    const response = await fetch(`${base}manifest.json`);
    if (!response.ok) return;
    const manifest = await response.json();
    const loaded = new Map<ClipAction, Clip>();
    for (const action of clipActions) {
      const entry = manifest?.[action];
      if (entry?.file !== `clips/${action}.webp` || !Number.isFinite(entry.milliseconds)
        || entry.milliseconds <= 0 || typeof entry.loop !== "boolean") continue;
      const url = base + entry.file;
      loaded.set(action, { url, ms: entry.milliseconds, loop: entry.loop });
      // Mobile browsers can fetch the rest on demand. Avoid racing the first board
      // upload with all thirteen animated clips.
      if (!lowSpecOn() || action === "idle" || action === "ron" || action === "tsumo_win") {
        const image = new Image();
        image.decoding = "async";
        image.fetchPriority = "low";
        image.src = url;
      }
    }
    clips.set(folder, loaded);
  } catch {
    // Cut-ins can use stills when the optional clip pack is unavailable.
  }
}

export async function preloadClips(apostles: readonly (string | undefined | null)[]): Promise<void> {
  for (const apostle of apostles) {
    const folder = folders.get(apostle ?? "");
    if (!folder) continue;
    if (!manifests.has(folder)) manifests.set(folder, loadClips(folder));
    await manifests.get(folder);
  }
}
