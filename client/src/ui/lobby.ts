import { apostlePicker, portraitFile } from "./apostle";
import type { ApostleInfo } from "../protocol/ApostleInfo";
import type { BoardRoom } from "../protocol/BoardRoom";
import type { ClientMsg } from "../protocol/ClientMsg";
import type { GameLength } from "../protocol/GameLength";
import type { RoomSettings } from "../protocol/RoomSettings";
import type { ApostleChoice } from "../protocol/ApostleChoice";
import { optionsButton } from "./options";
import { appDownloadIconButton } from "./appDownload";
import { fetchDownloadMeta, isPlayerAppWebView } from "../appEnv";
import { accountPanel } from "./account";
import { getAccount, subscribeAccount } from "../account";
import { loadNickname } from "../nickname";
import { codexButton, setCodexCatalog } from "./codex/codexDialog";
import { BOT_SPEED_LABELS, liveOptions } from "./settings";
import { loadApostleChoice, saveApostleChoice } from "../apostleChoice";
import { apostleLine, linesFor, nextLine } from "../lines";
import {
  cancelMatchmaking,
  fetchMatchmakingStatus,
  formatMatchmakingStatus,
  joinMatchmaking,
  MATCHMAKING_POLL_MS,
  startMatchmakingNow,
  type MatchmakingLength,
} from "../matchmaking";

/** Timer choices offered at room creation (plan 12 task 4). Default 30 + 10. */
export const BASE_SECONDS = [30, 60, 300] as const;
export const BONUS_SECONDS = [5, 10, 15] as const;
export const DEFAULT_SETTINGS: RoomSettings = { base_s: 30, bonus_s: 10, local_yakuman: true };

/** "기본 30초 + 턴당 10초" */
export function timerLabel(settings: Pick<RoomSettings, "base_s" | "bonus_s">): string {
  return `기본 ${settings.base_s}초 + 턴당 ${settings.bonus_s}초`;
}

/** Room info line for the chosen options. */
export function settingsLabel(settings: RoomSettings): string {
  const pace = settings.bot_speed ? ` · 봇 ${BOT_SPEED_LABELS[settings.bot_speed]}` : "";
  return `${timerLabel(settings)} · 로컬 역만 ${settings.local_yakuman ? "켬" : "끔"}${pace}`;
}

const BACKGROUNDS = {
  plaza: "햇살 광장",
  clubroom: "목조 모임방",
  "lantern-street": "등불 거리",
} as const;
const BACKGROUND_KEY = "trickcal.lobbyBackground";

export function lobby(
  name: string, send: (msg: ClientMsg) => void, practice: (msg: ClientMsg) => void = send,
  lastApostle?: string,
  rng: () => number = Math.random,
) {
  const screen = document.createElement("section");
  screen.className = "lobby";
  screen.innerHTML = `
    <img class="home-sky" alt="">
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
      <div class="home-options"></div>
    </header>
    <div class="home-hero" role="button" tabindex="0" aria-label="캐릭터를 눌러 대사 바꾸기" data-hero>
      <img class="home-apostle" src="data:image/gif;base64,R0lGODlhAQABAIAAAAAAAP///yH5BAEAAAAALAAAAAABAAEAAAIBRAA7" alt="" width="352" height="352">
      <p class="home-speech lobby-pitch"></p>
    </div>
    <div class="home-modes lobby-options home-actions">
      <form class="home-create">
        <button class="home-action" data-create aria-describedby="nickname-help">방 만들기</button>
      </form>
      <button class="home-action btn-primary" type="button" data-open-matchmaking aria-haspopup="dialog">자동 매칭</button>
      <button class="home-action" type="button" data-public-rooms aria-haspopup="dialog" aria-controls="public-rooms">공개 방 목록</button>
    </div>
    <div class="home-tools"></div>
    <dialog class="public-dialog panel" aria-modal="true" aria-label="공개 방 목록">
      <h2>공개 방</h2>
      <ul id="public-rooms" class="board-list"></ul>
      <form class="home-join">
        <label for="room-code">방 코드</label>
        <input id="room-code" name="code" maxlength="6" placeholder="6자리" autocomplete="off" autocapitalize="characters" spellcheck="false">
        <button data-join>참가</button>
      </form>
      <p id="practice-help" class="form-help" role="status"></p>
      <div class="apostle-dialog-actions">
        <button type="button" data-practice aria-describedby="nickname-help practice-help">봇과 대전</button>
        <button type="button" data-close-public>닫기</button>
      </div>
    </dialog>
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
    </dialog>
    <dialog class="matchmaking-setup panel" data-matchmaking-setup aria-label="자동 매칭 설정">
      <h2>자동 매칭</h2>
      <div class="home-matchmaking-row">
        <select aria-label="자동 매칭 대국 길이" data-matchmaking-length>
          <option value="hanchan">반장전</option>
          <option value="tonpuu">동풍전</option>
        </select>
        <button type="button" data-matchmaking>매칭 시작</button>
        <form method="dialog"><button type="submit">닫기</button></form>
      </div>
    </dialog>
    <dialog class="matchmaking-dialog panel" aria-modal="true" aria-label="자동 매칭">
      <h2>자동 매칭</h2>
      <p class="matchmaking-status" role="status"></p>
      <p class="form-help matchmaking-error" role="alert"></p>
      <div class="apostle-dialog-actions">
        <button type="button" data-matchmaking-start-now>현재 인원으로 방 입장</button>
        <button type="button" data-matchmaking-cancel>취소</button>
      </div>
    </dialog>`;
  const background = document.createElement("select");
  background.className = "home-background";
  for (const [key, label] of Object.entries(BACKGROUNDS)) background.add(new Option(label, key));
  const backgroundRow = document.createElement("label");
  backgroundRow.className = "opt-row";
  backgroundRow.append("로비 배경", background);
  const backdrop = screen.querySelector<HTMLImageElement>(".home-sky")!;
  try {
    const saved = localStorage.getItem(BACKGROUND_KEY);
    if (saved && Object.hasOwn(BACKGROUNDS, saved)) background.value = saved;
  } catch {
    // The default is still available when storage is blocked.
  }
  const showBackground = () => {
    backdrop.src = import.meta.env.BASE_URL + "art/lobby/" + background.value + ".webp";
  };
  showBackground();
  background.addEventListener("change", () => {
    showBackground();
    try { localStorage.setItem(BACKGROUND_KEY, background.value); } catch {
      // The selection still applies to this view.
    }
  });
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
  const tools = screen.querySelector<HTMLElement>(".home-tools")!;
  const codex = codexButton("yaku");
  codex.setAttribute("aria-label", "도감");
  codex.title = "도감";
  codex.innerHTML = '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 6c-3-2-6-2-9-1v14c3-1 6-1 9 1 3-2 6-2 9-1V5c-3-1-6-1-9 1v14"/></svg>';
  tools.append(codex);
  const homeOptions = screen.querySelector<HTMLElement>(".home-options")!;
  homeOptions.append(optionsButton({ compact: true, lobbyBackground: backgroundRow }));
  if (!isPlayerAppWebView()) {
    void fetchDownloadMeta().then(meta => {
      if (!meta?.available || !screen.isConnected) return;
      if (homeOptions.querySelector("[data-open-app-download]")) return;
      homeOptions.prepend(appDownloadIconButton(meta));
    });
  }
  screen.querySelector(".home-profile")!.after(accountPanel(tools));
  const nickname = screen.querySelector<HTMLInputElement>("[name=nickname]")!;
  const code = screen.querySelector<HTMLInputElement>("[name=code]")!;
  const create = screen.querySelector<HTMLButtonElement>("[data-create]")!;
  const join = screen.querySelector<HTMLButtonElement>("[data-join]")!;
  const practiceButton = screen.querySelector<HTMLButtonElement>("[data-practice]")!;
  const matchmakingSetup = screen.querySelector<HTMLDialogElement>("[data-matchmaking-setup]")!;
  const openMatchmaking = screen.querySelector<HTMLButtonElement>("[data-open-matchmaking]")!;
  openMatchmaking.addEventListener("click", () => {
    if (matchmakingSetup.showModal) matchmakingSetup.showModal();
    else matchmakingSetup.setAttribute("open", "");
  });
  const matchmakingButton = screen.querySelector<HTMLButtonElement>("[data-matchmaking]")!;
  const matchmakingLengthSelect = screen.querySelector<HTMLSelectElement>("[data-matchmaking-length]")!;
  const matchmakingDialog = screen.querySelector<HTMLDialogElement>(".matchmaking-dialog")!;
  const matchmakingStatus = matchmakingDialog.querySelector<HTMLElement>(".matchmaking-status")!;
  const matchmakingError = matchmakingDialog.querySelector<HTMLElement>(".matchmaking-error")!;
  const matchmakingStartNow = matchmakingDialog.querySelector<HTMLButtonElement>("[data-matchmaking-start-now]")!;
  const matchmakingCancel = matchmakingDialog.querySelector<HTMLButtonElement>("[data-matchmaking-cancel]")!;
  const list = screen.querySelector(".board-list")!;
  const boardToggle = screen.querySelector<HTMLButtonElement>("[data-public-rooms]")!;
  const publicDialog = screen.querySelector<HTMLDialogElement>(".public-dialog")!;
  const practicePicker = screen.querySelector<HTMLDialogElement>(".practice-picker")!;
  const closeButton = practicePicker.querySelector<HTMLButtonElement>("[data-close-practice]")!;
  const homeApostle = screen.querySelector<HTMLButtonElement>("[data-home-apostle]")!;
  const apostleDialog = screen.querySelector<HTMLDialogElement>(".apostle-dialog")!;
  const apostleHelp = apostleDialog.querySelector(".apostle-dialog-help")!;
  const heroArt = screen.querySelector<HTMLImageElement>(".home-apostle")!;
  const speech = screen.querySelector<HTMLElement>(".home-speech")!;
  const BLANK_GIF = heroArt.getAttribute("src")!;
  let catalog: ApostleInfo[] = [];
  // Feedback 2026-11-22 item 7: with no chosen apostle, one implemented apostle is featured per visit.
  let featured: string | undefined;
  const speaker = () => chosen?.apostle ?? featured;
  // The character is the speaker's first pose, and its bubble shows one of its home greetings.
  // With no speaker yet (catalog not loaded), both stay hidden: no fixed line, no default art.
  const showHero = () => {
    const name = speaker();
    const file = name && portraitFile(name);
    heroArt.classList.toggle("is-pose", Boolean(file));
    heroArt.style.visibility = file ? "" : "hidden";
    speech.style.visibility = name ? "" : "hidden";
    if (file) {
      heroArt.src = BLANK_GIF;
      heroArt.style.backgroundImage = 'url("' + import.meta.env.BASE_URL + "apostles/poses/" + file + '.webp")';
      heroArt.alt = name!;
    } else {
      heroArt.src = BLANK_GIF;
      heroArt.style.backgroundImage = "";
      heroArt.alt = "";
    }
    speech.textContent = name
      ? apostleLine(name, "home", rng) ?? linesFor(catalog.find(entry => entry.name === name))[0]
      : "";
  };
  const showChosen = () => {
    homeApostle.textContent = chosen ? `사도: ${chosen.apostle}` : "사도 선택";
    showHero();
  };
  showChosen();
  // Rooms start with the defaults; the host changes them in the waiting room (방 설정).
  const selectedLength = (): GameLength => "Hanchan";
  const settings = (): RoomSettings => {
    const speed = liveOptions().botSpeed;
    return speed ? { ...DEFAULT_SETTINGS, bot_speed: speed } : { ...DEFAULT_SETTINGS };
  };
  nickname.value = name;
  // A logged-in account supplies the nickname; logging out restores the saved guest name.
  const useAccountName = () => {
    const account = getAccount();
    nickname.readOnly = account !== null;
    nickname.title = account ? "계정 닉네임입니다. 계정 메뉴에서 바꿀 수 있습니다." : "";
    if (account) nickname.value = account.nickname;
    else if (nickname.readOnly === false && lastAccountName !== null) nickname.value = loadNickname() ?? "";
    lastAccountName = account?.nickname ?? null;
    nickname.dispatchEvent(new Event("input"));
  };
  let lastAccountName: string | null = null;
  let attached = false;
  const unsubscribeAccount = subscribeAccount(() => {
    attached ||= screen.isConnected;
    if (attached && !screen.isConnected) { unsubscribeAccount(); return; }
    useAccountName();
  });
  const closePublic = () => {
    publicDialog.close?.();
    publicDialog.removeAttribute("open");
    boardToggle.focus({ preventScroll: true });
  };
  boardToggle.addEventListener("click", () => {
    if (publicDialog.showModal) publicDialog.showModal();
    else publicDialog.setAttribute("open", "");
  });
  publicDialog.querySelector("[data-close-public]")!.addEventListener("click", closePublic);
  publicDialog.addEventListener("cancel", event => {
    event.preventDefault();
    closePublic();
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
    openMatchmaking.disabled = !valid;
    practiceButton.disabled = !valid || !catalog.length;
    matchmakingButton.disabled = !valid;
    homeApostle.disabled = !catalog.length;
    join.disabled = !valid || !/^[23456789ABCDEFGHJKMNPQRSTUVWXYZ]{6}$/.test(code.value);
    const reason = missing ? "닉네임을 먼저 입력하세요" : "";
    matchmakingButton.title = reason;
    for (const button of [practiceButton, openMatchmaking, create, join]) button.title = reason;
    join.textContent = reason || "참가";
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
    send({ type: "create_room", nickname: nickname.value.trim(), length: selectedLength(), public: true, apostle: chosen, settings: settings() });
  });
  const closePicker = () => {
    practicePicker.close();
    practicePicker.querySelector(".apostle-picker")?.remove();
    practiceButton.setAttribute("aria-expanded", "false");
    boardToggle.focus({ preventScroll: true });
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
    closePublic();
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

  // Auto-matchmaking modal & 1.5s polling (plan: cosmetics-fairytale-matchmaking).
  let activeTicketId: string | null = null;
  let activeLength: MatchmakingLength = "hanchan";
  let pollTimer: ReturnType<typeof setInterval> | null = null;
  let elapsedTimer: ReturnType<typeof setInterval> | null = null;
  let matchStartedAt = 0;
  let lastQueued = 1;
  let lastNeeded = 4;
  let lastWaitSecs = 0;
  let closedMatchmaking = false;
  const stopMatchmakingTimers = () => {
    if (pollTimer !== null) { clearInterval(pollTimer); pollTimer = null; }
    if (elapsedTimer !== null) { clearInterval(elapsedTimer); elapsedTimer = null; }
  };
  const closeMatchmakingDialog = () => {
    stopMatchmakingTimers();
    matchmakingDialog.close?.();
    matchmakingDialog.removeAttribute("open");
  };
  const renderMatchmakingStatus = () => {
    const elapsed = Math.max(lastWaitSecs, Math.floor((Date.now() - matchStartedAt) / 1000));
    matchmakingStatus.textContent = formatMatchmakingStatus(activeLength, {
      queued: lastQueued,
      needed: lastNeeded,
      wait_secs: elapsed,
    });
  };
  const finishMatched = (roomCode: string) => {
    activeTicketId = null;
    closeMatchmakingDialog();
    send({ type: "join_room", code: roomCode, nickname: nickname.value.trim() });
  };
  const cancelActiveMatchmaking = () => {
    closedMatchmaking = true;
    const tid = activeTicketId;
    activeTicketId = null;
    closeMatchmakingDialog();
    openMatchmaking.focus({ preventScroll: true });
    if (tid) void cancelMatchmaking(tid);
  };
  matchmakingButton.addEventListener("click", async () => {
    if (matchmakingButton.disabled) return;
    if (matchmakingSetup.open) {
      matchmakingSetup.close?.();
      matchmakingSetup.removeAttribute("open");
    }
    stopMatchmakingTimers();
    activeTicketId = null;
    closedMatchmaking = false;
    activeLength = matchmakingLengthSelect.value === "tonpuu" ? "tonpuu" : "hanchan";
    matchStartedAt = Date.now();
    lastQueued = 1;
    lastNeeded = 4;
    lastWaitSecs = 0;
    matchmakingError.textContent = "";
    matchmakingStartNow.disabled = true;
    renderMatchmakingStatus();
    if (matchmakingDialog.showModal) matchmakingDialog.showModal();
    else matchmakingDialog.setAttribute("open", "");
    try {
      const res = await joinMatchmaking(activeLength, nickname.value.trim());
      if (closedMatchmaking) {
        if (res.ticket_id) void cancelMatchmaking(res.ticket_id);
        return;
      }
      if (res.status === "matched" && res.code) {
        finishMatched(res.code);
        return;
      }
      activeTicketId = res.ticket_id;
      lastQueued = res.queued;
      lastNeeded = res.needed;
      lastWaitSecs = res.wait_secs;
      matchmakingStartNow.disabled = false;
      renderMatchmakingStatus();
      elapsedTimer = setInterval(renderMatchmakingStatus, 1000);
      pollTimer = setInterval(async () => {
        if (!activeTicketId || closedMatchmaking || (attached && !screen.isConnected)) {
          stopMatchmakingTimers();
          return;
        }
        try {
          const next = await fetchMatchmakingStatus(activeTicketId);
          if (!activeTicketId || closedMatchmaking) return;
          if (!next) {
            stopMatchmakingTimers();
            activeTicketId = null;
            matchmakingStartNow.disabled = true;
            matchmakingError.textContent = "매칭 대기 상태가 만료되었습니다.";
            return;
          }
          if (next.status === "matched" && next.code) {
            finishMatched(next.code);
            return;
          }
          lastQueued = next.queued;
          lastNeeded = next.needed;
          lastWaitSecs = next.wait_secs;
          renderMatchmakingStatus();
        } catch {
          // Keep polling on transient network errors until server expires the ticket.
        }
      }, MATCHMAKING_POLL_MS);
    } catch {
      stopMatchmakingTimers();
      matchmakingError.textContent = "자동 매칭 연결에 실패했습니다.";
    }
  });
  matchmakingStartNow.addEventListener("click", async () => {
    if (!activeTicketId || matchmakingStartNow.disabled) return;
    matchmakingStartNow.disabled = true;
    matchmakingError.textContent = "";
    try {
      const res = await startMatchmakingNow(activeTicketId);
      if (res && res.status === "matched" && res.code) {
        finishMatched(res.code);
        return;
      }
      matchmakingStartNow.disabled = false;
      matchmakingError.textContent = "방 입장에 실패했습니다.";
    } catch {
      matchmakingStartNow.disabled = false;
      matchmakingError.textContent = "방 입장에 실패했습니다.";
    }
  });
  matchmakingCancel.addEventListener("click", cancelActiveMatchmaking);
  matchmakingDialog.addEventListener("cancel", event => {
    event.preventDefault();
    cancelActiveMatchmaking();
  });
  // Clicking the home character changes its speech-bubble line (public-test request).
  const hero = screen.querySelector<HTMLElement>("[data-hero]")!;
  speech.setAttribute("aria-live", "polite");
  const speak = () => {
    const name = speaker();
    if (!name) return;
    const apostle = catalog.find(entry => entry.name === name);
    speech.textContent = nextLine(linesFor(apostle), speech.textContent ?? "");
    speech.classList.remove("is-new");
    void speech.offsetWidth;
    speech.classList.add("is-new");
  };
  hero.addEventListener("click", speak);
  hero.addEventListener("keydown", event => {
    if (event.key !== "Enter" && event.key !== " ") return;
    event.preventDefault();
    speak();
  });

  function refresh(rooms: BoardRoom[], apostles: ApostleInfo[]): void {
    catalog = apostles;
    setCodexCatalog(apostles);
    if (!featured && !chosen) {
      // Implemented apostles: a portrait and written home lines (21 in the client data).
      const pool = apostles.filter(entry => Boolean(portraitFile(entry.name)) && apostleLine(entry.name, "home", () => 0) !== null);
      if (pool.length) {
        featured = pool[Math.floor(rng() * pool.length) % pool.length].name;
        showHero();
      }
    }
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
  if (getAccount()) useAccountName();
  return Object.assign(screen, { refresh });
}
