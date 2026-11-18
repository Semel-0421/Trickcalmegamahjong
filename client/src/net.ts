import type { ClientMsg } from "./protocol/ClientMsg";
import type { ServerMsg } from "./protocol/ServerMsg";

export const SESSION_KEY = "trickcal.session";

export function savedSession(): { code: string; token: string; seat: number } | undefined {
  try {
    const saved = JSON.parse(sessionStorage.getItem(SESSION_KEY) ?? "null");
    if (typeof saved?.code === "string" && typeof saved.token === "string"
      && Number.isInteger(saved.seat) && saved.seat >= 0 && saved.seat < 4) return saved;
  } catch {
    sessionStorage.removeItem(SESSION_KEY);
  }
}

export class Net {
  private socket?: WebSocket;
  private retry?: number;
  private ping?: number;
  private backoff = 1_000;

  constructor(private readonly receive: (msg: ServerMsg) => void) {}

  connect(url: string): void {
    this.close();
    this.backoff = 1_000;
    this.open(url);
  }

  private open(url: string): void {
    const socket = new WebSocket(url);
    this.socket = socket;
    let reconnecting = false;
    socket.onopen = () => {
      if (this.socket !== socket) return;
      this.backoff = 1_000;
      const saved = savedSession();
      if (saved) reconnecting = this.send({ type: "reconnect", code: saved.code, token: saved.token });
      if (!reconnecting) this.send({ type: "subscribe" });
      this.ping = window.setInterval(() => this.send({ type: "ping" }), 20_000);
    };
    socket.onmessage = ({ data }) => {
      if (this.socket !== socket) return;
      let msg: ServerMsg;
      try {
        msg = JSON.parse(data);
      } catch {
        this.receive({ type: "error", code: "bad_message", message: "" });
        return;
      }
      if (msg.type === "joined") {
        const { code, token, seat } = msg;
        sessionStorage.setItem(SESSION_KEY, JSON.stringify({ code, token, seat }));
        this.send({ type: "unsubscribe" });
      }
      if (reconnecting && msg.type === "error" && (msg.code === "bad_token" || msg.code === "room_not_found")) {
        sessionStorage.removeItem(SESSION_KEY);
        reconnecting = false;
        this.send({ type: "subscribe" });
      }
      if (msg.type === "room") reconnecting = false;
      this.receive(msg);
    };
    socket.onclose = () => {
      if (this.socket !== socket) return;
      window.clearInterval(this.ping);
      this.retry = window.setTimeout(() => this.open(url), this.backoff);
      this.backoff = Math.min(this.backoff * 2, 10_000);
    };
  }

  send(msg: ClientMsg): boolean {
    if (this.socket?.readyState !== WebSocket.OPEN) return false;
    this.socket.send(JSON.stringify(msg));
    return true;
  }

  close(): void {
    window.clearTimeout(this.retry);
    window.clearInterval(this.ping);
    const socket = this.socket;
    this.socket = undefined;
    socket?.close();
  }
}
