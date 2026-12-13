import type { Seat } from "../protocol/Seat";
import type { Yaku } from "../protocol/Yaku";
import { WIN_TILE_IMPACT_MS, type OverlaySink } from "../scene/director";
import { sideOf } from "./popup";
import { PRESENTATION_MS } from "../scene/winTier";
import { winFxPlan } from "../scene/winFxTier";
import { lowSpecOn, reducedMotionOn } from "../ui/settings";
import { playWinTierFx, preloadWinFx, resolveWinFx } from "./winTierFx";
import { resultStamp } from "./resultStamp";
import { artFor } from "./art";
import { portraitFile } from "../ui/apostle";
import { LEAD_MS, loadThemeClip, loadThemeShots, playYakuman, resolveYakuman } from "./yakumanFx";
import type { AppState, HandResult } from "../state";
import { tileFace } from "../tiles";
import { meldTiles } from "../ui/meld";
import { profilePortrait, showProfileAbility } from "../ui/profile";
import { seatName } from "../ui/room";

const yakuNames: Record<Yaku, string> = {
  Riichi: "리치", DoubleRiichi: "더블 리치", Ippatsu: "일발", MenzenTsumo: "멘젠쯔모", Haitei: "해저로월", Houtei: "하저로어",
  Rinshan: "영상개화", Chankan: "창깡", Pinfu: "핑후", Tanyao: "탕야오", Iipeikou: "이페코", YakuhaiSeatWind: "자풍패",
  YakuhaiRoundWind: "장풍패", Haku: "역패 백", Hatsu: "역패 발", Chun: "역패 중", Chiitoitsu: "치또이츠",
  SanshokuDoujun: "삼색동순", Ittsu: "일기통관", Chanta: "찬타", SanshokuDoukou: "삼색동각", Sanankou: "산안커",
  Sankantsu: "산깡쯔", Toitoi: "또이또이", Shousangen: "소삼원", Honroutou: "혼노두", Honitsu: "혼일색", Junchan: "준찬타",
  Ryanpeikou: "량페코", Chinitsu: "청일색", Kokushi: "국사무쌍", Kokushi13: "국사무쌍 13면", Suuankou: "스안커",
  SuuankouTanki: "스안커 단기", Daisangen: "대삼원", Shousuushii: "소사희", Daisuushii: "대사희", Tsuuiisou: "자일색",
  Chinroutou: "청노두", Ryuuiisou: "녹일색", JunseiRyuuiisou: "순정녹일색", Chuuren: "구련보등", JunseiChuuren: "순정구련보등", Suukantsu: "스깡쯔",
  Tenhou: "천화", Chiihou: "지화", Renhou: "인화", SekijouSannen: "석상삼년", Daisharin: "대차륜", Daichikurin: "대죽림",
  Daisuurin: "대수린", Benikujaku: "홍공작", Hyakumangoku: "백만석", Kinmonkyou: "금문교", Suurenkou: "사연각",
  Kokuiisou: "흑일색", Daichisei: "대칠성", SevenSisters: "일곱 자매", WorldTreeEldr: "세계수 엘드르", Bolttagu: "볼따구",
  CultLeaderAdvent: "교주님 강림",
};

export function yakuName(yaku: Yaku): string {
  return yakuNames[yaku];
}

function text<K extends keyof HTMLElementTagNameMap>(tag: K, value: string): HTMLElementTagNameMap[K] {
  const element = document.createElement(tag);
  element.textContent = value;
  return element;
}

const scoreFormat = new Intl.NumberFormat("ko-KR");

function signed(value: number): string {
  const sign = value < 0 ? "−" : value > 0 ? "+" : "";
  return sign + scoreFormat.format(Math.abs(value));
}

function tileRow(ids: number[]): HTMLElement {
  const row = document.createElement("div");
  row.className = "result-tiles";
  row.append(...ids.map(id => tileFace(id)));
  return row;
}

function scoreTable(state: AppState, name: (seat: number) => string, deltas: number[], scores: number[]): HTMLTableElement {
  const table = document.createElement("table");
  table.className = "result-scores";
  const caption = text("caption", "점수 변화");
  const head = document.createElement("thead");
  const titles = document.createElement("tr");
  for (const label of ["이름", "증감", "점수"]) titles.append(text("th", label));
  head.append(titles);
  const body = document.createElement("tbody");
  const counters: ScoreCounter[] = [];
  deltas.forEach((delta, seat) => {
    const row = document.createElement("tr");
    const who = text("td", name(seat));
    const apostle = state.catalog.find(entry => entry.name === state.room?.seats[seat].apostle);
    if (apostle) who.prepend(profilePortrait(apostle, state.profiles.motions[seat], true), " ");
    showProfileAbility(who, state.profiles.abilities.find(notice => notice.seat === seat));
    const deltaCell = text("td", signed(delta));
    const scoreCell = text("td", `${scoreFormat.format(scores[seat])}점`);
    if (delta !== 0) row.classList.add(delta > 0 ? "is-gain" : "is-loss");
    row.append(who, deltaCell, scoreCell);
    body.append(row);
    counters.push({ deltaCell, scoreCell, delta, after: scores[seat] });
  });
  table.append(caption, head, body);
  countUpScores(table, counters);
  return table;
}

type ScoreCounter = { shown?: number; deltaCell: HTMLElement; scoreCell: HTMLElement; delta: number; after: number };

export const SCORE_COUNT_DELAY_MS = 350;
export const SCORE_COUNT_MS = 900;

/** Rolls each delta up from 0 and each score from its old value to the new one, then flashes gains and losses. */
function countUpScores(table: HTMLElement, counters: ScoreCounter[]): void {
  if (!counters.some(c => c.delta !== 0)) return;
  if (reducedMotionOn() || typeof requestAnimationFrame !== "function") {
    table.classList.add("is-settled");
    return;
  }
  const paint = (t: number) => {
    for (const c of counters) {
      const shown = Math.round(c.delta * t);
      if (c.delta === 0 || c.shown === shown) continue;
      c.shown = shown;
      // Both cells start with one text node. Keep it throughout the count.
      c.deltaCell.firstChild!.nodeValue = signed(shown);
      c.scoreCell.firstChild!.nodeValue = `${scoreFormat.format(c.after - c.delta + shown)}점`;
    }
  };
  // The DOM holds the final values until the first frame, so readers and tests see the settled numbers.
  let start: number | undefined;
  const fps = lowSpecOn() ? 30 : 0;
  let lastFrame = -1;
  const step = (now: number) => {
    if (!table.isConnected) return;
    if (start === undefined) {
      start = now + SCORE_COUNT_DELAY_MS;
      table.classList.add("is-counting");
    }
    const t = Math.min(1, Math.max(0, (now - start) / SCORE_COUNT_MS));
    const frame = Math.floor(t * SCORE_COUNT_MS * fps / 1000);
    if (!fps || frame !== lastFrame || t === 1) paint(1 - (1 - t) ** 3);
    lastFrame = frame;
    if (t < 1) requestAnimationFrame(step);
    else table.classList.replace("is-counting", "is-settled");
  };
  // On PC the table sits below the fold of the result panel: start counting once it scrolls into view.
  if (typeof IntersectionObserver !== "function") {
    requestAnimationFrame(step);
    return;
  }
  const seen = new IntersectionObserver(entries => {
    if (!entries.some(entry => entry.isIntersecting)) return;
    seen.disconnect();
    requestAnimationFrame(step);
  }, { threshold: 0.6 });
  seen.observe(table);
}

function winnerArt(state: AppState, seat: number, label: string): HTMLElement {
  const art = document.createElement("div");
  art.className = "result-character";
  const apostle = state.catalog.find(entry => entry.name === state.room?.seats[seat]?.apostle);
  if (apostle) art.append(profilePortrait(apostle, state.profiles.motions[seat], true));
  else {
    const placeholder = text("span", Array.from(label)[0] ?? "?");
    placeholder.className = "apostle-portrait result-placeholder";
    art.append(placeholder);
  }
  const plate = text("p", label);
  plate.className = "result-nameplate";
  art.append(plate);
  return art;
}

/** Result dialog shown after the presentation. `next` sends `next_round` or opens the standings. */
export function buildResultDialog(result: HandResult, state: AppState, next: () => void): HTMLElement {
  const layer = document.createElement("div");
  layer.className = "result-layer";
  if (lowSpecOn()) layer.classList.add("compact-result");
  const panel = document.createElement("section");
  panel.className = "panel hand-result";
  panel.setAttribute("role", "dialog");
  panel.setAttribute("aria-modal", "true");
  panel.setAttribute("aria-labelledby", "result-heading");
  const event = result.event;
  const win = "Win" in event ? event.Win : undefined;
  const name = (seat: number) => seatName(state.room, seat);
  const header = document.createElement("header");
  header.className = "result-header";
  const title = text("h2", win ? `${name(win.winner)} · ${win.from === null ? "쯔모" : "론"}` : "유국");
  title.id = "result-heading";
  header.append(title);
  if (win && win.from !== null) header.append(text("p", `방총 · ${name(win.from)}`));
  const content = document.createElement("div");
  content.className = "hand-result-content";
  const settled = win ?? ("Draw" in event ? event.Draw : undefined);
  if (win) {
    const hand = document.createElement("div");
    hand.className = "result-hand";
    // Hand row, then the winning tile set apart with its ツモ/ロン label (docs/design/27 6b).
    const winAt = win.hand.lastIndexOf(win.win_tile);
    const tiles = tileRow(winAt >= 0 ? win.hand.filter((_, i) => i !== winAt) : win.hand);
    tiles.classList.add("winning-hand");
    tiles.append(...win.melds.map(meld => meldTiles(meld, win.winner)));
    const winTile = document.createElement("div");
    winTile.className = "result-win";
    const winFace = tileFace(win.win_tile);
    winFace.classList.add("winning-tile");
    winTile.append(text("span", win.from === null ? "ツモ" : "ロン"), winFace);
    const handRow = document.createElement("div");
    handRow.className = "result-hand-row";
    handRow.append(tiles, winTile);
    hand.append(handRow);
    const dora = tileRow(state.view?.dora_indicators ?? []);
    dora.prepend("도라 표시패 ");
    hand.append(dora);
    if (win.ura_indicators.length) {
      const ura = tileRow(win.ura_indicators);
      ura.prepend("뒷도라 표시패 ");
      hand.append(ura);
    }
    const lines = document.createElement("ul");
    lines.className = "yaku-lines";
    for (const [yaku, han] of win.result.yaku) lines.append(text("li", `${yakuName(yaku)} ${han}판`));
    const extras: [string, number][] = [
      ["도라", win.result.dora], ["적도라", win.result.red], ["뒷도라", win.result.ura], ["본장", win.result.honba_han],
    ];
    for (const [name, n] of extras) if (n > 0) lines.append(text("li", `${name} ${n}판`));
    // Total line and tier stamp sit at the very top, above the hand row.
    const total = text("p", `${win.result.han}판 ${win.result.fu}부 · 획득 ${win.deltas[win.winner].toLocaleString("ko-KR")}점`);
    total.className = "result-total";
    const fxPlan = winFxPlan(win.result);
    if (fxPlan) total.append(resultStamp(fxPlan));
    content.append(total, header, hand, lines);
  } else if ("Draw" in event) {
    const hands = document.createElement("div");
    hands.className = "result-hand";
    event.Draw.tenpai.forEach((isTenpai, seat) => {
      if (!isTenpai) return;
      const row = tileRow(event.Draw.hands[seat]);
      row.classList.add("tenpai-hand");
      row.prepend(`${name(seat)} · 텐파이`);
      hands.append(row);
    });
    if (!hands.hasChildNodes()) hands.append(text("p", "텐파이 없음"));
    content.append(header, hands);
  }
  if (settled) content.append(scoreTable(state, name, settled.deltas, settled.scores_after));
  const button = text("button", "다음");
  button.type = "button";
  button.className = "btn-primary";
  button.addEventListener("click", next);
  panel.append(content);
  if (win) panel.append(winnerArt(state, win.winner, name(win.winner)));
  panel.append(button);
  panel.classList.toggle("has-character", Boolean(win));
  layer.append(panel);
  if (win) {
    // Tap anywhere outside the button to continue; the button keeps working as before.
    let advanced = false;
    layer.addEventListener("click", e => {
      if (advanced || (e.target as Element).closest("button")) return;
      advanced = true;
      next();
    });
  }
  return layer;
}

/** Screen rect of another seat's winning tile on the table (ron discard / tsumo draw); null when it cannot be found. */
export type WinTileLocator = (winner: Seat, from: Seat | null) => DOMRect | null;

/** Locate the actual draw or discard before hiding the interactive hand. */
function winTileRect(winner: Seat, me: Seat, stage: HTMLElement, from: Seat | null, id: number, locate?: WinTileLocator): DOMRect {
  const found = locate?.(winner, from);
  if (found && found.width > 0) return found;
  const table = stage.closest(".table-screen") ?? stage;
  let selector = `[data-seat="${winner}"] .backs > :last-child`;
  if (from !== null) selector = `[data-seat="${from}"] .river [data-tile="${id}"]`;
  else if (winner === me) selector = `.own-hand .hand-tile[data-tile="${id}"]`;
  const tile = table.querySelector(selector)?.getBoundingClientRect();
  if (tile && tile.width > 0) return tile;
  const rect = stage.getBoundingClientRect();
  const side = ((from ?? winner) - me + 4) % 4;
  const [fx, fy] = [[0.5, 0.85], [0.85, 0.5], [0.5, 0.2], [0.15, 0.5]][side];
  const w = rect.width / 24;
  return new DOMRect(rect.left + rect.width * fx - w / 2, rect.top + rect.height * fy - w * 0.7, w, w * 1.4);
}

const wait = (ms: number) => new Promise<void>(resolve => setTimeout(resolve, ms));

function handRow(ids: number[], title = ""): HTMLDivElement {
  const row = document.createElement("div");
  row.className = "presentation-hand";
  row.append(title, ...ids.map(id => tileFace(id)));
  return row;
}

function yakumanArt(seat: Seat, apostle: string | undefined): HTMLElement {
  const art = document.createElement("div");
  art.className = "yakuman-art";
  const file = apostle ? portraitFile(apostle) : undefined;
  if (file) {
    if (lowSpecOn()) {
      const image = new Image();
      image.alt = apostle!;
      image.decoding = "async";
      image.src = import.meta.env.BASE_URL + "apostles/portraits/" + file + ".webp";
      art.append(image);
      return art;
    }
    // First cell of the 4x4 pose sheet is the idle pose (512 px), sharper than the 128 px portrait.
    const pose = document.createElement("div");
    pose.className = "yakuman-pose";
    pose.setAttribute("role", "img");
    pose.setAttribute("aria-label", apostle!);
    pose.style.backgroundImage = `url("${import.meta.env.BASE_URL}apostles/poses/${file}.webp")`;
    art.append(pose);
    return art;
  }
  const image = new Image();
  image.alt = "";
  image.src = artFor(seat, apostle).still;
  art.append(image);
  return art;
}

export function makeWinScreen(
  host: () => HTMLElement | null,
  cutIn: OverlaySink["cutIn"],
  mySeat: () => Seat,
  nameFor: (seat: Seat) => string = seat => `${seat + 1}번 자리`,
  apostleOf: (seat: Seat) => string | undefined = () => undefined,
  locateWinTile?: WinTileLocator,
): OverlaySink["winScreen"] {
  preloadWinFx();
  return async (event, tier, _index, fx, tableReveal) => {
    if (!("Win" in event) && !("Draw" in event)) return;
    const win = "Win" in event ? event.Win : undefined;
    const tsumo = win?.from === null;
    const plan = win && tier === 5 ? resolveYakuman(win.result, yakuName) : null;
    // Start loading the theme clip as soon as the yakuman win arrives (never at page load).
    const reduced = reducedMotionOn();
    const hybrid = plan && !reduced ? loadThemeShots(plan.theme) : Promise.resolve(null);
    // Video is the fallback when hybrid images are not ready (or video mode is forced).
    const clip = plan && !reduced ? hybrid.then(shots => shots ? null : loadThemeClip(plan.theme.clip)) : Promise.resolve(null);
    const layer = document.createElement("section");
    layer.className = "round-presentation";
    layer.dataset.tier = String(tier);
    if (plan) {
      layer.dataset.yakuman = plan.theme.id;
      if (lowSpecOn()) layer.classList.add("compact-yakuman");
    }
    layer.setAttribute("aria-live", "polite");
    layer.style.setProperty("--presentation-ms", `${PRESENTATION_MS[tier]}ms`);
    const title = document.createElement("h2");
    title.textContent = win ? (tsumo ? "쯔모" : "론") : "유국";
    if (win) title.dataset.side = sideOf(win.winner, mySeat());
    const reveal = document.createElement("div");
    reveal.className = "presentation-reveal";
    if (!tableReveal && win) {
      const hand = handRow(win.hand);
      const tile = hand.querySelectorAll(".tile")[win.hand.lastIndexOf(win.win_tile)];
      tile?.classList.add("winning-tile");
      hand.append(...win.melds.map(meld => meldTiles(meld, win.winner)));
      const score = document.createElement("strong");
      score.textContent = `${nameFor(win.winner)} · ${win.deltas[win.winner].toLocaleString("ko-KR")}점`;
      reveal.append(hand, score);
    } else if (!tableReveal && "Draw" in event) {
      for (const [seat, tenpai] of event.Draw.tenpai.entries()) {
        if (!tenpai) continue;
        const hand = handRow(event.Draw.hands[seat], `${nameFor(seat)} · 텐파이`);
        hand.classList.add("tenpai-hand");
        reveal.append(hand);
      }
      if (!reveal.hasChildNodes()) reveal.textContent = "텐파이 없음";
    }
    if (tableReveal && !win) layer.dataset.win = "reveal";
    layer.append(title);
    if (!tableReveal) layer.append(reveal);
    const stage = host();
    // Read the board before inserting either overlay. Both use the same viewport box.
    const rect = stage?.getBoundingClientRect();
    const anchor = win && stage ? DOMRect.fromRect(winTileRect(win.winner, mySeat(), stage, win.from, win.win_tile, locateWinTile)) : null;
    if (rect) {
      Object.assign(layer.style, {
        top: `${rect.top}px`, left: `${rect.left}px`, width: `${rect.width}px`, height: `${rect.height}px`,
      });
      document.body.append(layer);
    }
    const impact = win && anchor ? document.createElement("div") : null;
    let revealTimer: ReturnType<typeof setTimeout> | undefined;
    let impactFrame = 0;
    if (impact && anchor && win) {
      if (tsumo && !tableReveal) impact.append(tileFace(win.win_tile));
      impact.classList.add("win-impact-tile");
      if (lowSpecOn()) impact.classList.add("compact-impact");
      impact.setAttribute("aria-hidden", "true");
      const placeImpact = (rect: DOMRect) => {
        // Share the moving projection with the sprite player during the camera move.
        Object.assign(anchor, { x: rect.x, y: rect.y, width: rect.width, height: rect.height });
        Object.assign(impact.style, {
          left: `${rect.left + rect.width / 2}px`, top: `${rect.top + rect.height / 2}px`,
          width: `${rect.width}px`,
        });
      };
      placeImpact(anchor);
      if (locateWinTile) {
        const followTile = () => {
          const rect = locateWinTile(win.winner, win.from);
          if (rect && rect.width > 0 && (rect.x !== anchor.x || rect.y !== anchor.y
              || rect.width !== anchor.width || rect.height !== anchor.height)) placeImpact(rect);
          impactFrame = requestAnimationFrame(followTile);
        };
        impactFrame = requestAnimationFrame(followTile);
      }
      layer.dataset.win = "impact";
      reveal.hidden = true;
      document.body.append(impact);
      revealTimer = setTimeout(() => {
        cancelAnimationFrame(impactFrame);
        impact.remove();
        layer.dataset.win = "reveal";
        reveal.hidden = false;
      }, WIN_TILE_IMPACT_MS);
    }
    // Tile-anchored effect (docs/design/27 6a); a yakuman scene follows it, anything else runs alongside.
    const tiers = fx && win && stage ? resolveWinFx(fx.tier) : null;
    const fxRun = fx && tiers
      ? playWinTierFx({
        host: layer, hostRect: rect, tile: anchor, plan: fx, tiers,
        lowGraphics: lowSpecOn(), reducedMotion: reduced,
      })
      : null;
    const skip = fx && stage && !plan ? new AbortController() : null;
    const tap = (event: PointerEvent) => {
      const target = event.target;
      if (target instanceof Element && (layer.contains(target) || target.closest(".win-tier-fx"))) {
        skip?.abort();
      }
    };
    const waitFor = (ms: number): Promise<void> => {
      if (!skip) return wait(ms);
      const { signal } = skip;
      if (signal.aborted) return Promise.resolve();
      return new Promise(resolve => {
        const timer = setTimeout(finish, ms);
        function finish() {
          clearTimeout(timer);
          signal.removeEventListener("abort", finish);
          resolve();
        }
        signal.addEventListener("abort", finish, { once: true });
      });
    };
    if (skip) {
      layer.style.pointerEvents = "auto";
      layer.style.touchAction = "manipulation";
      document.addEventListener("pointerdown", tap, true);
    }
    try {
      const duration = plan && stage && win
        ? Promise.all([fxRun?.done, wait(LEAD_MS)]).then(() => playYakuman(layer, plan, {
          clip, hybrid, reducedMotion: reduced,
          art: () => yakumanArt(win.winner, apostleOf(win.winner)),
          hand: () => {
            const row = handRow(win.hand);
            row.querySelectorAll(".tile")[win.hand.lastIndexOf(win.win_tile)]?.classList.add("winning-tile");
            row.append(...win.melds.map(meld => meldTiles(meld, win.winner)));
            return row;
          },
        }))
        : waitFor(PRESENTATION_MS[tier]);
      if (stage) {
        const cut = win
          ? tier >= 2 && waitFor(tableReveal ? 800 : 500).then(() => {
            if (skip?.signal.aborted) return;
            const action = tsumo ? "tsumo_win" : "ron";
            if (plan) return cutIn(win.winner, "win", tier, action, undefined, true);
            if (skip) return cutIn(win.winner, "win", tier, action, undefined, false, skip.signal);
            return cutIn(win.winner, "win", tier, action);
          })
          : tableReveal
            ? waitFor(800).then(() => cutIn(mySeat(), "win", tier, "exhaustive"))
            : cutIn(mySeat(), "win", tier, "exhaustive");
        await Promise.all([duration, cut]);
      } else {
        await duration;
      }
    } finally {
      document.removeEventListener("pointerdown", tap, true);
      skip?.abort();
      clearTimeout(revealTimer);
      cancelAnimationFrame(impactFrame);
      impact?.remove();
      fxRun?.skip();
      layer.remove();
    }
  };
}
