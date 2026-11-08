// A cabin in the pines on a rainy night, for the clips of the Replace glyph filter and of the
// layers: night, pines, cabin and rain each on a layer. The rain is one glyph, so that
// replacing `|` with `*` on every frame turns the rain into snow. Every cell carries a character a shade apart from its background
// (check-glyph-art.mjs --on-color).
import { loop } from './glyph-kit.mjs';
import { Canvas } from './project-text.mjs';

const W = 48;
const H = 28;
const FRAMES = 14;
/** Rows a drop falls per frame: FRAMES * FALL is the height, so that the loop closes. */
const FALL = 2;
const clamp = (v, lo, hi) => Math.max(lo, Math.min(hi, v));

function hash(x, y, seed = 0) {
  let h = (x * 374761393 + y * 668265263 + seed * 2147483647) | 0;
  h = Math.imul(h ^ (h >>> 13), 1274126177);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
}

const SKY = ['#0a0f24', '#0e1630', '#131d3c', '#182448', '#1d2b52'];
const C = {
  star: '#3a4a7a',
  hill: ['#141f38', '#1f2d4d'],
  pine: ['#0f2a22', '#1d4636', '#2f6a4e'],
  trunk: '#3b2a1e',
  wall: ['#4a2f1e', '#6b4429', '#8a5a35'],
  roof: ['#3a1c1c', '#6e2d2a', '#94403a'],
  window: ['#ffc94d', '#fff1b8', '#c98a12'],
  door: '#2a1a12',
  smoke: ['#2e3550', '#4b5475'],
  ground: ['#0f1f17', '#1a3324', '#28503a'],
  puddle: ['#1d2b52', '#3c5a8f'],
  rain: '#9fc3ff',
};

/** The still layers: the night (sky, hills, ground), the pines, the cabin and its light. */
function scene() {
  const [night, pines, cabin] = [new Canvas(W, H), new Canvas(W, H), new Canvas(W, H)];
  let cv = night;
  const ridge = (x, base, amp, f, seed) => base - amp * (0.5 + 0.5 * Math.sin(x * f + seed)) - 1.2 * hash(x, 0, seed);
  for (let y = 0; y < H; y++) {
    for (let x = 0; x < W; x++) {
      const sky = SKY[clamp(Math.floor((y / 19) * SKY.length), 0, SKY.length - 1)];
      const r = hash(x, y, 1);
      cv.set(x, y, r < 0.04 ? '.' : r < 0.5 ? "'" : '`', r < 0.04 ? '#5b6fa8' : C.star, sky);
      if (y >= ridge(x, 19, 4, 0.18, 1)) cv.set(x, y, '^', C.hill[1], C.hill[0]);
    }
  }
  cv = pines;
  // Pines: tiers of needles, edged with slopes, the lit side to the left, on a dark trunk.
  const pine = (px, top, h) => {
    for (let y = top; y < top + h; y++) {
      const k = y - top;
      const half = Math.floor(k / 3) + (k % 3);
      for (let x = px - half; x <= px + half; x++) {
        const ch = x === px - half ? '/' : x === px + half ? '\\' : '^';
        cv.set(x, y, ch, C.pine[x <= px ? 2 : 1], C.pine[0]);
      }
    }
    cv.set(px, top + h, '!', '#5a4030', C.trunk);
  };
  for (const [px, top, h] of [[3, 9, 12], [9, 12, 10], [41, 8, 13], [46, 12, 9], [35, 13, 8], [14, 15, 6]]) pine(px, top, h);
  cv = night;
  // The ground, wet grass with puddles reflecting the sky.
  for (let y = 21; y < H; y++) {
    for (let x = 0; x < W; x++) {
      const r = hash(x, y, 7);
      cv.set(x, y, r < 0.5 ? '"' : r < 0.8 ? ',' : ';', C.ground[r < 0.5 ? 2 : 1], C.ground[0]);
    }
  }
  for (const [px, py, w] of [[6, 25, 5], [30, 26, 7], [40, 23, 4]]) {
    for (let x = px; x < px + w; x++) cv.set(x, py, '~', C.puddle[1], C.puddle[0]);
  }
  cv = cabin;
  // The cabin: plank walls, a gabled roof, a warm window, a door and a smoking chimney.
  const [left, right, eaves, sill] = [18, 31, 14, 21];
  for (let y = eaves; y < sill; y++) {
    for (let x = left; x <= right; x++) cv.set(x, y, '=', C.wall[y % 2 ? 2 : 1], C.wall[0]);
  }
  for (let y = 0; y < 6; y++) {
    for (let x = left - 1 + y; x <= right + 1 - y; x++) {
      const edge = x === left - 1 + y ? '/' : x === right + 1 - y ? '\\' : '-';
      cv.set(x, eaves - 1 - y, edge, C.roof[edge === '-' ? 1 : 2], C.roof[0]);
    }
  }
  for (let y = 4; y < 9; y++) cv.set(28, y, '#', '#6a6a7a', '#3a3a48');
  for (let y = 16; y <= 18; y++) {
    for (let x = 20; x <= 23; x++) cv.set(x, y, x === 21 || y === 17 ? '+' : '.', C.window[2], y === 16 ? C.window[1] : C.window[0]);
  }
  for (let y = 16; y < sill; y++) for (let x = 26; x <= 28; x++) cv.set(x, y, x === 28 && y === 18 ? 'o' : '|', '#4a3020', C.door);
  // The light of the window on the grass.
  for (let y = sill; y < sill + 3; y++) {
    for (let x = 19 - (y - sill); x <= 24 + (y - sill); x++) cv.set(x, y, '"', '#8a7a3a', '#1f2a18');
  }
  // Smoke curling out of the chimney.
  for (const [x, y, ch, c] of [[28, 3, 'o', 1], [29, 2, '~', 1], [30, 1, 'o', 0], [31, 0, '~', 0]]) cv.set(x, y, ch, C.smoke[1], c ? C.smoke[0] : null);
  return [night, pines, cabin];
}

/** The rain of frame `f`: one glyph, `|`, falling straight down. */
function rain(f) {
  const cv = new Canvas(W, H);
  for (let i = 0; i < 90; i++) {
    const x = Math.floor(hash(i, 0, 21) * W);
    const y = (Math.floor(hash(i, 1, 22) * H) + f * FALL) % H;
    cv.set(x, y, '|', C.rain, null);
  }
  return cv;
}

export function rainyCabin(font) {
  const still = scene();
  const frames = loop(FRAMES, (f) => ({ ms: 80, cels: [...still.map((cv) => cv.clone()), rain(f)] }));
  return { cols: W, rows: H, font, layers: [{ name: 'Night' }, { name: 'Pines' }, { name: 'Cabin' }, { name: 'Rain' }], frames };
}
