import { abilityCard, apostlePicker, personalityNames, portrait } from "./apostle";
import type { ApostleInfo } from "../protocol/ApostleInfo";
import type { ClientMsg } from "../protocol/ClientMsg";
import type { RoomInfo } from "../protocol/RoomInfo";
import type { Seat } from "../protocol/Seat";
import { showToast } from "../toast";
import { settingsLabel } from "./lobby";

export function seatName(room: RoomInfo | undefined, seat: Seat): string {
  const info = room?.seats[seat];
  if (info?.kind === "bot") return `봇 ${seat + 1}`;
  return info?.nickname ?? (info?.kind === "empty" ? "빈자리" : `${seat + 1}번 좌석`);
}

export function roomScreen(
  room: RoomInfo, seat: Seat | undefined, send: (msg: ClientMsg) => void, catalog: ApostleInfo[] = [], back?: () => void,
): HTMLElement {
  const screen = document.createElement("section");
  screen.className = "panel room";
  screen.innerHTML = `
    <h1>대국 준비</h1>
    <div class="room-code"><strong></strong><button type="button">코드 복사</button></div>
    <ol class="room-seats" aria-label="좌석"></ol>
    <p class="room-settings"></p>
    <div class="room-start"></div>
    <div class="room-picker"></div>`;
  screen.querySelector("strong")!.textContent = room.code;
  screen.querySelector("button")!.addEventListener("click", async () => {
    try {
      await navigator.clipboard.writeText(room.code);
      showToast("방 코드를 복사했습니다.");
    } catch {
      showToast("방 코드를 복사할 수 없습니다.");
    }
  });
  screen.querySelector(".room-settings")!.textContent =
    `${room.length === "Tonpuu" ? "동풍전" : "반장전"} · ${room.public ? "공개 방" : "비공개 방"}${
      room.settings ? ` · ${settingsLabel(room.settings)}` : ""} · 빈자리는 시작할 때 봇이 채웁니다.`;
  const seats = screen.querySelector("ol")!;
  room.seats.forEach((info, index) => {
    const item = document.createElement("li");
    item.textContent = seatName(room, index) + (index === room.host ? " · 방장" : "");
    const apostle = catalog.find(entry => entry.name === info.apostle);
    if (apostle) {
      const title = document.createElement("p");
      title.className = "seat-apostle";
      title.append(portrait(apostle), ` ${apostle.name}`);
      if (info.personality) title.append(` · ${personalityNames[info.personality]}`);
      item.append(title, abilityCard(apostle));
    }
    seats.append(item);
  });
  const start = screen.querySelector(".room-start")!;
  if (seat === room.host && !room.started) {
    const button = document.createElement("button");
    button.textContent = "시작";
    button.dataset.start = "";
    button.addEventListener("click", () => send({ type: "start_game" }));
    const missing = room.seats.some(info => info.kind === "human" && !info.apostle);
    const missingPersonality = room.seats.some(info => info.kind === "human" && !info.personality);
    button.disabled = room.locked || missing || missingPersonality;
    start.append(button);
    if (missing || missingPersonality) {
      const names = room.seats.flatMap((info, index) =>
        info.kind === "human" && (missing ? !info.apostle : !info.personality) ? [seatName(room, index)] : []);
      const reason = document.createElement("p");
      reason.dataset.startHint = "";
      reason.textContent = missing
        ? `모든 참가자가 사도를 골라야 합니다. ${names.join(", ")}`
        : `공명 사도의 성격을 골라 주세요. ${names.join(", ")}`;
      start.append(reason);
    }
  } else if (!room.started) {
    start.textContent = "방장이 시작하기를 기다리는 중";
  }
  if (back && !room.started) {
    const exit = document.createElement("button");
    exit.type = "button";
    exit.dataset.leave = "";
    exit.textContent = "방 나가기";
    exit.addEventListener("click", () => {
      if (seat === room.host && !window.confirm("로비로 돌아갈까요?")) return;
      back();
    });
    screen.querySelector(".room-code")!.append(exit);
  }
  const picker = screen.querySelector(".room-picker")!;
  if (room.locked) {
    picker.textContent = "탁이 찼습니다. 사도를 바꿀 수 없습니다.";
  } else if (seat !== undefined && catalog.length) {
    picker.append(apostlePicker(catalog, choice => send({ type: "choose_apostle", ...choice })));
  }
  return screen;
}
