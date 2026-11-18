import { afterEach, expect, test, vi } from "vitest";
import { lobby } from "./lobby";
import { roomScreen } from "./room";
import type { RoomInfo } from "../protocol/RoomInfo";

afterEach(() => document.body.replaceChildren());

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
  screen.querySelector<HTMLInputElement>("[value=Tonpuu]")!.click();
  screen.querySelector<HTMLButtonElement>("[data-create]")!.click();
  expect(send).toHaveBeenCalledWith({ type: "create_room", nickname: "손님", length: "Tonpuu", public: false, apostle: null });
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
    code: "ABC234", host: 0, started: false, public: false, locked: false, length: "Tonpuu",
    seats: [{ nickname: "방장", kind: "human", apostle: null, personality: null }, empty, empty, empty],
  };
  const send = vi.fn();
  const host = roomScreen(room, 0, send);
  host.querySelector<HTMLButtonElement>("[data-start]")!.click();
  expect(send).toHaveBeenCalledWith({ type: "start_game" });
  expect(roomScreen(room, 1, send).querySelector("[data-start]")).toBeNull();
  expect(roomScreen(room, 1, send).textContent).toContain("방장이 시작하기를 기다리는 중");
});

test("practice_sends_create_room_via_practice", () => {
  const send = vi.fn();
  const practice = vi.fn();
  const screen = lobby("손님", send, practice);
  document.body.append(screen);
  screen.querySelector<HTMLInputElement>("[value=Tonpuu]")!.click();
  screen.querySelector<HTMLButtonElement>("[data-practice]")!.click();
  expect(practice).toHaveBeenCalledWith({ type: "create_room", nickname: "손님", length: "Tonpuu", public: false, apostle: null });
  expect(send).not.toHaveBeenCalled();
});

test("practice_disabled_without_nickname", () => {
  const screen = lobby("", vi.fn(), vi.fn());
  expect(screen.querySelector<HTMLButtonElement>("[data-practice]")!.disabled).toBe(true);
});
