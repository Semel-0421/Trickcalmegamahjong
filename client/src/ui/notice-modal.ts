import { acceptNotice, FULL_FAN_NOTICE, noticeAccepted } from "../notice";

export function showNoticeModal(): void {
  if (noticeAccepted()) return;

  const dialog = document.createElement("dialog");
  dialog.className = "panel notice-modal";
  dialog.setAttribute("aria-label", "비공식 팬게임 안내");
  dialog.setAttribute("aria-describedby", "fan-notice-text");
  const text = document.createElement("p");
  text.id = "fan-notice-text";
  text.textContent = FULL_FAN_NOTICE;
  const confirm = document.createElement("button");
  confirm.type = "button";
  confirm.autofocus = true;
  confirm.textContent = "확인";
  confirm.addEventListener("click", () => {
    acceptNotice();
    dialog.close();
    dialog.remove();
  });
  dialog.addEventListener("cancel", event => event.preventDefault());
  dialog.append(text, confirm);
  document.body.append(dialog);
  dialog.showModal();
}
