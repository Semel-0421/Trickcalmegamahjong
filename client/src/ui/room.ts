import { abilityCard, apostlePicker, personalityNames, portrait, portraitFile } from "./apostle";
import type { ApostleInfo } from "../protocol/ApostleInfo";
import type { ClientMsg } from "../protocol/ClientMsg";
import type { RoomInfo } from "../protocol/RoomInfo";
import type { Seat } from "../protocol/Seat";
import { showToast } from "../toast";
import { optionsButton } from "./options";
import { BASE_SECONDS, BONUS_SECONDS, DEFAULT_SETTINGS, settingsLabel } from "./lobby";
import { BOT_SPEED_LABELS } from "./settings";
import type { BotSpeed } from "../protocol/BotSpeed";
import type { GameLength } from "../protocol/GameLength";

export function seatName(room: RoomInfo | undefined, seat: Seat): string {
  const info = room?.seats[seat];
  if (info?.kind === "bot") return `봇 ${seat + 1}`;
  return info?.nickname ?? (info?.kind === "empty" ? "빈자리" : `${seat + 1}번 좌석`);
}

export function roomScreen(
  room: RoomInfo, seat: Seat | undefined, send: (msg: ClientMsg) => boolean | void, catalog: ApostleInfo[] = [], back?: () => void,
): HTMLElement {
  const screen = document.createElement("section");
  screen.className = "panel room";
  screen.innerHTML = `
    <div class="room-head"><h1>대국 준비</h1></div>
    <div class="room-code"><strong></strong><button type="button">코드 복사</button></div>
    <ol class="room-seats" aria-label="좌석"></ol>
    <p class="room-settings"></p>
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
  screen.querySelector(".room-head")!.append(screen.querySelector(".room-code")!, optionsButton());
  const mode = `${room.length === "Tonpuu" ? "동풍전" : "반장전"} · ${room.public ? "공개 방" : "비공개 방"}`;
  screen.querySelector(".room-settings")!.textContent =
    `${mode}${
      room.settings ? ` · ${settingsLabel(room.settings)}` : ""} · 빈자리는 시작할 때 봇이 채웁니다.`;
  const seats = screen.querySelector("ol")!;
  const canChoose = seat !== undefined && !room.locked && !room.started && catalog.length > 0;
  room.seats.forEach((info, index) => {
    // Waiting room: four illustration slots left to right; "?" until an apostle is chosen (public test).
    const item = document.createElement("li");
    item.className = "room-seat";
    if (info.kind === "empty") item.classList.add("is-empty");
    if (index === seat) item.classList.add("is-me");
    const apostle = catalog.find(entry => entry.name === info.apostle);
    const art = document.createElement("div");
    art.className = "room-seat-art";
    const file = apostle && portraitFile(apostle.name);
    if (file) {
      // No LD illustrations ship yet: show the first pose of the 4x4 pose sheet, enlarged.
      const image = document.createElement("span");
      image.className = "room-seat-pose";
      image.setAttribute("role", "img");
      image.setAttribute("aria-label", apostle.name);
      image.style.backgroundImage = 'url("' + import.meta.env.BASE_URL + "apostles/poses/" + file + '.webp")';
      art.append(image);
    } else {
      art.textContent = "?";
      art.setAttribute("aria-label", "사도 미선택");
    }
    const name = document.createElement("p");
    name.className = "room-seat-name";
    name.textContent = seatName(room, index) + (index === room.host ? " · 방장" : "");
    if (index === seat && canChoose) {
      const open = document.createElement("button");
      open.type = "button";
      open.className = "room-apostle-trigger";
      open.dataset.openRoomApostle = "";
      open.setAttribute("aria-haspopup", "dialog");
      open.setAttribute("aria-label", apostle ? `내 사도 변경 · ${apostle.name}` : "내 사도 선택");
      const label = document.createElement("span");
      label.textContent = apostle ? "사도 변경" : "사도 선택";
      open.append(art, label);
      item.append(open, name);
    } else {
      item.append(art, name);
    }
    if (apostle) {
      const title = document.createElement("p");
      title.className = "seat-apostle";
      title.append(portrait(apostle), ` ${apostle.name}`);
      if (info.personality) title.append(` · ${personalityNames[info.personality]}`);
      const more = document.createElement("details");
      more.className = "room-seat-ability";
      const summary = document.createElement("summary");
      summary.textContent = apostle.ability_name;
      more.append(summary, abilityCard(apostle));
      item.append(title, more);
    }
    seats.append(item);
  });
  const start = screen.querySelector(".room-start")!;
  if (seat === room.host && !room.started) {
    const button = document.createElement("button");
    button.textContent = "시작";
    button.classList.add("btn-primary");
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
    } else if (!room.locked) {
      const summary = document.createElement("p");
      summary.className = "ready-summary";
      summary.textContent = `${mode} · 빈자리는 봇이 채웁니다.`;
      start.append(summary);
    }
  } else if (!room.started) {
    start.textContent = "방장이 시작하기를 기다리는 중";
  }
  if (back && !room.started) {
    const exit = document.createElement("button");
    exit.type = "button";
    exit.dataset.leave = "";
    exit.textContent = "방 나가기";
    exit.classList.add("btn-text");
    // window.confirm is always "cancel" inside the Android WebView, so the host confirms in-page.
    let armed = seat !== room.host;
    exit.addEventListener("click", () => {
      if (!armed) {
        armed = true;
        exit.textContent = "한 번 더 누르면 나가기";
        return;
      }
      back();
    });
    screen.querySelector(".room-code")!.append(exit);
  }
  if (seat === room.host && !room.started && !room.locked) {
    const [settingsButton, settingsDialog] = roomSettingsControls(room, send);
    screen.querySelector(".room-head")!.append(settingsButton);
    screen.append(settingsDialog);
  }
  if (room.locked) {
    const notice = document.createElement("p");
    notice.textContent = "탁이 찼습니다. 사도를 바꿀 수 없습니다.";
    start.append(notice);
  } else if (canChoose) {
    const dialog = document.createElement("dialog");
    dialog.className = "panel room-picker";
    dialog.setAttribute("aria-label", "내 사도 선택");
    dialog.innerHTML = `
      <button type="button" data-close-room-apostle>닫기</button>`;
    const open = screen.querySelector<HTMLButtonElement>("[data-open-room-apostle]")!;
    const close = dialog.querySelector<HTMLButtonElement>("[data-close-room-apostle]")!;
    const picker = apostlePicker(catalog, choice => {
      if (send({ type: "choose_apostle", ...choice }) !== false) {
        const current = picker.closest("dialog");
        if (current?.open) current.close();
      }
    });
    dialog.append(picker);
    open.addEventListener("click", () => dialog.showModal());
    close.addEventListener("click", () => dialog.close());
    dialog.addEventListener("close", () => open.focus({ preventScroll: true }));
    screen.append(dialog);
  }
  return screen;
}

/** Host's "방 설정" button (bottom right) and its popup: length, timer, public, local yakuman. */
function roomSettingsControls(room: RoomInfo, send: (msg: ClientMsg) => void): HTMLElement[] {
  const current = room.settings ?? DEFAULT_SETTINGS;
  const open = document.createElement("button");
  open.type = "button";
  open.className = "room-settings-button";
  open.dataset.roomSettings = "";
  open.setAttribute("aria-haspopup", "dialog");
  open.textContent = "방 설정";
  const dialog = document.createElement("dialog");
  dialog.className = "room-settings-dialog panel";
  dialog.setAttribute("aria-label", "방 설정");
  const radios = (name: string, values: readonly (string | number)[], label: (v: string | number) => string, checked: string | number) =>
    `<fieldset class="home-seg" aria-label="${name}"><legend>${name}</legend>${values.map(v =>
      `<label><input type="radio" name="${name}" value="${v}"${v === checked ? " checked" : ""}> ${label(v)}</label>`).join("")}</fieldset>`;
  dialog.innerHTML = `
    <form method="dialog">
      <h2>방 설정</h2>
      ${radios("대국 길이", ["Hanchan", "Tonpuu"], v => (v === "Tonpuu" ? "동풍전" : "반장전"), room.length)}
      ${radios("기본 시간", BASE_SECONDS, v => `${v}초`, current.base_s)}
      ${radios("턴당 추가 시간", BONUS_SECONDS, v => `+${v}초`, current.bonus_s)}
      ${radios("봇 속도", Object.keys(BOT_SPEED_LABELS), v => BOT_SPEED_LABELS[v as BotSpeed], current.bot_speed ?? "normal")}
      <label class="home-check"><input type="checkbox" role="switch" name="public"${room.public ? " checked" : ""}> 공개 방</label>
      <label class="home-check"><input type="checkbox" role="switch" name="local_yakuman"${current.local_yakuman ? " checked" : ""}> 로컬 역만 11종</label>
      <p class="form-help">로컬 역만: 인화·석상삼년·대차륜 등 11종의 지역 역만을 인정할지 정합니다.</p>
      <div class="apostle-dialog-actions">
        <button type="submit" data-room-settings-ok>확인</button>
        <button type="button" data-room-settings-close>닫기</button>
      </div>
    </form>`;
  const value = (name: string) => dialog.querySelector<HTMLInputElement>(`[name="${name}"]:checked`)!.value;
  const close = () => {
    dialog.close?.();
    dialog.removeAttribute("open");
  };
  open.addEventListener("click", () => {
    if (dialog.showModal) dialog.showModal();
    else dialog.setAttribute("open", "");
  });
  dialog.querySelector("[data-room-settings-close]")!.addEventListener("click", close);
  dialog.querySelector("form")!.addEventListener("submit", event => {
    event.preventDefault();
    const speed = value("봇 속도") as BotSpeed;
    send({
      type: "update_room",
      length: value("대국 길이") as GameLength,
      public: dialog.querySelector<HTMLInputElement>("[name=public]")!.checked,
      settings: {
        base_s: Number(value("기본 시간")),
        bonus_s: Number(value("턴당 추가 시간")),
        local_yakuman: dialog.querySelector<HTMLInputElement>("[name=local_yakuman]")!.checked,
        ...(speed !== "normal" || current.bot_speed ? { bot_speed: speed } : {}),
      },
    });
    close();
  });
  return [open, dialog];
}
