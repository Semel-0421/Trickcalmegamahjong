import type { ClientMsg } from "../protocol/ClientMsg";
import { subscribeEmotes, type EmoteEvent } from "../state";

export type EmoteDef = {
  id: number;
  icon: string;
  text: string;
  label: string;
};

export const EMOTES: readonly EmoteDef[] = [
  { id: 0, icon: "😊", text: "헤헤, 좋아!", label: "😊 헤헤, 좋아!" },
  { id: 1, icon: "😱", text: "으악?!", label: "😱 으악?!" },
  { id: 2, icon: "😏", text: "덤벼봐~", label: "😏 덤벼봐~" },
  { id: 3, icon: "🙏", text: "고마워요!", label: "🙏 고마워요!" },
  { id: 4, icon: "😭", text: "흐앙...", label: "😭 흐앙..." },
  { id: 5, icon: "🤔", text: "음...", label: "🤔 음..." },
];

export const EMOTE_BUBBLE_MS = 2200;
const MUTE_KEY = "trickcal.emotes.muted";

type ActiveBubble = {
  seat: number;
  emote: number;
  expiresAt: number;
  timer?: ReturnType<typeof setTimeout>;
};

const activeBubbles = new Map<number, ActiveBubble>();
let lastAppliedSeq = 0;
let subscriptionReady = false;

export function isEmotesMuted(): boolean {
  try {
    return localStorage.getItem(MUTE_KEY) === "1";
  } catch {
    return false;
  }
}

export function setEmotesMuted(muted: boolean): void {
  try {
    localStorage.setItem(MUTE_KEY, muted ? "1" : "0");
  } catch {
    /* private mode: ignore storage failures */
  }
}

function clearSeatBubbleDom(root: ParentNode, seat: number): void {
  root
    .querySelectorAll(
      `.seat-card[data-seat="${seat}"] .seat-emote-bubble, .seat-area[data-seat="${seat}"] .seat-emote-bubble, .table-scores li[data-seat="${seat}"] .seat-emote-bubble`,
    )
    .forEach(node => node.remove());
}

export function resetEmotes(): void {
  for (const entry of activeBubbles.values()) {
    if (entry.timer) clearTimeout(entry.timer);
  }
  activeBubbles.clear();
  lastAppliedSeq = 0;
  if (typeof document !== "undefined") {
    document.querySelectorAll(".seat-emote-bubble").forEach(node => node.remove());
  }
}

function findSeatHost(root: ParentNode, seat: number): HTMLElement | null {
  return (
    root.querySelector<HTMLElement>(`.seat-card[data-seat="${seat}"]`)
    ?? root.querySelector<HTMLElement>(`.seat-area[data-seat="${seat}"]`)
    ?? root.querySelector<HTMLElement>(`.table-scores li[data-seat="${seat}"]`)
  );
}

function mountBubble(root: ParentNode, seat: number, emote: number): void {
  const def = EMOTES[emote];
  if (!def || isEmotesMuted()) return;
  const host = findSeatHost(root, seat);
  if (!host) return;
  clearSeatBubbleDom(root, seat);
  const bubble = document.createElement("span");
  bubble.className = "seat-emote-bubble";
  bubble.dataset.emote = String(emote);
  bubble.setAttribute("role", "status");
  bubble.setAttribute("aria-live", "polite");
  bubble.textContent = def.label;
  host.append(bubble);
}

export function showSeatEmote(seat: number, emote: number, root?: ParentNode): void {
  if (!EMOTES[emote] || isEmotesMuted()) return;
  const prev = activeBubbles.get(seat);
  if (prev?.timer) clearTimeout(prev.timer);
  const entry: ActiveBubble = {
    seat,
    emote,
    expiresAt: Date.now() + EMOTE_BUBBLE_MS,
  };
  entry.timer = setTimeout(() => {
    if (activeBubbles.get(seat) !== entry) return;
    activeBubbles.delete(seat);
    clearSeatBubbleDom(root ?? document, seat);
  }, EMOTE_BUBBLE_MS);
  activeBubbles.set(seat, entry);
  if (root) {
    mountBubble(root, seat, emote);
  } else if (typeof document !== "undefined") {
    mountBubble(document, seat, emote);
  }
}

function ensureSubscription(): void {
  if (subscriptionReady) return;
  subscriptionReady = true;
  subscribeEmotes(event => {
    lastAppliedSeq = event.seq;
    const screen = typeof document !== "undefined" ? document.querySelector<HTMLElement>(".table-screen") : null;
    showSeatEmote(event.seat, event.emote, screen ?? undefined);
  });
}

export function syncSeatEmotes(screen: HTMLElement, lastEmote: EmoteEvent | null): void {
  ensureSubscription();
  const now = Date.now();
  for (const [seat, entry] of activeBubbles.entries()) {
    if (entry.expiresAt <= now) {
      if (entry.timer) clearTimeout(entry.timer);
      activeBubbles.delete(seat);
    } else {
      mountBubble(screen, seat, entry.emote);
    }
  }
  if (lastEmote && lastEmote.seq !== lastAppliedSeq) {
    lastAppliedSeq = lastEmote.seq;
    showSeatEmote(lastEmote.seat, lastEmote.emote, screen);
  }
}

export function emoteControls(send: (msg: ClientMsg) => boolean): HTMLElement {
  const corner = document.createElement("div");
  corner.className = "emote-corner";

  const toggle = document.createElement("button");
  toggle.type = "button";
  toggle.className = "emote-toggle";
  toggle.textContent = "이모티콘";
  toggle.setAttribute("aria-expanded", "false");
  toggle.setAttribute("aria-haspopup", "true");

  const picker = document.createElement("div");
  picker.className = "emote-picker";
  picker.setAttribute("role", "group");
  picker.setAttribute("aria-label", "이모티콘 선택");
  picker.hidden = true;

  const setOpen = (open: boolean) => {
    picker.hidden = !open;
    toggle.setAttribute("aria-expanded", String(open));
  };

  toggle.addEventListener("click", () => {
    setOpen(Boolean(picker.hidden));
  });

  const grid = document.createElement("div");
  grid.className = "emote-grid";
  for (const item of EMOTES) {
    const button = document.createElement("button");
    button.type = "button";
    button.className = "emote-option";
    button.dataset.emote = String(item.id);
    button.textContent = item.label;
    button.addEventListener("click", () => {
      send({ type: "emote", emote: item.id });
      setOpen(false);
    });
    grid.append(button);
  }

  const mute = document.createElement("button");
  mute.type = "button";
  mute.className = "emote-mute-toggle";
  mute.textContent = "이모티콘 끄기";
  mute.setAttribute("aria-pressed", String(isEmotesMuted()));
  mute.addEventListener("click", () => {
    const next = !isEmotesMuted();
    setEmotesMuted(next);
    mute.setAttribute("aria-pressed", String(next));
    if (next) {
      for (const entry of activeBubbles.values()) {
        if (entry.timer) clearTimeout(entry.timer);
      }
      activeBubbles.clear();
      const host = corner.closest(".table-screen") ?? document;
      host.querySelectorAll(".seat-emote-bubble").forEach(node => node.remove());
    }
  });

  picker.append(grid, mute);
  corner.append(toggle, picker);

  corner.addEventListener("keydown", event => {
    if (event.key === "Escape" && !picker.hidden) {
      setOpen(false);
      toggle.focus();
    }
  });

  if (typeof document !== "undefined") {
    const onOutside = (event: Event) => {
      if (!corner.isConnected) {
        document.removeEventListener("pointerdown", onOutside, true);
        return;
      }
      if (!picker.hidden && event.target instanceof Node && !corner.contains(event.target)) {
        setOpen(false);
      }
    };
    document.addEventListener("pointerdown", onOutside, true);
  }

  return corner;
}
