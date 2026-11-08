// Stonehenge at the solstice: one day in a loop. The sun rises in the gap of the great
// trilithon, climbs over the stones and sets on the right; their shadows reach toward us, long at
// dawn and dusk, short at noon. Sky and ground are colored by zone, every cell keeps a glyph.
import { Canvas } from '../project-text.mjs';
import { TAU, clamp, loop, mix } from '../glyph-kit.mjs';

export const meta = {
  title: 'Stonehenge, solstice',
  category: 'place',
  rights: 'free',
  note: 'Une journée en boucle : le soleil se lève dans la porte des pierres, passe au-dessus et se couche, les ombres s\'allongent vers nous.',
};

const COLS = 64;
const ROWS = 36;
const HORIZON = 25; // first ground row
const FRAMES = 60;

// Uprights: x, width, height in rows above the horizon; `lintel` joins it to the next one.
const UPRIGHTS = [
  { x: 1, w: 4, h: 8 }, { x: 7, w: 4, h: 9, lintel: true }, { x: 12, w: 4, h: 9 },
  { x: 19, w: 5, h: 13, lintel: true }, { x: 30, w: 5, h: 13 },
  { x: 37, w: 4, h: 9, lintel: true }, { x: 42, w: 4, h: 9 },
  { x: 49, w: 3, h: 5 }, { x: 54, w: 4, h: 9, lintel: true }, { x: 59, w: 4, h: 9 },
];

const hash = (x, y, s = 0) => {
  let h = Math.imul(x + 101, 374761393) ^ Math.imul(y + 7, 668265263) ^ Math.imul(s + 3, 1274126177);
  h = Math.imul(h ^ (h >>> 13), 1103515245);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
};

// The sun goes round an ellipse whose center is just below the horizon: it comes up in the gap
// of the great trilithon (x 26), passes high over the stones and sets on the right.
function sunAt(t) {
  const a = TAU * t + 0.16;
  const rx = 17;
  const x = 27 + rx - rx * Math.cos(a);
  const y = HORIZON + 2 - 23 * Math.sin(a);
  return { x, y, elev: clamp((HORIZON - y) / 22, -1, 1) };
}

function skyColor(y, sun) {
  const day = clamp(sun.elev * 2, 0, 1);
  const low = clamp(1 - Math.abs(sun.elev + 0.02) * 4, 0, 1); // glow while the sun is near the horizon
  const top = mix('#0a0e20', '#4f86c8', day);
  const bottom = mix(mix('#141a34', '#a8cdee', day), '#ee8a4e', low);
  return mix(top, bottom, (y / HORIZON) ** 1.5);
}

function scene(t) {
  const cv = new Canvas(COLS, ROWS);
  const sun = sunAt(t);
  const day = clamp(sun.elev * 2, 0, 1);
  const low = clamp(1 - Math.abs(sun.elev + 0.02) * 4, 0, 1);

  // Sky: faint strokes of air, stars that fade with the day.
  for (let y = 0; y < HORIZON; y++) {
    for (let x = 0; x < COLS; x++) {
      const bg = skyColor(y, sun);
      const h = hash(x, y);
      let ch = h < 0.25 ? '.' : h < 0.4 ? '`' : h < 0.55 ? "'" : h < 0.7 ? '-' : ',';
      let fg = mix(bg, '#ffffff', 0.1);
      if (h > 0.955 && day < 0.5) {
        ch = h > 0.985 ? '*' : h > 0.97 ? '+' : '·';
        fg = mix('#fff4d0', bg, day * 2);
      }
      cv.set(x, y, ch, fg, bg);
    }
  }
  // Clouds drift across one width per day.
  const clouds = [[4, 3, 13], [30, 6, 9], [48, 2, 11], [18, 10, 7], [56, 12, 8]];
  for (const [x0, y, w] of clouds) {
    const lit = mix(mix('#2c3048', '#f6f3ec', day), '#ffb07a', low * 0.7);
    for (let dx = 0; dx < w; dx++) {
      const x = (((x0 + dx + Math.round(t * COLS)) % COLS) + COLS) % COLS;
      const bg = skyColor(y, sun);
      const ch = dx === 0 ? '(' : dx === w - 1 ? ')' : '~-=~-~'[dx % 6];
      cv.set(x, y, ch, lit, mix(bg, lit, 0.2));
      if (dx > 1 && dx < w - 2) cv.set(x, y - 1, dx % 3 ? '_' : '.', mix(lit, bg, 0.2), mix(bg, lit, 0.08));
    }
  }

  // The sun: a round disc and turning rays, behind the stones, hidden by the ground.
  const sx = Math.round(sun.x);
  const sy = Math.round(sun.y);
  const warm = mix('#ffcf6a', '#fff6dc', day);
  const disc = [' .--. ', '/@@@@\\', '\\@@@@/', " '--' "];
  for (let k = 0; k < 12; k++) {
    const a = (k / 12) * TAU + t * TAU * 6;
    const rx = Math.round(sx + Math.cos(a) * 5.2);
    const ry = Math.round(sy + Math.sin(a) * 3.2);
    const c = cv.get(rx, ry);
    if (!c || ry >= HORIZON) continue;
    const dir = ((Math.round((a / TAU) * 8) % 4) + 4) % 4;
    cv.set(rx, ry, ['-', '\\', '|', '/'][dir], mix(warm, c.bg, 0.25));
  }
  disc.forEach((line, row) => [...line].forEach((ch, col) => {
    const x = sx - 3 + col;
    const y = sy - 2 + row;
    if (ch === ' ' || y >= HORIZON) return;
    const c = cv.get(x, y);
    if (!c) return;
    const fill = ch === '@';
    cv.set(x, y, fill ? (col + row) % 2 ? ':' : '.' : ch, fill ? mix(warm, '#ff9a3a', 0.35) : warm, fill ? mix(warm, '#fffbe8', 0.6) : mix(warm, c.bg, 0.3));
  }));

  // Ground: rows of grass, darker toward us.
  for (let y = HORIZON; y < ROWS; y++) {
    for (let x = 0; x < COLS; x++) {
      const far = (y - HORIZON) / (ROWS - HORIZON);
      const light = Math.max(day, sun.elev > 0 ? low * 0.7 : 0);
      const g = mix(mix('#121e16', '#6a9444', light), mix('#0a120c', '#40682a', light), far);
      const glow = y === HORIZON ? mix(g, '#ee8a4e', low * 0.5) : g;
      const h = hash(x, y, 5);
      const ch = y === HORIZON ? (h < 0.5 ? '_' : '.') : [',', '"', "'", '.', ';', '`', 'v', ','][Math.floor(h * 8)];
      cv.set(x, y, ch, mix(glow, '#d8ec94', 0.3 * light + 0.12), glow);
    }
  }
  // Shadows reach toward us, away from the sun, long when it is low: a ground cell is in shadow
  // when the line back to the sun meets a stone close enough. At dawn only the gaps let light in.
  if (sun.elev > -0.02) {
    const cot = 1 / Math.tan(Math.asin(clamp(sun.elev, 0.04, 1)));
    for (let y = HORIZON + 1; y < ROWS; y++) {
      const d = y - HORIZON;
      for (let x = 0; x < COLS; x++) {
        const xs = x + (sun.x - x) * (d / (d + 10));
        const stone = UPRIGHTS.find((u) => xs >= u.x - 0.3 && xs < u.x + u.w + 0.3);
        if (!stone || d > stone.h * 0.35 * cot) continue;
        const c = cv.get(x, y);
        const edge = d > stone.h * 0.35 * cot - 1;
        cv.set(x, y, edge ? '.' : hash(x, y, 2) < 0.5 ? '-' : '=', mix(c.bg, '#000000', 0.5), mix(c.bg, '#000000', edge ? 0.2 : 0.32));
      }
    }
  }

  // The stones, lit on the side of the sun.
  const dark = mix('#16181e', '#5a5649', day);
  const lit = mix('#2a2c36', '#c2baa4', day);
  const grain = [':', ';', '%', '#', '=', '+', '!', ':', '%', '|'];
  for (const s of UPRIGHTS) {
    const top = HORIZON - s.h;
    for (let y = top; y < HORIZON; y++) {
      for (let dx = 0; dx < s.w; dx++) {
        const x = s.x + dx;
        const side = sun.x < x + 0.5 ? (s.w - dx) / s.w : (dx + 1) / s.w;
        const col = mix(dark, lit, 0.25 + side * 0.6 * Math.max(day, low));
        let ch = grain[Math.floor(hash(x, Math.floor(y / 2), 9) * grain.length)];
        if (dx === 0) ch = y === top ? '.' : '(';
        else if (dx === s.w - 1) ch = y === top ? '.' : ')';
        else if (y === top) ch = '_';
        cv.set(x, y, ch, mix(col, '#ffffff', 0.15), mix(col, '#000000', 0.4));
      }
    }
    if (s.lintel) {
      const next = UPRIGHTS[UPRIGHTS.indexOf(s) + 1];
      const y = HORIZON - Math.max(s.h, next.h) - 1;
      for (let x = s.x - 1; x <= next.x + next.w; x++) {
        const end = x === s.x - 1 || x === next.x + next.w;
        cv.set(x, y, end ? (x < s.x ? '[' : ']') : x % 4 ? '=' : '#', mix(lit, '#ffffff', 0.12), mix(dark, '#000000', 0.25));
        cv.set(x, y - 1, end ? '.' : '_', mix(lit, '#ffffff', 0.2));
      }
    }
  }
  // A fallen stone in the grass.
  [...'<%%=%%#%%>'].forEach((ch, i) => cv.set(44 + i, 31, ch, mix(lit, '#000000', 0.15), mix(dark, '#000000', 0.3)));
  return cv;
}

export function draw(font) {
  const frames = loop(FRAMES, (f) => ({ ms: 110, cels: [scene(f / FRAMES)] }));
  return { cols: COLS, rows: ROWS, font, layers: [{ name: 'Stonehenge' }], frames };
}
