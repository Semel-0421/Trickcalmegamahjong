type FsDoc = Document & {
  webkitFullscreenElement?: Element | null;
  webkitFullscreenEnabled?: boolean;
  webkitExitFullscreen?: () => Promise<void> | void;
};
type FsElement = HTMLElement & { webkitRequestFullscreen?: () => Promise<void> | void };

const OFF_LABEL = "전체화면";
const ON_LABEL = "전체화면 끝내기";
/** Short visible text next to the icon (the aria-label keeps the full wording). */
const OFF_TEXT = "전체화면";
const ON_TEXT = "창 모드";
const ICON_OFF = '<svg viewBox="0 0 24 24" aria-hidden="true" focusable="false"><path d="M4 9V4h5M15 4h5v5M20 15v5h-5M9 20H4v-5" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/></svg>';
const ICON_ON = '<svg viewBox="0 0 24 24" aria-hidden="true" focusable="false"><path d="M9 4v5H4M20 9h-5V4M15 20v-5h5M4 15h5v5" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/></svg>';

export function fullscreenSupported(doc: Document): boolean {
  const el = doc.documentElement as FsElement;
  const d = doc as FsDoc;
  if (typeof el.requestFullscreen !== "function" && typeof el.webkitRequestFullscreen !== "function") return false;
  return d.fullscreenEnabled !== false && d.webkitFullscreenEnabled !== false;
}

export function isFullscreen(doc: Document): boolean {
  return Boolean(doc.fullscreenElement ?? (doc as FsDoc).webkitFullscreenElement);
}

export async function toggleFullscreen(doc: Document): Promise<void> {
  const el = doc.documentElement as FsElement;
  const d = doc as FsDoc;
  try {
    if (isFullscreen(doc)) {
      if (typeof d.exitFullscreen === "function") await d.exitFullscreen();
      else await d.webkitExitFullscreen?.();
      return;
    }
    if (typeof el.requestFullscreen === "function") await el.requestFullscreen();
    else await el.webkitRequestFullscreen?.();
    const view = doc.defaultView;
    if (view?.matchMedia?.("(pointer: coarse)").matches) {
      const orientation = view.screen?.orientation as (ScreenOrientation & { lock?: (o: string) => Promise<void> }) | undefined;
      await orientation?.lock?.("landscape").catch(() => {});
    }
  } catch {
    // Rejected (no user gesture, policy): leave the state as it is.
  }
}

export function mountFullscreenToggle(doc: Document): HTMLButtonElement | null {
  const existing = doc.querySelector<HTMLButtonElement>(".fullscreen-toggle");
  if (existing) return existing;
  if (!fullscreenSupported(doc)) return null;
  const button = doc.createElement("button");
  button.type = "button";
  button.className = "fullscreen-toggle";
  const sync = (): void => {
    const on = isFullscreen(doc);
    button.setAttribute("aria-label", on ? ON_LABEL : OFF_LABEL);
    button.setAttribute("aria-pressed", String(on));
    button.title = on ? ON_LABEL : OFF_LABEL;
    button.innerHTML = `${on ? ICON_ON : ICON_OFF}<span class="fs-label">${on ? ON_TEXT : OFF_TEXT}</span>`;
  };
  sync();
  button.addEventListener("click", () => { void toggleFullscreen(doc); });
  doc.addEventListener("fullscreenchange", sync);
  doc.addEventListener("webkitfullscreenchange", sync);
  doc.body.append(button);
  return button;
}
