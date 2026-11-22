import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { mountFullscreenToggle, toggleFullscreen } from "./fullscreen";

const el = document.documentElement as unknown as Record<string, unknown>;
const doc = document as unknown as Record<string, unknown>;
let request: ReturnType<typeof vi.fn>;
let exit: ReturnType<typeof vi.fn>;

function setFs(element: Element | null): void {
  Object.defineProperty(document, "fullscreenElement", { value: element, configurable: true });
}

beforeEach(() => {
  document.body.innerHTML = '<div id="app"></div>';
  request = vi.fn().mockResolvedValue(undefined);
  exit = vi.fn().mockResolvedValue(undefined);
  el.requestFullscreen = request;
  doc.exitFullscreen = exit;
  setFs(null);
});
afterEach(() => {
  delete el.requestFullscreen;
  delete el.webkitRequestFullscreen;
  delete doc.exitFullscreen;
  delete doc.fullscreenElement;
  document.querySelector(".fullscreen-toggle")?.remove();
});

test("hides when unsupported", () => {
  delete el.requestFullscreen;
  expect(mountFullscreenToggle(document)).toBeNull();
  expect(document.querySelector(".fullscreen-toggle")).toBeNull();
});

test("click enters fullscreen", () => {
  mountFullscreenToggle(document)!.click();
  expect(request).toHaveBeenCalledTimes(1);
});

test("click exits when fullscreen", () => {
  const button = mountFullscreenToggle(document)!;
  setFs(document.documentElement);
  button.click();
  expect(exit).toHaveBeenCalledTimes(1);
});

test("label follows fullscreenchange", () => {
  const button = mountFullscreenToggle(document)!;
  setFs(document.documentElement);
  document.dispatchEvent(new Event("fullscreenchange"));
  expect(button.getAttribute("aria-label")).toBe("전체화면 끝내기");
  expect(button.getAttribute("aria-pressed")).toBe("true");
  setFs(null);
  document.dispatchEvent(new Event("fullscreenchange"));
  expect(button.getAttribute("aria-label")).toBe("전체화면");
  expect(button.getAttribute("aria-pressed")).toBe("false");
});

test("webkit prefix works", () => {
  delete el.requestFullscreen;
  const webkit = vi.fn();
  el.webkitRequestFullscreen = webkit;
  mountFullscreenToggle(document)!.click();
  expect(webkit).toHaveBeenCalledTimes(1);
});

test("rejection leaves state", async () => {
  request.mockRejectedValue(new Error("denied"));
  const button = mountFullscreenToggle(document)!;
  await expect(toggleFullscreen(document)).resolves.toBeUndefined();
  expect(button.getAttribute("aria-pressed")).toBe("false");
});

test("survives render", () => {
  mountFullscreenToggle(document);
  document.getElementById("app")!.replaceChildren();
  expect(document.querySelector(".fullscreen-toggle")).not.toBeNull();
});

test("mount is idempotent", () => {
  mountFullscreenToggle(document);
  mountFullscreenToggle(document);
  expect(document.querySelectorAll(".fullscreen-toggle")).toHaveLength(1);
});
