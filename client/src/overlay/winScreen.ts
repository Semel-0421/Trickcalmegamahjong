import type { Seat } from "../protocol/Seat";
import type { Yaku } from "../protocol/Yaku";
import type { OverlaySink } from "../scene/director";
import { sideOf } from "./popup";
import { PRESENTATION_MS } from "../scene/winTier";
import { winFxPlan, type WinFxPlan } from "../scene/winFxTier";
import { lowSpecOn } from "../ui/settings";
import { playWinTierFx, preloadWinFx, resolveWinFx } from "./winTierFx";
import { resultSequence, resultStamp } from "./resultSequence";
import { artFor } from "./art";
import { portraitFile } from "../ui/apostle";
import { LEAD_MS, loadThemeClip, loadThemeShots, playYakuman, resolveYakuman } from "./yakumanFx";
import type { AppState, HandResult } from "../state";
import { tileFace } from "../tiles";
import { meldTiles } from "../ui/meld";
import { profilePortrait, showProfileAbility } from "../ui/profile";
import { seatName } from "../ui/room";

const yakuNames: Record<Yaku, string> = {
  Riichi: "리치", DoubleRiichi: "더블 리치", Ippatsu: "잇파츠", MenzenTsumo: "멘젠 쯔모", Haitei: "하이테이", Houtei: "호테이",
  Rinshan: "린샨카이호", Chankan: "창깡", Pinfu: "핑후", Tanyao: "탕야오", Iipeikou: "이페코", YakuhaiSeatWind: "역패 지카제",
  YakuhaiRoundWind: "역패 바카제", Haku: "역패 하쿠", Hatsu: "역패 하츠", Chun: "역패 츈", Chiitoitsu: "치또이츠",
  SanshokuDoujun: "산쇼쿠 도준", Ittsu: "잇키츠칸", Chanta: "찬타", SanshokuDoukou: "산쇼쿠 도코", Sanankou: "산안코",
  Sankantsu: "산깡쯔", Toitoi: "또이또이", Shousangen: "쇼산겐", Honroutou: "혼로토", Honitsu: "혼이츠", Junchan: "준찬",
  Ryanpeikou: "량페코", Chinitsu: "친이츠", Kokushi: "코쿠시무소", Kokushi13: "코쿠시무소 13면", Suuankou: "스안코",
  SuuankouTanki: "스안코 단기", Daisangen: "다이산겐", Shousuushii: "쇼스시", Daisuushii: "다이스시", Tsuuiisou: "츠이소",
  Chinroutou: "친로토", Ryuuiisou: "류이소", Chuuren: "츄렌포토", JunseiChuuren: "준세이 츄렌포토", Suukantsu: "스깡쯔",
  Tenhou: "텐호", Chiihou: "치호", Renhou: "렌호", SekijouSannen: "세키조산넨", Daisharin: "다이샤린", Daichikurin: "다이치쿠린",
  Daisuurin: "다이스린", Benikujaku: "베니쿠자쿠", Hyakumangoku: "햐쿠만고쿠", Kinmonkyou: "킨몬쿄", Suurenkou: "스렌코",
  Kokuiisou: "코쿠이소", Daichisei: "다이치세이", SevenSisters: "일곱 자매", WorldTreeEldr: "세계수 엘드르", Bolttagu: "볼따구",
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

function signed(value: number): string {
  const sign = value < 0 ? "−" : value > 0 ? "+" : "";
  return sign + Math.abs(value).toLocaleString("ko-KR");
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
  deltas.forEach((delta, seat) => {
    const row = document.createElement("tr");
    const who = text("td", name(seat));
    const apostle = state.catalog.find(entry => entry.name === state.room?.seats[seat].apostle);
    if (apostle) who.prepend(profilePortrait(apostle, state.profiles.motions[seat], true), " ");
    showProfileAbility(who, state.profiles.abilities.find(notice => notice.seat === seat));
    row.append(who, text("td", signed(delta)), text("td", `${scores[seat].toLocaleString("ko-KR")}점`));
    body.append(row);
  });
  table.append(caption, head, body);
  return table;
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
  content.append(header);
  const settled = win ?? ("Draw" in event ? event.Draw : undefined);
  let fxPlan: WinFxPlan | null = null;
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
    const total = document.createElement("p");
    total.className = "result-total";
    const han = text("span", String(win.result.han));
    han.className = "result-han";
    han.dataset.value = String(win.result.han);
    const gained = win.deltas[win.winner];
    const points = text("span", gained.toLocaleString("ko-KR"));
    points.className = "result-points";
    points.dataset.value = String(gained);
    total.append(han, `판 ${win.result.fu}부 · 획득 `, points, "점");
    content.append(hand, lines, total);
    fxPlan = winFxPlan(win.result);
    if (fxPlan) total.append(resultStamp(fxPlan));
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
    content.append(hands);
  }
  if (settled) content.append(scoreTable(state, name, settled.deltas, settled.scores_after));
  const button = text("button", "다음");
  button.type = "button";
  button.addEventListener("click", next);
  panel.append(content);
  if (win) panel.append(winnerArt(state, win.winner, name(win.winner)));
  panel.append(button);
  panel.classList.toggle("has-character", Boolean(win));
  layer.append(panel);
  if (win) {
    const glow = document.createElement("canvas");
    glow.className = "result-glow";
    glow.setAttribute("aria-hidden", "true");
    layer.append(glow);
    // Tap once to finish the sequence, again to continue. The button keeps working as before.
    const sequence = resultSequence({
      layer, plan: fxPlan, next,
      reducedMotion: globalThis.matchMedia?.("(prefers-reduced-motion: reduce)").matches ?? false,
    });
    layer.addEventListener("click", e => {
      if (!(e.target as Element).closest("button")) sequence.tap();
    });
    // Starts once the dialog is attached; a detached dialog keeps its final state.
    setTimeout(() => { if (layer.isConnected) sequence.start(); }, 0);
  }
  return layer;
}

/** Where the winner's winning tile sits on the table: right end of the own hand, else a spot on that seat's side. */
function winTileRect(winner: Seat, me: Seat, stage: HTMLElement): DOMRect | null {
  const rect = stage.getBoundingClientRect();
  if (winner === me) {
    const tiles = stage.querySelectorAll(".own-hand .hand-tile");
    const last = tiles[tiles.length - 1] ?? stage.querySelector(".own-hand");
    const r = last?.getBoundingClientRect();
    if (r && r.width > 0) return tiles.length ? r : new DOMRect(r.right - r.height * 0.7, r.top, r.height * 0.7, r.height);
    return new DOMRect(rect.left + rect.width * 0.6, rect.bottom - rect.height * 0.12, rect.width / 24, rect.height / 8);
  }
  const side = (winner - me + 4) % 4;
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
): OverlaySink["winScreen"] {
  preloadWinFx();
  return async (event, tier, _index, fx) => {
    if (!("Win" in event) && !("Draw" in event)) return;
    const win = "Win" in event ? event.Win : undefined;
    const tsumo = win?.from === null;
    const plan = win && tier === 5 ? resolveYakuman(win.result, yakuName) : null;
    // Start loading the theme clip as soon as the yakuman win arrives (never at page load).
    const hybrid = plan ? loadThemeShots(plan.theme) : null;
    // Video is the fallback when hybrid images are not ready (or video mode is forced).
    const clip = plan ? hybrid!.then(shots => shots ? null : loadThemeClip(plan.theme.clip)) : null;
    const layer = document.createElement("section");
    layer.className = "round-presentation";
    layer.dataset.tier = String(tier);
    if (plan) layer.dataset.yakuman = plan.theme.id;
    layer.setAttribute("aria-live", "polite");
    layer.style.setProperty("--presentation-ms", `${PRESENTATION_MS[tier]}ms`);
    const title = document.createElement("h2");
    title.textContent = win ? (tsumo ? "쯔모" : "론") : "유국";
    if (win) title.dataset.side = sideOf(win.winner, mySeat());
    const reveal = document.createElement("div");
    reveal.className = "presentation-reveal";
    if (win) {
      const hand = handRow(win.hand);
      const tile = hand.querySelectorAll(".tile")[win.hand.lastIndexOf(win.win_tile)];
      tile?.classList.add("winning-tile");
      hand.append(...win.melds.map(meld => meldTiles(meld, win.winner)));
      const score = document.createElement("strong");
      score.textContent = `${nameFor(win.winner)} · ${win.deltas[win.winner].toLocaleString("ko-KR")}점`;
      reveal.append(hand, score);
    } else if ("Draw" in event) {
      for (const [seat, tenpai] of event.Draw.tenpai.entries()) {
        if (!tenpai) continue;
        const hand = handRow(event.Draw.hands[seat], `${nameFor(seat)} · 텐파이`);
        hand.classList.add("tenpai-hand");
        reveal.append(hand);
      }
      if (!reveal.hasChildNodes()) reveal.textContent = "텐파이 없음";
    }
    layer.append(title, reveal);
    const stage = host();
    if (stage) {
      const rect = stage.getBoundingClientRect();
      Object.assign(layer.style, {
        top: `${rect.top}px`, left: `${rect.left}px`, width: `${rect.width}px`, height: `${rect.height}px`,
      });
      document.body.append(layer);
    }
    // Tile-anchored effect (docs/design/27 6a); a yakuman scene follows it, anything else runs alongside.
    const tiers = fx && win && stage ? resolveWinFx(fx.tier) : null;
    const fxRun = fx && tiers
      ? playWinTierFx({
        host: layer, tile: win && stage ? winTileRect(win.winner, mySeat(), stage) : null, plan: fx, tiers,
        lowGraphics: lowSpecOn(), reducedMotion: globalThis.matchMedia?.("(prefers-reduced-motion: reduce)").matches ?? false,
      })
      : null;
    try {
      const duration = plan && stage && win
        ? (fxRun?.done ?? Promise.resolve()).then(() => wait(LEAD_MS)).then(() => playYakuman(layer, plan, {
          clip: clip!,
          hybrid: hybrid!,
          reducedMotion: globalThis.matchMedia?.("(prefers-reduced-motion: reduce)").matches ?? false,
          art: () => yakumanArt(win.winner, apostleOf(win.winner)),
          hand: () => {
            const row = handRow(win.hand);
            row.querySelectorAll(".tile")[win.hand.lastIndexOf(win.win_tile)]?.classList.add("winning-tile");
            row.append(...win.melds.map(meld => meldTiles(meld, win.winner)));
            return row;
          },
        }))
        : wait(PRESENTATION_MS[tier]);
      if (stage) {
        const cut = win
          ? tier >= 2 && wait(500).then(() => {
            const action = tsumo ? "tsumo_win" : "ron";
            return plan ? cutIn(win.winner, "win", tier, action, undefined, true) : cutIn(win.winner, "win", tier, action);
          })
          : cutIn(mySeat(), "win", tier, "exhaustive");
        await Promise.all([duration, cut]);
      } else {
        await duration;
      }
    } finally {
      fxRun?.skip();
      layer.remove();
    }
  };
}
