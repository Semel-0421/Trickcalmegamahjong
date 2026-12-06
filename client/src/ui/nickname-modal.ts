import { loadNickname, saveNickname, validNickname } from "../nickname";

/**
 * First-visit nickname prompt (plan 12 task 9). Modal, cannot be dismissed (Escape is blocked)
 * until a valid name is entered. Does nothing when a saved name exists.
 */
export function showNicknameModal(onSaved: (name: string) => void): HTMLDialogElement | null {
  if (loadNickname() !== null) return null;
  const dialog = document.createElement("dialog");
  dialog.className = "panel nickname-modal";
  dialog.setAttribute("aria-label", "닉네임 설정");
  dialog.innerHTML = `
    <form method="dialog">
      <h2>닉네임을 정해 주세요</h2>
      <label for="first-nickname">닉네임</label>
      <input id="first-nickname" name="first-nickname" placeholder="1~12자" autocomplete="nickname" maxlength="24" required>
      <p class="form-help" role="status">1~12자로 입력하면 시작할 수 있습니다.</p>
      <button type="submit" class="btn-primary" disabled>이 이름으로 시작</button>
    </form>`;
  const input = dialog.querySelector("input")!;
  const confirm = dialog.querySelector<HTMLButtonElement>("button")!;
  const help = dialog.querySelector(".form-help")!;
  input.addEventListener("input", () => {
    const ok = validNickname(input.value);
    confirm.disabled = !ok;
    help.textContent = ok ? "" : "1~12자로 입력하면 시작할 수 있습니다.";
  });
  dialog.addEventListener("cancel", event => event.preventDefault());
  dialog.querySelector("form")!.addEventListener("submit", event => {
    event.preventDefault();
    if (!validNickname(input.value)) return;
    const name = input.value.trim();
    saveNickname(name);
    dialog.close?.();
    dialog.remove();
    onSaved(name);
  });
  document.body.append(dialog);
  dialog.showModal?.();
  input.focus();
  return dialog;
}
