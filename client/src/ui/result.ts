import type { AppState, HandResult } from "../state";
import type { Yaku } from "../protocol/Yaku";
import { tileFace } from "../tiles";
import { seatName } from "./room";
import { meldTiles } from "./table";
import { profilePortrait, showProfileAbility } from "./profile";

const yakuNames: Record<Yaku, string> = {
  Riichi: "리치", DoubleRiichi: "더블 리치", Ippatsu: "일발", MenzenTsumo: "멘젠 쯔모",
  Haitei: "해저로월", Houtei: "하저로어", Rinshan: "영상개화", Chankan: "창깡",
  Pinfu: "핑후", Tanyao: "탕야오", Iipeikou: "이페코", YakuhaiSeatWind: "자풍패",
  YakuhaiRoundWind: "장풍패", Haku: "역패 백", Hatsu: "역패 발", Chun: "역패 중",
  Chiitoitsu: "칠대자", SanshokuDoujun: "삼색동순", Ittsu: "일기통관", Chanta: "찬타",
  SanshokuDoukou: "삼색동각", Sanankou: "삼안커", Sankantsu: "삼깡쯔", Toitoi: "대대화",
  Shousangen: "소삼원", Honroutou: "혼노두", Honitsu: "혼일색", Junchan: "준찬",
  Ryanpeikou: "량페코", Chinitsu: "청일색", Kokushi: "국사무쌍", Kokushi13: "국사무쌍 13면",
  Suuankou: "스안커", SuuankouTanki: "스안커 단기", Daisangen: "대삼원",
  Shousuushii: "소사희", Daisuushii: "대사희", Tsuuiisou: "자일색", Chinroutou: "청노두",
  Ryuuiisou: "녹일색", Chuuren: "구련보등", JunseiChuuren: "순정구련보등", Suukantsu: "스깡쯔",
  Tenhou: "천화", Chiihou: "지화", Renhou: "인화", SekijouSannen: "석상삼년",
  Daisharin: "대차륜", Daichikurin: "대죽림", Daisuurin: "대수린", Benikujaku: "홍공작",
  Hyakumangoku: "백만석", Kinmonkyou: "금문교", Suurenkou: "사연각", Kokuiisou: "흑일색",
  Daichisei: "대칠성", SevenSisters: "일곱 자매", WorldTreeEldr: "세계수 엘드르",
  Bolttagu: "볼따구", CultLeaderAdvent: "교주님 강림",
};

export function yakuName(yaku: Yaku): string {
  return yakuNames[yaku];
}

function node<K extends keyof HTMLElementTagNameMap>(tag: K, text: string): HTMLElementTagNameMap[K] {
  const element = document.createElement(tag);
  element.textContent = text;
  return element;
}

function signed(value: number, decimals = 0): string {
  const sign = value < 0 ? "−" : value > 0 ? "+" : "";
  return sign + Math.abs(value).toLocaleString("ko-KR", {
    minimumFractionDigits: decimals, maximumFractionDigits: decimals,
  });
}

function tiles(label: string, ids: number[]): HTMLElement {
  const row = node("div", label);
  row.className = "result-tiles";
  row.append(...ids.map(id => tileFace(id)));
  return row;
}

export function handOverlay(result: HandResult, state: AppState, next: () => void): HTMLElement {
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
  const title = node("h2", win ? `${name(win.winner)} · ${win.from === null ? "쯔모" : "론"}` : "유국");
  title.id = "result-heading";
  panel.append(title);
  const settled = "Win" in event ? event.Win : event.Draw;
  if (win) {
    if (win.from !== null) panel.append(node("p", `방총 · ${name(win.from)}`));
    const hand = tiles("", win.hand);
    hand.classList.add("winning-hand");
    hand.querySelectorAll(".tile")[win.hand.indexOf(win.win_tile)]?.classList.add("winning-tile");
    hand.append(...win.melds.map(meld => meldTiles(meld, win.winner)));
    panel.append(hand, tiles("도라 표시패", state.view?.dora_indicators ?? []));
    if (win.ura_indicators.length) panel.append(tiles("뒷도라 표시패", win.ura_indicators));
    const lines = document.createElement("ul");
    lines.className = "yaku-lines";
    for (const [yaku, han] of win.result.yaku) lines.append(node("li", `${yakuName(yaku)} ${han}판`));
    lines.append(
      node("li", `도라 ${win.result.dora}판`), node("li", `적도라 ${win.result.red}판`),
      node("li", `뒷도라 ${win.result.ura}판`), node("li", `본장 ${win.result.honba_han}판`),
    );
    panel.append(lines, node("strong", `${win.result.han}판 ${win.result.fu}부 · 획득 ${win.deltas[win.winner].toLocaleString("ko-KR")}점`));
  } else if ("Draw" in event) {
    event.Draw.tenpai.forEach((isTenpai, seat) => {
      if (isTenpai) {
        const hand = tiles(`${name(seat)} · 텐파이`, event.Draw.hands[seat]);
        hand.classList.add("tenpai-hand");
        panel.append(hand);
      }
    });
    if (!event.Draw.tenpai.some(Boolean)) panel.append(node("p", "텐파이 없음"));
  }
  const scores = document.createElement("ul");
  scores.className = "result-scores";
  settled.deltas.forEach((delta, seat) => {
    const row = node("li", `${name(seat)} · ${signed(delta)} · ${settled.scores_after[seat].toLocaleString("ko-KR")}점`);
    const apostle = state.catalog.find(entry => entry.name === state.room?.seats[seat].apostle);
    if (apostle) row.prepend(profilePortrait(apostle, state.profiles.motions[seat], true), " ");
    showProfileAbility(row, state.profiles.abilities.find(notice => notice.seat === seat));
    scores.append(row);
  });
  const button = node("button", "다음");
  button.type = "button";
  button.addEventListener("click", next);
  const content = document.createElement("div");
  content.className = "hand-result-content";
  content.append(...panel.childNodes, scores);
  panel.append(content, button);
  layer.append(panel);
  return layer;
}

export function verificationNote(state: AppState): string {
  const rounds = Object.keys(state.commits).map(Number).sort((a, b) => a - b);
  if (Object.values(state.verification).includes("mismatch")) return "패산 검증: 불일치";
  if (rounds.length && rounds.every((round, index) => round === index && state.verification[round] === "matched")) {
    return "패산 검증: 모든 국 일치";
  }
  return "패산 검증: 일부 국 확인 불가";
}

export function gameOver(state: AppState, game: NonNullable<AppState["game"]>, back: () => void): HTMLElement {
  const screen = document.createElement("section");
  screen.className = "panel game-over";
  screen.innerHTML = `
    <h1>게임 종료</h1>
    <div class="game-over-table"><table>
      <thead><tr><th scope="col">순위</th><th scope="col">이름</th><th scope="col">점수</th><th scope="col">순위점</th><th scope="col">우마</th></tr></thead>
      <tbody></tbody>
    </table></div>`;
  const tbody = screen.querySelector("tbody")!;
  const seats = [0, 1, 2, 3].sort((a, b) => game.result.ranks[a] - game.result.ranks[b]);
  const uma = [30, 10, -10, -30];
  for (const seat of seats) {
    const rank = game.result.ranks[seat];
    const row = document.createElement("tr");
    row.append(...[
      `${rank}위`, seatName(state.room, seat), game.result.final_scores[seat].toLocaleString("ko-KR"),
      signed(game.result.placement_points[seat], 1), signed(uma[rank - 1]),
    ].map(value => node("td", value)));
    tbody.append(row);
  }
  if (game.result.leftover_deposits) {
    screen.append(node("p", `1위에게 지급된 남은 공탁금 ${game.result.leftover_deposits.toLocaleString("ko-KR")}점`));
  }
  const seed = node("p", "시드 ");
  seed.append(node("code", game.seedHex));
  const button = node("button", "로비로");
  button.type = "button";
  button.addEventListener("click", back);
  screen.append(seed, node("p", verificationNote(state)), button);
  return screen;
}
