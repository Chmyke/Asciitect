// The Eiffel Tower by day (its night lighting is protected, the day view is free): a lattice
// of / \ X over a blue sky colored by zone, clouds drifting, a flock of birds crossing, and the
// lift of the top going up and down the shaft.
import { Canvas } from '../project-text.mjs';
import { TAU, clamp, loop, mix } from '../glyph-kit.mjs';

export const meta = {
  title: 'Eiffel Tower by day',
  category: 'place',
  rights: 'free',
  note: 'La tour de jour : les nuages glissent, une volée d\'oiseaux passe, l\'ascenseur monte au sommet et redescend.',
};

const COLS = 64;
const ROWS = 36;
const FRAMES = 64;
const CX = 31.5; // axis of the tower, between two columns
const TOP = 3;
const GROUND = 32;
const P1 = 25; // first platform
const P2 = 16; // second platform
const P3 = 7; // the top

const hash = (x, y, s = 0) => {
  let h = Math.imul(x + 101, 374761393) ^ Math.imul(y + 7, 668265263) ^ Math.imul(s + 3, 1274126177);
  h = Math.imul(h ^ (h >>> 13), 1103515245);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
};

/** Half width of the tower at row `y` (fractional): the concave curve of its edges. */
const half = (y) => 0.5 + 16 * ((y - TOP) / (GROUND - TOP)) ** 2.3;
/** Half width of the opening between the legs: the great arch, then the gap up to the second floor. */
function gap(y) {
  if (y > P1 + 0.5) {
    const u = (GROUND - y) / (GROUND - P1 - 0.2);
    return (half(GROUND) - 4.5) * Math.sqrt(clamp(1 - u * u, 0, 1));
  }
  if (y > P2 + 1) return Math.max(0, half(y) - 2.6);
  return 0;
}

function sky(cv, t) {
  for (let y = 0; y < ROWS; y++) {
    for (let x = 0; x < COLS; x++) {
      const bg = mix('#3f7fc8', '#bcdcf2', (y / GROUND) ** 1.3);
      const h = hash(x, y);
      const ch = h < 0.2 ? '.' : h < 0.35 ? '`' : h < 0.5 ? "'" : h < 0.6 ? '-' : ',';
      cv.set(x, y, ch, mix(bg, '#ffffff', 0.12), bg);
    }
  }
  // Clouds, in two bands that drift at their own pace, each one whole period per loop.
  const bands = [
    { y: 3, period: 32, shift: 1, parts: [[0, 11], [17, 7]] },
    { y: 11, period: 64, shift: -1, parts: [[6, 14], [38, 9]] },
  ];
  for (const b of bands) {
    for (const [x0, w] of b.parts) {
      for (let rep = 0; rep < COLS / b.period + 1; rep++) {
        for (let dx = 0; dx < w; dx++) {
          const x = Math.round(x0 + dx + rep * b.period + b.shift * t * b.period) % COLS;
          const xx = (x + COLS) % COLS;
          const c = cv.get(xx, b.y);
          const ch = dx === 0 ? '(' : dx === w - 1 ? ')' : '~=~-~=-'[dx % 7];
          cv.set(xx, b.y, ch, '#fbfbf6', mix(c.bg, '#ffffff', 0.45));
          if (dx > 1 && dx < w - 2) {
            const u = cv.get(xx, b.y - 1);
            cv.set(xx, b.y - 1, dx % 4 === 2 ? '.' : '_', '#ffffff', mix(u.bg, '#ffffff', dx > 2 && dx < w - 3 ? 0.3 : 0.12));
          }
        }
      }
    }
  }
}

function tower(cv) {
  const iron = '#4a301c';
  const light = '#8a5a30';
  const shade = '#2a1a10';
  for (let y = TOP; y < GROUND; y++) {
    const hw = half(y + 0.5);
    const g = gap(y + 0.5);
    for (let x = 0; x < COLS; x++) {
      const d = Math.abs(x + 0.5 - CX);
      if (d > hw + 0.5 || d < g - 0.5) continue;
      const left = x + 0.5 < CX;
      const c = cv.get(x, y);
      const outer = d > hw - 0.6;
      const inner = g > 0 && d < g + 0.5;
      let ch;
      let fg = left ? light : iron;
      if (outer) ch = left ? '/' : '\\';
      else if (inner) ch = left ? '\\' : '/';
      else {
        // Lattice: crosses in the legs, finer up the shaft.
        const k = (Math.floor(x - CX + 64) + y) % 2;
        ch = y < P2 ? (y % 2 ? '|' : 'X') : k ? 'X' : (y % 3 ? '+' : '#');
        fg = mix(left ? light : iron, shade, 0.2);
      }
      if (hw < 1.2 && d < 1) ch = y < TOP + 2 ? '|' : 'H';
      cv.set(x, y, ch, fg, mix(c.bg, '#c89a64', outer ? 0.35 : 0.25));
    }
  }
  // Platforms: a deck and a railing, wider than the tower.
  for (const [py, over] of [[P1, 2.5], [P2, 1.5], [P3, 1]]) {
    const hw = half(py + 0.5) + over;
    for (let x = Math.floor(CX - hw); x <= Math.ceil(CX + hw) - 1; x++) {
      const end = x === Math.floor(CX - hw) || x === Math.ceil(CX + hw) - 1;
      const c = cv.get(x, py);
      cv.set(x, py, end ? (x < CX ? '[' : ']') : x % 2 ? '=' : '#', '#f0d7a8', mix(c.bg, iron, 0.75));
      const r = cv.get(x, py - 1);
      if (Math.abs(x + 0.5 - CX) > half(py - 0.5) + 0.4 || py === P3) cv.set(x, py - 1, end ? '.' : x % 3 ? '_' : '|', light, r.bg);
    }
  }
  // The antenna and its flag pole.
  const ax = Math.floor(CX);
  for (let y = 0; y < TOP; y++) cv.set(ax, y, y === 0 ? "'" : '|', light);
  cv.set(ax + 1, 0, '>', '#e05040');
  cv.set(ax + 1, 1, '¬', light);
}

function ground(cv) {
  for (let y = GROUND; y < ROWS; y++) {
    for (let x = 0; x < COLS; x++) {
      const d = Math.abs(x + 0.5 - CX);
      const h = hash(x, y, 4);
      const path = d < 4 + (y - GROUND) * 2;
      const bg = path ? mix('#c9b48a', '#a8916a', (y - GROUND) / 4) : mix('#4f8a3a', '#2f5f26', (y - GROUND) / 4);
      const bush = y === GROUND && !path;
      const ch = path ? [':', '.', ',', '.'][Math.floor(h * 4)] : bush ? (x % 3 === 0 ? '(' : x % 3 === 2 ? ')' : h < 0.5 ? '@' : 'o') : ['"', ',', "'", ';', 'v'][Math.floor(h * 5)];
      cv.set(x, y, ch, path ? '#8a7450' : bush ? '#9fd27a' : '#9bd070', bush ? '#2f6a2a' : bg);
    }
  }
  // The tower stands on four feet of stone.
  for (const side of [-1, 1]) {
    const fx = Math.round(CX + side * (half(GROUND) - 2) - 2);
    [...'[##]'].forEach((ch, i) => cv.set(fx + i, GROUND, ch, '#d8c8a8', '#6e6250'));
  }
}

/** The lift of the top: a lit cabin in the shaft, up and down once per loop. */
function lift(cv, t) {
  const y = Math.round(P2 - 1 - (P2 - P3 - 2) * (1 - Math.cos(TAU * t)) / 2);
  const x = Math.floor(CX);
  const c = cv.get(x, y);
  cv.set(x, y, '¤', '#ffe27a', '#6a4a20');
  const l = cv.get(x - 1, y);
  if (l) cv.set(x - 1, y, '[', '#ffe27a', l.bg);
  if (c) cv.set(x + 1, y, ']', '#ffe27a', cv.get(x + 1, y).bg);
}

/** A flock in a V crossing the sky once per loop, wings beating. */
function birds(cv, t, f) {
  const flock = [[0, 0], [-2, 1], [-4, 2], [-2, -1], [-4, -2], [-6, 3]];
  const span = COLS + 12;
  flock.forEach(([dx, dy], i) => {
    const x = Math.round(-6 + t * span + dx) ;
    const y = Math.round(8 + dy + Math.sin(TAU * t * 2 + i) * 0.6);
    const up = (f + i) % 4 < 2;
    const c = cv.get(x, y);
    if (c) cv.set(x, y, up ? 'v' : '~', '#26303c');
  });
}

function scene(t, f) {
  const cv = new Canvas(COLS, ROWS);
  sky(cv, t);
  birds(cv, t, f);
  tower(cv);
  lift(cv, t);
  ground(cv);
  return cv;
}

export function draw(font) {
  const frames = loop(FRAMES, (f) => ({ ms: 110, cels: [scene((f % FRAMES) / FRAMES, f % FRAMES)] }));
  return { cols: COLS, rows: ROWS, font, layers: [{ name: 'Tower' }], frames };
}
