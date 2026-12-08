import { getAccount, LOGIN_PATHS } from "../../account";
import { loadApostleChoice } from "../../apostleChoice";
import { fetchProfileStats, type ProfileFilter, type ProfileStats } from "../../profile/api";
import {
  fmtAvg, fmtInt, fmtRate, HAN_BUCKET_LABELS, HAN_BUCKET_ORDER, sortedYaku, yakuLabel,
} from "../../profile/format";
import { portraitFile } from "../apostle";
import { mountAchievements } from "../progressionDialogs";
import { barSvg, donutSvg, lineSvg } from "./charts";
import "../../styles/profile.css";

type Tab = "career" | "data" | "achievements";
const TABS: [Tab, string][] = [["career", "커리어"], ["data", "데이터"], ["achievements", "업적"]];
const RECENT_MIN = 5, RECENT_MAX = 50, RECENT_STEP = 5, RECENT_DEFAULT = 10;
const EMPTY_NOTE = "아직 기록이 없습니다 — 한 판 끝내면 쌓여요";

function el<K extends keyof HTMLElementTagNameMap>(tag: K, className = "", text = ""): HTMLElementTagNameMap[K] {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text) node.textContent = text;
  return node;
}

function chip(label: string, attr: string, value: string, pressed: boolean): HTMLButtonElement {
  const button = el("button", "profile-chip", label);
  button.type = "button";
  button.dataset[attr] = value;
  button.setAttribute("aria-pressed", String(pressed));
  return button;
}

/** One stat cell: label plus a value tagged data-stat so tests and screenshots can find it. */
function stat(label: string, key: string, value: string): HTMLElement {
  const cell = el("div", "profile-stat");
  cell.append(el("span", "profile-stat-label", label));
  const v = el("strong", "profile-stat-value", value);
  v.dataset.stat = key;
  cell.append(v);
  return cell;
}

/** Two stat pairs per row so the data tab stays short on a phone held sideways. */
function statTable(rows: [string, string, string][]): HTMLElement {
  const grid = el("div", "profile-stat-table");
  for (const [label, key, value] of rows) grid.append(stat(label, key, value));
  return grid;
}

function section(title: string, ...children: HTMLElement[]): HTMLElement {
  const box = el("section", "profile-section");
  box.append(el("h3", "", title), ...children);
  return box;
}

function svgBox(svg: string, className: string): HTMLElement {
  const box = el("div", className);
  box.innerHTML = svg;
  return box;
}

function placeLegend(places: number[], games: number): HTMLElement {
  const list = el("ul", "profile-legend");
  places.forEach((n, i) => {
    const item = el("li");
    item.append(el("span", `profile-swatch donut-p${i + 1}`), el("span", "", `${i + 1}위 ${n}회 (${fmtRate(games > 0 ? n / games : null)})`));
    list.append(item);
  });
  return list;
}

export function openProfileScreen(): HTMLElement {
  const existing = document.querySelector<HTMLElement>(".profile-screen");
  if (existing) return existing;

  const filter: ProfileFilter = { opponents: "all", length: "all", recent: RECENT_DEFAULT };
  let tab: Tab = "career";
  let data: ProfileStats | "login-required" | "error" | "loading" = "loading";
  let seq = 0;

  const root = el("div", "profile-screen");
  root.setAttribute("role", "dialog");
  root.setAttribute("aria-label", "프로필");
  root.setAttribute("aria-modal", "true");
  const opener = document.activeElement instanceof HTMLElement ? document.activeElement : null;
  const side = el("aside", "profile-side");
  const main = el("div", "profile-main");
  const filters = el("div", "profile-filters");
  const panel = el("div", "profile-panel");
  const tabsBar = el("nav", "profile-tabs");
  tabsBar.setAttribute("role", "tablist");
  tabsBar.setAttribute("aria-orientation", "vertical");
  panel.id = "profile-tab-panel";
  panel.setAttribute("role", "tabpanel");
  main.append(filters, panel);
  root.append(side, main, tabsBar);

  const close = () => {
    root.remove();
    document.removeEventListener("keydown", onKey);
    if (opener?.isConnected) opener.focus();
  };
  const FOCUSABLE = "button:not([disabled]), a[href], [tabindex]";
  const onKey = (event: KeyboardEvent) => {
    if (event.key === "Escape") { close(); return; }
    if (event.key !== "Tab") return;
    // Keep Tab inside the overlay, like the modal codex dialog does.
    const items = [...root.querySelectorAll<HTMLElement>(FOCUSABLE)]
      .filter(item => item.tabIndex >= 0 && !item.closest("[hidden]"));
    if (!items.length) return;
    const first = items[0], last = items[items.length - 1];
    const active = document.activeElement;
    if (!root.contains(active) || (event.shiftKey && active === first) || (!event.shiftKey && active === last)) {
      event.preventDefault();
      (event.shiftKey ? last : first).focus();
    }
  };
  document.addEventListener("keydown", onKey);
  tabsBar.addEventListener("keydown", event => {
    const index = TABS.findIndex(([key]) => key === tab);
    let next: number;
    switch (event.key) {
      case "ArrowUp": next = (index + TABS.length - 1) % TABS.length; break;
      case "ArrowDown": next = (index + 1) % TABS.length; break;
      case "Home": next = 0; break;
      case "End": next = TABS.length - 1; break;
      default: return;
    }
    event.preventDefault();
    tabsBar.querySelector<HTMLButtonElement>(`[data-tab=${TABS[next][0]}]`)?.click();
  });

  const portraitBox = (apostle: string | null, fallbackName: string): HTMLElement => {
    const box = el("div", "profile-portrait");
    const name = apostle ?? loadApostleChoice()?.apostle ?? (fallbackName || null);
    const file = name ? portraitFile(name) : undefined;
    if (file) {
      const image = el("img");
      image.alt = name ?? "";
      image.addEventListener("error", () => { image.remove(); box.textContent = Array.from(name!)[0]; }, { once: true });
      image.src = import.meta.env.BASE_URL + "apostles/portraits/" + file + ".webp";
      box.append(image);
    } else if (name) {
      box.textContent = Array.from(name)[0];
    }
    return box;
  };

  const renderSide = () => {
    side.replaceChildren();
    const back = el("button", "profile-back", "← 프로필");
    back.type = "button";
    back.dataset.profileClose = "";
    back.setAttribute("aria-label", "프로필 닫기");
    back.addEventListener("click", close);
    const loaded = typeof data === "object" ? data : null;
    const info = el("div", "profile-identity");
    const nickname = loaded?.nickname ?? getAccount()?.nickname ?? "게스트";
    info.append(el("strong", "profile-name", nickname));
    if (loaded?.title) info.append(el("span", "profile-title", `«${loaded.title}»`));
    if (loaded) {
      const { rank } = loaded;
      info.append(el("span", "profile-rank", rank.next_promo_points !== null
        ? `${rank.rank_name} ${rank.rank_points}/${rank.next_promo_points}pt`
        : `${rank.rank_name} ${rank.rank_points}pt`));
    }
    side.append(back, portraitBox(loaded?.top_apostle ?? null, nickname), info);
  };

  const renderTabs = () => {
    const hadFocus = tabsBar.contains(document.activeElement);
    tabsBar.replaceChildren();
    panel.setAttribute("aria-labelledby", `profile-tab-${tab}`);
    for (const [key, label] of TABS) {
      const button = el("button", "profile-tab", label);
      button.type = "button";
      button.dataset.tab = key;
      button.id = `profile-tab-${key}`;
      button.tabIndex = key === tab ? 0 : -1;
      button.setAttribute("aria-controls", panel.id);
      button.setAttribute("role", "tab");
      button.setAttribute("aria-selected", String(key === tab));
      button.addEventListener("click", () => { tab = key; panel.scrollTop = 0; renderAll(); });
      tabsBar.append(button);
    }
    if (hadFocus) tabsBar.querySelector<HTMLElement>(`[data-tab=${tab}]`)?.focus();
  };

  const renderFilters = () => {
    const focusedIndex = [...filters.querySelectorAll("button")].findIndex(button => button === document.activeElement);
    filters.replaceChildren();
    filters.hidden = tab === "achievements" || data === "login-required";
    const opp = el("div", "profile-chip-group");
    opp.append(chip("전체", "opponents", "all", filter.opponents === "all"), chip("사람 대국만", "opponents", "human", filter.opponents === "human"));
    const len = el("div", "profile-chip-group");
    len.append(
      chip("동풍", "length", "tonpuu", filter.length === "tonpuu"),
      chip("반장", "length", "hanchan", filter.length === "hanchan"),
      chip("둘 다", "length", "all", filter.length === "all"),
    );
    filters.append(opp, len);
    if (!filters.hidden && focusedIndex >= 0) filters.querySelectorAll("button")[focusedIndex]?.focus();
    opp.addEventListener("click", event => {
      const target = (event.target as HTMLElement).closest<HTMLButtonElement>("[data-opponents]");
      if (!target) return;
      filter.opponents = target.dataset.opponents as ProfileFilter["opponents"];
      void load(true);
    });
    len.addEventListener("click", event => {
      const target = (event.target as HTMLElement).closest<HTMLButtonElement>("[data-length]");
      if (!target) return;
      filter.length = target.dataset.length as ProfileFilter["length"];
      void load(true);
    });
  };

  const message = (text: string, retry = false): HTMLElement => {
    const box = el("div", "profile-message");
    box.append(el("p", "", text));
    if (retry) {
      const button = el("button", "", "다시 시도");
      button.type = "button";
      button.dataset.retry = "";
      button.addEventListener("click", () => void load());
      box.append(button);
    }
    return box;
  };

  const careerPanel = (s: ProfileStats): HTMLElement[] => {
    const none = s.games === 0;
    const out: HTMLElement[] = [];
    if (none) out.push(el("p", "profile-empty", EMPTY_NOTE));
    const donutBody = el("div", "profile-donut-body");
    donutBody.append(svgBox(donutSvg(s.places), "profile-donut"), placeLegend(s.places, s.games));
    const core = el("div", "profile-core");
    core.append(
      stat("평균 순위", "avg_place", fmtAvg(s.avg_place)),
      stat("화료율", "win", fmtRate(s.rates.win)),
      stat("방총률", "deal_in", fmtRate(s.rates.deal_in)),
      stat("리치율", "riichi", fmtRate(s.rates.riichi)),
    );
    const top = el("div", "profile-career-top");
    top.append(section("순위 분포", donutBody), section("핵심 지표", core));
    const recent = el("div", "profile-recent");
    const minus = el("button", "profile-step", "−");
    minus.type = "button";
    minus.dataset.recent = "minus";
    minus.setAttribute("aria-label", "최근 판 수 줄이기");
    minus.disabled = filter.recent <= RECENT_MIN;
    const plus = el("button", "profile-step", "+");
    plus.type = "button";
    plus.dataset.recent = "plus";
    plus.setAttribute("aria-label", "최근 판 수 늘리기");
    plus.disabled = filter.recent >= RECENT_MAX;
    const step = (delta: number) => {
      filter.recent = Math.min(RECENT_MAX, Math.max(RECENT_MIN, filter.recent + delta));
      void load();
    };
    minus.addEventListener("click", () => step(-RECENT_STEP));
    plus.addEventListener("click", () => step(RECENT_STEP));
    recent.append(minus, el("span", "profile-recent-n", `${filter.recent}판`), plus);
    const line = section("최근 순위", svgBox(lineSvg(s.recent_places), "profile-line"), recent);
    out.push(top, line);
    return out;
  };

  const dataPanel = (s: ProfileStats): HTMLElement[] => {
    const r = s.rates;
    const out: HTMLElement[] = [];
    if (s.games === 0) out.push(el("p", "profile-empty", EMPTY_NOTE));
    const placeRows: [string, string, string][] = s.places.map((n, i) => [
      `${i + 1}위`, `place${i + 1}`, `${n}회 (${fmtRate(s.games > 0 ? n / s.games : null)})`,
    ]);
    out.push(section("메인 지표", statTable([
      ["총 대국", "games", fmtInt(s.games)], ["총 국", "rounds", fmtInt(s.rounds)],
      ["평균 순위", "avg_place", fmtAvg(s.avg_place)], ["연대율", "top2_rate", fmtRate(s.top2_rate)],
      ["토비율", "tobi_rate", fmtRate(s.tobi_rate)], ["화료율", "win", fmtRate(r.win)],
      ["방총률", "deal_in", fmtRate(r.deal_in)], ["리치율", "riichi", fmtRate(r.riichi)],
      ["후로율", "call", fmtRate(r.call)], ["유국률", "draw", fmtRate(r.draw)],
      ...placeRows,
    ])));
    out.push(section("세부 지표", statTable([
      ["쯔모율", "tsumo", fmtRate(r.tsumo)], ["론율", "ron", fmtRate(r.ron)],
      ["리치 화료율", "win_riichi", fmtRate(r.win_riichi)], ["다마 화료율", "win_dama", fmtRate(r.win_dama)],
      ["후로 화료율", "win_open", fmtRate(r.win_open)], ["리치 성공률", "riichi_success", fmtRate(r.riichi_success)],
      ["리치 론율", "ron_riichi", fmtRate(r.ron_riichi)], ["다마 론율", "ron_dama", fmtRate(r.ron_dama)],
      ["후로 론율", "ron_open", fmtRate(r.ron_open)], ["리치 쯔모율", "tsumo_riichi", fmtRate(r.tsumo_riichi)],
      ["다마 쯔모율", "tsumo_dama", fmtRate(r.tsumo_dama)], ["후로 쯔모율", "tsumo_open", fmtRate(r.tsumo_open)],
      ["일발률", "ippatsu", fmtRate(r.ippatsu)], ["다마텐율", "dama", fmtRate(r.dama)],
      ["평균 화료점", "avg_win_points", fmtInt(s.avg_win_points === null ? null : Math.round(s.avg_win_points))],
      ["평균 방총점", "avg_deal_in_points", fmtInt(s.avg_deal_in_points === null ? null : Math.round(s.avg_deal_in_points))],
      ["최대 방총", "max_deal_in", fmtInt(s.max_deal_in)], ["최대 연장", "max_renchan", fmtInt(s.max_renchan)],
      ["화료순", "avg_win_turn", fmtAvg(s.avg_win_turn, 1)],
    ])));
    const buckets: [string, number][] = HAN_BUCKET_ORDER.map(key => [HAN_BUCKET_LABELS[key] ?? key, s.han_buckets[key] ?? 0]);
    out.push(section("화료 판수", svgBox(barSvg(buckets), "profile-bars")));
    const yaku = sortedYaku(s.yaku);
    out.push(section("역별 횟수", yaku.length
      ? statTable(yaku.map(([key, n]) => [yakuLabel(key), `yaku_${key}`, `${n}회`]))
      : el("p", "profile-empty", "아직 화료 기록이 없습니다.")));
    return out;
  };

  const renderPanel = (fromLoad = false) => {
    // New stats must not remount the achievements list (it refreshes itself and would lose its notice).
    if (fromLoad && tab === "achievements") return;
    panel.replaceChildren();
    if (tab === "achievements") {
      const host = el("div", "profile-achievements");
      panel.append(host);
      mountAchievements(host);
      return;
    }
    if (data === "loading") {
      const loading = message("불러오는 중…");
      loading.setAttribute("role", "status");
      panel.append(loading);
      return;
    }
    if (data === "error") { panel.append(message("전적을 불러오지 못했습니다. 잠시 뒤 다시 시도해 주세요.", true)); return; }
    if (data === "login-required") {
      const box = message("로그인하면 전적을 볼 수 있어요.");
      const links = el("div", "profile-login-links");
      for (const [key, label] of [["google", "Google로 로그인"], ["kakao", "카카오로 로그인"]] as const) {
        const link = el("a", "profile-login", label);
        link.href = LOGIN_PATHS[key];
        links.append(link);
      }
      box.append(links);
      panel.append(box);
      return;
    }
    panel.append(...(tab === "career" ? careerPanel(data) : dataPanel(data)));
  };

  const renderAll = (fromLoad = false) => { renderSide(); renderTabs(); renderFilters(); renderPanel(fromLoad); };

  async function load(showLoading = false): Promise<void> {
    const mine = ++seq;
    if (showLoading || typeof data !== "object") {
      data = "loading";
      renderFilters();
      renderPanel(true);
    }
    else renderFilters();
    let result: ProfileStats | "login-required" | "error";
    try {
      result = await fetchProfileStats({ ...filter });
    } catch {
      result = "error";
    }
    if (mine !== seq) return;
    data = result;
    renderAll(true);
  }

  renderAll();
  void load();
  document.body.append(root);
  tabsBar.querySelector<HTMLElement>(`[data-tab=${tab}]`)?.focus();
  return root;
}
