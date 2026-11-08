// Big Ben over Westminster Bridge, twelve hours in a loop: the hour hand goes round once, the
// minute hand twelve times, the sky goes from day to night (the clock face lights up) and back,
// gulls pass and a red double-decker bus crosses the bridge.
import { Canvas } from '../project-text.mjs';
import { TAU, clamp, loop, mix } from '../glyph-kit.mjs';

export const meta = {
  title: 'Big Ben',
  category: 'place',
  rights: 'free',
  note: 'Douze heures en accéléré : les aiguilles tournent, le cadran s\'allume la nuit, un bus rouge traverse le pont et des mouettes passent.',
};

const COLS = 64;
const ROWS = 36;
const FRAMES = 160; // the most a loop of 10 s holds at 60 ms: the minute hand turns 27 degrees a frame
const CX = 17; // the clock: center cell
const CY = 14;
const R = 5.6;
const DECK = 28; // the bridge
const WATER = 31;

const hash = (x, y, s = 0) => {
  let h = Math.imul(x + 101, 374761393) ^ Math.imul(y + 7, 668265263) ^ Math.imul(s + 3, 1274126177);
  h = Math.imul(h ^ (h >>> 13), 1103515245);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
};
/** Rounds a blend so that the frames share a small set of colors. */
const step = (v, n = 6) => Math.round(clamp(v, 0, 1) * n) / n;

function sky(cv, day) {
  for (let y = 0; y < WATER; y++) {
    for (let x = 0; x < COLS; x++) {
      const bg = mix(mix('#0c1226', '#5d8fc4', day), mix('#2a2140', '#f2c79a', day), step(y / DECK, 14));
      const h = hash(x, y);
      let ch = h < 0.2 ? '.' : h < 0.35 ? '`' : h < 0.5 ? "'" : h < 0.6 ? '-' : ',';
      let fg = mix(bg, '#ffffff', 0.1);
      if (h > 0.965 && day < 0.4 && y < 18) {
        ch = h > 0.985 ? '*' : '+';
        fg = '#f6eed0';
      }
      cv.set(x, y, ch, fg, bg);
    }
  }
}

/** The Elizabeth Tower: spire, belfry, the clock stage, a long shaft of narrow windows. */
function tower(cv, day) {
  const stone = mix('#4a3f2c', '#d2b06a', day);
  const dark = mix('#241e14', '#8a6c38', day);
  const lit = mix('#ffd77a', '#3a2c18', day);
  const box = (x0, x1, y0, y1, fill) => {
    for (let y = y0; y <= y1; y++) for (let x = x0; x <= x1; x++) fill(x, y, x === x0, x === x1);
  };
  // Spire: a slim pyramid with a gilded tip.
  cv.set(CX, 0, '*', '#ffd04a');
  cv.set(CX, 1, 'A', '#ffd04a');
  for (let y = 2; y <= 5; y++) {
    const hw = Math.floor((y - 1) * 0.9);
    for (let x = CX - hw; x <= CX + hw; x++) {
      const edge = x === CX - hw || x === CX + hw;
      cv.set(x, y, edge ? (x < CX ? '/' : '\\') : y % 2 ? '^' : ':', edge ? stone : dark, mix(stone, '#000000', edge ? 0.55 : 0.3));
    }
  }
  // Belfry: pointed openings, the bells behind.
  box(CX - 5, CX + 5, 6, 7, (x, y, l, r) => {
    const ch = l ? '[' : r ? ']' : y === 6 ? (x % 2 ? 'n' : '|') : x % 2 ? ':' : '|';
    cv.set(x, y, ch, y === 6 ? stone : dark, mix(stone, '#000000', 0.45));
  });
  // Clock stage: a square of carved stone around the face.
  box(CX - 7, CX + 7, 8, 20, (x, y, l, r) => {
    const ch = l || r ? '#' : y === 8 || y === 20 ? '=' : '%&§8'[(x + y) % 4];
    cv.set(x, y, ch, l || r ? stone : dark, mix(stone, '#000000', l || r ? 0.25 : 0.4));
  });
  for (const x of [CX - 7, CX + 7]) cv.set(x, 7, '^', '#ffd04a');
  // Shaft: narrow gothic windows down to the bridge.
  box(CX - 6, CX + 6, 21, DECK - 1, (x, y, l, r) => {
    const win = !l && !r && x % 2 === 0;
    const ch = l || r ? '|' : win ? (y % 3 === 0 ? 'n' : '|') : y % 3 === 0 ? '-' : ':';
    cv.set(x, y, ch, win ? lit : stone, mix(stone, '#000000', win ? 0.55 : 0.35));
  });
}

/** The clock face: a ring, twelve marks, two hands; it glows at night. */
function clock(cv, t, day) {
  const face = mix('#f4e6b0', '#efe8d4', day);
  const ink = '#1c1a16';
  for (let y = CY - 6; y <= CY + 6; y++) {
    for (let x = CX - 6; x <= CX + 6; x++) {
      const dx = x - CX;
      const dy = y - CY;
      const d = Math.hypot(dx, dy);
      if (d > R + 0.5) continue;
      if (d > R - 0.6) {
        const a = Math.atan2(dy, dx);
        const s = Math.abs(Math.sin(a));
        const c = Math.abs(Math.cos(a));
        const ch = s > 0.92 ? (dy < 0 ? '_' : '¯') : c > 0.92 ? '|' : dx * dy < 0 ? '/' : '\\';
        cv.set(x, y, ch, '#ffd04a', mix('#2a2418', face, 0.15));
        continue;
      }
      cv.set(x, y, '·', mix(face, '#b8a880', 0.5), face);
    }
  }
  // Hour marks.
  for (let h = 0; h < 12; h++) {
    const a = (h / 12) * TAU - Math.PI / 2;
    const x = Math.round(CX + Math.cos(a) * (R - 1.4));
    const y = Math.round(CY + Math.sin(a) * (R - 1.4));
    cv.set(x, y, h % 3 === 0 ? (h % 6 === 0 ? '|' : '-') : '.', ink);
  }
  // Hands: the hour hand once round, the minute hand twelve times.
  // A hand is a clean digital line: one cell per step along its major axis, never two side by
  // side, so a slanted hand stays one stroke wide.
  const hand = (turns, len, heavy, color) => {
    const a = turns * TAU - Math.PI / 2;
    const ux = Math.cos(a);
    const uy = Math.sin(a);
    const s = Math.abs(uy);
    const c = Math.abs(ux);
    const major = Math.max(c, s);
    const n = Math.round(len * major);
    for (let i = 1; i <= n; i++) {
      const x = Math.round(CX + (ux / major) * i);
      const y = Math.round(CY + (uy / major) * i);
      let ch = s > 0.92 ? '|' : c > 0.92 ? (heavy ? '=' : '-') : ux * uy > 0 ? '\\' : '/';
      if (i === n && !heavy) ch = c > 0.92 ? (ux > 0 ? '>' : '<') : s > 0.92 ? (uy > 0 ? 'v' : '^') : ch;
      cv.set(x, y, ch, color);
    }
  };
  // Twelve turns a loop is fast (27 degrees a frame): the minute hand is also drawn faintly half a
  // frame behind, so its sweep reads as one smooth motion.
  const minute = t * 12;
  hand(minute - 6 / FRAMES, R - 1.2, false, mix(face, '#3a2a10', 0.4));
  hand(minute, R - 1.2, false, '#3a2a10');
  hand(t + 2 / 12, 3, true, '#000000');
  cv.set(CX, CY, 'o', '#000000');
}

/** The Houses of Parliament, a long row of pinnacles and windows behind the bridge. */
function parliament(cv, day) {
  const stone = mix('#3a3224', '#c4a264', day);
  const lit = mix('#ffd77a', '#4a3a20', day);
  for (let x = CX + 8; x < COLS; x++) {
    const tall = (x - CX) % 9 === 0;
    const top = tall ? 17 : 21 + ((x % 3) === 0 ? -1 : 0);
    for (let y = top; y < DECK; y++) {
      let ch;
      let fg = stone;
      if (y === top) ch = tall ? 'A' : '^';
      else if (tall && y < 21) ch = y === 18 ? 'H' : '|';
      else if (y === 22 || y === 25) ch = '=';
      else if (x % 2 === 0) {
        ch = 'n';
        fg = lit;
      } else ch = ':';
      cv.set(x, y, ch, fg, mix(stone, '#000000', y === top ? 0.2 : 0.5));
    }
  }
}

/** The bridge, its arches, the river under it. */
function bridge(cv, t, day) {
  const green = mix('#14301e', '#3f7a52', day);
  for (let x = 0; x < COLS; x++) {
    cv.set(x, DECK, x % 4 === 0 ? '+' : '=', mix('#9aa0a4', '#e0e4e0', day), mix(green, '#000000', 0.2));
    cv.set(x, DECK - 1, x % 2 ? '|' : 'i', mix('#3a4a40', '#2a5a3c', day));
  }
  for (let y = DECK + 1; y < ROWS; y++) {
    for (let x = 0; x < COLS; x++) {
      const k = ((x % 16) + 16) % 16;
      const arch = Math.abs(k - 8) < 6 - Math.max(0, DECK + 2 - y) * 1.5;
      const pier = !arch && y < WATER + 1;
      if (pier) {
        cv.set(x, y, y === DECK + 1 ? '_' : '#', mix('#4a5048', '#a8a89c', day), mix(green, '#000000', 0.3));
        continue;
      }
      // Water: ripples that run along, eight whole periods per loop.
      const w = Math.sin((x * 0.7 + y * 1.3) + TAU * t * 8);
      const bg = mix(mix('#06101c', '#2a4a6a', day), mix('#0a1626', '#3c6080', day), step((y - DECK) / 8, 3));
      cv.set(x, y, w > 0.5 ? '~' : w > -0.2 ? '-' : '_', mix(bg, '#c8d8e8', 0.3), bg);
    }
  }
  // Light of the lamps and the clock on the water at night.
  if (day < 0.5) for (let y = WATER; y < ROWS; y++) cv.set(CX + ((y + Math.floor(t * 24)) % 2), y, '~', '#ffd77a');
}

/** A red double-decker crossing the bridge once per loop. */
function bus(cv, t, f) {
  const art = [' ____________ ', '|[][][][][][]\\', '|[][][][][]|[]|', "'-(o)----(o)-'"];
  const span = COLS + 16;
  const x0 = Math.round(-15 + t * span);
  art.forEach((line, row) => [...line].forEach((ch, col) => {
    if (ch === ' ') return;
    const win = ch === '[' || ch === ']';
    const wheel = ch === 'o' || ch === '(' || ch === ')';
    const spin = wheel && ch === 'o' ? (f % 2 ? 'o' : '+') : ch;
    const c = cv.get(x0 + col, DECK - 4 + row);
    if (c) cv.set(x0 + col, DECK - 4 + row, spin, win ? '#fff2c0' : wheel ? '#e8e8e8' : '#ffd0c8', wheel ? '#1a1a1a' : '#c8202a');
  }));
}

function gulls(cv, t, f) {
  [[0, 0], [9, 2], [20, -1]].forEach(([dx, dy], i) => {
    const x = Math.round(COLS + 4 - ((t * (COLS + 16) + dx * 1.7) % (COLS + 16)));
    const y = Math.round(4 + dy + i + Math.sin(TAU * t * 3 + i) * 0.7);
    const c = cv.get(x, y);
    if (c && x > CX + 8) cv.set(x, y, (f + i * 2) % 4 < 2 ? 'v' : '-', '#f4f4f0');
  });
}

function scene(t, f) {
  const cv = new Canvas(COLS, ROWS);
  const day = step(clamp(0.5 + Math.cos(TAU * t) * 1.4, 0, 1), 8);
  sky(cv, day);
  gulls(cv, t, f);
  parliament(cv, day);
  tower(cv, day);
  clock(cv, t, day);
  bridge(cv, t, day);
  bus(cv, t, f);
  return cv;
}

export function draw(font) {
  const frames = loop(FRAMES, (f) => ({ ms: 60, cels: [scene((f % FRAMES) / FRAMES, f % FRAMES)] }));
  return { cols: COLS, rows: ROWS, font, layers: [{ name: 'Big Ben' }], frames };
}
