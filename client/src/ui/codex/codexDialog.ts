import type { ApostleInfo } from "../../protocol/ApostleInfo";
import type { Yaku } from "../../protocol/Yaku";
import { apostleCodex } from "./apostleCodex";
import { FU_EXAMPLES, FU_POINT_NOTE, FU_STEPS, FU_TABLES } from "./fuGuide";
import { openHanLabel, YAKU_GROUPS, YAKU_NOTE, yakuList, yakuName } from "./yakuList";
import { clearStats, loadStats, summarize } from "../../stats";
import "./codex.css";

/** The 도감 window: 역 일람, 부수 계산, 사도 도감. Lives on <body>, so table redraws never close it. */

export type CodexTab = "yaku" | "fu" | "apostles" | "stats";

const TABS: Array<[CodexTab, string]> = [["yaku", "역 일람"], ["fu", "부수 계산"], ["apostles", "사도 도감"], ["stats", "통계"]];
const FOCUSABLE = "button:not([disabled]), input:not([disabled]), select:not([disabled]), [tabindex]:not([tabindex='-1'])";

let catalog: ApostleInfo[] = [];
let open: { dialog: HTMLDialogElement; select(tab: CodexTab): void; apostles: { update(): void }; close(): void } | null = null;

function el<K extends keyof HTMLElementTagNameMap>(tag: K, className = "", text = ""): HTMLElementTagNameMap[K] {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text) node.textContent = text;
  return node;
}

function statsPanel(): HTMLElement {
  const panel = el("div", "codex-stats");
  const render = () => {
    const sum = summarize(loadStats());
    panel.replaceChildren();
    if (sum.games === 0 && sum.hands === 0) {
      panel.append(el("p", "codex-note", "아직 기록이 없습니다."));
      return;
    }
    const pct = (v: number | null) => (v === null ? "-" : `${(v * 100).toFixed(1)}%`);
    const list = el("ul", "codex-stats-list");
    const row = (label: string, value: string) => list.append(el("li", "", `${label}: ${value}`));
    row("대국 수", `${sum.games}`);
    row("평균 순위", sum.avgPlacement === null ? "-" : sum.avgPlacement.toFixed(2));
    row("화료율", pct(sum.winRate));
    row("방총률", pct(sum.dealInRate));
    panel.append(list, el("h3", "", "자주 낸 역 TOP 5"));
    const yaku = el("ol", "codex-stats-list");
    for (const y of sum.topYaku) yaku.append(el("li", "", `${yakuName(y.name as Yaku)} ${y.count}회`));
    panel.append(sum.topYaku.length ? yaku : el("p", "codex-note", "아직 화료 기록이 없습니다."));
    panel.append(el("h3", "", "사도별 기록"));
    const apostles = el("ul", "codex-stats-list");
    for (const a of sum.apostles) apostles.append(el("li", "", `${a.name}: ${a.games}판, 1위율 ${pct(a.firstRate)}`));
    panel.append(sum.apostles.length ? apostles : el("p", "codex-note", "아직 대국 기록이 없습니다."));
  };
  render();
  const reset = el("button", "opt-action", "기록 초기화");
  reset.type = "button";
  reset.addEventListener("click", () => {
    if (!confirm("통계 기록을 모두 지울까요?")) return;
    clearStats();
    render();
    panel.append(reset);
  });
  panel.append(reset);
  return panel;
}

function yakuPanel(): HTMLElement {
  const panel = el("div", "codex-yaku");
  panel.append(el("p", "codex-note", YAKU_NOTE));
  const filter = el("input");
  filter.type = "search";
  filter.placeholder = "역 이름 검색";
  filter.setAttribute("aria-label", "역 이름 검색");
  const body = el("div");
  const draw = () => {
    const query = filter.value.trim();
    const sections: HTMLElement[] = [];
    for (const group of YAKU_GROUPS) {
      const keys = (Object.keys(yakuList) as Yaku[]).filter(key =>
        yakuList[key].group === group && yakuName(key).includes(query));
      if (!keys.length) continue;
      const section = el("section", "codex-section");
      section.append(el("h3", "", group));
      for (const key of keys) {
        const info = yakuList[key];
        const row = el("div", "codex-yaku-row");
        row.dataset.yaku = key;
        const han = el("span", "codex-han", info.open === null ? `${info.closed}판 · 멘젠 한정` : `멘젠 ${info.closed}판 · 울면 ${openHanLabel(info)}`);
        row.append(el("strong", "", yakuName(key)), han, el("span", "codex-cond", info.condition));
        section.append(row);
      }
      sections.push(section);
    }
    body.replaceChildren(...sections);
  };
  filter.addEventListener("input", draw);
  draw();
  panel.append(filter, body);
  return panel;
}

function fuPanel(): HTMLElement {
  const panel = el("div", "codex-fu");
  const steps = el("section", "codex-section");
  const order = el("ol");
  for (const step of FU_STEPS) order.append(el("li", "", step));
  steps.append(el("h3", "", "계산 순서"), order);
  panel.append(steps);
  for (const table of FU_TABLES) {
    const section = el("section", "codex-section");
    const node = el("table");
    const head = el("tr");
    for (const cell of table.head) head.append(el("th", "", cell));
    node.append(head);
    for (const row of table.rows) {
      const tr = el("tr");
      for (const cell of row) tr.append(el("td", "", cell));
      node.append(tr);
    }
    section.append(el("h3", "", table.title), node);
    panel.append(section);
  }
  const examples = el("section", "codex-section");
  examples.append(el("h3", "", "계산 예시"));
  for (const example of FU_EXAMPLES) {
    const box = el("div", "codex-example");
    box.append(el("strong", "", example.title), el("p", "", example.steps.join(" + ")), el("p", "codex-total", example.total));
    examples.append(box);
  }
  panel.append(examples, el("p", "codex-note", FU_POINT_NOTE));
  return panel;
}

/** Give the codex the apostle list. A window that is already open fills in its 사도 도감 tab. */
export function setCodexCatalog(list: ApostleInfo[]): void {
  if (list === catalog) return;
  catalog = list;
  open?.apostles.update();
}

export function openCodex(
  tab: CodexTab = "yaku", list?: ApostleInfo[], opener: Element | null = document.activeElement,
): HTMLDialogElement {
  if (list) setCodexCatalog(list);
  if (open) {
    open.select(tab);
    return open.dialog;
  }
  const dialog = el("dialog", "options-dialog codex-dialog");
  dialog.setAttribute("role", "dialog");
  dialog.setAttribute("aria-modal", "true");
  dialog.setAttribute("aria-labelledby", "codex-title");
  const frame = el("div", "options-frame");
  const head = el("header", "options-head");
  const title = el("h2", "", "도감");
  title.id = "codex-title";
  const close = el("button", "options-close", "닫기");
  close.type = "button";
  close.setAttribute("aria-label", "도감 닫기");
  head.append(title, close);

  const tabs = el("div", "codex-tabs");
  tabs.setAttribute("role", "tablist");
  const apostles = apostleCodex(() => catalog);
  const panels: Record<CodexTab, HTMLElement> = { yaku: yakuPanel(), fu: fuPanel(), apostles, stats: statsPanel() };
  const buttons = new Map<CodexTab, HTMLButtonElement>();
  const body = el("div", "codex-body");
  body.setAttribute("role", "tabpanel");
  const select = (next: CodexTab) => {
    for (const [key, button] of buttons) {
      button.setAttribute("aria-selected", String(key === next));
      button.tabIndex = key === next ? 0 : -1;
    }
    dialog.dataset.tab = next;
    if (next === "stats") panels.stats = statsPanel();
    body.replaceChildren(panels[next]);
    body.scrollTop = 0;
  };
  for (const [key, label] of TABS) {
    const button = el("button", "codex-tab", label);
    button.type = "button";
    button.dataset.tab = key;
    button.setAttribute("role", "tab");
    button.addEventListener("click", () => select(key));
    buttons.set(key, button);
    tabs.append(button);
  }
  tabs.addEventListener("keydown", event => {
    const index = TABS.findIndex(([key]) => key === dialog.dataset.tab);
    const next = event.key === "ArrowRight" ? index + 1 : event.key === "ArrowLeft" ? index - 1 : -1;
    if (next < 0) return;
    const key = TABS[(next + TABS.length) % TABS.length][0];
    select(key);
    buttons.get(key)!.focus();
  });
  frame.append(head, tabs, body);
  dialog.append(frame);

  let closed = false;
  const closeDialog = () => {
    if (closed) return;
    closed = true;
    open = null;
    try { dialog.close?.(); } catch { /* not open */ }
    dialog.remove();
    const target = opener instanceof HTMLElement && opener.isConnected
      ? opener : document.querySelector<HTMLElement>("[data-open-codex]");
    target?.focus();
  };
  close.addEventListener("click", closeDialog);
  dialog.addEventListener("cancel", event => { event.preventDefault(); closeDialog(); });
  dialog.addEventListener("click", event => { if (event.target === dialog) closeDialog(); });
  dialog.addEventListener("keydown", event => {
    if (event.key === "Escape") {
      event.preventDefault();
      closeDialog();
      return;
    }
    if (event.key !== "Tab") return;
    const items = [...dialog.querySelectorAll<HTMLElement>(FOCUSABLE)];
    if (!items.length) return;
    const first = items[0];
    const last = items[items.length - 1];
    const active = document.activeElement;
    if (event.shiftKey && (active === first || !dialog.contains(active))) {
      event.preventDefault();
      last.focus();
    } else if (!event.shiftKey && (active === last || !dialog.contains(active))) {
      event.preventDefault();
      first.focus();
    }
  });

  document.body.append(dialog);
  try {
    if (typeof dialog.showModal === "function") dialog.showModal();
    else dialog.setAttribute("open", "");
  } catch {
    dialog.setAttribute("open", "");
  }
  open = { dialog, select, apostles, close: closeDialog };
  select(tab);
  buttons.get(tab)!.focus();
  return dialog;
}

/** Close the window if it is open (used by tests). */
export function closeCodex(): void {
  open?.close();
}

/** A 도감 button that opens the window on `tab`. */
export function codexButton(tab: CodexTab = "yaku", list?: () => ApostleInfo[]): HTMLButtonElement {
  const button = el("button", "options-gear codex-button");
  button.type = "button";
  button.dataset.openCodex = "";
  button.setAttribute("aria-haspopup", "dialog");
  button.append(el("span", "options-gear-label", "도감"));
  button.addEventListener("click", () => openCodex(tab, list?.(), button));
  return button;
}
