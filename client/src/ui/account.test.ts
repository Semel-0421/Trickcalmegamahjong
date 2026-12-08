import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { getAccount, setAccount, statsSummary, type Account } from "../account";
import { resetFirstLoginPrompt } from "./account";
import { lobby } from "./lobby";
import { closeOptions, openOptions } from "./options";

type Reply = { status?: number; body?: unknown };
let routes: Record<string, Reply>;
let calls: Array<{ path: string; method: string; body?: string }>;

function reply({ status = 200, body }: Reply): Response {
  return new Response(status === 204 || body === undefined ? null : JSON.stringify(body), { status });
}

beforeEach(() => {
  routes = { "GET /auth/providers": { body: { google: true, kakao: true } } };
  calls = [];
  vi.stubGlobal("fetch", vi.fn(async (path: string, init: RequestInit = {}) => {
    const method = init.method ?? "GET";
    calls.push({ path, method, body: init.body as string | undefined });
    expect(init.credentials).toBe("same-origin");
    return reply(routes[`${method} ${path}`] ?? { status: 404 });
  }));
  resetFirstLoginPrompt();
  setAccount(null);
});
afterEach(() => {
  closeOptions();
  document.body.replaceChildren();
  vi.unstubAllGlobals();
  setAccount(null);
});

const settle = () => new Promise(resolve => setTimeout(resolve, 0));
const member: Account = { nickname: "마작왕", stats: { games: 4, firsts: 1, rank_sum: 10 } };
const mount = async () => {
  const screen = lobby("", vi.fn());
  document.body.append(screen);
  await settle();
  return screen;
};
const logins = (screen: HTMLElement) => [...screen.querySelectorAll<HTMLAnchorElement>(".account-login")];

test("both providers show login links next to the guest start", async () => {
  const screen = await mount();
  expect(logins(screen).map(link => [link.textContent, link.getAttribute("href")])).toEqual([
    ["Google로 로그인", "/auth/google/start"], ["카카오로 로그인", "/auth/kakao/start"],
  ]);
  expect(screen.querySelector("[data-practice]")).not.toBeNull();
});

test("the last used provider is listed first and remembered on click", async () => {
  localStorage.removeItem("trickcal.lastProvider");
  const first = await mount();
  expect(logins(first).map(link => link.textContent)).toEqual(["Google로 로그인", "카카오로 로그인"]);
  logins(first)[1]!.addEventListener("click", event => event.preventDefault());
  logins(first)[1]!.click();
  expect(localStorage.getItem("trickcal.lastProvider")).toBe("kakao");
  document.body.replaceChildren();
  const second = await mount();
  expect(logins(second).map(link => link.textContent)).toEqual(["카카오로 로그인", "Google로 로그인"]);
  localStorage.removeItem("trickcal.lastProvider");
});

test("only configured providers are shown, and none when both are off", async () => {
  routes["GET /auth/providers"] = { body: { google: false, kakao: true } };
  expect((await mount()).querySelectorAll(".account-login")).toHaveLength(1);
  document.body.replaceChildren();
  routes["GET /auth/providers"] = { body: { google: false, kakao: false } };
  expect((await mount()).querySelectorAll(".account-login")).toHaveLength(0);
});

test("a network error hides both login buttons and the guest start still works", async () => {
  vi.stubGlobal("fetch", vi.fn(async () => { throw new TypeError("offline"); }));
  const screen = await mount();
  expect(logins(screen)).toHaveLength(0);
  const nickname = screen.querySelector<HTMLInputElement>("[name=nickname]")!;
  nickname.value = "손님1";
  nickname.dispatchEvent(new Event("input"));
  expect(screen.querySelector<HTMLButtonElement>("[data-create]")!.disabled).toBe(false);
});

test("the privacy link is on the home screen and in settings", async () => {
  const screen = await mount();
  expect(screen.querySelector<HTMLAnchorElement>("[data-privacy-link]")!.getAttribute("href")).toBe("/privacy");
  const dialog = openOptions();
  expect(dialog.querySelector<HTMLAnchorElement>("[data-privacy-link]")!.getAttribute("href")).toBe("/privacy");
});

test("guests also get the profile button, which opens the login prompt", async () => {
  const screen = await mount();
  const base = fetch as unknown as (path: string, init?: RequestInit) => Promise<Response>;
  vi.stubGlobal("fetch", vi.fn(async (path: string, init?: RequestInit) =>
    path.startsWith("/me/profile/stats") ? new Response(null, { status: 401 }) : base(path, init)));
  const button = screen.querySelector<HTMLButtonElement>("[data-profile-menu]")!;
  expect(button).not.toBeNull();
  button.click();
  await new Promise(r => setTimeout(r, 0));
  expect(document.querySelector(".profile-screen")!.textContent).toContain("로그인");
  document.querySelector(".profile-screen")!.remove();
});

test("logged in: nickname, record summary, and the account nickname fills the field", async () => {
  setAccount(member);
  const screen = await mount();
  expect(logins(screen)).toHaveLength(0);
  expect([...screen.querySelectorAll(".home-tools button")].map(button => button.getAttribute("aria-label")))
    .toEqual(["도감", "프로필", "상점", "임무", "업적", "해금"]);
  expect(screen.querySelector(".account-summary")!.textContent).toBe("마작왕 · 대국 4 · 1위 1 · 평균 순위 2.50");
  const nickname = screen.querySelector<HTMLInputElement>("[name=nickname]")!;
  expect(nickname.value).toBe("마작왕");
  expect(nickname.readOnly).toBe(true);
});

test("no record line before the first game", () => {
  expect(statsSummary({ games: 0, firsts: 0, rank_sum: 0 })).toBeNull();
});

test("logout calls the server and returns to the logged-out home", async () => {
  routes["POST /auth/logout"] = { status: 204 };
  setAccount(member);
  const screen = await mount();
  screen.querySelector<HTMLButtonElement>("[data-account-menu]")!.click();
  document.querySelector<HTMLButtonElement>("[data-account-logout]")!.click();
  await settle();
  expect(calls.some(call => call.method === "POST" && call.path === "/auth/logout")).toBe(true);
  expect(getAccount()).toBeNull();
  expect(logins(screen)).toHaveLength(2);
  expect(screen.querySelector<HTMLInputElement>("[name=nickname]")!.readOnly).toBe(false);
  expect(document.querySelector(".account-dialog")).toBeNull();
});

test("nickname change posts JSON and updates the account", async () => {
  routes["POST /me/nickname"] = { status: 204 };
  setAccount(member);
  const screen = await mount();
  screen.querySelector<HTMLButtonElement>("[data-account-menu]")!.click();
  document.querySelector<HTMLButtonElement>("[data-account-rename]")!.click();
  const input = document.querySelector<HTMLInputElement>("#account-nickname")!;
  input.value = "새이름";
  input.dispatchEvent(new Event("input"));
  document.querySelector(".account-dialog form")!.dispatchEvent(new Event("submit", { cancelable: true }));
  await settle();
  expect(calls.find(call => call.path === "/me/nickname")).toMatchObject({ method: "POST", body: JSON.stringify({ nickname: "새이름" }) });
  expect(getAccount()!.nickname).toBe("새이름");
  expect(screen.querySelector<HTMLInputElement>("[name=nickname]")!.value).toBe("새이름");
});

test("a rejected nickname keeps the dialog open with a message", async () => {
  routes["POST /me/nickname"] = { status: 400 };
  setAccount(member);
  const screen = await mount();
  screen.querySelector<HTMLButtonElement>("[data-account-menu]")!.click();
  document.querySelector<HTMLButtonElement>("[data-account-rename]")!.click();
  const input = document.querySelector<HTMLInputElement>("#account-nickname")!;
  input.value = "나쁜이름";
  input.dispatchEvent(new Event("input"));
  document.querySelector(".account-dialog form")!.dispatchEvent(new Event("submit", { cancelable: true }));
  await settle();
  expect(getAccount()!.nickname).toBe("마작왕");
  expect(document.querySelector(".account-dialog .form-help")!.textContent).toContain("바꾸지 못했습니다");
});

test("first login with a 손님 name asks for a nickname once", async () => {
  setAccount({ nickname: "손님4821", stats: { games: 0, firsts: 0, rank_sum: 0 } });
  await mount();
  expect(document.querySelectorAll(".account-dialog")).toHaveLength(1);
  document.body.replaceChildren();
  await mount();
  expect(document.querySelectorAll(".account-dialog")).toHaveLength(0);
});

test("delete account asks first, then DELETE /me and returns to logged out", async () => {
  routes["DELETE /me"] = { status: 204 };
  setAccount(member);
  const dialog = openOptions();
  dialog.querySelector<HTMLButtonElement>("[data-delete-account]")!.click();
  expect(calls.some(call => call.method === "DELETE")).toBe(false);
  expect(dialog.querySelector<HTMLElement>("[aria-label='계정 삭제 확인']")!.hidden).toBe(false);
  dialog.querySelector<HTMLButtonElement>("[data-confirm-delete-account]")!.click();
  await settle();
  expect(calls.filter(call => call.method === "DELETE" && call.path === "/me")).toHaveLength(1);
  expect(getAccount()).toBeNull();
  expect(dialog.querySelector(".opt-status")!.textContent).toBe("계정을 삭제했습니다.");
});

test("cancelling the delete confirm sends nothing, and guests see no delete button", async () => {
  setAccount(member);
  const dialog = openOptions();
  dialog.querySelector<HTMLButtonElement>("[data-delete-account]")!.click();
  dialog.querySelector<HTMLElement>("[aria-label='계정 삭제 확인'] button:last-of-type")!.click();
  expect(calls.some(call => call.method === "DELETE")).toBe(false);
  closeOptions();
  setAccount(null);
  expect(openOptions().querySelector("[data-delete-account]")).toBeNull();
});
