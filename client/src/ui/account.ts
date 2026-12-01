import {
  currentMe, currentProviders, loginUrl, NICKNAME_RULE_KO, onAccountChange, postLogout, postNickname, deleteAccount,
  setMe, statsSummary, validAccountNickname,
} from "../account";
import { showToast } from "../toast";

function el<K extends keyof HTMLElementTagNameMap>(
  tag: K, className = "", text = "", attrs: Record<string, string> = {},
): HTMLElementTagNameMap[K] {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text) node.textContent = text;
  for (const [key, value] of Object.entries(attrs)) node.setAttribute(key, value);
  return node;
}

function button(label: string, onClick: () => void, className = ""): HTMLButtonElement {
  const node = el("button", className, label, { type: "button" });
  node.addEventListener("click", onClick);
  return node;
}

function modal(label: string, dismissible: boolean): HTMLDialogElement {
  const dialog = el("dialog", "panel account-dialog", "", { "aria-label": label });
  dialog.addEventListener("cancel", event => {
    event.preventDefault();
    if (dismissible) closeModal(dialog);
  });
  return dialog;
}

function showModal(dialog: HTMLDialogElement): void {
  document.body.append(dialog);
  try {
    if (typeof dialog.showModal === "function") dialog.showModal();
    else dialog.setAttribute("open", "");
  } catch {
    dialog.setAttribute("open", "");
  }
}

function closeModal(dialog: HTMLDialogElement): void {
  try { dialog.close?.(); } catch { /* not open */ }
  dialog.remove();
}

/** Nickname dialog. `required` (first login) cannot be dismissed. Resolves once a name is saved. */
export function openNicknameDialog(required: boolean, initial = ""): HTMLDialogElement {
  const dialog = modal("닉네임 설정", !required);
  const form = el("form", "account-form", "", { method: "dialog" });
  const input = el("input", "", "", {
    id: "account-nickname", name: "account-nickname", placeholder: "1~12자", autocomplete: "nickname", maxlength: "24",
  });
  input.value = initial;
  const help = el("p", "form-help", NICKNAME_RULE_KO, { role: "status" });
  const ok = el("button", "", "확인", { type: "submit" });
  const row = el("div", "account-actions");
  row.append(ok);
  if (!required) row.append(button("취소", () => closeModal(dialog)));
  form.append(
    el("h2", "", required ? "닉네임을 정해 주세요" : "닉네임 변경"),
    el("label", "", "닉네임", { for: "account-nickname" }), input, help, row,
  );
  dialog.append(form);
  const sync = () => { ok.disabled = !validAccountNickname(input.value); };
  input.addEventListener("input", sync);
  sync();
  form.addEventListener("submit", async event => {
    event.preventDefault();
    const name = input.value.trim();
    if (!validAccountNickname(name)) return;
    ok.disabled = true;
    const saved = await postNickname(name);
    if (saved === null) {
      help.textContent = "저장하지 못했습니다. 닉네임 규칙을 확인하고 다시 시도해 주세요.";
      sync();
      return;
    }
    const me = currentMe();
    if (me) setMe({ ...me, nickname: saved });
    closeModal(dialog);
  });
  showModal(dialog);
  input.focus();
  return dialog;
}

/** 개인정보 처리 안내 (plain language). */
export function openPrivacy(): HTMLDialogElement {
  const dialog = modal("개인정보 처리 안내", true);
  const list = (items: string[]) => {
    const ul = el("ul", "account-list");
    for (const item of items) ul.append(el("li", "", item));
    return ul;
  };
  const body = el("div", "account-privacy");
  body.append(
    el("h2", "", "개인정보 처리 안내"),
    el("p", "", "로그인은 선택입니다. 로그인하지 않아도 모든 대국을 즐길 수 있습니다."),
    el("h3", "", "저장하는 것"),
    list([
      "로그인 종류 (Google 또는 카카오)",
      "알아볼 수 없게 바꾼 계정 번호",
      "닉네임",
      "가입일",
      "전적 (대국 수, 1등 횟수, 순위 합, 최근 대국 시각)",
      "로그인 유지용 정보 (해시로만 저장)",
    ]),
    el("h3", "", "저장하지 않는 것"),
    list(["실명", "이메일", "전화번호", "프로필 사진", "로그인 제공자의 토큰"]),
    el("h3", "", "삭제"),
    el("p", "", "설정 > 계정 삭제를 누르면 계정과 모든 기록이 즉시 지워집니다."),
    el("h3", "", "백업"),
    el("p", "", "서버 백업은 암호화되어 Cloudflare R2에 보관됩니다."),
  );
  const row = el("div", "account-actions");
  row.append(button("닫기", () => closeModal(dialog)));
  dialog.append(body, row);
  showModal(dialog);
  return dialog;
}

export function privacyLink(): HTMLButtonElement {
  return button("개인정보 처리 안내", () => openPrivacy(), "privacy-link");
}

/** Home-screen account area: login buttons for guests, profile and stats when logged in. */
export function accountPanel(): HTMLElement {
  const panel = el("section", "account-panel", "", { "aria-label": "계정" });
  let seen = false;
  const render = () => {
    const me = currentMe();
    if (!me) {
      const providers = currentProviders();
      const nodes: HTMLElement[] = [];
      if (providers.google) nodes.push(link("Google로 로그인", loginUrl("google"), "login-google"));
      if (providers.kakao) nodes.push(link("카카오로 로그인", loginUrl("kakao"), "login-kakao"));
      nodes.push(privacyLink());
      panel.replaceChildren(...nodes);
      return;
    }
    const logout = button("로그아웃", async () => {
      logout.disabled = true;
      if (await postLogout()) setMe(null);
      else {
        logout.disabled = false;
        showToast("로그아웃하지 못했습니다. 잠시 후 다시 시도해 주세요.");
      }
    });
    panel.replaceChildren(
      el("strong", "account-name", me.nickname ?? "닉네임 없음"),
      el("span", "account-stats", statsSummary(me.stats)),
      button("닉네임 변경", () => openNicknameDialog(false, me.nickname ?? "")),
      logout,
      privacyLink(),
    );
  };
  onAccountChange(render, () => {
    seen ||= panel.isConnected;
    return !seen || panel.isConnected;
  });
  render();
  return panel;
}

function link(label: string, href: string, className: string): HTMLAnchorElement {
  return el("a", `account-login ${className}`, label, { href });
}

/** Settings window section: privacy notice always, account deletion only when logged in. */
export function accountSettingsSection(onDone: () => void): HTMLElement {
  const section = el("section", "opt-section");
  section.append(el("h3", "", "계정"));
  section.append(button("개인정보 처리 안내", () => openPrivacy(), "opt-action"));
  if (!currentMe()) return section;
  const remove = button("계정 삭제", () => {
    remove.hidden = true;
    confirm.hidden = false;
    no.focus();
  }, "opt-action opt-danger");
  const confirm = el("div", "opt-confirm", "", { role: "group", "aria-label": "계정 삭제 확인" });
  confirm.hidden = true;
  const no = button("취소", () => {
    confirm.hidden = true;
    remove.hidden = false;
    remove.focus();
  }, "opt-action");
  const yes = button("삭제하기", async () => {
    yes.disabled = no.disabled = true;
    if (await deleteAccount()) {
      setMe(null);
      showToast("계정과 모든 기록을 삭제했습니다.");
      onDone();
      return;
    }
    yes.disabled = no.disabled = false;
    showToast("계정을 삭제하지 못했습니다. 잠시 후 다시 시도해 주세요.");
  }, "opt-action opt-danger");
  confirm.append(
    el("p", "", "계정과 전적을 모두 삭제합니다. 이 작업은 되돌릴 수 없습니다. 정말 삭제할까요?"), yes, no,
  );
  section.append(remove, confirm);
  return section;
}
