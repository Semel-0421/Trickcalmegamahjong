/** Outside-match dialogs (Plan 25): Daily Missions, Shop (tile back / table mat / title), and Apostle Unlocks. */

import {
  buyShopItem, claimAchievements, claimMissions, equipCosmetic, getProgress, getShopItems, refreshProgress,
  unlockApostleWithStickers, type AchievementState, type CosmeticSlot, type FullProgress, type ShopItem,
} from "../progression";

function esc(value: string): string {
  return value.replace(/[&<>"']/g, ch => (
    ch === "&" ? "&amp;" : ch === "<" ? "&lt;" : ch === ">" ? "&gt;" : ch === '"' ? "&quot;" : "&#39;"
  ));
}

function openShell(label: string): HTMLDialogElement {
  const dialog = document.createElement("dialog");
  dialog.className = "panel progression-dialog";
  dialog.setAttribute("aria-label", label);
  document.body.append(dialog);
  if (dialog.showModal) dialog.showModal();
  else dialog.setAttribute("open", "");
  dialog.addEventListener("cancel", event => { event.preventDefault(); closeDialog(dialog); });
  return dialog;
}

function closeDialog(dialog: HTMLDialogElement): void {
  try { dialog.close?.(); } catch { /* not open */ }
  dialog.remove();
}

/** Original simple SVG icons (gold coin & smiling crepe sticker) — never ripped assets. */
export const GOLD_ICON = `<svg class="currency-ico" viewBox="0 0 20 20" aria-hidden="true"><circle cx="10" cy="10" r="8.5" fill="#f0bd43" stroke="#996814" stroke-width="1.5"/><circle cx="10" cy="10" r="5.5" fill="none" stroke="#fff2b3" stroke-width="1"/><text x="10" y="13.5" text-anchor="middle" font-size="9" font-weight="700" fill="#704606">G</text></svg>`;
export const STICKER_ICON = `<svg class="currency-ico" viewBox="0 0 20 20" aria-hidden="true"><circle cx="10" cy="10" r="8.5" fill="#f7a8be" stroke="#a64362" stroke-width="1.5"/><circle cx="7.5" cy="8.5" r="1.1" fill="#5a2033"/><circle cx="12.5" cy="8.5" r="1.1" fill="#5a2033"/><path d="M7 12.2q3 2.3 6 0" fill="none" stroke="#5a2033" stroke-width="1.4" stroke-linecap="round"/></svg>`;

export function openMissionsDialog(): HTMLDialogElement {
  const dialog = openShell("일일 임무");
  const render = (prog: FullProgress | null, notice = "") => {
    if (!prog) {
      dialog.innerHTML = `<h2>일일 임무</h2><p>로그인 후 이용할 수 있습니다.</p><div class="apostle-dialog-actions"><button type="button" data-close>닫기</button></div>`;
      dialog.querySelector("[data-close]")!.addEventListener("click", () => closeDialog(dialog));
      return;
    }
    const canClaim =
      prog.daily_missions.some(m => m.count >= m.target && !m.claimed) ||
      (prog.daily_missions.every(m => m.count >= m.target) && !prog.daily_bonus_claimed);
    const rows = prog.daily_missions
      .map(m => {
        const done = m.count >= m.target;
        const badge = m.claimed ? "수령 완료" : done ? "달성" : `${m.count} / ${m.target}`;
        return `<li class="mission-row${done ? " is-done" : ""}"><span>${m.label} <small class="mission-reward">+30 골드</small></span><strong>${badge}</strong></li>`;
      })
      .join("");
    dialog.innerHTML = `
      <h2>일일 임무 <small>(${prog.day_kst})</small></h2>
      <p class="progression-balances">${GOLD_ICON} ${prog.gold} 골드 · ${STICKER_ICON} ${prog.stickers} 스티커 · 봇 보상 ${prog.bot_games_rewarded_today}/${prog.bot_daily_game_cap}판</p>
      <ul class="mission-list">${rows}</ul>
      <p class="mission-bonus">3종 모두 달성 시: ${STICKER_ICON} 크레페 칭찬스티커 1장 + 100 골드 (${prog.daily_bonus_claimed ? "수령 완료" : "대기"})</p>
      <p class="mission-bonus mission-first-win">오늘 첫 1위 보너스: ${STICKER_ICON} 크레페 칭찬스티커 1장 (${prog.first_win_sticker_claimed ? "달성 완료" : "대기 — 대국 1위 시 자동 지급"})</p>
      <p class="form-help" role="status">${notice}</p>
      <div class="apostle-dialog-actions">
        <button type="button" data-claim ${canClaim ? "" : "disabled"}>보상 수령</button>
        <button type="button" data-close>닫기</button>
      </div>`;
    dialog.querySelector("[data-close]")!.addEventListener("click", () => closeDialog(dialog));
    dialog.querySelector("[data-claim]")!.addEventListener("click", async () => {
      const res = await claimMissions();
      const msg = res && (res.gold_gained > 0 || res.stickers_gained > 0)
        ? `보상 수령 완료: +${res.gold_gained} 골드${res.stickers_gained ? `, +${res.stickers_gained} 스티커` : ""}`
        : "수령할 보상이 없습니다.";
      render(getProgress(), msg);
    });
  };
  render(getProgress());
  void refreshProgress().then(p => { if (dialog.isConnected) render(p); });
  return dialog;
}

const SLOT_LABELS: Record<CosmeticSlot, string> = {
  tile_back: "패 뒷면",
  table_mat: "테이블보",
  title: "칭호",
};

export function openShopDialog(): HTMLDialogElement {
  const dialog = openShell("꾸미기 상점");
  let activeSlot: CosmeticSlot = "tile_back";

  const render = (prog: FullProgress | null, items: ShopItem[], notice = "") => {
    const filtered = items.filter(i => i.slot === activeSlot);
    const tabs = (Object.keys(SLOT_LABELS) as CosmeticSlot[])
      .map(s => `<button type="button" class="shop-tab${s === activeSlot ? " is-active" : ""}" data-slot="${s}">${SLOT_LABELS[s]}</button>`)
      .join("");
    const cards = filtered
      .map(item => {
        const swatch = item.slot === "title"
          ? `<span class="shop-title-preview">${item.value}</span>`
          : `<span class="shop-swatch" style="background:${item.value}"></span>`;
        const price = item.currency === "gold" ? `${GOLD_ICON} ${item.price}` : `${STICKER_ICON} ${item.price}`;
        const btn = item.owned
          ? `<button type="button" data-equip="${item.id}" data-unequip="${item.equipped ? "1" : "0"}">${item.equipped ? "장착 해제" : "장착"}</button>`
          : `<button type="button" data-buy="${item.id}">${price} 구매</button>`;
        return `<li class="shop-row">${swatch}<span class="shop-name">${item.name}</span>${btn}</li>`;
      })
      .join("");

    dialog.innerHTML = `
      <h2>꾸미기 상점</h2>
      <p class="progression-balances">${prog ? `${GOLD_ICON} ${prog.gold} 골드 · ${STICKER_ICON} ${prog.stickers} 스티커` : "로그인 후 구매할 수 있습니다."}</p>
      <div class="shop-tabs" role="tablist">${tabs}</div>
      <ul class="shop-list">${cards || "<li>품목이 없습니다.</li>"}</ul>
      <p class="form-help" role="status">${notice}</p>
      <div class="apostle-dialog-actions"><button type="button" data-close>닫기</button></div>`;

    dialog.querySelector("[data-close]")!.addEventListener("click", () => closeDialog(dialog));
    dialog.querySelectorAll<HTMLButtonElement>("[data-slot]").forEach(btn => {
      btn.addEventListener("click", () => {
        activeSlot = btn.dataset.slot as CosmeticSlot;
        render(getProgress(), getShopItems());
      });
    });
    dialog.querySelectorAll<HTMLButtonElement>("[data-buy]").forEach(btn => {
      btn.addEventListener("click", async () => {
        const id = btn.dataset.buy!;
        const r = await buyShopItem(id);
        const msg = r.ok ? "구매 완료!" : r.status === 402 ? "재화가 부족합니다." : "구매하지 못했습니다.";
        render(getProgress(), getShopItems(), msg);
      });
    });
    dialog.querySelectorAll<HTMLButtonElement>("[data-equip]").forEach(btn => {
      btn.addEventListener("click", async () => {
        const id = btn.dataset.equip!;
        const unequip = btn.dataset.unequip === "1";
        const ok = await equipCosmetic(activeSlot, unequip ? null : id);
        render(getProgress(), getShopItems(), ok ? (unequip ? "기본값으로 되돌렸습니다." : "장착 완료!") : "장착에 실패했습니다.");
      });
    });
  };

  render(getProgress(), getShopItems());
  void refreshProgress().then(p => { if (dialog.isConnected) render(p, getShopItems()); });
  return dialog;
}

export function openUnlockDialog(): HTMLDialogElement {
  const dialog = openShell("사도 해금");
  let filterText = "";

  const render = (prog: FullProgress | null, notice = "") => {
    if (!prog) {
      dialog.innerHTML = `<h2>사도 해금</h2><p>로그인 후 이용할 수 있습니다.</p><div class="apostle-dialog-actions"><button type="button" data-close>닫기</button></div>`;
      dialog.querySelector("[data-close]")!.addEventListener("click", () => closeDialog(dialog));
      return;
    }
    const q = filterText.trim();
    const list = prog.quests
      .filter(x => !q || x.apostle.includes(q) || x.description.includes(q))
      .sort((a, b) => Number(a.unlocked) - Number(b.unlocked) || b.count / b.target - a.count / a.target);
    const rows = list
      .slice(0, 40)
      .map(item => {
        const action = item.unlocked
          ? `<span class="unlock-done">해금됨</span>`
          : `<button type="button" data-unlock="${item.apostle}">${STICKER_ICON} ${item.sticker_price}장 해금</button>`;
        return `<li class="unlock-row">
          <div class="unlock-meta"><strong>${item.apostle}</strong> <small>${item.difficulty} · ${item.count}/${item.target}</small><div class="unlock-desc">${item.description}</div></div>
          ${action}
        </li>`;
      })
      .join("");

    dialog.innerHTML = `
      <h2>사도 해금 (${prog.unlocked_apostles.length}/${prog.quests.length})</h2>
      <p class="progression-balances">${STICKER_ICON} 보유 스티커: ${prog.stickers}장</p>
      <input type="search" class="unlock-search" placeholder="사도 이름 또는 퀘스트 검색" value="${filterText}">
      <ul class="unlock-list">${rows}</ul>
      <p class="form-help" role="status">${notice}</p>
      <div class="apostle-dialog-actions"><button type="button" data-close>닫기</button></div>`;

    dialog.querySelector("[data-close]")!.addEventListener("click", () => closeDialog(dialog));
    const search = dialog.querySelector<HTMLInputElement>(".unlock-search")!;
    search.addEventListener("input", () => {
      filterText = search.value;
      render(getProgress());
    });
    dialog.querySelectorAll<HTMLButtonElement>("[data-unlock]").forEach(btn => {
      btn.addEventListener("click", async () => {
        const apostle = btn.dataset.unlock!;
        const r = await unlockApostleWithStickers(apostle);
        const msg = r.ok ? `${apostle} 해금 완료! (플레이스홀더 초상으로 바로 선택 가능)` : r.status === 402 ? "스티커가 부족합니다." : "해금하지 못했습니다.";
        render(getProgress(), msg);
      });
    });
  };

  render(getProgress());
  void refreshProgress().then(p => { if (dialog.isConnected) render(p); });
  return dialog;
}

function achievementSortRank(a: AchievementState): number {
  if (a.unlocked && !a.claimed) return 0;
  if (!a.unlocked) return 1;
  return 2;
}

/**
 * Renders the achievement list into `host` and keeps it fresh. Shared by the 업적 dialog and the profile
 * screen's 업적 tab. `onClose` adds a 닫기 button (the dialog); the tab has its own back button instead.
 */
export function mountAchievements(host: HTMLElement, onClose?: () => void): void {
  const render = (prog: FullProgress | null, notice = "") => {
    if (!prog) {
      host.innerHTML = `<h2>업적</h2><p>로그인 후 이용할 수 있습니다.</p>${onClose ? '<div class="apostle-dialog-actions"><button type="button" data-close>닫기</button></div>' : ""}`;
      host.querySelector("[data-close]")?.addEventListener("click", () => onClose?.());
      return;
    }
    const list = [...(prog.achievements ?? [])].sort((a, b) => achievementSortRank(a) - achievementSortRank(b));
    const unlockedCount = list.filter(a => a.unlocked).length;
    const claimableCount = list.filter(a => a.unlocked && !a.claimed).length;

    const rows = list
      .map(a => {
        const clamped = Math.max(0, Math.min(a.count, a.target));
        const pct = a.target > 0 ? Math.max(0, Math.min(100, Math.round((clamped / a.target) * 100))) : (a.unlocked ? 100 : 0);
        const stateCls = a.claimed ? " is-claimed" : a.unlocked ? " is-claimable is-done" : "";
        const statusLabel = a.claimed ? "수령 완료" : a.unlocked ? "수령 가능" : `${clamped} / ${a.target}`;
        const rewardParts = [
          a.reward_gold > 0 ? `${GOLD_ICON} ${a.reward_gold}` : "",
          a.reward_stickers > 0 ? `${STICKER_ICON} ${a.reward_stickers}` : "",
        ].filter(Boolean).join(" · ");
        return `<li class="achievement-row${stateCls}" data-ach-id="${esc(a.id)}">
          <div class="achievement-main">
            <div class="achievement-title">
              <strong class="achievement-name">${esc(a.name)}</strong>
              <span class="achievement-meme">${esc(a.meme)}</span>
            </div>
            <div class="achievement-desc">${esc(a.description)}</div>
            <div class="achievement-bar" role="progressbar" aria-valuemin="0" aria-valuemax="${a.target}" aria-valuenow="${clamped}">
              <div class="achievement-bar-fill" style="width:${pct}%"></div>
            </div>
          </div>
          <div class="achievement-side">
            ${rewardParts ? `<span class="achievement-rewards">${rewardParts}</span>` : ""}
            <strong class="achievement-status">${statusLabel}</strong>
          </div>
        </li>`;
      })
      .join("");

    host.innerHTML = `
      <h2>업적 (${unlockedCount}/${list.length})</h2>
      <p class="progression-balances">${GOLD_ICON} ${prog.gold} 골드 · ${STICKER_ICON} ${prog.stickers} 스티커</p>
      <ul class="achievement-list">${rows || '<li class="achievement-empty">표시할 업적이 없습니다.</li>'}</ul>
      <p class="form-help" role="status">${esc(notice)}</p>
      <div class="apostle-dialog-actions">
        <button type="button" data-claim-achievements ${claimableCount > 0 ? "" : "disabled"}>${claimableCount > 0 ? `보상 수령 (${claimableCount})` : "보상 수령"}</button>
        ${onClose ? '<button type="button" data-close>닫기</button>' : ""}
      </div>`;

    host.querySelector("[data-close]")?.addEventListener("click", () => onClose?.());
    host.querySelector("[data-claim-achievements]")!.addEventListener("click", async () => {
      const res = await claimAchievements();
      const msg = res && res.claimed_count > 0
        ? `업적 ${res.claimed_count}종 보상 수령 완료: +${res.gold_gained} 골드${res.stickers_gained ? `, +${res.stickers_gained} 스티커` : ""}`
        : "수령할 업적 보상이 없습니다.";
      render(getProgress(), msg);
    });
  };

  render(getProgress());
  void refreshProgress().then(p => { if (host.isConnected) render(p); });
}

export function openAchievementsDialog(): HTMLDialogElement {
  const dialog = openShell("업적");
  mountAchievements(dialog, () => closeDialog(dialog));
  return dialog;
}
