import type { ApostleInfo } from "../protocol/ApostleInfo";
import { ABILITY_NOTICE_MS, profileFrame, type AbilityNotice, type ProfileMotion } from "../profile-motion";
import { lowSpecOn } from "./settings";
import { portrait, portraitFile } from "./apostle";

const loadedAtlases = new Map<string, Promise<boolean>>();

function loadAtlas(url: string): Promise<boolean> {
  const loaded = loadedAtlases.get(url);
  if (loaded) return loaded;
  const image = new Image();
  image.src = url;
  const ready = image.decode().then(() => true, () => false);
  loadedAtlases.set(url, ready);
  return ready;
}

export function profilePortrait(apostle: ApostleInfo, queue: readonly ProfileMotion[] = [], labelled = false): HTMLElement {
  const mark = portrait(apostle, labelled);
  const file = portraitFile(apostle.name);
  // Small HUD portraits already have a dedicated thumbnail. Avoid decoding
  // a 2048-square pose sheet alongside the win sprites on budget devices.
  if (!file) return mark;
  const compact = lowSpecOn();
  const url = import.meta.env.BASE_URL + "apostles/poses/" + file + ".webp";
  const blinkOffset = file.charCodeAt(0) * 191;
  mark.classList.add("profile-portrait");
  const frame = compact ? null : document.createElement("span");
  if (frame) {
    frame.className = "profile-frame";
    frame.hidden = true;
    frame.setAttribute("aria-hidden", "true");
    frame.style.backgroundImage = 'url("' + url + '")';
    mark.append(frame);
  } else {
    mark.querySelector("img")?.classList.add("profile-thumbnail");
  }

  function refresh(): void {
    const now = Date.now();
    const current = profileFrame(queue, now);
    if (frame) {
      frame.dataset.pose = String(current.pose + 1);
      frame.style.backgroundPosition = (current.pose % 4 * 100 / 3) + "% " + (Math.floor(current.pose / 4) * 100 / 3) + "%";
    }
    mark.dataset.motion = current.move ?? "idle";
    mark.style.setProperty("--motion-delay", "-" + (now - (current.start ?? now)) + "ms");
    if (frame && !current.move) {
      const phase = (now + blinkOffset) % 6_000;
      mark.style.setProperty("--blink-delay", "-" + phase + "ms");
    }
    if (current.next !== undefined) {
      setTimeout(() => { if (mark.isConnected) refresh(); }, Math.max(0, current.next - Date.now()));
    }
  }

  refresh();
  if (frame && typeof Image.prototype.decode === "function") {
    void loadAtlas(url).then(ready => {
      if (ready) {
        frame.hidden = false;
        mark.classList.add("profile-atlas-ready");
      }
    });
  }
  return mark;
}

export function showProfileAbility(profile: HTMLElement, notice: AbilityNotice | undefined): void {
  const remaining = (notice?.expires ?? 0) - Date.now();
  if (!notice || remaining <= 0) return;
  const tag = document.createElement("span");
  tag.className = "profile-ability-tag";
  tag.textContent = "능력 발동";
  tag.title = notice.ability;
  profile.classList.add("profile-ability-active");
  profile.style.setProperty("--skill-delay", "-" + (ABILITY_NOTICE_MS - remaining) + "ms");
  profile.append(tag);
  setTimeout(() => {
    profile.classList.remove("profile-ability-active");
    tag.remove();
  }, remaining);
}
