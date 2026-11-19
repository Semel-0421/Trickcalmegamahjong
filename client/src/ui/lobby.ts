import { apostlePicker, portraitFile } from "./apostle";
import type { ApostleInfo } from "../protocol/ApostleInfo";
import type { BoardRoom } from "../protocol/BoardRoom";
import type { ClientMsg } from "../protocol/ClientMsg";
import type { GameLength } from "../protocol/GameLength";
import type { RoomSettings } from "../protocol/RoomSettings";
import type { ApostleChoice } from "../protocol/ApostleChoice";
import { loadApostleChoice, saveApostleChoice } from "../apostleChoice";

/** Timer choices offered at room creation (plan 12 task 4). Default 30 + 10. */
export const BASE_SECONDS = [30, 60, 300] as const;
export const BONUS_SECONDS = [5, 10, 15] as const;

/** "기본 30초 + 턴당 10초" */
export function timerLabel(settings: Pick<RoomSettings, "base_s" | "bonus_s">): string {
  return `기본 ${settings.base_s}초 + 턴당 ${settings.bonus_s}초`;
}

/** Room info line for the chosen options. */
export function settingsLabel(settings: RoomSettings): string {
  return `${timerLabel(settings)} · 로컬 역만 ${settings.local_yakuman ? "켬" : "끔"}`;
}

export function lobby(
  name: string, send: (msg: ClientMsg) => void, practice: (msg: ClientMsg) => void = send,
  lastApostle?: string,
) {
  const screen = document.createElement("section");
  screen.className = "lobby";
  screen.innerHTML = `
    <div class="home-sky" aria-hidden="true"><div class="home-tree"></div></div>
    <header class="home-top">
      <div class="home-profile">
        <div class="home-avatar" aria-hidden="true"></div>
        <div class="home-name">
          <label for="nickname">닉네임</label>
          <input id="nickname" name="nickname" placeholder="1~12자" autocomplete="nickname" aria-describedby="nickname-help">
          <button type="button" class="home-apostle-button" data-home-apostle aria-haspopup="dialog" aria-expanded="false">사도 선택</button>
        </div>
        <p id="nickname-help" class="form-help home-help"></p>
      </div>
      <h1 class="home-title">트릭컬 메가 마작</h1>
    </header>
    <div class="home-hero">
      <img class="home-apostle" src="/art/apostles/daya/clips/idle.webp" alt="" width="352" height="352">
      <p class="home-speech lobby-pitch">교주님, 오늘도 한 판 해요!</p>
    </div>
    <div class="home-modes lobby-options">
      <section class="home-card home-practice">
        <h2>봇과 바로 대국 <span class="home-practice-length"></span></h2>
        <p>사도를 고르고 지금 바로 시작합니다.</p>
        <button type="button" data-practice aria-describedby="practice-help">사도 고르고 시작</button>
        <p id="practice-help" class="form-help" role="status"></p>
      </section>
      <form class="home-card home-create">
        <h2>방 만들기</h2>
        <fieldset aria-label="대국 길이" class="home-seg">
          <label><input type="radio" name="length" value="Hanchan" checked> 반장전</label>
          <label><input type="radio" name="length" value="Tonpuu"> 동풍전</label>
        </fieldset>
        <fieldset aria-label="기본 시간" class="home-seg home-timer">
          ${BASE_SECONDS.map(s => `<label><input type="radio" name="base" value="${s}"${s === 30 ? " checked" : ""}> ${s}초</label>`).join("")}
        </fieldset>
        <fieldset aria-label="턴당 추가 시간" class="home-seg home-timer">
          ${BONUS_SECONDS.map(s => `<label><input type="radio" name="bonus" value="${s}"${s === 10 ? " checked" : ""}> +${s}초</label>`).join("")}
        </fieldset>
        <label class="home-check"><input type="checkbox" role="switch" name="public" checked> 공개 방</label>
        <label class="home-check"><input type="checkbox" role="switch" name="local_yakuman" checked> 로컬 역만 11종</label>
        <button data-create>방 만들기</button>
      </form>
      <form class="home-card home-join">
        <h2>방 참가</h2>
        <label for="room-code">방 코드</label>
        <input id="room-code" name="code" maxlength="6" placeholder="6자리" autocomplete="off" autocapitalize="characters" spellcheck="false">
        <button data-join>참가</button>
      </form>
      <section class="home-card home-board board-panel" aria-label="공개 방 목록">
        <h2>공개 방</h2>
        <button type="button" aria-controls="public-rooms" aria-expanded="false"></button>
        <ul id="public-rooms" class="board-list"></ul>
      </section>
    </div>
    <dialog class="practice-picker panel" role="dialog" aria-modal="true" aria-label="사도 선택">
      <button type="button" data-close-practice>닫기</button>
    </dialog>
    <dialog class="apostle-dialog panel" aria-modal="true" aria-label="내 사도 선택">
      <div class="apostle-dialog-body"></div>
      <p class="form-help apostle-dialog-help" role="status"></p>
      <div class="apostle-dialog-actions">
        <button type="button" data-apostle-ok>확인</button>
        <button type="button" data-apostle-close>닫기</button>
      </div>
    </dialog>`;
  let chosen: ApostleChoice | null = loadApostleChoice();
  const setAvatar = (name: string | undefined) => {
    const icon = name && portraitFile(name);
    const avatar = screen.querySelector(".home-avatar")!;
    if (!icon) return;
    const image = document.createElement("img");
    image.alt = "";
    image.addEventListener("error", () => image.remove(), { once: true });
    image.src = import.meta.env.BASE_URL + "apostles/portraits/" + icon + ".webp";
    avatar.replaceChildren(image);
  };
  setAvatar(chosen?.apostle ?? lastApostle);
  const nickname = screen.querySelector<HTMLInputElement>("[name=nickname]")!;
  const code = screen.querySelector<HTMLInputElement>("[name=code]")!;
  const create = screen.querySelector<HTMLButtonElement>("[data-create]")!;
  const join = screen.querySelector<HTMLButtonElement>("[data-join]")!;
  const practiceButton = screen.querySelector<HTMLButtonElement>("[data-practice]")!;
  const publicRoom = screen.querySelector<HTMLInputElement>("[name=public]")!;
  const list = screen.querySelector(".board-list")!;
  const boardToggle = screen.querySelector<HTMLButtonElement>("[aria-controls=public-rooms]")!;
  const practicePicker = screen.querySelector("dialog")!;
  const closeButton = practicePicker.querySelector<HTMLButtonElement>("[data-close-practice]")!;
  const homeApostle = screen.querySelector<HTMLButtonElement>("[data-home-apostle]")!;
  const apostleDialog = screen.querySelector<HTMLDialogElement>(".apostle-dialog")!;
  const apostleHelp = apostleDialog.querySelector(".apostle-dialog-help")!;
  const showChosen = () => {
    homeApostle.textContent = chosen ? `사도: ${chosen.apostle}` : "사도 선택";
  };
  showChosen();
  const lengthLabel = screen.querySelector(".home-practice-length")!;
  const selectedLength = () => create.form!.querySelector<HTMLInputElement>("[name=length]:checked")!.value as GameLength;
  const settings = (): RoomSettings => ({
    base_s: Number(create.form!.querySelector<HTMLInputElement>("[name=base]:checked")!.value),
    bonus_s: Number(create.form!.querySelector<HTMLInputElement>("[name=bonus]:checked")!.value),
    local_yakuman: create.form!.querySelector<HTMLInputElement>("[name=local_yakuman]")!.checked,
  });
  const updateLength = () => { lengthLabel.textContent = selectedLength() === "Tonpuu" ? "동풍전" : "반장전"; };
  screen.querySelector(".home-seg")!.addEventListener("change", updateLength);
  updateLength();
  let catalog: ApostleInfo[] = [];
  nickname.value = name;
  boardToggle.addEventListener("click", () => {
    boardToggle.setAttribute("aria-expanded", String(boardToggle.getAttribute("aria-expanded") === "false"));
  });

  const validate = () => {
    const size = Array.from(nickname.value.trim()).length;
    const missing = size === 0;
    const valid = size >= 1 && size <= 12 && !/\p{Cc}/u.test(nickname.value);
    const help = missing
      ? "닉네임을 입력하면 시작할 수 있습니다."
      : "닉네임을 1~12자로 입력해 주세요.";
    screen.querySelector("#nickname-help")!.textContent = valid ? "" : help;
    screen.querySelector("#practice-help")!.textContent = !missing && !catalog.length ? "사도 목록을 기다리는 중입니다." : "";
    screen.classList.toggle("home-needs-nickname", missing);
    create.disabled = !valid;
    practiceButton.disabled = !valid || !catalog.length;
    homeApostle.disabled = !catalog.length;
    join.disabled = !valid || !/^[23456789ABCDEFGHJKMNPQRSTUVWXYZ]{6}$/.test(code.value);
    const reason = missing ? "닉네임을 먼저 입력하세요" : "";
    const practiceLabel = chosen && catalog.some(entry => entry.name === chosen!.apostle)
      ? `${chosen.apostle}로 시작` : "사도 고르고 시작";
    for (const [button, label] of [[practiceButton, practiceLabel], [create, "방 만들기"], [join, "참가"]] as const) {
      button.title = reason;
      button.textContent = reason || label;
    }
    for (const button of list.querySelectorAll<HTMLButtonElement>("button")) {
      button.disabled = !valid;
      button.title = reason;
      button.textContent = reason || "참가";
    }
  };
  nickname.addEventListener("input", validate);
  code.addEventListener("input", () => {
    code.value = code.value.toUpperCase().slice(0, 6);
    validate();
  });
  create.form!.addEventListener("submit", event => {
    event.preventDefault();
    if (create.disabled) return;
    send({ type: "create_room", nickname: nickname.value.trim(), length: selectedLength(), public: publicRoom.checked, apostle: chosen, settings: settings() });
  });
  const closePicker = () => {
    practicePicker.close();
    practicePicker.querySelector(".apostle-picker")?.remove();
    practiceButton.setAttribute("aria-expanded", "false");
    practiceButton.focus({ preventScroll: true });
  };
  closeButton.addEventListener("click", closePicker);
  practicePicker.addEventListener("keydown", event => {
    if (event.key !== "Escape") return;
    event.preventDefault();
    closePicker();
  });
  practicePicker.addEventListener("cancel", event => {
    event.preventDefault();
    closePicker();
  });
  const closeApostleDialog = () => {
    apostleDialog.close?.();
    apostleDialog.removeAttribute("open");
    apostleDialog.querySelector(".apostle-picker")?.remove();
    homeApostle.setAttribute("aria-expanded", "false");
    homeApostle.focus({ preventScroll: true });
  };
  homeApostle.addEventListener("click", () => {
    if (homeApostle.disabled) return;
    const picker = apostlePicker(catalog, choice => {
      chosen = choice;
      saveApostleChoice(choice);
      setAvatar(choice.apostle);
      showChosen();
      validate();
      closeApostleDialog();
    });
    apostleHelp.textContent = "";
    apostleDialog.querySelector(".apostle-dialog-body")!.replaceChildren(picker);
    if (apostleDialog.showModal) apostleDialog.showModal();
    else apostleDialog.setAttribute("open", "");
    homeApostle.setAttribute("aria-expanded", "true");
    picker.querySelector("input")?.focus();
  });
  apostleDialog.querySelector("[data-apostle-ok]")!.addEventListener("click", () => {
    const inner = apostleDialog.querySelector<HTMLButtonElement>(".apostle-selection [data-select-apostle]");
    if (!inner || inner.disabled) {
      apostleHelp.textContent = "사도를 고른 뒤 확인을 눌러 주세요.";
      return;
    }
    inner.click();
  });
  apostleDialog.querySelector("[data-apostle-close]")!.addEventListener("click", closeApostleDialog);
  apostleDialog.addEventListener("cancel", event => {
    event.preventDefault();
    closeApostleDialog();
  });
  practiceButton.addEventListener("click", () => {
    if (practiceButton.disabled) return;
    const length = selectedLength();
    // A home-screen apostle skips the picker (plan 12 task 10).
    if (chosen && catalog.some(entry => entry.name === chosen!.apostle)) {
      practice({ type: "create_room", nickname: nickname.value.trim(), length, public: false, apostle: chosen, settings: settings() });
      return;
    }
    const picker = apostlePicker(catalog, apostle => {
      validate();
      if (practiceButton.disabled) return;
      practice({ type: "create_room", nickname: nickname.value.trim(), length, public: false, apostle, settings: settings() });
      closePicker();
    });
    practicePicker.append(picker);
    practicePicker.showModal();
    practiceButton.setAttribute("aria-expanded", "true");
    picker.querySelector("input")?.focus();
  });
  join.form!.addEventListener("submit", event => {
    event.preventDefault();
    if (!join.disabled) send({ type: "join_room", nickname: nickname.value.trim(), code: code.value });
  });
  function refresh(rooms: BoardRoom[], apostles: ApostleInfo[]): void {
    catalog = apostles;
    boardToggle.textContent = `공개 방 ${rooms.length}개`;
    const rows = rooms.map(room => {
      const row = document.createElement("li");
      const summary = document.createElement("span");
      summary.textContent = `${room.code} · ${room.host} · ${room.length === "Tonpuu" ? "동풍전" : "반장전"} · ${room.humans}/4`;
      const button = document.createElement("button");
      button.type = "button";
      button.textContent = "참가";
      button.dataset.boardCode = room.code;
      button.setAttribute("aria-label", `${room.code} 방 참가`);
      button.addEventListener("click", () => {
        send({ type: "join_room", nickname: nickname.value.trim(), code: room.code });
      });
      row.append(summary, button);
      return row;
    });
    const empty = document.createElement("li");
    empty.className = "board-empty";
    empty.textContent = "열린 방이 없습니다";
    list.replaceChildren(...(rows.length ? rows : [empty]));
    validate();
  }

  practiceButton.setAttribute("aria-expanded", "false");
  practiceButton.setAttribute("aria-haspopup", "dialog");
  refresh([], []);
  return Object.assign(screen, { refresh });
}
