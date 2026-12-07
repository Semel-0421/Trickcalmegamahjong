import { closeOptions } from "./options";
import { closeAppDownloadDialog } from "./appDownload";
import { resetDownloadMetaCache } from "../appEnv";
import { afterEach, expect, test, vi } from "vitest";
import apostleLines from "../apostle-lines.json";
import { lobby } from "./lobby";
import { roomScreen } from "./room";
import { updateOptions } from "./settings";
import type { RoomInfo } from "../protocol/RoomInfo";

afterEach(() => {
  closeAppDownloadDialog();
  closeOptions();
  resetDownloadMetaCache();
  vi.unstubAllGlobals();
  document.body.replaceChildren();
});

function enter(input: HTMLInputElement, value: string) {
  input.value = value;
  input.dispatchEvent(new Event("input"));
}

test("nickname_validation", () => {
  const screen = lobby("", vi.fn());
  const nickname = screen.querySelector<HTMLInputElement>("[name=nickname]")!;
  const create = screen.querySelector<HTMLButtonElement>("[data-create]")!;
  expect(create.disabled).toBe(true);
  enter(nickname, "  가나다  ");
  expect(create.disabled).toBe(false);
  enter(nickname, "가".repeat(13));
  expect(create.disabled).toBe(true);
});

test("code_uppercased", () => {
  const screen = lobby("", vi.fn());
  const code = screen.querySelector<HTMLInputElement>("[name=code]")!;
  enter(code, "ab234c");
  expect(code.value).toBe("AB234C");
});

test("create_sends_create_room", () => {
  const send = vi.fn();
  const screen = lobby("  손님 ", send);
  document.body.append(screen);
  screen.querySelector<HTMLButtonElement>("[data-create]")!.click();
  // Rooms start with defaults; options change in the waiting room (방 설정).
  expect(send).toHaveBeenCalledWith({ type: "create_room", nickname: "손님", length: "Hanchan", public: true, apostle: null, settings: { base_s: 30, bonus_s: 10, local_yakuman: true } });
  updateOptions({ botSpeed: "fast" });
  try {
    screen.querySelector<HTMLButtonElement>("[data-create]")!.click();
    expect(send).toHaveBeenLastCalledWith(expect.objectContaining({
      settings: { base_s: 30, bonus_s: 10, local_yakuman: true, bot_speed: "fast" },
    }));
  } finally {
    updateOptions({ botSpeed: null });
  }
});

test("join_sends_join_room", () => {
  const send = vi.fn();
  const screen = lobby("손님", send);
  document.body.append(screen);
  enter(screen.querySelector<HTMLInputElement>("[name=code]")!, "abc234");
  screen.querySelector<HTMLButtonElement>("[data-join]")!.click();
  expect(send).toHaveBeenCalledWith({ type: "join_room", code: "ABC234", nickname: "손님" });
});

test("only_host_sees_start", () => {
  const empty = { nickname: null, kind: "empty", apostle: null, personality: null } as const;
  const room: RoomInfo = {
    code: "ABC234", host: 0, started: false, public: false, locked: false, settings: null, length: "Tonpuu",
    seats: [{ nickname: "방장", kind: "human", apostle: "클로에", personality: "mad" }, empty, empty, empty],
  };
  const send = vi.fn();
  const host = roomScreen(room, 0, send);
  host.querySelector<HTMLButtonElement>("[data-start]")!.click();
  expect(send).toHaveBeenCalledWith({ type: "start_game" });
  expect(roomScreen(room, 1, send).querySelector("[data-start]")).toBeNull();
  expect(roomScreen(room, 1, send).textContent).toContain("방장이 시작하기를 기다리는 중");
});

test("practice_disabled_without_nickname", () => {
  const screen = lobby("", vi.fn(), vi.fn());
  expect(screen.querySelector<HTMLButtonElement>("[data-practice]")!.disabled).toBe(true);
  expect(screen.querySelector("#nickname-help")?.textContent).toBe("닉네임을 입력하면 시작할 수 있습니다.");
});

test("card actions show the nickname requirement and restore their labels on input", () => {
  const screen = lobby("", vi.fn());
  screen.refresh([{ code: "ABC234", host: "방장", length: "Tonpuu", humans: 2 }], []);
  const reason = "닉네임을 먼저 입력하세요";
  const actions = Array.from(screen.querySelectorAll<HTMLButtonElement>(
    "[data-create], [data-open-matchmaking], [data-join], [data-board-code], [data-practice]",
  ));
  for (const action of actions) {
    expect(action.disabled).toBe(true);
    expect(action.title).toBe(reason);
  }
  enter(screen.querySelector<HTMLInputElement>("#nickname")!, "손님");
  expect(actions.map(action => action.textContent)).toEqual(["방 만들기", "자동 매칭", "참가", "참가", "봇과 대전"]);
  expect(actions.every(action => !action.title)).toBe(true);
});

test("room_leave_confirms_for_the_host", () => {
  const empty = { nickname: null, kind: "empty", apostle: null, personality: null } as const;
  const room: RoomInfo = {
    code: "ABC234", host: 0, started: false, public: false, locked: false, settings: null, length: "Tonpuu",
    seats: [{ nickname: "방장", kind: "human", apostle: null, personality: null }, empty, empty, empty],
  };
  const back = vi.fn();
  const confirm = vi.fn(() => false);
  vi.stubGlobal("confirm", confirm);
  const host = roomScreen(room, 0, vi.fn(), [], back);
  expect(host.textContent).toContain("빈자리는 시작할 때 봇이 채웁니다.");
  expect(host.querySelector("[data-start-hint]")?.textContent).toContain("방장");
  host.querySelector<HTMLButtonElement>("[data-leave]")!.click();
  expect(confirm).toHaveBeenCalledOnce();
  expect(back).not.toHaveBeenCalled();
  confirm.mockReturnValue(true);
  host.querySelector<HTMLButtonElement>("[data-leave]")!.click();
  expect(back).toHaveBeenCalledOnce();
  const guest = roomScreen(room, 1, vi.fn(), [], back);
  guest.querySelector<HTMLButtonElement>("[data-leave]")!.click();
  expect(back).toHaveBeenCalledTimes(2);
  expect(confirm).toHaveBeenCalledTimes(2);
});

test("host_changes_room_options_in_the_waiting_room", () => {
  HTMLDialogElement.prototype.showModal = function () { this.open = true; };
  HTMLDialogElement.prototype.close = function () { this.open = false; };
  const room = {
    code: "ABC234", host: 0, started: false, public: true, locked: false, length: "Hanchan" as const,
    settings: { base_s: 60, bonus_s: 5, local_yakuman: false },
    seats: [0, 1, 2, 3].map(() => ({ nickname: null, kind: "empty" as const, apostle: null, personality: null })) as never,
  };
  const send = vi.fn();
  const host = roomScreen(room, 0, send);
  document.body.append(host);
  expect(host.querySelector(".room-settings")!.textContent).toContain("기본 60초 + 턴당 5초 · 로컬 역만 끔");
  host.querySelector<HTMLButtonElement>("[data-room-settings]")!.click();
  const dialog = host.querySelector<HTMLDialogElement>(".room-settings-dialog")!;
  expect(dialog.open).toBe(true);
  dialog.querySelector<HTMLInputElement>('[name="기본 시간"][value="300"]')!.click();
  dialog.querySelector<HTMLInputElement>('[name="대국 길이"][value="Tonpuu"]')!.click();
  dialog.querySelector<HTMLInputElement>('[name="봇 속도"][value="fast"]')!.click();
  dialog.querySelector<HTMLInputElement>("[name=local_yakuman]")!.click();
  dialog.querySelector<HTMLButtonElement>("[data-room-settings-ok]")!.click();
  expect(send).toHaveBeenCalledWith({
    type: "update_room", length: "Tonpuu", public: true, settings: { base_s: 300, bonus_s: 5, local_yakuman: true, bot_speed: "fast" },
  });
  expect(roomScreen(room, 1, vi.fn()).querySelector("[data-room-settings]")).toBeNull();
  host.remove();
});

test("home_apostle_button_picks_and_preapplies", () => {
  HTMLDialogElement.prototype.showModal = function () { this.open = true; };
  HTMLDialogElement.prototype.close = function () { this.open = false; };
  localStorage.clear();
  const send = vi.fn();
  const practice = vi.fn();
  const screen = lobby("손님", send, practice);
  document.body.append(screen);
  const catalog = [{
    name: "클로에", race: "요정", personality: "mad" as const, eldain: false,
    ability_name: "능력", trigger: "임의", limit: "1", effect: "효과", kind: "공격",
  }];
  screen.refresh([{ code: "ABC234", host: "방장", length: "Tonpuu", humans: 2 }], catalog);
  const open = screen.querySelector<HTMLButtonElement>("[data-home-apostle]")!;
  // Directly under the nickname field.
  expect(open.previousElementSibling?.getAttribute("name")).toBe("nickname");
  open.click();
  const dialog = screen.querySelector<HTMLDialogElement>(".apostle-dialog")!;
  expect(dialog.open).toBe(true);
  const ok = dialog.querySelector<HTMLButtonElement>("[data-apostle-ok]")!;
  const close = dialog.querySelector<HTMLButtonElement>("[data-apostle-close]")!;
  expect([ok.textContent, close.textContent]).toEqual(["확인", "닫기"]);
  close.click();
  expect(dialog.open).toBe(false);
  open.click();
  dialog.querySelector<HTMLButtonElement>('[data-apostle="클로에"]')?.click();
  ok.click();
  expect(dialog.open).toBe(false);
  expect(open.textContent).toBe("사도: 클로에");
  screen.querySelector<HTMLButtonElement>("[data-create]")!.click();
  expect(send).toHaveBeenCalledWith(expect.objectContaining({ apostle: { apostle: "클로에", personality: null } }));
  screen.querySelector<HTMLButtonElement>("[data-practice]")!.click();
  expect(send).toHaveBeenCalledTimes(1);
  expect(practice).toHaveBeenCalledWith(expect.objectContaining({ public: false, apostle: { apostle: "클로에", personality: null } }));
  screen.remove();
  localStorage.clear();
});

test("waiting room shows four slots with illustrations or a question mark", () => {
  const empty = { nickname: null, kind: "empty", apostle: null, personality: null } as const;
  const room: RoomInfo = {
    code: "ABC234", host: 0, started: false, public: false, locked: false, settings: null, length: "Tonpuu",
    seats: [{ nickname: "방장", kind: "human", apostle: "클로에", personality: "mad" },
      { nickname: "손님", kind: "human", apostle: null, personality: null }, empty, empty],
  };
  const catalog = [{
    name: "클로에", race: "요정", personality: "mad" as const, eldain: false,
    ability_name: "능력", trigger: "임의", limit: "1", effect: "효과", kind: "공격",
  }];
  const screen = roomScreen(room, 1, vi.fn(), catalog);
  const slots = [...screen.querySelectorAll(".room-seat")];
  expect(slots).toHaveLength(4);
  expect(slots[0].querySelector<HTMLElement>(".room-seat-pose")!.style.backgroundImage).toContain("apostles/poses/");
  expect(slots.slice(1).map(slot => slot.querySelector(".room-seat-art")!.textContent)).toEqual(["?", "?", "?"]);
  expect(slots[1].classList.contains("is-me")).toBe(true);
});

test("clicking the home character changes its line, using the chosen apostle", async () => {
  const { linesFor } = await import("../lines");
  localStorage.setItem("trickcal.apostle", JSON.stringify({ apostle: "클로에", personality: null }));
  const catalog = [{
    name: "클로에", race: "요정", personality: "mad" as const, eldain: false,
    ability_name: "쁘띠 세바스티안", trigger: "임의", limit: "1", effect: "효과", kind: "공격",
  }];
  const screen = lobby("손님", vi.fn());
  screen.refresh([], catalog);
  const speech = screen.querySelector(".home-speech")!;
  const first = speech.textContent;
  screen.querySelector<HTMLElement>("[data-hero]")!.click();
  expect(speech.textContent).not.toBe(first);
  expect(linesFor(catalog[0])).toContain(speech.textContent);
  // 클로에 has written home lines (docs/design/16), so the bubble cycles through those.
  expect(linesFor(catalog[0])).toHaveLength(3);
  localStorage.clear();
});

// Feedback 2026-11-22 item 7: no fixed home line, a random implemented apostle when none is chosen.
const FIXED_LINE = "교주님, 오늘도 한 판 해요!";
const homeLines = apostleLines as Record<string, { home: string[] }>;
const info = (name: string) => ({
  name, race: "요정", personality: "pure" as const, eldain: false,
  ability_name: "능력", trigger: "임의", limit: "1", effect: "효과", kind: "공격",
});
const catalog = [info("다야(퓨어샤인)"), info("없는 사도"), info("비비"), info("실비아")];

test("home screen shows no fixed line and no default Daya art", () => {
  localStorage.clear();
  const screen = lobby("손님", vi.fn(), vi.fn(), undefined, () => 0);
  document.body.append(screen);
  expect(screen.textContent).not.toContain(FIXED_LINE);
  expect(screen.querySelector(".home-apostle")!.getAttribute("src") ?? "").not.toContain("daya");
  screen.refresh([], catalog);
  expect(screen.querySelector(".home-speech")!.textContent).not.toContain(FIXED_LINE);
});

test("unchosen home picks a random implemented apostle through rng", () => {
  localStorage.clear();
  const rng = vi.fn(() => 0.5);
  const screen = lobby("손님", vi.fn(), vi.fn(), undefined, rng);
  document.body.append(screen);
  screen.refresh([], catalog);
  expect(rng).toHaveBeenCalled();
  // Implemented pool: 다야, 비비, 실비아 (없는 사도 has no portrait or lines). rng 0.5 picks index 1.
  const hero = screen.querySelector<HTMLImageElement>(".home-apostle")!;
  expect(hero.alt).toBe("비비");
  expect(hero.style.backgroundImage).toContain("apostles/poses/");
  const line = screen.querySelector(".home-speech")!.textContent;
  expect(homeLines["비비"].home).toContain(line);
  expect(line).not.toBe(FIXED_LINE);
});

test("rng zero shows the first implemented apostle and its first home line", () => {
  localStorage.clear();
  const screen = lobby("손님", vi.fn(), vi.fn(), undefined, () => 0);
  document.body.append(screen);
  screen.refresh([], catalog);
  expect(screen.querySelector<HTMLImageElement>(".home-apostle")!.alt).toBe("다야(퓨어샤인)");
  expect(screen.querySelector(".home-speech")!.textContent).toBe(homeLines["다야(퓨어샤인)"].home[0]);
});

test("the random pick is kept across later refreshes", () => {
  localStorage.clear();
  const screen = lobby("손님", vi.fn(), vi.fn(), undefined, () => 0);
  screen.refresh([], catalog);
  screen.refresh([], [info("실비아")]);
  expect(screen.querySelector<HTMLImageElement>(".home-apostle")!.alt).toBe("다야(퓨어샤인)");
});

test("a chosen apostle is shown and its home lines are used instead of a random pick", () => {
  localStorage.setItem("trickcal.apostle", JSON.stringify({ apostle: "실비아", personality: null }));
  const screen = lobby("손님", vi.fn(), vi.fn(), undefined, () => 0);
  document.body.append(screen);
  screen.refresh([], catalog);
  expect(screen.querySelector<HTMLImageElement>(".home-apostle")!.alt).toBe("실비아");
  expect(homeLines["실비아"].home).toContain(screen.querySelector(".home-speech")!.textContent);
  localStorage.clear();
});


test("lobby background defaults to the plaza and restores a saved built-in choice", () => {
  const key = "trickcal.lobbyBackground";
  localStorage.setItem(key, "unknown");
  try {
    const screen = lobby("손님", vi.fn());
    screen.querySelector<HTMLButtonElement>("[data-open-options]")!.click();
    const select = document.querySelector<HTMLSelectElement>(".home-background")!;
    const dialog = document.querySelector(".lobby-options-dialog")!;
    expect(dialog.querySelector('.opt-categories [aria-pressed="true"]')!.textContent).toBe("화면");
    dialog.querySelectorAll<HTMLButtonElement>(".opt-categories button")[1].click();
    expect(select.closest("section")!.hidden).toBe(true);
    expect(select.value).toBe("plaza");
    expect(select.options).toHaveLength(3);
    select.value = "lantern-street";
    select.dispatchEvent(new Event("change"));
    expect(screen.querySelector(".home-sky")!.getAttribute("src")).toContain("lantern-street.webp");
    closeOptions();
    const reopened = lobby("손님", vi.fn());
    expect(reopened.querySelector(".home-sky")!.getAttribute("src")).toContain("lantern-street.webp");
    reopened.querySelector<HTMLButtonElement>("[data-open-options]")!.click();
    expect(document.querySelector('.opt-categories [aria-pressed="true"]')!.textContent).toBe("화면");
  } finally {
    closeOptions();
    localStorage.removeItem(key);
  }
});

test("lobby mounts Android app download button before options gear on web browsers and hides it in player-app WebView", async () => {
  const metaBody = {
    available: true,
    filename: "trickcal-mahjong.apk",
    download_url: "/download/trickcal-mahjong.apk",
    version_code: 6,
    version_name: "0.1.11-alpha",
    size_bytes: 7_340_032,
    sha256: "abc123",
    built_at: "2026-12-07T00:00:00Z",
    min_sdk: 26,
    guest_only: true,
  };
  vi.stubGlobal("fetch", vi.fn(async (path: string) => {
    if (path === "/download/meta.json") return new Response(JSON.stringify(metaBody), { status: 200 });
    return new Response(null, { status: 404 });
  }));

  const screen = lobby("손님", vi.fn());
  document.body.append(screen);
  await new Promise(resolve => setTimeout(resolve, 0));

  const optionButtons = [...screen.querySelectorAll<HTMLButtonElement>(".home-options > button")];
  expect(optionButtons.map(b => b.getAttribute("aria-label"))).toEqual(["안드로이드 앱 다운로드", "설정"]);
  optionButtons[0].click();
  expect(document.querySelector(".app-download-dialog h2")?.textContent).toBe("안드로이드 앱 다운로드");
  closeAppDownloadDialog();

  document.body.replaceChildren();
  resetDownloadMetaCache();
  vi.stubGlobal("navigator", {
    userAgent: "Mozilla/5.0 (Linux; Android 14; Pixel 8; wv) TrickcalPlayerApp/0.1.11-alpha (code=6)",
  });
  const webviewScreen = lobby("손님", vi.fn());
  document.body.append(webviewScreen);
  await new Promise(resolve => setTimeout(resolve, 0));
  expect(webviewScreen.querySelector("[data-open-app-download]")).toBeNull();
});
