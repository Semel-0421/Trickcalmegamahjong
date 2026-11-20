import { afterEach, expect, test, vi } from "vitest";
import { loadNickname, NICKNAME_KEY, saveNickname, validNickname } from "../nickname";
import { showNicknameModal } from "./nickname-modal";

// jsdom does not implement opening or closing a native dialog.
HTMLDialogElement.prototype.showModal = function () { this.open = true; };
HTMLDialogElement.prototype.close = function () { this.open = false; };

afterEach(() => {
  localStorage.clear();
  document.body.replaceChildren();
});

test("nickname rule matches the lobby", () => {
  expect(validNickname("교주")).toBe(true);
  expect(validNickname("  ")).toBe(false);
  expect(validNickname("가".repeat(13))).toBe(false);
});

test("modal blocks until a valid name, then saves it", () => {
  const onSaved = vi.fn();
  const dialog = showNicknameModal(onSaved)!;
  const input = dialog.querySelector("input")!;
  const button = dialog.querySelector("button")!;
  expect(button.disabled).toBe(true);
  const cancel = new Event("cancel", { cancelable: true });
  dialog.dispatchEvent(cancel);
  expect(cancel.defaultPrevented).toBe(true);
  expect(dialog.isConnected).toBe(true);
  input.value = "  교주  ";
  input.dispatchEvent(new Event("input"));
  expect(button.disabled).toBe(false);
  dialog.querySelector("form")!.dispatchEvent(new Event("submit", { cancelable: true }));
  expect(onSaved).toHaveBeenCalledWith("교주");
  expect(dialog.isConnected).toBe(false);
  expect(localStorage.getItem(NICKNAME_KEY)).toBe("교주");
});

test("a saved name skips the modal and is reused", () => {
  saveNickname("손님");
  expect(loadNickname()).toBe("손님");
  expect(showNicknameModal(vi.fn())).toBeNull();
  expect(document.querySelector(".nickname-modal")).toBeNull();
});
