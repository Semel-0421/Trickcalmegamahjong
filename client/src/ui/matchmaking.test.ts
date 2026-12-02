import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { lobby } from "./lobby";
import { formatMatchmakingStatus, MATCHMAKING_POLL_MS } from "../matchmaking";

beforeEach(() => {
  vi.useFakeTimers();
  HTMLDialogElement.prototype.showModal = function () {
    this.setAttribute("open", "");
  };
  HTMLDialogElement.prototype.close = function () {
    this.removeAttribute("open");
  };
});

async function flushMicrotasks() {
  for (let i = 0; i < 6; i++) {
    await Promise.resolve();
  }
}

afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
  document.body.replaceChildren();
});

test("formatMatchmakingStatus formats hanchan and tonpuu labels", () => {
  expect(
    formatMatchmakingStatus("hanchan", { queued: 2, needed: 4, wait_secs: 5 }),
  ).toBe("자동 매칭 대기 중 (반장전) · 2 / 4명 · 경과 5초");
  expect(
    formatMatchmakingStatus("tonpuu", { queued: 3, needed: 4, wait_secs: 12 }),
  ).toBe("자동 매칭 대기 중 (동풍전) · 3 / 4명 · 경과 12초");
});

test("auto matchmaking polls every 1.5s and joins room on match", async () => {
  let statusPolls = 0;
  const fetchMock = vi.fn(async (input: RequestInfo | URL) => {
    const url = String(input);
    if (url === "/matchmaking/join") {
      return {
        ok: true,
        json: async () => ({
          ticket_id: "t-1",
          status: "waiting",
          queued: 2,
          needed: 4,
          wait_secs: 1,
          code: null,
        }),
      };
    }
    if (url.startsWith("/matchmaking/status?")) {
      statusPolls += 1;
      return {
        ok: true,
        json: async () => ({
          ticket_id: "t-1",
          status: "matched",
          queued: 4,
          needed: 4,
          wait_secs: 2,
          code: "ABC234",
        }),
      };
    }
    return { ok: false, status: 404, json: async () => ({}) };
  });
  vi.stubGlobal("fetch", fetchMock);

  const send = vi.fn();
  const screen = lobby("테스터", send);
  document.body.append(screen);

  const btn = screen.querySelector<HTMLButtonElement>("[data-matchmaking]")!;
  expect(btn.disabled).toBe(false);
  btn.click();
  await flushMicrotasks();

  expect(fetchMock).toHaveBeenCalledWith(
    "/matchmaking/join",
    expect.objectContaining({ method: "POST" }),
  );

  const dialog = screen.querySelector<HTMLDialogElement>(".matchmaking-dialog")!;
  expect(dialog.open).toBe(true);
  expect(dialog.querySelector(".matchmaking-error")?.textContent).toBe("");
  expect(dialog.querySelector(".matchmaking-status")?.textContent).toContain(
    "자동 매칭 대기 중 (반장전) · 2 / 4명",
  );

  await vi.advanceTimersByTimeAsync(MATCHMAKING_POLL_MS);
  await flushMicrotasks();

  expect(statusPolls).toBe(1);
  expect(send).toHaveBeenCalledWith({
    type: "join_room",
    code: "ABC234",
    nickname: "테스터",
  });
  expect(dialog.open).toBe(false);
});

test("start-now joins immediately and cancel stops polling", async () => {
  let joinCount = 0;
  let cancelCount = 0;
  let statusPolls = 0;
  const fetchMock = vi.fn(async (input: RequestInfo | URL, init?: RequestInit) => {
    const url = String(input);
    if (url === "/matchmaking/join") {
      joinCount += 1;
      const body = JSON.parse(String(init?.body ?? "{}"));
      expect(body.length).toBe("tonpuu");
      return {
        ok: true,
        json: async () => ({
          ticket_id: `t-${joinCount}`,
          status: "waiting",
          queued: 1,
          needed: 4,
          wait_secs: 0,
          code: null,
        }),
      };
    }
    if (url === "/matchmaking/start-now") {
      return {
        ok: true,
        json: async () => ({
          ticket_id: "t-1",
          status: "matched",
          queued: 1,
          needed: 4,
          wait_secs: 1,
          code: "XYZ789",
        }),
      };
    }
    if (url === "/matchmaking/cancel") {
      cancelCount += 1;
      return { ok: true, status: 204, json: async () => null };
    }
    if (url.startsWith("/matchmaking/status?")) {
      statusPolls += 1;
      return {
        ok: true,
        json: async () => ({
          ticket_id: "t-2",
          status: "waiting",
          queued: 1,
          needed: 4,
          wait_secs: 1,
          code: null,
        }),
      };
    }
    return { ok: false, status: 404, json: async () => ({}) };
  });
  vi.stubGlobal("fetch", fetchMock);

  const send = vi.fn();
  const screen = lobby("  손님 ", send);
  document.body.append(screen);

  const lengthSelect = screen.querySelector<HTMLSelectElement>(
    "[data-matchmaking-length]",
  )!;
  lengthSelect.value = "tonpuu";

  const btn = screen.querySelector<HTMLButtonElement>("[data-matchmaking]")!;
  btn.click();
  await flushMicrotasks();

  const startNow = screen.querySelector<HTMLButtonElement>(
    "[data-matchmaking-start-now]",
  )!;
  expect(startNow.disabled).toBe(false);
  startNow.click();
  await flushMicrotasks();

  expect(send).toHaveBeenCalledWith({
    type: "join_room",
    code: "XYZ789",
    nickname: "손님",
  });

  // Open again and cancel
  btn.click();
  await flushMicrotasks();
  expect(joinCount).toBe(2);
  const cancelBtn = screen.querySelector<HTMLButtonElement>(
    "[data-matchmaking-cancel]",
  )!;
  cancelBtn.click();
  await flushMicrotasks();

  expect(cancelCount).toBe(1);
  const dialog = screen.querySelector<HTMLDialogElement>(".matchmaking-dialog")!;
  expect(dialog.open).toBe(false);

  // Advance timer to verify polling stopped after cancel
  await vi.advanceTimersByTimeAsync(MATCHMAKING_POLL_MS * 3);
  expect(statusPolls).toBe(0);
});
