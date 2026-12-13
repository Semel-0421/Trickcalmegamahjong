import { ABILITY_NOTICE_MS, type AbilityNotice } from "../profile-motion";
import type { Event } from "../protocol/Event";
import type { PlayerView } from "../protocol/PlayerView";
import type { Seat } from "../protocol/Seat";
import type { ClipAction } from "../overlay/clips";
import type { BreakDiceInfo, DiceInfo } from "../overlay/dice";
import { applyEvent, layout as layoutAt, type Slot } from "./layout";
import { drawTier, winTier, type WinTier } from "./winTier";
import { highestWinFx, winFxPlan, type WinFxPlan } from "./winFxTier";

type Layout = Map<string, Slot>;

export type Step =
  | {
      kind: "draw" | "discard" | "tsumogiri" | "riichi" | "call" | "dora" | "deal" | "riichiStick" | "ability";
      event: Event;
      from: Layout;
      to: Layout;
      abilityNotice?: AbilityNotice;
    }
  | { kind: "win" | "draw-end"; event: Event; tier: WinTier; index: number; /** Tile-anchored effect; only the highest win of an update (double ron) carries one. */ fx?: WinFxPlan }
  | { kind: "dice"; event: Event; /** The undealt wall, put on the table under the dice. */ preview?: Layout };

/** `setSpeed` and `flush` are additions to the plan's interface: the Director needs them for catch-up. */
export const WIN_TILE_IMPACT_MS = 450;

export interface SceneSink {
  revealDraw?(draw: Extract<Event, { Draw: unknown }>["Draw"]): (() => void) | undefined;
  revealWin?(win: Extract<Event, { Win: unknown }>["Win"]): (() => void) | undefined;
  snap(l: Layout): void;
  animate(step: Step): Promise<void>;
  /** Playback speed multiplier for running and future animations. */
  setSpeed(speed: number): void;
  /** Finish every running animation immediately (they resolve). */
  flush(): void;
  /** Rolls 3D dice in the table's center, one entry per roll. Without it the overlay's dice are used. */
  rollDice?(rolls: [number, number][]): Promise<void>;
}

export interface OverlaySink {
  cutIn(seat: Seat, kind: "riichi" | "ability" | "win", tier?: WinTier, clip?: ClipAction, notice?: AbilityNotice, yakumanLayer?: boolean, signal?: AbortSignal): Promise<void>;
  callPopup(seat: Seat, text: "치" | "퐁" | "깡"): Promise<void>;
  winScreen(event: Event, tier: WinTier, index: number, fx?: WinFxPlan, tableReveal?: boolean): Promise<void>;
  /** First-dealer dice before the first deal. */
  dice?(dice: DiceInfo, mySeat: Seat): Promise<void>;
  /** The dealer's wall-break dice before a later deal. */
  breakDice?(dice: BreakDiceInfo, mySeat: Seat): Promise<void>;
}

type Item = { step: Step; final: boolean };

const isPresentation = (s: Step) => s.kind === "win" || s.kind === "draw-end";

function stepKind(event: Event): Extract<Step, { from: Layout }>["kind"] | null {
  if ("Dealt" in event) return "deal";
  if ("Drew" in event || "DrewHidden" in event) return "draw";
  if ("Discarded" in event) {
    const d = event.Discarded;
    return d.riichi ? "riichi" : d.tsumogiri ? "tsumogiri" : "discard";
  }
  if ("Called" in event) return "call";
  if ("DoraRevealed" in event) return "dora";
  if ("RiichiAccepted" in event) return "riichiStick";
  if ("AbilityUsed" in event) return "ability";
  return null;
}

function callText(event: Event): "치" | "퐁" | "깡" {
  if ("Called" in event) {
    const m = event.Called.meld;
    if ("Chi" in m) return "치";
    if ("Pon" in m) return "퐁";
  }
  return "깡";
}

const isDiceEvent = (e: Event): boolean => "DiceRolled" in e || "WallBreakRolled" in e;

const BURST_LIMIT = 6;
const KEEP_ON_MY_TURN = new Set<Step["kind"]>(["dice", "deal", "riichi", "call", "ability"]);
const FAST_LIMIT = 2;
const OVERLAY_WAIT_MS = 700;

export class Director {
  private queue: Item[] = [];
  private view: PlayerView | undefined;

  // Adjacent steps share the same immutable snapshot at their boundary.
  private lastLayout?: { view: PlayerView; slots: Layout };

  private lay(view: PlayerView) {
    if (this.lastLayout?.view !== view) this.lastLayout = { view, slots: layoutAt(view) };
    return this.lastLayout.slots;
  }
  private current: Item | null = null;
  private running = false;
  private lastWasPresentation = false;
  private cut: (() => void) | null = null;
  private idleWaiters: (() => void)[] = [];
  private doneCallbacks: ((event: Event) => void)[] = [];
  private dealingCallbacks: ((dealing: boolean) => void)[] = [];
  private wasDealing = false;

  constructor(
    private sink: SceneSink,
    private overlay: OverlaySink,
    private mySeat: () => Seat,
  ) {}

  onPresentationDone(cb: (event: Event) => void): void {
    this.doneCallbacks.push(cb);
  }

  /**
   * True from the moment a dice or deal step is queued until the deal step has finished playing.
   * The UI hides the hand, hint, buttons and clocks meanwhile. Dropped steps (catch-up) end it too.
   */
  isDealing(): boolean {
    const dealish = (s: Step) => s.kind === "dice" || s.kind === "deal";
    return this.queue.some(i => dealish(i.step)) || (this.current !== null && dealish(this.current.step));
  }

  onDealingChange(cb: (dealing: boolean) => void): void {
    this.dealingCallbacks.push(cb);
  }

  private notifyDealing(): void {
    const now = this.isDealing();
    if (now === this.wasDealing) return;
    this.wasDealing = now;
    for (const cb of this.dealingCallbacks) cb(now);
  }

  idle(): Promise<void> {
    if (!this.running && this.queue.length === 0) return Promise.resolve();
    return new Promise(resolve => this.idleWaiters.push(resolve));
  }

  push(update: { view: PlayerView; events: Event[] }, opts: { reconnect?: boolean } = {}): void {
    const prev = this.view;
    this.view = update.view;
    const first = update.events.find(e => !isDiceEvent(e));
    const startsWithDeal = first !== undefined && "Dealt" in first;

    const hasPresentation = update.events.some(event => "Win" in event || "Draw" in event);
    if (opts.reconnect || (!prev && !startsWithDeal && !hasPresentation)) {
      this.dropPending(false);
      this.finishCurrent();
      if (!this.currentIsPresentation()) this.sink.snap(this.lay(update.view));
      this.lastWasPresentation = false;
      this.notifyDealing();
      return;
    }

    let cur = prev ?? update.view;
    const items: Item[] = [];
    const abilityExpires = Date.now() + ABILITY_NOTICE_MS;
    let winIndex = 0;
    const wins = update.events.flatMap(e => ("Win" in e ? [e.Win.result] : []));
    const fxWin = highestWinFx(wins);
    update.events.forEach((event, i) => {
      const isLast = i === update.events.length - 1;
      if (isDiceEvent(event)) {
        cur = applyEvent(cur, event); // later layouts of this update use the new hand's break
        items.push({ step: { kind: "dice", event }, final: false });
        return;
      }
      if ("Win" in event) {
        const fx = winIndex === fxWin ? winFxPlan(event.Win.result) ?? undefined : undefined;
        items.push({ step: { kind: "win", event, tier: winTier(event.Win.result), index: winIndex++, fx }, final: false });
        return;
      }
      if ("Draw" in event) {
        items.push({ step: { kind: "draw-end", event, tier: drawTier, index: 0 }, final: false });
        return;
      }
      const kind = stepKind(event);
      const to = isLast ? update.view : applyEvent(cur, event);
      if (kind !== null) {
        let fromView = cur;
        if (kind === "deal") {
          fromView = {
            ...to, my_hand: [], my_draw: null, others_hand_sizes: [0, 0, 0, 0],
            wall_remaining: 122, dora_indicators: [],
          };
        }
        const abilityNotice = "AbilityUsed" in event ? { ...event.AbilityUsed, expires: abilityExpires } : undefined;
        items.push({ step: { kind, event, from: this.lay(fromView), to: this.lay(to), abilityNotice }, final: false });
      }
      cur = to;
    });
    for (let i = items.length - 1; i >= 0; i--) {
      if (isPresentation(items[i].step)) {
        items[i].final = true;
        break;
      }
    }
    // The dice are rolled over the undealt wall: show it under them.
    items.forEach((item, i) => {
      const next = items[i + 1]?.step;
      if (item.step.kind === "dice" && next && next.kind === "deal") item.step.preview = next.from;
    });
    this.queue.push(...items);

    this.catchUp(update.view);
    this.notifyDealing();
    void this.pump();
  }

  // ---- catch-up rules ----

  private myTurn(view: PlayerView): boolean {
    if (view.seat !== this.mySeat()) return false;
    return view.legal_actions.some(
      a => typeof a === "object" && "Discard" in a || a === "Tsumo" || a === "Ron",
    );
  }

  private catchUp(view: PlayerView): void {
    if (this.currentIsPresentation()) return;
    const pendingPlain = this.queue.filter(i => !isPresentation(i.step)).length;
    if (pendingPlain > BURST_LIMIT) {
      this.dropPending(true);
      this.finishCurrent();
      this.sink.snap(this.lay(view));
    } else if (this.myTurn(view)) {
      // Input never waits for animation (hand clicks use the newest view), so most steps just finish.
      // The deal, a riichi declaration and a call are short and happen once; they still play.
      this.queue = this.queue.filter(i => isPresentation(i.step) || KEEP_ON_MY_TURN.has(i.step.kind));
      const keeping = this.queue.length > 0 || (this.current !== null && KEEP_ON_MY_TURN.has(this.current.step.kind));
      if (!keeping) {
        this.finishCurrent();
        this.sink.snap(this.lay(view));
      }
    }
  }

  /** Remove queued non-presentation steps. Presentation steps always stay. */
  private dropPending(_snapAfter: boolean): void {
    this.queue = this.queue.filter(i => isPresentation(i.step));
  }

  private finishCurrent(): void {
    if (this.current && !isPresentation(this.current.step)) {
      this.sink.flush();
      this.cut?.();
    }
  }

  private currentIsPresentation(): boolean {
    return this.current !== null && isPresentation(this.current.step);
  }

  // ---- playback ----

  private async pump(): Promise<void> {
    if (this.running) return;
    this.running = true;
    try {
      for (;;) {
        const item = this.queue.shift();
        if (!item) break;
        this.sink.setSpeed(!isPresentation(item.step) && this.queue.length + 1 > FAST_LIMIT ? 2 : 1);
        this.current = item;
        try {
          await this.play(item.step);
        } finally {
          this.current = null;
          this.notifyDealing();
        }
        this.lastWasPresentation = isPresentation(item.step);
        if (item.final) for (const cb of this.doneCallbacks) cb(item.step.event);
      }
      if (!this.lastWasPresentation && this.view) this.sink.snap(this.lay(this.view));
    } finally {
      this.running = false;
      this.notifyDealing();
      const waiters = this.idleWaiters;
      this.idleWaiters = [];
      for (const w of waiters) w();
    }
  }

  private async play(step: Step): Promise<void> {
    if (step.kind === "dice") {
      if (step.preview) this.sink.snap(step.preview);
      const rolls = "DiceRolled" in step.event ? step.event.DiceRolled.rolls
        : "WallBreakRolled" in step.event ? [step.event.WallBreakRolled.roll] : [];
      if (this.sink.rollDice) await this.sink.rollDice(rolls as [number, number][]);
      else if ("DiceRolled" in step.event) await this.overlay.dice?.(step.event.DiceRolled, this.mySeat());
      else if ("WallBreakRolled" in step.event) {
        const { roll, dealer, break_at } = step.event.WallBreakRolled;
        await this.overlay.breakDice?.({ roll, dealer, break_at }, this.mySeat());
      }
      return;
    }
    if (step.kind === "win" || step.kind === "draw-end") {
      const cleanup = "Win" in step.event
        ? this.sink.revealWin?.(step.event.Win)
        : "Draw" in step.event ? this.sink.revealDraw?.(step.event.Draw) : undefined;
      try {
        const args = [step.event, step.tier, step.index, step.fx] as const;
        await Promise.all([
          this.sink.animate(step),
          cleanup ? this.overlay.winScreen(...args, true) : this.overlay.winScreen(...args),
        ]);
      } finally {
        cleanup?.();
      }
      return;
    }
    const scene = step.kind === "ability" ? Promise.resolve() : this.sink.animate(step);
    const overlays: Promise<void>[] = [];
    const e = step.event;
    if (step.kind === "riichi" && "Discarded" in e) overlays.push(this.overlay.cutIn(e.Discarded.seat, "riichi"));
    if (step.kind === "ability" && step.abilityNotice) {
      const notice = step.abilityNotice;
      overlays.push(this.overlay.cutIn(notice.seat, "ability", undefined, undefined, notice));
    }
    if (step.kind === "call" && "Called" in e) {
      const text = callText(e);
      const clip = text === "치" ? "chi" : text === "퐁" ? "pon" : "kan";
      overlays.push(this.overlay.cutIn(e.Called.seat, "riichi", undefined, clip));
      overlays.push(this.overlay.callPopup(e.Called.seat, text));
    }
    let timer: ReturnType<typeof setTimeout> | undefined;
    const parts = [scene];
    if (overlays.length) {
      const cap = new Promise<void>(resolve => { timer = setTimeout(resolve, OVERLAY_WAIT_MS); });
      parts.push(Promise.race([Promise.all(overlays), cap]).then(() => {}));
    }
    const flushed = new Promise<void>(resolve => (this.cut = resolve));
    try {
      await Promise.race([Promise.all(parts), flushed]);
    } finally {
      clearTimeout(timer);
      this.cut = null;
    }
  }
}
