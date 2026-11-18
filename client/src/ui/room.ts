import type { ClientMsg } from "../protocol/ClientMsg";
import type { RoomInfo } from "../protocol/RoomInfo";
import type { Seat } from "../protocol/Seat";
import { showToast } from "../toast";

export function seatName(room: RoomInfo | undefined, seat: Seat): string {
  const info = room?.seats[seat];
  return info?.nickname ?? (info?.kind === "bot" ? "봇" : info?.kind === "empty" ? "빈자리" : `${seat + 1}번 좌석`);
}

export function roomScreen(room: RoomInfo, seat: Seat | undefined, send: (msg: ClientMsg) => void): HTMLElement {
  const screen = document.createElement("section");
  screen.className = "panel room";
  screen.innerHTML = `
    <h1>대국 준비</h1>
    <div class="room-code"><strong></strong><button type="button">코드 복사</button></div>
    <ol class="room-seats" aria-label="좌석"></ol>
    <div class="room-start"></div>`;
  screen.querySelector("strong")!.textContent = room.code;
  screen.querySelector("button")!.addEventListener("click", async () => {
    try {
      await navigator.clipboard.writeText(room.code);
      showToast("방 코드를 복사했습니다.");
    } catch {
      showToast("방 코드를 복사할 수 없습니다.");
    }
  });
  const seats = screen.querySelector("ol")!;
  room.seats.forEach((_, index) => {
    const item = document.createElement("li");
    item.textContent = seatName(room, index) + (index === room.host ? " · 방장" : "");
    seats.append(item);
  });
  const start = screen.querySelector(".room-start")!;
  if (seat === room.host && !room.started) {
    const button = document.createElement("button");
    button.textContent = "시작";
    button.dataset.start = "";
    button.addEventListener("click", () => send({ type: "start_game" }));
    start.append(button);
  } else if (!room.started) {
    start.textContent = "방장이 시작하기를 기다리는 중";
  }
  return screen;
}
