export const FAN_NOTICE =
  "비공식 팬게임입니다. 트릭컬 리바이브와 관련 권리는 에피드게임즈에 있습니다. 이 게임은 무료이며 상업적으로 이용하지 않습니다.";

const NOTICE_KEY = "trickcal.notice.v1";

export const FULL_FAN_NOTICE =
  "이 게임은 트릭컬 리바이브의 비공식 팬게임입니다. 트릭컬 리바이브와 등장인물에 관한 권리는 에피드게임즈에 있습니다. 이 게임은 무료이며 광고·후원·판매 등 어떤 상업적 이용도 하지 않습니다. 원작의 그림·음성·음악·글꼴은 사용하지 않습니다.";

export function noticeAccepted(): boolean {
  try {
    return localStorage.getItem(NOTICE_KEY) === "1";
  } catch {
    return false;
  }
}

export function acceptNotice(): void {
  try {
    localStorage.setItem(NOTICE_KEY, "1");
  } catch {
    // Confirmation still closes the dialog when storage is unavailable.
  }
}
