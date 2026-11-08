// The Pale Blue Dot (Voyager 1, 1990, NASA, public domain): bands of sunlight scattered in the
// camera across the black, and in one of them the Earth, a single character. Light runs slowly
// along the bands; a caption types itself out, holds, and fades.
import { Canvas } from '../project-text.mjs';
import { BG, TAU, clamp, loop, mix } from '../glyph-kit.mjs';

export const meta = {
  title: 'Pale Blue Dot',
  category: 'place',
  rights: 'free',
  note: 'Des rayons de lumière diffractée ondulent dans le noir ; la Terre tient en un seul caractère, une légende s\'écrit puis s\'efface.',
};

const COLS = 64;
const ROWS = 36;
const FRAMES = 72;
const EARTH = [44, 15];
const CAPTION = "That's here. That's home.";
const SUB = 'Voyager 1, 6 billion km out';

const hash = (x, y, s = 0) => {
  let h = Math.imul(x + 101, 374761393) ^ Math.imul(y + 7, 668265263) ^ Math.imul(s + 3, 1274126177);
  h = Math.imul(h ^ (h >>> 13), 1103515245);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
};
const step = (v, n = 8) => Math.round(clamp(v, 0, 1) * n) / n;

// The bands of scattered light: axis at row 18, slant, width, color, how fast the light runs.
const BANDS = [
  { x: 9, slant: 0.18, w: 2.2, color: '#b06a3c', speed: 1 },
  { x: 23, slant: 0.2, w: 4.2, color: '#d9b48a', speed: -1 },
  { x: 43, slant: 0.21, w: 3.4, color: '#c98652', speed: 2 },
  { x: 56, slant: 0.19, w: 1.6, color: '#8a9cb0', speed: 1 },
];

function scene(f) {
  const t = f / FRAMES;
  const cv = new Canvas(COLS, ROWS, BG);
  for (let y = 0; y < 29; y++) {
    for (let x = 0; x < COLS; x++) {
      let best = null;
      for (const b of BANDS) {
        const ax = b.x + b.slant * (y - 18);
        const d = Math.abs(x + 0.5 - ax) / b.w;
        // Light runs along the band in waves, a whole number of times per loop.
        const wave = 0.75 + 0.25 * Math.sin(TAU * (y / 9 - t * b.speed) + b.x);
        const flicker = 0.85 + 0.15 * hash(x, y, Math.floor(t * 12) % 12 === 0 ? 1 : 2);
        const v = Math.exp(-d * d * 1.6) * wave * flicker * (1 - Math.abs(y - 14) / 30);
        if (!best || v > best.v) best = { v, b, d: x + 0.5 - ax };
      }
      const v = best.v;
      if (v < 0.12) {
        // Grain of the black: a few dim specks.
        if (hash(x, y, 7) > 0.975) cv.set(x, y, hash(x, y, 8) > 0.5 ? '.' : '`', '#2a3038');
        continue;
      }
      const edge = Math.abs(best.d) > best.b.w * 0.55;
      const ch = v > 0.8 ? '|' : v > 0.62 ? (edge ? (best.d < 0 ? '(' : ')') : '¦') : v > 0.45 ? ':' : v > 0.3 ? (hash(x, y) > 0.5 ? "'" : ',') : '.';
      // The bands lean a little: where the light is strong, a slanted stroke now and then.
      const stroke = v > 0.55 && hash(x, y, 3) > 0.8 ? '/' : ch;
      cv.set(x, y, stroke, mix(BG, best.b.color, step(0.25 + v * 0.85)));
    }
  }

  // The Earth: one character, blue, a hint brighter now and then.
  const [ex, ey] = EARTH;
  const pulse = (1 + Math.cos(TAU * t * 3)) / 2;
  cv.set(ex, ey, '·', mix('#7fb8ff', '#d8ecff', step(pulse, 4)));

  // The caption: typed one letter per frame, held, then faded; a mark rings the Earth meanwhile.
  const typed = clamp(f - 6, 0, CAPTION.length);
  const fade = f < 52 ? 1 : clamp(1 - (f - 52) / 10, 0, 1);
  if (typed > 0 && fade > 0) {
    const x0 = Math.floor((COLS - CAPTION.length) / 2);
    [...CAPTION.slice(0, typed)].forEach((ch, i) => {
      if (ch !== ' ') cv.set(x0 + i, 31, ch, mix(BG, '#e8eef4', step(fade, 5)));
    });
    if (typed < CAPTION.length && f % 2 === 0) cv.set(x0 + typed, 31, '_', mix(BG, '#e8eef4', step(fade, 5)));
    if (typed === CAPTION.length) {
      const s0 = Math.floor((COLS - SUB.length) / 2);
      [...SUB].forEach((ch, i) => ch !== ' ' && cv.set(s0 + i, 33, ch, mix(BG, '#6a7686', step(fade, 5))));
      const ring = mix(BG, '#9fd0ff', step(fade * 0.8, 5));
      cv.set(ex - 1, ey, '(', ring);
      cv.set(ex + 1, ey, ')', ring);
    }
  }
  return cv;
}

export function draw(font) {
  const frames = loop(FRAMES, (f) => ({ ms: 110, cels: [scene((f + 34) % FRAMES)] }));
  return { cols: COLS, rows: ROWS, font, layers: [{ name: 'Pale Blue Dot' }], frames };
}
