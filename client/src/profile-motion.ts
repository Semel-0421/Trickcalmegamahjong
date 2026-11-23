import type { Event } from "./protocol/Event";

export const ABILITY_NOTICE_MS = 3_000;

// Zero-based cells of the 4×4 art sheet. Each pair holds a pose for a number of milliseconds.
const clips = {
  draw: [[1, 100], [2, 260]],
  discard: [[1, 70], [3, 230]],
  chi: [[4, 440]],
  pon: [[5, 440]],
  kan: [[6, 480]],
  riichi: [[7, 640]],
  ron: [[8, 540], [10, 660]],
  tsumo: [[9, 540], [10, 660]],
  exhaustive: [[11, 1_080]],
  loss: [[12, 1_080]],
  ability: [[13, 440], [14, 640]],
} as const;

type Move = keyof typeof clips;
export type ProfileMotion = { move: Move; start: number; end: number };
export type AbilityNotice = Extract<Event, { AbilityUsed: unknown }>["AbilityUsed"] & { expires: number };
export type ProfilePresentation = {
  motions: Partial<Record<number, ProfileMotion[]>>;
  abilities: AbilityNotice[];
};

export function advanceProfiles(previous: ProfilePresentation, events: readonly Event[], now: number): ProfilePresentation {
  const motions: ProfilePresentation["motions"] = {};
  for (const [seat, queue] of Object.entries(previous.motions)) {
    const active = queue?.filter(clip => clip.end > now);
    if (active?.length) motions[Number(seat)] = active;
  }
  let abilities = previous.abilities.filter(notice => notice.expires > now);

  function play(seat: number, move: Move, replace = false): void {
    let queue = replace ? [] : motions[seat] ?? [];
    // Catch up to live play when many updates land together.
    if ((queue.at(-1)?.end ?? now) > now + 900) {
      queue = queue.filter(clip => clip.start <= now);
    }
    const start = queue.at(-1)?.end ?? now;
    const end = start + clips[move].reduce((total, [, duration]) => total + duration, 0);
    motions[seat] = [...queue, { move, start, end }];
  }

  const winners = new Set(events.flatMap(event => "Win" in event ? [event.Win.winner] : []));
  for (const event of events) {
    if ("Dealt" in event) {
      for (const seat of Object.keys(motions)) delete motions[Number(seat)];
    } else if ("Drew" in event || "DrewHidden" in event) {
      play("Drew" in event ? event.Drew.seat : event.DrewHidden.seat, "draw");
    } else if ("Discarded" in event) {
      play(event.Discarded.seat, event.Discarded.riichi ? "riichi" : "discard");
    } else if ("Called" in event) {
      const { meld, seat } = event.Called;
      play(seat, "Chi" in meld ? "chi" : "Pon" in meld ? "pon" : "kan");
    } else if ("AbilityUsed" in event) {
      const notice = { ...event.AbilityUsed, expires: now + ABILITY_NOTICE_MS };
      abilities = [notice, ...abilities.filter(entry => entry.seat !== notice.seat)];
      play(notice.seat, "ability");
    } else if ("Win" in event) {
      const { winner, from, deltas } = event.Win;
      play(winner, from === null ? "tsumo" : "ron", true);
      deltas.forEach((delta, seat) => {
        if (delta < 0 && !winners.has(seat)) play(seat, "loss", true);
      });
    } else if ("Draw" in event) {
      for (let seat = 0; seat < 4; seat++) play(seat, "exhaustive", true);
    }
  }
  return { motions, abilities };
}

export function profileFrame(queue: readonly ProfileMotion[], now: number): {
  pose: number; move?: Move; start?: number; next?: number;
} {
  for (const clip of queue) {
    if (now < clip.start) return { pose: 0, next: clip.start };
    if (now >= clip.end) continue;
    let next = clip.start;
    for (const [pose, duration] of clips[clip.move]) {
      next += duration;
      if (now < next) return { pose, move: clip.move, start: clip.start, next };
    }
  }
  return { pose: 0 };
}
