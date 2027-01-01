// Generates assets/mark.svg and assets/mark-ondark.svg from the palette: a dial of ticks, one of
// which has leapt out of the circle. Usage: node scripts/brand-mark.mjs
import { readFileSync, writeFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';

const TICKS = 12;
const LEAPING = 1;
const CENTRE = { x: 29, y: 35 };
const INNER = 16;
const OUTER = 25;
const LEAP = 9;

export const loadPalette = () => JSON.parse(readFileSync(new URL('../assets/palette.json', import.meta.url), 'utf8'));

const round = (value) => Math.round(value * 100) / 100;
const point = (angle, radius) => `${round(CENTRE.x + radius * Math.sin(angle))} ${round(CENTRE.y - radius * Math.cos(angle))}`;

function tick(index, colours) {
  const angle = (index * 2 * Math.PI) / TICKS;
  const leaping = index === LEAPING;
  const shift = leaping ? LEAP : 0;
  const line = `M${point(angle, INNER + shift)} L${point(angle, OUTER + shift)}`;
  return `<path d="${line}" stroke="${leaping ? colours.leap : colours.dial}" stroke-width="${leaping ? 7 : 5.5}" stroke-linecap="round"/>`;
}

export function markBody(colours) {
  const ticks = Array.from({ length: TICKS }, (_, index) => tick(index, colours));
  return [...ticks, `<circle cx="${CENTRE.x}" cy="${CENTRE.y}" r="5" fill="${colours.leap}"/>`].join('\n  ');
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  const p = loadPalette();
  for (const [file, colours] of [['mark.svg', p.mark.light], ['mark-ondark.svg', p.mark.dark]]) {
    writeFileSync(
      new URL(`../assets/${file}`, import.meta.url),
      `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64" width="64" height="64" fill="none" role="img" aria-label="${p.name}">\n  <title>${p.name}</title>\n  ${markBody(colours)}\n</svg>\n`,
    );
  }
  console.log('wrote assets/mark.svg and assets/mark-ondark.svg');
}
