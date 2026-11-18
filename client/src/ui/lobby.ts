import type { ClientMsg } from "../protocol/ClientMsg";
import type { GameLength } from "../protocol/GameLength";

export function lobby(
  name: string, send: (msg: ClientMsg) => void, practice: (msg: ClientMsg) => void = send,
): HTMLElement {
  const screen = document.createElement("section");
  screen.className = "lobby";
  screen.innerHTML = `
    <h1>트릭컬 판타지 마작 대전</h1>
    <div class="panel lobby-panel">
      <label for="nickname">닉네임</label>
      <input id="nickname" name="nickname" placeholder="1~12자" autocomplete="nickname">
      <div class="lobby-options">
        <form>
          <h2>방 만들기</h2>
          <fieldset aria-label="대국 길이">
            <label><input type="radio" name="length" value="Hanchan" checked> 반장전</label>
            <label><input type="radio" name="length" value="Tonpuu"> 동풍전</label>
          </fieldset>
          <button data-create>방 만들기</button>
          <button type="button" data-practice>봇과 바로 대국</button>
          <p class="hint">방 코드 없이 봇 3명과 바로 시작합니다.</p>
        </form>
        <form>
          <h2>방 참가</h2>
          <label for="room-code">방 코드</label>
          <input id="room-code" name="code" maxlength="6" placeholder="6자리" autocomplete="off" autocapitalize="characters" spellcheck="false">
          <button data-join>참가</button>
        </form>
      </div>
    </div>`;
  const nickname = screen.querySelector<HTMLInputElement>("[name=nickname]")!;
  const code = screen.querySelector<HTMLInputElement>("[name=code]")!;
  const create = screen.querySelector<HTMLButtonElement>("[data-create]")!;
  const join = screen.querySelector<HTMLButtonElement>("[data-join]")!;
  const practiceButton = screen.querySelector<HTMLButtonElement>("[data-practice]")!;
  nickname.value = name;

  const validate = () => {
    const size = Array.from(nickname.value.trim()).length;
    const valid = size >= 1 && size <= 12 && !/\p{Cc}/u.test(nickname.value);
    create.disabled = !valid;
    practiceButton.disabled = !valid;
    join.disabled = !valid || !/^[23456789ABCDEFGHJKMNPQRSTUVWXYZ]{6}$/.test(code.value);
  };
  nickname.addEventListener("input", validate);
  code.addEventListener("input", () => {
    code.value = code.value.toUpperCase().slice(0, 6);
    validate();
  });
  create.form!.addEventListener("submit", event => {
    event.preventDefault();
    if (create.disabled) return;
    const length = create.form!.querySelector<HTMLInputElement>("input:checked")!.value as GameLength;
    send({ type: "create_room", nickname: nickname.value.trim(), length, public: false, apostle: null });
  });
  practiceButton.addEventListener("click", () => {
    if (practiceButton.disabled) return;
    const length = create.form!.querySelector<HTMLInputElement>("input:checked")!.value as GameLength;
    practice({ type: "create_room", nickname: nickname.value.trim(), length, public: false, apostle: null });
  });
  join.form!.addEventListener("submit", event => {
    event.preventDefault();
    if (!join.disabled) send({ type: "join_room", nickname: nickname.value.trim(), code: code.value });
  });
  validate();
  return screen;
}
