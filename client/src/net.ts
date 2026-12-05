import type { ClientMsg } from "./protocol/ClientMsg";
import type { PlayerView } from "./protocol/PlayerView";
import type { ServerMsg } from "./protocol/ServerMsg";

export const SESSION_KEY = "trickcal.session";
type Update = Extract<ServerMsg, { type: "update" }>;
const optionalViewFields = ["wall_choice", "private_notes", "prompt"] as const;
type OptionalViewField = (typeof optionalViewFields)[number];
type ViewPatch = Partial<Omit<PlayerView, OptionalViewField>> & {
  [K in OptionalViewField]?: PlayerView[K] | null;
};
type ViewDelta = Omit<Update, "type" | "view"> & { type: "view_delta"; patch: ViewPatch };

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
    let previousView: PlayerView | undefined;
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
      let msg: ServerMsg | ViewDelta;
      try {
        msg = JSON.parse(data);
      } catch {
        this.receive({ type: "error", code: "bad_message", message: "" });
        return;
      }
      if (msg.type === "joined") {
        previousView = undefined;
        const { code, token, seat } = msg;
        sessionStorage.setItem(SESSION_KEY, JSON.stringify({ code, token, seat }));
        this.send({ type: "unsubscribe" });
      }
      if (msg.type === "view_delta") {
        if (!previousView) {
          socket.close();
          return;
        }
        const view = { ...previousView, ...msg.patch } as PlayerView;
        for (const field of optionalViewFields) {
          if (msg.patch[field] === null) delete view[field];
        }
        msg = { type: "update", view, events: msg.events, timer: msg.timer };
      }
      if (msg.type === "update") previousView = msg.view;
      if (msg.type === "game_over") previousView = undefined;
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
