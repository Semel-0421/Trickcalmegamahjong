import { fullscreenSupported, isFullscreen, toggleFullscreen } from "../fullscreen";
import { FULL_FAN_NOTICE } from "../notice";
import {
  BOT_SPEED_LABELS, SFX_THEME_LABELS, clampPercent, liveOptions, liveQuick, lowSpecOn, reducedMotionOn, resetAllSettings, setLowSpecOption,
  subscribeSettings, updateOptions, updateQuick, type OptionSettings, type QuickSettings,
} from "./settings";
import type { SfxTheme } from "../scene/sfx";
import type { BotSpeed } from "../protocol/BotSpeed";
import { BGM_CREDIT_KO } from "../audio/bgm";
import { deleteAccount, getAccount, PRIVACY_PATH } from "../account";
import { fetchDownloadMeta, isPlayerAppWebView } from "../appEnv";
import { appDownloadMenuButton } from "./appDownload";

/**
 * In-game options window (설정): sound, play toggles, screen, reset.
 * It lives on <body> like the other popups, because the table DOM is rebuilt on every server update.
 */

const FOCUSABLE = "button:not([disabled]), input:not([disabled]), select:not([disabled]), summary, [href], [tabindex]:not([tabindex='-1'])";

const playToggles: Array<[keyof QuickSettings, string, string]> = [
  ["autoSort", "자동 패 정리", "손패를 종류와 숫자 순으로 정리합니다. 끄면 남은 패의 위치를 유지합니다."],
  ["autoWin", "자동 화료", "화료가 가능하면 확인 없이 론이나 쯔모를 합니다."],
  ["noCalls", "후로 없음", "치·퐁·깡 기회를 자동으로 넘깁니다. 론은 넘기지 않습니다."],
  ["autoDiscard", "쯔모 버림", "쯔모한 패를 자동으로 버립니다. 화료·리치·깡이 가능하면 멈춥니다."],
  ["oneTapDiscard", "한 번 눌러 버리기", "손패를 한 번만 눌러 버립니다. 끄면 한 번 골라 다시 눌러 버립니다."],
  ["riichiConfirm", "리치 확인", "리치할 패를 고르면 대기패와 후리텐 위험을 보여 주고 한 번 더 확인합니다."],
];

let open: { dialog: HTMLDialogElement; close(): void } | null = null;
let counter = 0;

/** A full-width on/off row. `role="switch"` button, so the whole row is one 44px-plus target. */
function switchRow(name: string, help: string, get: () => boolean, set: (on: boolean) => void) {
  const button = document.createElement("button");
  button.type = "button";
  button.className = "opt-switch";
  button.setAttribute("role", "switch");
  const text = document.createElement("span");
  text.className = "opt-text";
  const title = document.createElement("span");
  title.className = "opt-name";
  title.textContent = name;
  const note = document.createElement("small");
  note.className = "opt-help";
  note.textContent = help;
  text.append(title, note);
  const state = document.createElement("span");
  state.className = "opt-state";
  state.setAttribute("aria-hidden", "true");
  button.append(text, state);
  const sync = () => {
    const on = get();
    button.setAttribute("aria-checked", String(on));
    state.textContent = on ? "켜짐" : "꺼짐";
  };
  button.addEventListener("click", () => set(!get()));
  sync();
  return { node: button, sync };
}

function sliderRow(
  name: string, volume: () => number, muted: () => boolean,
  setVolume: (value: number) => void, setMuted: (on: boolean) => void,
) {
  const id = `opt-vol-${counter++}`;
  const row = document.createElement("div");
  row.className = "opt-row opt-slider";
  row.setAttribute("role", "group");
  row.setAttribute("aria-labelledby", id);
  const label = document.createElement("span");
  label.className = "opt-name";
  label.id = id;
  label.textContent = name;
  const range = document.createElement("input");
  range.type = "range";
  range.min = "0";
  range.max = "100";
  range.step = "1";
  range.className = "opt-range";
  range.setAttribute("aria-label", `${name} 볼륨`);
  const output = document.createElement("output");
  output.className = "opt-value";
  const mute = switchRow("음소거", "", muted, setMuted);
  mute.node.classList.add("opt-mute");
  range.addEventListener("input", () => setVolume(clampPercent(Number(range.value))));
  row.append(label, range, output, mute.node);
  const sync = () => {
    const value = volume();
    range.value = String(value);
    range.setAttribute("aria-valuetext", `${value}%`);
    output.textContent = `${value}%`;
    row.classList.toggle("is-muted", muted());
    mute.sync();
  };
  sync();
  return { node: row, sync };
}

function section(title: string, ...children: HTMLElement[]): HTMLElement {
  const node = document.createElement("section");
  node.className = "opt-section";
  const heading = document.createElement("h3");
  heading.textContent = title;
  node.append(heading, ...children);
  return node;
}

/** Open the options window. A second call while it is open just returns focus to it. */
export function openOptions(opener: Element | null = document.activeElement, lobbyBackground?: HTMLElement): HTMLDialogElement {
  if (open) {
    open.dialog.querySelector<HTMLElement>(FOCUSABLE)?.focus();
    return open.dialog;
  }
  const dialog = document.createElement("dialog");
  dialog.className = "options-dialog";
  dialog.setAttribute("role", "dialog");
  dialog.setAttribute("aria-modal", "true");
  dialog.setAttribute("aria-labelledby", "options-title");

  const frame = document.createElement("div");
  frame.className = "options-frame";
  const head = document.createElement("header");
  head.className = "options-head";
  const title = document.createElement("h2");
  title.id = "options-title";
  title.textContent = "설정";
  const close = document.createElement("button");
  close.type = "button";
  close.className = "options-close";
  close.textContent = "닫기";
  close.setAttribute("aria-label", "설정 닫기");
  head.append(title, close);

  const syncs: Array<() => void> = [];
  const track = <T extends { node: HTMLElement; sync: () => void }>(item: T): HTMLElement => {
    syncs.push(item.sync);
    return item.node;
  };
  const opt = (): OptionSettings => liveOptions();

  const sound = section("소리",
    track(sliderRow("배경음악", () => opt().bgmVolume, () => opt().bgmMuted,
      value => updateOptions({ bgmVolume: value }), on => updateOptions({ bgmMuted: on }))),
    track(sliderRow("효과음", () => opt().sfxVolume, () => opt().sfxMuted,
      value => updateOptions({ sfxVolume: value }), on => updateOptions({ sfxMuted: on }))));
  const bgmCredit = document.createElement("p");
  bgmCredit.className = "opt-help bgm-credit";
  bgmCredit.dataset.bgmCredit = "1";
  bgmCredit.textContent = BGM_CREDIT_KO;
  const themeRow = document.createElement("label");
  themeRow.className = "opt-row";
  const theme = document.createElement("select");
  theme.setAttribute("aria-label", "효과음 종류");
  for (const [value, label] of Object.entries(SFX_THEME_LABELS)) theme.add(new Option(label, value));
  theme.addEventListener("change", () => updateOptions({ sfxTheme: theme.value as SfxTheme }));
  syncs.push(() => { theme.value = opt().sfxTheme; });
  themeRow.append("효과음 종류", theme);
  sound.append(themeRow, bgmCredit);

  const play = section("플레이", ...playToggles.map(([key, name, help]) =>
    track(switchRow(name, help, () => liveQuick()[key], on => updateQuick({ [key]: on })))));
  const pace = document.createElement("label");
  pace.className = "opt-row";
  const speed = document.createElement("select");
  speed.setAttribute("aria-label", "봇 속도");
  for (const [value, label] of Object.entries(BOT_SPEED_LABELS)) speed.add(new Option(label, value));
  speed.addEventListener("change", () => updateOptions({ botSpeed: speed.value as BotSpeed }));
  syncs.push(() => { speed.value = opt().botSpeed ?? "normal"; });
  pace.append("새 대국의 봇 속도", speed);
  play.append(pace);

  const screen = section("화면",
    track(switchRow("저사양 모드", "그림자와 파티클을 끕니다. 처음 3초가 느리면 자동으로 켜집니다.",
      lowSpecOn, setLowSpecOption)),
    track(switchRow("움직임 줄이기", "연출과 화면 전환의 움직임을 줄입니다. 정하기 전에는 기기 설정을 따릅니다.",
      () => reducedMotionOn(opt()), on => updateOptions({ reducedMotion: on }))));

  const reset = document.createElement("button");
  reset.type = "button";
  reset.className = "opt-action";
  reset.textContent = "설정 초기화";
  const confirm = document.createElement("div");
  confirm.className = "opt-confirm";
  confirm.hidden = true;
  confirm.setAttribute("role", "group");
  confirm.setAttribute("aria-label", "설정 초기화 확인");
  const ask = document.createElement("p");
  ask.textContent = "모든 설정을 처음 상태로 되돌릴까요?";
  const yes = document.createElement("button");
  yes.type = "button";
  yes.className = "opt-action opt-danger";
  yes.textContent = "되돌리기";
  const no = document.createElement("button");
  no.type = "button";
  no.className = "opt-action";
  no.textContent = "취소";
  confirm.append(ask, yes, no);
  reset.addEventListener("click", () => {
    reset.hidden = true;
    confirm.hidden = false;
    no.focus();
  });
  no.addEventListener("click", () => {
    confirm.hidden = true;
    reset.hidden = false;
    reset.focus();
  });
  yes.addEventListener("click", () => {
    resetAllSettings();
    const background = lobbyBackground?.querySelector("select");
    if (background) {
      background.selectedIndex = 0;
      background.dispatchEvent(new Event("change"));
    }
    confirm.hidden = true;
    reset.hidden = false;
    reset.focus();
    status.textContent = "설정을 처음 상태로 되돌렸습니다.";
  });
  const status = document.createElement("p");
  status.className = "opt-status";
  status.setAttribute("role", "status");
  const notice = document.createElement("p");
  notice.textContent = FULL_FAN_NOTICE;
  const privacy = document.createElement("a");
  privacy.className = "opt-action opt-link";
  privacy.href = PRIVACY_PATH;
  privacy.target = "_blank";
  privacy.rel = "noopener";
  privacy.dataset.privacyLink = "";
  privacy.textContent = "개인정보 처리 안내";
  const fontCredit = document.createElement("p");
  fontCredit.className = "opt-help font-credit";
  fontCredit.append("글꼴: 주아(우아한형제들), 고운돋움(류양희) · SIL OFL 1.1 ");
  const fontLicense = document.createElement("a");
  fontLicense.href = "/licenses/fonts-OFL.txt";
  fontLicense.target = "_blank";
  fontLicense.rel = "noopener";
  fontLicense.textContent = "라이선스";
  fontCredit.append(fontLicense);
  const other = section("기타", reset, confirm, status, privacy, notice, fontCredit);
  if (!isPlayerAppWebView()) {
    void fetchDownloadMeta().then(meta => {
      if (!meta?.available || !dialog.isConnected) return;
      if (other.querySelector("[data-open-app-download]")) return;
      privacy.before(appDownloadMenuButton(meta));
    });
  }

  // 계정 삭제: only for a logged-in account. Asks first, then DELETE /me removes everything on the server.
  if (getAccount()) {
    const remove = document.createElement("button");
    remove.type = "button";
    remove.className = "opt-action opt-danger";
    remove.dataset.deleteAccount = "";
    remove.textContent = "계정 삭제";
    const sure = document.createElement("div");
    sure.className = "opt-confirm";
    sure.hidden = true;
    sure.setAttribute("role", "group");
    sure.setAttribute("aria-label", "계정 삭제 확인");
    const warn = document.createElement("p");
    warn.textContent = "계정과 전적이 모두 삭제되고 되돌릴 수 없습니다. 삭제할까요?";
    const doDelete = document.createElement("button");
    doDelete.type = "button";
    doDelete.className = "opt-action opt-danger";
    doDelete.dataset.confirmDeleteAccount = "";
    doDelete.textContent = "삭제하기";
    const keep = document.createElement("button");
    keep.type = "button";
    keep.className = "opt-action";
    keep.textContent = "취소";
    sure.append(warn, doDelete, keep);
    remove.addEventListener("click", () => { remove.hidden = true; sure.hidden = false; keep.focus(); });
    keep.addEventListener("click", () => { sure.hidden = true; remove.hidden = false; remove.focus(); });
    doDelete.addEventListener("click", async () => {
      doDelete.disabled = true;
      if (await deleteAccount()) {
        remove.remove();
        sure.remove();
        status.textContent = "계정을 삭제했습니다.";
      } else {
        doDelete.disabled = false;
        status.textContent = "계정을 삭제하지 못했습니다. 잠시 뒤 다시 시도해 주세요.";
      }
    });
    other.append(remove, sure);
  }

  const body = document.createElement("div");
  body.className = "options-body";
  let fullscreenCleanup: (() => void) | undefined;
  let fullscreen: HTMLButtonElement | undefined;
  if (lobbyBackground) {
    dialog.classList.add("lobby-options-dialog");
    fullscreen = document.createElement("button");
    fullscreen.type = "button";
    fullscreen.className = "opt-action";
    fullscreen.disabled = !fullscreenSupported(document);
    const fullscreenButton = fullscreen;
    const syncFullscreen = () => {
      const active = isFullscreen(document);
      fullscreenButton.textContent = active ? "창 모드" : "전체화면";
      fullscreenButton.setAttribute("aria-pressed", String(active));
    };
    syncFullscreen();
    fullscreen.addEventListener("click", async () => {
      await toggleFullscreen(document);
      syncFullscreen();
    });
    document.addEventListener("fullscreenchange", syncFullscreen);
    document.addEventListener("webkitfullscreenchange", syncFullscreen);
    fullscreenCleanup = () => {
      document.removeEventListener("fullscreenchange", syncFullscreen);
      document.removeEventListener("webkitfullscreenchange", syncFullscreen);
    };
    screen.prepend(fullscreen, lobbyBackground);
    const categories = document.createElement("div");
    categories.className = "opt-categories";
    categories.setAttribute("role", "group");
    categories.setAttribute("aria-label", "옵션 카테고리");
    const more = document.createElement("details");
    const summary = document.createElement("summary");
    summary.textContent = "기타 설정";
    other.querySelector("h3")!.hidden = true;
    more.append(summary, other);
    screen.append(more);
    const panels = [screen, sound, play];
    const tabs = panels.map((panel, index) => {
      const tab = document.createElement("button");
      tab.type = "button";
      tab.className = "opt-action";
      tab.textContent = panel.querySelector("h3")!.textContent;
      panel.querySelector("h3")!.hidden = true;
      panel.id = `lobby-option-panel-${index}`;
      panel.hidden = index !== 0;
      tab.setAttribute("aria-pressed", String(index === 0));
      tab.setAttribute("aria-controls", panel.id);
      tab.addEventListener("click", () => {
        for (const [i, item] of panels.entries()) {
          item.hidden = i !== index;
          tabs[i].setAttribute("aria-pressed", String(i === index));
        }
        body.scrollTop = 0;
      });
      return tab;
    });
    categories.append(...tabs);
    body.append(...panels);
    frame.append(head, categories, body);
  } else {
    body.append(sound, play, screen, other);
    frame.append(head, body);
  }
  dialog.append(frame);

  const sync = () => syncs.forEach(fn => fn());
  const unsubscribe = subscribeSettings(sync);

  let closed = false;
  const closeDialog = () => {
    if (closed) return;
    closed = true;
    unsubscribe();
    fullscreenCleanup?.();
    open = null;
    try { dialog.close?.(); } catch { /* not open */ }
    dialog.remove();
    // The table redraws its DOM, so the gear that opened this may be gone: fall back to the live one.
    const target = opener instanceof HTMLElement && opener.isConnected
      ? opener : document.querySelector<HTMLElement>("[data-open-options]");
    target?.focus();
  };
  close.addEventListener("click", closeDialog);
  dialog.addEventListener("cancel", event => { event.preventDefault(); closeDialog(); });
  dialog.addEventListener("click", event => { if (event.target === dialog) closeDialog(); });
  dialog.addEventListener("keydown", event => {
    if (event.key === "Escape") {
      event.preventDefault();
      closeDialog();
      return;
    }
    if (event.key !== "Tab") return;
    const items = [...dialog.querySelectorAll<HTMLElement>(FOCUSABLE)].filter(item => !item.closest("[hidden]") && (item.tagName === "SUMMARY" || !item.closest("details:not([open])")));
    if (items.length === 0) return;
    const first = items[0];
    const last = items[items.length - 1];
    const active = document.activeElement;
    if (event.shiftKey && (active === first || !dialog.contains(active))) {
      event.preventDefault();
      last.focus();
    } else if (!event.shiftKey && (active === last || !dialog.contains(active))) {
      event.preventDefault();
      first.focus();
    }
  });

  document.body.append(dialog);
  try {
    if (typeof dialog.showModal === "function") dialog.showModal();
    else dialog.setAttribute("open", "");
  } catch {
    dialog.setAttribute("open", "");
  }
  open = { dialog, close: closeDialog };
  sync();
  (fullscreen && !fullscreen.disabled ? fullscreen : dialog.querySelector<HTMLElement>(lobbyBackground ? ".opt-categories button" : ".opt-range"))?.focus();
  return dialog;
}

/** Close the window if it is open (used when a screen is torn down and by tests). */
export function closeOptions(): void {
  open?.close();
}

/** The gear that opens the window. `compact` is the icon-only 44x44 button for the table corner. */
export function optionsButton({ compact = false, lobbyBackground }: { compact?: boolean; lobbyBackground?: HTMLElement } = {}): HTMLButtonElement {
  const button = document.createElement("button");
  button.type = "button";
  button.className = compact ? "options-gear is-compact" : "options-gear";
  button.dataset.openOptions = "";
  button.setAttribute("aria-haspopup", "dialog");
  button.setAttribute("aria-label", "설정");
  button.title = "설정";
  const icon = document.createElement("span");
  icon.className = "options-gear-icon";
  icon.setAttribute("aria-hidden", "true");
  if (lobbyBackground) icon.innerHTML = '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 7h16M4 12h16M4 17h16"/><circle cx="9" cy="7" r="2"/><circle cx="15" cy="12" r="2"/><circle cx="10" cy="17" r="2"/></svg>';
  else icon.textContent = "⚙";
  button.append(icon);
  if (!compact) {
    const label = document.createElement("span");
    label.className = "options-gear-label";
    label.textContent = "설정";
    button.append(label);
  }
  button.addEventListener("click", () => openOptions(button, lobbyBackground));
  return button;
}
