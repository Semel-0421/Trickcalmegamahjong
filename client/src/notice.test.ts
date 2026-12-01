import { afterEach, expect, test, vi } from "vitest";
import { FOOTER_EPID_NOTICE, FULL_FAN_NOTICE } from "./notice";

const text = "이 게임은 트릭컬 리바이브의 비공식 팬게임입니다. 트릭컬 리바이브와 등장인물에 관한 권리는 에피드게임즈에 있습니다. 이 게임은 무료이며 광고·후원·판매 등 어떤 상업적 이용도 하지 않습니다. 원작의 그림·음성·음악·글꼴은 사용하지 않습니다. 에피드의 문제제기시 수정 또는 삭제될 수 있습니다.";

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

afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
  vi.doUnmock("./wasm/engine_wasm.js");
  localStorage.clear();
  document.body.replaceChildren();
});

test("first visit goes straight to nickname entry", async () => {
  await boot();
  expect(document.querySelector("dialog.nickname-modal[open]")).not.toBeNull();
  expect(document.body.textContent).not.toContain("비공식 팬게임");
});

test("the options window contains the full fan notice", async () => {
  const { openOptions, closeOptions } = await import("./ui/options");
  expect(openOptions().textContent).toContain(text);
  closeOptions();
  expect(document.body.textContent).not.toContain(FULL_FAN_NOTICE);
});

test("footer shows the epid notice alongside engine version", async () => {
  await boot();
  const footer = document.querySelector("footer");
  expect(footer?.textContent).toContain("엔진 버전 test");
  expect(footer?.textContent).toContain(FOOTER_EPID_NOTICE);
});
