import type { AppState } from "../state";
import { buildResultDialog, yakuName } from "../overlay/winScreen";
import { seatName } from "./room";

export { yakuName };

export function handOverlay(...args: Parameters<typeof buildResultDialog>): HTMLElement {
  return buildResultDialog(...args);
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
