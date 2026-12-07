import type { ErrorCode } from "./protocol/ErrorCode";

export const errorText: Record<ErrorCode, string> = {
  bad_message: "잘못된 메시지입니다.",
  room_not_found: "방을 찾을 수 없습니다.",
  room_full: "방이 가득 찼습니다.",
  not_host: "방장만 시작할 수 있습니다.",
  unknown_apostle: "등록되지 않은 사도입니다.",
  need_personality: "공명 사도의 성격을 골라 주세요.",
  locked: "사도 선택이 잠겼습니다.",
  apostle_missing: "모든 참가자가 사도를 골라야 합니다.",
  apostle_locked: "아직 해금하지 않은 사도입니다.",
  not_started: "아직 대국을 시작하지 않았습니다.",
  already_started: "이미 시작한 대국입니다.",
  illegal_action: "허용되지 않은 행동입니다.",
  not_your_turn: "지금은 행동할 차례가 아닙니다.",
  bad_nickname: "닉네임은 1~12자로 입력해 주세요.",
  bad_token: "이전 접속 정보를 사용할 수 없습니다.",
};

export function showToast(text: string): void {
  document.querySelector(".toast")?.remove();
  const toast = document.createElement("div");
  toast.className = "toast";
  toast.setAttribute("role", "status");
  toast.textContent = text;
  document.body.append(toast);
  window.setTimeout(() => toast.remove(), 4_000);
}
