export type MatchmakingLength = "hanchan" | "tonpuu";

export type MatchmakingStatus = {
  ticket_id: string;
  status: "waiting" | "matched";
  queued: number;
  needed: number;
  wait_secs: number;
  code: string | null;
};

export const MATCHMAKING_POLL_MS = 1500;

export function formatMatchmakingStatus(
  length: MatchmakingLength,
  status: Pick<MatchmakingStatus, "queued" | "needed" | "wait_secs">,
): string {
  const label = length === "tonpuu" ? "동풍전" : "반장전";
  return `자동 매칭 대기 중 (${label}) · ${status.queued} / ${status.needed}명 · 경과 ${status.wait_secs}초`;
}

export async function joinMatchmaking(
  length: MatchmakingLength,
  nickname: string,
  ticketId?: string,
): Promise<MatchmakingStatus> {
  const body = ticketId
    ? { length, nickname, ticket_id: ticketId }
    : { length, nickname };
  const res = await fetch("/matchmaking/join", {
    method: "POST",
    credentials: "same-origin",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(body),
  });
  if (!res.ok) {
    throw new Error(`matchmaking join failed: ${res.status}`);
  }
  return (await res.json()) as MatchmakingStatus;
}

export async function fetchMatchmakingStatus(
  ticketId: string,
): Promise<MatchmakingStatus | null> {
  const res = await fetch(
    `/matchmaking/status?ticket_id=${encodeURIComponent(ticketId)}`,
    { credentials: "same-origin" },
  );
  if (!res.ok) return null;
  return (await res.json()) as MatchmakingStatus;
}

export async function cancelMatchmaking(ticketId: string): Promise<void> {
  await fetch("/matchmaking/cancel", {
    method: "POST",
    credentials: "same-origin",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ ticket_id: ticketId }),
  });
}

export async function startMatchmakingNow(
  ticketId: string,
): Promise<MatchmakingStatus | null> {
  const res = await fetch("/matchmaking/start-now", {
    method: "POST",
    credentials: "same-origin",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ ticket_id: ticketId }),
  });
  if (!res.ok) return null;
  return (await res.json()) as MatchmakingStatus;
}
