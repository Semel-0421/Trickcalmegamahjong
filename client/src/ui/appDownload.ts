import { getAccount } from "../account";
import { formatBytesMb, isIosBrowser, type AvailableDownloadMeta } from "../appEnv";

const FOCUSABLE = "a[href], button:not([disabled]), [tabindex]:not([tabindex='-1'])";

const DOWNLOAD_ICON_SVG =
  '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 4v10m0 0-4-4m4 4 4-4M5 18h14"/></svg>';

let activeDialog: { dialog: HTMLDialogElement; close(): void } | null = null;

/** Compact 44x44 icon button mounted in the lobby's `.home-options` corner. */
export function appDownloadIconButton(meta: AvailableDownloadMeta): HTMLButtonElement {
  const button = document.createElement("button");
  button.type = "button";
  button.className = "app-download-trigger";
  button.dataset.openAppDownload = "";
  button.setAttribute("aria-haspopup", "dialog");
  button.setAttribute("aria-label", "안드로이드 앱 다운로드");
  button.title = "안드로이드 앱 다운로드";
  button.innerHTML = DOWNLOAD_ICON_SVG;
  button.addEventListener("click", () => openAppDownloadDialog(meta, button));
  return button;
}

/** Full-label secondary action button mounted in Settings (`기타`). */
export function appDownloadMenuButton(meta: AvailableDownloadMeta): HTMLButtonElement {
  const button = document.createElement("button");
  button.type = "button";
  button.className = "opt-action";
  button.dataset.openAppDownload = "";
  button.setAttribute("aria-haspopup", "dialog");
  button.textContent = "안드로이드 앱 다운로드";
  button.addEventListener("click", () => openAppDownloadDialog(meta, button));
  return button;
}

/** Opens the Android APK download & installation guide modal on `document.body`. */
export function openAppDownloadDialog(
  meta: AvailableDownloadMeta,
  opener: Element | null = document.activeElement,
): HTMLDialogElement {
  if (activeDialog) {
    activeDialog.dialog.querySelector<HTMLElement>(FOCUSABLE)?.focus();
    return activeDialog.dialog;
  }

  const dialog = document.createElement("dialog");
  dialog.className = "panel app-download-dialog";
  dialog.setAttribute("role", "dialog");
  dialog.setAttribute("aria-modal", "true");
  dialog.setAttribute("aria-labelledby", "app-download-title");

  const title = document.createElement("h2");
  title.id = "app-download-title";
  title.textContent = "안드로이드 앱 다운로드";

  const metaLine = document.createElement("p");
  metaLine.className = "app-download-meta";
  metaLine.textContent = `버전 ${meta.version_name ?? "수동 배포"} · ${formatBytesMb(meta.size_bytes)} · Android 8.0 이상`;

  const noticeBox = document.createElement("div");
  noticeBox.className = "app-download-notice";
  const guestNotice = document.createElement("p");
  guestNotice.textContent =
    "안내: 현재 안드로이드 앱은 손님 대국 전용입니다. Google·카카오 소셜 로그인 및 랭크·재화·상점·전적 연동은 웹 브라우저에서 이용해 주세요.";
  noticeBox.append(guestNotice);

  if (getAccount() !== null) {
    const accountWarn = document.createElement("p");
    accountWarn.className = "app-download-account-warn";
    accountWarn.textContent = "지금 웹에서 로그인한 계정 기록은 앱으로 이어지지 않습니다.";
    noticeBox.append(accountWarn);
  }

  dialog.append(title, metaLine, noticeBox);

  if (isIosBrowser()) {
    const iosWarn = document.createElement("p");
    iosWarn.className = "app-download-ios-warn";
    iosWarn.setAttribute("role", "note");
    iosWarn.textContent = "안드로이드 기기 전용 APK 파일입니다.";
    dialog.append(iosWarn);
  }

  const steps = document.createElement("ol");
  steps.className = "app-download-steps";
  for (const stepText of [
    "아래 'APK 다운로드' 버튼을 눌러 trickcal-mahjong.apk 파일을 받습니다.",
    "다운로드 알림 또는 파일 앱에서 APK를 엽니다. ('출처를 알 수 없는 앱 설치 허용' 안내가 나오면 허용해 주세요.)",
    "설치 후 앱을 실행하면 바로 손님 대국을 플레이할 수 있습니다.",
  ]) {
    const li = document.createElement("li");
    li.textContent = stepText;
    steps.append(li);
  }

  const tip = document.createElement("p");
  tip.className = "app-download-tip";
  tip.textContent = "카카오톡 등 인앱 브라우저에서 다운로드가 시작되지 않으면 Chrome 등 기본 브라우저로 열어 주세요.";

  const actions = document.createElement("div");
  actions.className = "apostle-dialog-actions app-download-actions";

  const downloadLink = document.createElement("a");
  downloadLink.className = "btn-primary app-download-button";
  downloadLink.dataset.apkDownload = "";
  downloadLink.href = meta.download_url || "/download/trickcal-mahjong.apk";
  downloadLink.setAttribute("download", meta.filename || "trickcal-mahjong.apk");
  downloadLink.textContent = "APK 다운로드";

  const closeButton = document.createElement("button");
  closeButton.type = "button";
  closeButton.dataset.appDownloadClose = "";
  closeButton.textContent = "닫기";

  actions.append(downloadLink, closeButton);
  dialog.append(steps, tip, actions);

  let closed = false;
  const closeDialog = () => {
    if (closed) return;
    closed = true;
    activeDialog = null;
    try { dialog.close?.(); } catch { /* not open */ }
    dialog.remove();
    const target = opener instanceof HTMLElement && opener.isConnected
      ? opener
      : document.querySelector<HTMLElement>("[data-open-app-download], [data-open-options]");
    target?.focus();
  };

  closeButton.addEventListener("click", closeDialog);
  dialog.addEventListener("cancel", event => {
    event.preventDefault();
    event.stopPropagation();
    closeDialog();
  });
  dialog.addEventListener("click", event => {
    if (event.target === dialog) closeDialog();
  });
  dialog.addEventListener("keydown", event => {
    if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      closeDialog();
      return;
    }
    if (event.key !== "Tab") return;
    event.stopPropagation();
    const items = [...dialog.querySelectorAll<HTMLElement>(FOCUSABLE)].filter(item => !item.closest("[hidden]"));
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
  activeDialog = { dialog, close: closeDialog };
  downloadLink.focus();
  return dialog;
}

/** Closes the APK download dialog if open (used by screen teardown and tests). */
export function closeAppDownloadDialog(): void {
  activeDialog?.close();
}
