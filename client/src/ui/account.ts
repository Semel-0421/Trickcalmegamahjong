import {
  changeNickname, fetchProviders, getAccount, logout, LOGIN_PATHS, needsNickname, PRIVACY_PATH, statsSummary,
  subscribeAccount, type Account, type Providers,
} from "../account";
import { getProgress, refreshProgress, setProgress, subscribeProgress, type FullProgress } from "../progression";
import { openMissionsDialog, openShopDialog, openUnlockDialog } from "./progressionDialogs";
import { validNickname } from "../nickname";

let promptedFirstLogin = false;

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

function accountDialog(account: Account): HTMLDialogElement {
  const dialog = dialogShell("내 계정");
  dialog.innerHTML = `
    <h2>내 계정</h2>
    <p class="account-dialog-name"></p>
    <p class="account-dialog-stats"></p>
    <div class="apostle-dialog-actions">
      <button type="button" data-account-rename>닉네임 변경</button>
      <button type="button" data-account-logout>로그아웃</button>
      <button type="button" data-account-close>닫기</button>
    </div>
    <p class="form-help" role="status"></p>
    <p><a href="${PRIVACY_PATH}" target="_blank" rel="noopener" class="account-link">개인정보 처리 안내</a></p>`;
  dialog.querySelector(".account-dialog-name")!.textContent = account.nickname;
  dialog.querySelector(".account-dialog-stats")!.textContent = statsSummary(account.stats) ?? "아직 기록된 대국이 없습니다.";
  const help = dialog.querySelector(".form-help")!;
  dialog.querySelector("[data-account-close]")!.addEventListener("click", () => closeDialog(dialog));
  dialog.addEventListener("cancel", event => { event.preventDefault(); closeDialog(dialog); });
  dialog.querySelector("[data-account-rename]")!.addEventListener("click", () => {
    closeDialog(dialog);
    openDialog(nicknameDialog("닉네임 변경", getAccount()?.nickname ?? "", false));
  });
  dialog.querySelector("[data-account-logout]")!.addEventListener("click", async () => {
    if (await logout()) closeDialog(dialog);
    else help.textContent = "로그아웃하지 못했습니다. 잠시 뒤 다시 시도해 주세요.";
  });
  return dialog;
}

/**
 * Home-screen account strip. Logged out: provider login links (only for configured providers) beside the
 * unchanged guest start. Logged in: nickname, record summary and a menu. Always: the privacy notice link.
 */
export function accountPanel(): HTMLElement {
  const root = document.createElement("div");
  root.className = "home-account";
  let providers: Providers = { google: false, kakao: false };
  const render = (account: Account | null, progress: FullProgress | null = getProgress()) => {
    const nodes: HTMLElement[] = [];
    if (account) {
      const info = document.createElement("span");
      info.className = "account-summary";
      const rankPart = progress ? `[${progress.rank_name}]` : null;
      const currencyPart = progress ? `${progress.gold}G · 스티커 ${progress.stickers}` : null;
      info.textContent = [rankPart, account.nickname, statsSummary(account.stats), currencyPart].filter(Boolean).join(" · ");
      const mkBtn = (label: string, attr: string, onClick: () => void) => {
        const b = document.createElement("button");
        b.type = "button";
        b.className = "account-button";
        b.dataset[attr] = "";
        b.setAttribute("aria-haspopup", "dialog");
        b.textContent = label;
        b.addEventListener("click", onClick);
        return b;
      };
      const missionsBtn = mkBtn("임무", "missionsMenu", () => openMissionsDialog());
      const shopBtn = mkBtn("상점", "shopMenu", () => openShopDialog());
      const unlockBtn = mkBtn("해금", "unlockMenu", () => openUnlockDialog());
      const menu = mkBtn("계정", "accountMenu", () => {
        const latest = getAccount();
        if (latest) openDialog(accountDialog(latest));
      });
      nodes.push(info, missionsBtn, shopBtn, unlockBtn, menu);
    } else {
      for (const [key, label] of [["google", "Google로 로그인"], ["kakao", "카카오로 로그인"]] as const) {
        if (!providers[key]) continue;
        const link = document.createElement("a");
        link.className = `account-button account-login account-login-${key}`;
        link.href = LOGIN_PATHS[key];
        link.textContent = label;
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
