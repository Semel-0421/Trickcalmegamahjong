import {
  changeNickname, fetchProviders, getAccount, lastProvider, logout, LOGIN_PATHS, needsNickname, PRIVACY_PATH, rememberProvider, statsSummary,
  subscribeAccount, type Account, type Providers,
} from "../account";
import {
  DEFAULT_RANK_RULES, getProgress, refreshProgress, resolveCosmetics, setProgress, subscribeProgress,
  type FullProgress,
} from "../progression";
import { openAchievementsDialog, openMissionsDialog, openShopDialog, openUnlockDialog } from "./progressionDialogs";
import { validNickname } from "../nickname";
import { openProfileScreen } from "./profile/profileScreen";

let promptedFirstLogin = false;

function esc(value: string): string {
  return value.replace(/[&<>"']/g, ch => (
    ch === "&" ? "&amp;" : ch === "<" ? "&lt;" : ch === ">" ? "&gt;" : ch === '"' ? "&quot;" : "&#39;"
  ));
}

function fmtDeltas(deltas: [number, number, number, number]): string {
  return `${deltas.map(d => (d > 0 ? `+${d}` : `${d}`)).join(" / ")}pt`;
}

export function formatHudRank(progress: FullProgress): string {
  return progress.next_promo_points !== null
    ? `[${progress.rank_name} ${progress.rank_points}/${progress.next_promo_points}pt]`
    : `[${progress.rank_name} ${progress.rank_points}pt]`;
}

function renderRankBoxHtml(progress: FullProgress): string {
  const promo = progress.next_promo_points;
  const remain = promo !== null ? Math.max(0, promo - progress.rank_points) : 0;
  const pointsLabel = promo !== null
    ? `${progress.rank_points} / ${promo} pt (승급까지 ${remain}pt)`
    : `${progress.rank_points} pt (최고 등급)`;
  const pct = promo !== null && promo > 0
    ? Math.max(0, Math.min(100, Math.round((progress.rank_points / promo) * 100)))
    : 100;
  const rules = progress.rank_rules ?? DEFAULT_RANK_RULES;
  const stageRows = rules.stages
    .map(stage => {
      const range = stage.promo_points !== null
        ? `${stage.start_points}→${stage.promo_points}`
        : `${stage.start_points}~`;
      const ruleNote = stage.bot_allowed
        ? "봇 인정 · 감점 없음"
        : stage.demote_allowed
          ? "4인 대국 · 강등 있음"
          : "4인 대국";
      return `<tr><td>${esc(stage.name)}(${range})</td><td>${stage.promo_points !== null ? `${stage.promo_points}pt 승급` : "최고 등급"}</td><td>${ruleNote}</td></tr>`;
    })
    .join("");
  const overrides = rules.stages.filter(stage => stage.deltas_tonpu || stage.deltas_hanchan);
  const deltaRows = overrides.map(stage =>
    `<li>${esc(stage.name)} · 동풍전 ${fmtDeltas(stage.deltas_tonpu ?? rules.deltas_tonpu)} · 반장전 ${fmtDeltas(stage.deltas_hanchan ?? rules.deltas_hanchan)}</li>`
  ).join("");
  return `
    <div class="account-rank-header"><span class="account-rank-badge">${esc(progress.rank_name)}</span> · <span class="account-rank-points">${pointsLabel}</span></div>
    <div class="rank-progress-bar" role="progressbar" aria-valuemin="0" aria-valuemax="${promo ?? progress.rank_points}" aria-valuenow="${progress.rank_points}">
      <div class="rank-progress-fill" style="width: ${pct}%"></div>
    </div>
    <details class="rank-rules-details">
      <summary>등급 포인트 및 보상 기준 보기</summary>
      <table class="rank-stage-table">
        <thead><tr><th scope="col">단계(시작→승급)</th><th scope="col">기준</th><th scope="col">적용 조건</th></tr></thead>
        <tbody>${stageRows}</tbody>
      </table>
      <p class="rank-rules-note"><strong>${overrides.length ? "사제 이상 순위 변동" : "순위 변동"}</strong> 동풍전 ${fmtDeltas(rules.deltas_tonpu)} · 반장전 ${fmtDeltas(rules.deltas_hanchan)}</p>
      ${deltaRows ? `<ul class="rank-rules-note">${deltaRows}</ul>` : ""}
      <p class="rank-rules-note"><strong>변동·강등 규칙:</strong> 사도는 봇 대국 인정 및 3·4위 감점 없음(0pt) · 이품사도 이상은 4인 사람 대국에서만 포인트 변동, 0pt 미만 시 이전 단계 시작점으로 강등.</p>
    </details>`;
}

function dialogShell(label: string): HTMLDialogElement {
  const dialog = document.createElement("dialog");
  dialog.className = "panel account-dialog";
  dialog.setAttribute("aria-label", label);
  return dialog;
}
function openDialog(dialog: HTMLDialogElement): void {
  document.body.append(dialog);
  if (dialog.showModal) dialog.showModal();
  else dialog.setAttribute("open", "");
}
function closeDialog(dialog: HTMLDialogElement): void {
  try { dialog.close?.(); } catch { /* not open */ }
  dialog.remove();
}

/** Nickname form shared by the first-login prompt and 닉네임 변경. */
function nicknameDialog(title: string, initial: string, skippable: boolean): HTMLDialogElement {
  const dialog = dialogShell(title);
  dialog.innerHTML = `
    <form method="dialog">
      <h2></h2>
      <label for="account-nickname">닉네임</label>
      <input id="account-nickname" name="account-nickname" placeholder="1~12자" autocomplete="nickname" maxlength="24">
      <p class="form-help" role="status"></p>
      <div class="apostle-dialog-actions">
        <button type="submit" data-account-save>확인</button>
        <button type="button" data-account-cancel>${skippable ? "나중에" : "취소"}</button>
      </div>
    </form>`;
  dialog.querySelector("h2")!.textContent = title;
  const input = dialog.querySelector<HTMLInputElement>("input")!;
  const save = dialog.querySelector<HTMLButtonElement>("[data-account-save]")!;
  const help = dialog.querySelector(".form-help")!;
  input.value = initial;
  const sync = () => {
    const ok = validNickname(input.value);
    save.disabled = !ok;
    help.textContent = ok ? "" : "1~12자로 입력해 주세요.";
  };
  input.addEventListener("input", sync);
  sync();
  dialog.querySelector("[data-account-cancel]")!.addEventListener("click", () => closeDialog(dialog));
  dialog.addEventListener("cancel", event => { event.preventDefault(); closeDialog(dialog); });
  dialog.querySelector("form")!.addEventListener("submit", async event => {
    event.preventDefault();
    if (save.disabled) return;
    save.disabled = true;
    if (await changeNickname(input.value)) closeDialog(dialog);
    else {
      help.textContent = "닉네임을 바꾸지 못했습니다. 다른 이름을 써 보세요.";
      save.disabled = false;
    }
  });
  return dialog;
}

export function accountDialog(account: Account): HTMLDialogElement {
  const dialog = dialogShell("내 계정");
  dialog.innerHTML = `
    <h2>내 계정</h2>
    <p class="account-dialog-name"></p>
    <p class="account-dialog-stats"></p>
    <div class="account-rank-box" hidden></div>
    <div class="apostle-dialog-actions">
      <button type="button" data-account-rename>닉네임 변경</button>
      <button type="button" data-account-logout>로그아웃</button>
      <button type="button" data-account-close>닫기</button>
    </div>
    <p class="form-help" role="status"></p>
    <p><a href="${PRIVACY_PATH}" target="_blank" rel="noopener" class="account-link">개인정보 처리 안내</a></p>`;
  dialog.querySelector(".account-dialog-name")!.textContent = account.nickname;
  dialog.querySelector(".account-dialog-stats")!.textContent = statsSummary(account.stats) ?? "아직 기록된 대국이 없습니다.";
  const rankBox = dialog.querySelector<HTMLElement>(".account-rank-box")!;
  const syncRank = (prog: FullProgress | null) => {
    if (!prog) {
      rankBox.hidden = true;
      rankBox.replaceChildren();
      return;
    }
    const wasOpen = rankBox.querySelector<HTMLDetailsElement>(".rank-rules-details")?.open ?? false;
    rankBox.hidden = false;
    rankBox.innerHTML = renderRankBoxHtml(prog);
    if (wasOpen) rankBox.querySelector<HTMLDetailsElement>(".rank-rules-details")!.open = true;
  };
  syncRank(getProgress());
  const unsub = subscribeProgress(prog => {
    if (!dialog.isConnected) { unsub(); return; }
    syncRank(prog);
  });
  const close = () => { unsub(); closeDialog(dialog); };
  const help = dialog.querySelector(".form-help")!;
  dialog.querySelector("[data-account-close]")!.addEventListener("click", close);
  dialog.addEventListener("cancel", event => { event.preventDefault(); close(); });
  dialog.querySelector("[data-account-rename]")!.addEventListener("click", () => {
    close();
    openDialog(nicknameDialog("닉네임 변경", getAccount()?.nickname ?? "", false));
  });
  dialog.querySelector("[data-account-logout]")!.addEventListener("click", async () => {
    if (await logout()) close();
    else help.textContent = "로그아웃하지 못했습니다. 잠시 뒤 다시 시도해 주세요.";
  });
  return dialog;
}

/**
 * Home-screen account strip. Logged out: provider login links (only for configured providers) beside the
 * unchanged guest start. Logged in: nickname, record summary and a menu. Always: the privacy notice link.
 */
export function accountPanel(lobbyTools?: HTMLElement): HTMLElement {
  const root = document.createElement("div");
  root.className = "home-account";
  const progression = document.createElement("span");
  progression.className = "home-tools-account";
  lobbyTools?.append(progression);
  const iconPaths = {
    profileMenu: "M12 11a4 4 0 1 0 0-8 4 4 0 0 0 0 8m-8 10c0-4 3.5-6 8-6s8 2 8 6",
    missionsMenu: "M9 5H5v16h14V5h-4m-6 0V3h6v4H9Zm-1 9 2 2 5-5",
    achievementsMenu: "M8 4h8v6a4 4 0 0 1-8 0zm0 2H4v2a4 4 0 0 0 4 4m8-6h4v2a4 4 0 0 1-4 4m-4 2v5m-4 1h8",
    shopMenu: "M5 10v10h14V10M3 10l2-5h14l2 5c-1 3-4 3-5 0-1 3-4 3-5 0-1 3-4 3-5 0H3m7 10v-5h4v5",
    unlockMenu: "M5 11h14v10H5zm3 0V7a4 4 0 0 1 8 0m-4 8v2",
  } as const;
  let providers: Providers = { google: false, kakao: false };
  const render = (account: Account | null, progress: FullProgress | null = getProgress()) => {
    const nodes: HTMLElement[] = [];
    progression.replaceChildren();
    const mkBtn = (label: string, attr: string, onClick: () => void) => {
      const b = document.createElement("button");
      b.type = "button";
      b.className = "account-button";
      b.dataset[attr] = "";
      b.setAttribute("aria-haspopup", "dialog");
      if (lobbyTools && Object.hasOwn(iconPaths, attr)) {
        b.title = label;
        b.setAttribute("aria-label", label);
        b.innerHTML = `<svg viewBox="0 0 24 24" aria-hidden="true"><path d="${iconPaths[attr as keyof typeof iconPaths]}"/></svg>`;
      } else {
        b.textContent = label;
      }
      b.addEventListener("click", onClick);
      return b;
    };
    const profileBtn = mkBtn("프로필", "profileMenu", () => openProfileScreen());
    if (account) {
      const info = document.createElement("span");
      info.className = "account-summary";
      const rankPart = progress ? formatHudRank(progress) : null;
      const equippedTitle = progress ? resolveCosmetics(progress).title : null;
      const titlePart = equippedTitle ? `«${equippedTitle}»` : null;
      const currencyPart = progress ? `${progress.gold}G · 스티커 ${progress.stickers}` : null;
      const summaryText = [rankPart, titlePart, account.nickname, statsSummary(account.stats), currencyPart].filter(Boolean).join(" · ");
      info.textContent = summaryText;
      info.title = summaryText;
      const missionsBtn = mkBtn("임무", "missionsMenu", () => openMissionsDialog());
      const achievementsBtn = mkBtn("업적", "achievementsMenu", () => openAchievementsDialog());
      const claimableAchievements = progress?.achievements?.filter(a => a.unlocked && !a.claimed).length ?? 0;
      if (claimableAchievements > 0) {
        const badge = document.createElement("span");
        badge.className = "account-badge";
        badge.textContent = String(claimableAchievements);
        badge.setAttribute("aria-label", `수령 가능한 업적 ${claimableAchievements}개`);
        if (lobbyTools) achievementsBtn.setAttribute("aria-label", `업적, 수령 가능 ${claimableAchievements}개`);
        achievementsBtn.append(badge);
      }
      const shopBtn = mkBtn("상점", "shopMenu", () => openShopDialog());
      const unlockBtn = mkBtn("해금", "unlockMenu", () => openUnlockDialog());
      const menu = mkBtn("계정", "accountMenu", () => {
        const latest = getAccount();
        if (latest) openDialog(accountDialog(latest));
      });
      if (lobbyTools) {
        progression.append(profileBtn, shopBtn, missionsBtn, achievementsBtn, unlockBtn);
        nodes.push(info, menu);
      } else {
        nodes.push(info, profileBtn, missionsBtn, achievementsBtn, shopBtn, unlockBtn, menu);
      }
    } else {
      if (lobbyTools) progression.append(profileBtn);
      else nodes.push(profileBtn);
      const entries = [["google", "Google로 로그인"], ["kakao", "카카오로 로그인"]] as const;
      const last = lastProvider();
      const ordered = [...entries].sort((a, b) => Number(b[0] === last) - Number(a[0] === last));
      for (const [key, label] of ordered) {
        if (!providers[key]) continue;
        const link = document.createElement("a");
        link.className = `account-button account-login account-login-${key}`;
        link.href = LOGIN_PATHS[key];
        link.textContent = label;
        link.addEventListener("click", () => rememberProvider(key));
        nodes.push(link);
      }
    }
    const privacy = document.createElement("a");
    privacy.className = "account-link";
    privacy.href = PRIVACY_PATH;
    privacy.target = "_blank";
    privacy.rel = "noopener";
    privacy.dataset.privacyLink = "";
    privacy.textContent = "개인정보 처리 안내";
    nodes.push(privacy);
    root.replaceChildren(...nodes);
  };
  const maybePrompt = (account: Account | null) => {
    if (!needsNickname(account) || promptedFirstLogin) return;
    promptedFirstLogin = true;
    openDialog(nicknameDialog("닉네임을 정해 주세요", "", true));
  };
  render(getAccount(), getProgress());
  maybePrompt(getAccount());
  if (getAccount()) void refreshProgress();
  let seen = false;
  const unsubscribe = subscribeAccount(account => {
    seen ||= root.isConnected;
    if (seen && !root.isConnected) { unsubscribe(); unsubProg(); return; }
    if (account) void refreshProgress();
    else setProgress(null);
    render(account, getProgress());
    maybePrompt(account);
  });
  const unsubProg = subscribeProgress(progress => {
    seen ||= root.isConnected;
    if (seen && !root.isConnected) { unsubscribe(); unsubProg(); return; }
    render(getAccount(), progress);
  });
  void fetchProviders().then(found => { providers = found; render(getAccount(), getProgress()); });
  return root;
}

/** Test hook: the first-login prompt shows once per page load. */
export function resetFirstLoginPrompt(): void {
  promptedFirstLogin = false;
}
