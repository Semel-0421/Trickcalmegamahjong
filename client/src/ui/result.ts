import type { AppState } from "../state";
import { getAccount } from "../account";
import { getProgress, refreshProgress, type FullProgress, type LastMatchReward } from "../progression";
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

function renderMatchRewards(container: HTMLElement, progress: FullProgress, r: LastMatchReward): void {
  container.replaceChildren();
  const heading = node("h2", "계정 등급 · 획득 보상");
  heading.className = "game-over-rewards-title";

  let rankText: string;
  if (r.promoted) {
    rankText = `승급! ${r.prev_rank_name} → ${r.new_rank_name} (${r.new_points}pt 시작)`;
  } else if (r.demoted) {
    rankText = `강등: ${r.prev_rank_name} → ${r.new_rank_name} (${r.new_points}pt 시작)`;
  } else {
    const baseDelta = r.rank_delta > 0 ? `+${r.rank_delta}pt` : `${r.rank_delta}pt`;
    const botNote = r.rank_delta === 0 && !r.all_human && r.new_stage >= 1
      ? " (봇 포함 대국 · 이품사도 이상 미반영)"
      : "";
    const deltaStr = `${baseDelta}${botNote}`;
    const targetSuffix = progress.next_promo_points !== null ? ` / ${progress.next_promo_points}pt` : "";
    rankText = `${r.new_rank_name} ${r.prev_points}pt → ${r.new_points}pt (${deltaStr})${targetSuffix}`;
  }

  const rankLine = node("p", `등급 포인트: ${rankText}`);
  rankLine.className = `reward-line reward-rank${r.promoted ? " is-promoted" : r.demoted ? " is-demoted" : ""}`;

  const rewardParts: string[] = [
    `+${r.gold_gained} 골드${r.gold_gained === 0 && !r.all_human ? " (오늘 봇 대국 골드 상한 도달)" : ""}`,
  ];
  if (r.stickers_gained > 0) {
    rewardParts.push(`+${r.stickers_gained} 크레페 칭찬스티커 (오늘 첫 1위 보너스!)`);
  }
  const currencyLine = node("p", `획득 보상: ${rewardParts.join(" · ")}`);
  currencyLine.className = "reward-line reward-currency";

  const close = node("button", "×");
  close.type = "button";
  close.className = "game-over-rewards-close";
  close.setAttribute("aria-label", "보상 내역 닫기");
  close.addEventListener("click", () => { container.hidden = true; });

  container.append(close, heading, rankLine, currencyLine);
  if (r.newly_unlocked.length > 0) {
    const unlockLine = node("p", `사도 해금 달성: ${r.newly_unlocked.join(", ")}`);
    unlockLine.className = "reward-line reward-unlock";
    container.append(unlockLine);
  }
}

export function gameOver(state: AppState, game: NonNullable<AppState["game"]>, back: () => void): HTMLElement {
  const screen = document.createElement("section");
  screen.className = "panel game-over";
  screen.innerHTML = `
    <h1>게임 종료</h1>
    <div class="game-over-table"><table>
      <thead><tr><th scope="col">순위</th><th scope="col">이름</th><th scope="col">점수</th><th scope="col" title="마작 대국 순위점(오카·우마 포함)">순위점</th><th scope="col">우마</th></tr></thead>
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
  if (getAccount()) {
    const rewards = node("div", "보상 정산 불러오는 중…");
    rewards.className = "game-over-rewards";
    rewards.setAttribute("aria-live", "polite");
    let rendered = false;
    const cached = getProgress();
    if (cached?.last_match_reward) {
      renderMatchRewards(rewards, cached, cached.last_match_reward);
      rendered = true;
    }
    void refreshProgress().then(fresh => {
      if (fresh?.last_match_reward) {
        renderMatchRewards(rewards, fresh, fresh.last_match_reward);
        rendered = true;
      } else if (!rendered) {
        rewards.textContent = "이번 대국의 계정 보상 내역이 없습니다.";
      }
    });
    screen.append(rewards);
  }
  const seed = node("p", "시드 ");
  seed.append(node("code", game.seedHex));
  const button = node("button", "로비로");
  button.type = "button";
  button.addEventListener("click", back);
  screen.append(seed, node("p", verificationNote(state)), button);
  return screen;
}
