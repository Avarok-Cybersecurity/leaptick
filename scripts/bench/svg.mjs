// Draws one horizontal grouped-bar chart (linear scale from zero, higher is better) as SVG text.
export const THEMES = {
  light: { surface: '#fcfcfb', text: '#17151f', muted: '#55516a', grid: '#e4e2ea', colors: ['#3730a3', '#a9a5b8'] },
  dark: { surface: '#15131d', text: '#f1eefb', muted: '#b9b2cf', grid: '#2e2a3b', colors: ['#a5b4fc', '#6b6680'] },
};

const esc = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
export const fmtRate = (v) => `${v.toFixed(v >= 100 ? 0 : 1)} M/s`;

/** groups: [{ label, values: [number] }], series: [label]; values are millions per second. */
export function barChart({ title, subtitle, groups, series, theme }) {
  const t = THEMES[theme];
  const W = 900, left = 230, right = 90, top = 76, barH = 15, gap = 3, groupGap = 16;
  const highest = Math.max(...groups.flatMap((g) => g.values));
  const step = [5, 10, 20, 50, 100, 200, 250, 500, 1000, 2000].find((s) => highest / s <= 6) ?? 5000;
  const hi = Math.ceil(highest / step) * step;
  const x = (v) => left + (v / hi) * (W - left - right);
  const groupH = series.length * (barH + gap) + groupGap;
  const H = top + groups.length * groupH + 50;
  const out = [
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${W} ${H}" width="${W}" height="${H}" role="img" aria-label="${esc(title)}">`,
    `<rect width="${W}" height="${H}" fill="${t.surface}"/>`,
    `<g font-family="ui-sans-serif, -apple-system, 'Segoe UI', Helvetica, Arial, sans-serif">`,
    `<text x="20" y="30" font-size="18" font-weight="600" fill="${t.text}">${esc(title)}</text>`,
    `<text x="20" y="52" font-size="13" fill="${t.muted}">${esc(subtitle)}</text>`,
  ];
  for (let v = 0; v <= hi; v += step) {
    const gx = x(v).toFixed(1);
    out.push(`<line x1="${gx}" y1="${top - 6}" x2="${gx}" y2="${H - 44}" stroke="${t.grid}"/>`);
    out.push(`<text x="${gx}" y="${H - 30}" font-size="11" text-anchor="middle" fill="${t.muted}">${v.toLocaleString('en-US')}</text>`);
  }
  groups.forEach((g, gi) => {
    const y0 = top + gi * groupH;
    out.push(`<text x="${left - 10}" y="${y0 + barH + 5}" font-size="13" text-anchor="end" fill="${t.text}">${esc(g.label)}</text>`);
    g.values.forEach((value, si) => {
      const y = y0 + si * (barH + gap);
      const w = Math.max(1, x(value) - left);
      out.push(`<rect x="${left}" y="${y}" width="${w.toFixed(1)}" height="${barH}" rx="2" fill="${t.colors[si]}"/>`);
      out.push(`<text x="${(left + w + 6).toFixed(1)}" y="${y + barH - 3}" font-size="11" fill="${t.muted}">${fmtRate(value)}</text>`);
    });
  });
  series.forEach((label, si) => {
    const lx = 20 + si * 150;
    out.push(`<rect x="${lx}" y="${H - 16}" width="10" height="10" rx="2" fill="${t.colors[si]}"/>`);
    out.push(`<text x="${lx + 14}" y="${H - 7}" font-size="11" fill="${t.text}">${esc(label)}</text>`);
  });
  out.push('</g></svg>');
  return `${out.join('\n')}\n`;
}
