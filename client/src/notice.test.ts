import { afterEach, expect, test, vi } from "vitest";
import { FAN_NOTICE } from "./notice";

const key = "trickcal.notice.v1";
const text = "이 게임은 트릭컬 리바이브의 비공식 팬게임입니다. 트릭컬 리바이브와 등장인물에 관한 권리는 에피드게임즈에 있습니다. 이 게임은 무료이며 광고·후원·판매 등 어떤 상업적 이용도 하지 않습니다. 원작의 그림·음성·음악·글꼴은 사용하지 않습니다.";

// jsdom does not implement opening or closing a native dialog.
HTMLDialogElement.prototype.showModal = function () { this.open = true; };
HTMLDialogElement.prototype.close = function () { this.open = false; };

async function boot() {
  vi.resetModules();
  document.body.innerHTML = '<div id="app"></div>';
  vi.stubGlobal("WebSocket", class {});
  vi.doMock("./wasm/engine_wasm.js", () => ({ default: async () => {}, engine_version: () => "test" }));
  await import("./main");
}

function notice() {
  return document.querySelector<HTMLDialogElement>("dialog.notice-modal[open]");
}

afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
  vi.doUnmock("./wasm/engine_wasm.js");
  localStorage.clear();
  document.body.replaceChildren();
});

test("modal_shown_first_visit", async () => {
  await boot();
  expect(notice()?.textContent).toContain(text);
  expect(notice()?.querySelector("button")?.textContent).toBe("확인");
});

test("modal_hidden_after_confirm", async () => {
  await boot();
  notice()!.querySelector("button")!.click();
  expect(notice()).toBeNull();
  expect(localStorage.getItem(key)).toBe("1");
  // Plan 12 task 9: the nickname prompt follows right after the notice on a first visit.
  expect(document.querySelector("dialog.nickname-modal[open]")).not.toBeNull();
  await boot();
  expect(notice()).toBeNull();
});

test("modal_works_without_storage", async () => {
  const fail = () => { throw new Error("Storage unavailable"); };
  vi.spyOn(Storage.prototype, "getItem").mockImplementation(fail);
  vi.spyOn(Storage.prototype, "setItem").mockImplementation(fail);
  await boot();
  expect(notice()?.textContent).toContain(text);
  notice()!.querySelector("button")!.click();
  expect(notice()).toBeNull();
});

test("fan notice text", () => {
  expect(FAN_NOTICE).toBe(
    "비공식 팬게임입니다. 트릭컬 리바이브와 관련 권리는 에피드게임즈에 있습니다. 이 게임은 무료이며 상업적으로 이용하지 않습니다.",
  );
});
