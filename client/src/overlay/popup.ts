import type { OverlaySink } from "../scene/director";

export function makeCallPopup(host: () => HTMLElement | null): OverlaySink["callPopup"] {
  return (_seat, text) => {
    const stage = host();
    if (!stage) return Promise.resolve();
    const rect = stage.getBoundingClientRect();
    const node = document.createElement("div");
    node.className = "table-popup popup-call";
    node.textContent = text;
    node.style.setProperty("--popup-scale", text === "깡" ? "1.3" : "1");
    node.style.left = `${rect.left}px`;
    node.style.width = `${rect.width}px`;
    node.style.top = `${rect.top + rect.height * 0.36}px`;
    document.body.append(node);
    return new Promise(resolve => setTimeout(() => { node.remove(); resolve(); }, 600));
  };
}
