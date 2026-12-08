/** Pure SVG-string charts for the profile screen. Colours come from CSS classes (profile.css), never inline. */

const R = 42;
const CIRC = 2 * Math.PI * R;

function esc(value: string): string {
  return value.replace(/[&<>"']/g, ch => (
    ch === "&" ? "&amp;" : ch === "<" ? "&lt;" : ch === ">" ? "&gt;" : ch === '"' ? "&quot;" : "&#39;"
  ));
}

/** Ring of 1st..4th place shares; the total is written in the middle. All zeros draws just the empty ring. */
export function donutSvg(places: number[]): string {
  const total = places.reduce((sum, n) => sum + n, 0);
  let offset = 0;
  const arcs = total > 0
    ? places.map((n, i) => {
      if (n <= 0) return "";
      const len = (n / total) * CIRC;
      const arc = `<circle class="donut-seg donut-p${i + 1}" cx="60" cy="60" r="${R}" fill="none" stroke-width="16" `
        + `stroke-dasharray="${len.toFixed(2)} ${(CIRC - len).toFixed(2)}" stroke-dashoffset="${(-offset).toFixed(2)}" `
        + `transform="rotate(-90 60 60)"/>`;
      offset += len;
      return arc;
    }).join("")
    : "";
  return `<svg class="donut" viewBox="0 0 120 120" role="img" aria-label="순위 분포 ${places.join(" / ")}">`
    + `<circle class="donut-track" cx="60" cy="60" r="${R}" fill="none" stroke-width="16"/>${arcs}`
    + `<text class="donut-total" x="60" y="62" text-anchor="middle">${total}</text>`
    + `<text class="donut-caption" x="60" y="78" text-anchor="middle">판</text></svg>`;
}

/** Recent places oldest -> newest, left to right. 1st place is the top line. */
export function lineSvg(places: number[]): string {
  const W = 320, H = 120, padX = 22, padY = 14;
  const innerW = W - padX * 2, innerH = H - padY * 2;
  const y = (place: number) => padY + ((Math.min(4, Math.max(1, place)) - 1) / 3) * innerH;
  const x = (i: number) => (places.length <= 1 ? W / 2 : padX + (i / (places.length - 1)) * innerW);
  const grid = [1, 2, 3, 4].map(p =>
    `<line class="line-grid" x1="${padX}" x2="${W - padX}" y1="${y(p)}" y2="${y(p)}"/>`
    + `<text class="line-label" x="${padX - 6}" y="${y(p) + 3}" text-anchor="end">${p}</text>`).join("");
  const pts = places.map((p, i) => [x(i), y(p)] as const);
  const path = pts.length > 1
    ? `<polyline class="line-path" fill="none" points="${pts.map(([px, py]) => `${px.toFixed(1)},${py.toFixed(1)}`).join(" ")}"/>`
    : "";
  const dots = pts.map(([px, py], i) =>
    `<circle class="line-dot line-dot-p${places[i]}" cx="${px.toFixed(1)}" cy="${py.toFixed(1)}" r="3.5"/>`).join("");
  return `<svg class="line-chart" viewBox="0 0 ${W} ${H}" role="img" aria-label="최근 ${places.length}판 순위">${grid}${path}${dots}</svg>`;
}

/** Horizontal bars, one row per bucket, scaled to the largest count. */
export function barSvg(buckets: [string, number][]): string {
  const rowH = 20, labelW = 78, W = 320, valueW = 34;
  const H = Math.max(rowH, buckets.length * rowH);
  const max = Math.max(0, ...buckets.map(([, n]) => n));
  const barMax = W - labelW - valueW;
  const rows = buckets.map(([label, n], i) => {
    const top = i * rowH;
    const w = max > 0 ? Math.max(n > 0 ? 2 : 0, (n / max) * barMax) : 0;
    return `<text class="bar-label" x="${labelW - 6}" y="${top + 14}" text-anchor="end">${esc(label)}</text>`
      + `<rect class="bar-fill" x="${labelW}" y="${top + 4}" width="${w.toFixed(1)}" height="12" rx="3"/>`
      + `<text class="bar-value" x="${labelW + w + 6}" y="${top + 14}">${n}</text>`;
  }).join("");
  return `<svg class="bar-chart" viewBox="0 0 ${W} ${H}" role="img" aria-label="화료 판수 분포">${rows}</svg>`;
}
