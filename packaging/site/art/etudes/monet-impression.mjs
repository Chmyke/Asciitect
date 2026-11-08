// Impression, Sunrise (Monet, 1872): the harbor of Le Havre in a blue haze, the orange sun low
// over the water and its broken reflection, a dark rowing boat in front. Grounds of color by
// zone, brush strokes as glyphs; the boat rocks and the reflection shimmers.
import { Canvas } from '../project-text.mjs';
import { TAU, clamp, loop, mix, rng } from '../glyph-kit.mjs';

export const meta = {
  title: 'Impression, Sunrise',
  category: 'painting',
  rights: 'free',
  note: 'La barque tangue, les petites barques au loin dansent, le reflet orange du soleil ondule sur l\'eau.',
};

const COLS = 64;
const ROWS = 36;
const FRAMES = 16;
const HORIZON = 17;
/** Blends in a few steps only, to keep the colors of a frame under the 256 of a GIF. */
const q = (v) => Math.round(clamp(v, 0, 1) * 6) / 6;
const SUN = { x: 38, y: 10 };

const C = {
  sky: '#7f97a5', sky2: '#a7a6a0', glow: '#d6a07c', haze: '#6a8494', water: '#3f5d6e', water2: '#557789',
  stroke: '#9fb4bf', dark: '#2f4654', ship: '#4c6474', ship2: '#5d7586', sun: '#ff6a1f', sun2: '#ff9a4a',
  boat: '#0b1218', boat2: '#152029', far: '#24363f',
};

// The rowing boat, three poses of its rocking: bow up, level, bow down.
const BOAT = [
  [
    '            O         ',
    '           /#\      _/',
    '    ,      |#|    _/  ',
    '  _/|_____/_A_\__/    ',
    ' (__________________) ',
    "   `--..________..-'  ",
  ],
  [
    '            O          ',
    '           /#\         ',
    '    ,      |#|       _/',
    '  _/|_____/_A_\_____/  ',
    ' \__________________/  ',
    "  `--..________..--'   ",
  ],
  [
    '            O          ',
    '           /#\         ',
    '  _        |#|         ',
    '  \`._____/_A_\______./',
    '   \__________________/',
    "    `--..________..-'  ",
  ],
];

const FAR = [
  ['  i  ', ' _|_ ', ' \\_/ '],
  [' ,o  ', '_/|__', '\\___/'],
];

export function draw(font) {
  const r = rng(1872);
  // Fixed brush strokes of the sky and the haze, and the masts of the harbor.
  const strokes = Array.from({ length: 70 }, () => ({ x: Math.floor(r() * COLS), y: Math.floor(r() * HORIZON), ch: "`',.-~:;"[Math.floor(r() * 8)] }));
  const masts = [3, 6, 7, 11, 14, 15, 19, 24].map((x, i) => ({ x, top: 4 + Math.floor(r() * 6), h: i % 2 }));
  const frames = loop(FRAMES, (f) => {
    const t = (f % FRAMES) / FRAMES;
    const cv = new Canvas(COLS, ROWS);
    // Sky: blue-grey, warming around the sun; the haze over the harbor; the water below.
    for (let y = 0; y < ROWS; y++) {
      for (let x = 0; x < COLS; x++) {
        let bg;
        if (y < HORIZON) {
          const warm = clamp(1 - Math.hypot((x - SUN.x) / 26, (y - SUN.y) / 10), 0, 1);
          bg = mix(mix(C.sky, C.sky2, q(y / HORIZON)), C.glow, q(warm * 0.7));
        } else bg = mix(C.haze, C.water, q((y - HORIZON) / 8));
        cv.set(x, y, ' ', null, bg);
      }
    }
    for (const s of strokes) cv.set(s.x, s.y, s.ch, C.stroke);
    // The harbor on the left, ghostly: masts, yards, hulls, a chimney and its smoke.
    for (const m of masts) {
      for (let y = m.top; y < HORIZON; y++) cv.set(m.x, y, '|', C.ship);
      cv.set(m.x - 1, m.top + 2, '-', C.ship2);
      cv.set(m.x + 1, m.top + 2, '-', C.ship2);
      if (m.h) cv.set(m.x, m.top - 1, '+', C.ship2);
    }
    for (let x = 1; x < 27; x++) cv.set(x, HORIZON - 1, x % 7 === 3 ? 'H' : '=', C.ship);
    for (let x = 2; x < 25; x++) cv.set(x, HORIZON, x % 5 ? '_' : '#', C.far);
    cv.set(52, HORIZON - 3, '|', C.ship2);
    cv.set(52, HORIZON - 2, '|', C.ship2);
    cv.set(51, HORIZON - 1, '/', C.ship2);
    cv.set(53, HORIZON - 1, '\\', C.ship2);
    for (let k = -1; k < 6; k++) {
      const u = (k + t) / 6;
      if (u < 0 || u >= 1) continue;
      cv.set(Math.round(53 + u * 6 + Math.sin(u * 5 + t * TAU)), Math.floor(HORIZON - 4 - u * 6), "oO°*'."[Math.floor(u * 6)], mix(C.ship2, C.sky2, q(u)));
    }
    // The water: small horizontal strokes rolling slowly, a whole wave per loop.
    for (let y = HORIZON + 1; y < ROWS; y++) {
      for (let x = 0; x < COLS; x++) {
        const v = Math.sin(x * 0.55 + y * 1.7 + t * TAU) + Math.sin(x * 0.21 - y * 0.9 - 2 * t * TAU);
        const ch = v > 1.5 ? '=' : v > 1.1 ? '~' : v > 0.6 ? '-' : v < -1.5 ? '.' : v < -1.2 ? '_' : v < -0.9 ? ',' : null;
        if (ch) cv.set(x, y, ch, v > 0 ? C.water2 : C.dark);
      }
    }
    // The sun, and its reflection: orange dashes in a column that sways row by row.
    // The sun: a small disc of orange ground, lit in its middle.
    for (const [dx, dy, ch] of [[-1, 0, '('], [0, 0, '@'], [1, 0, ')'], [0, -1, '_'], [0, 1, '-']]) {
      cv.set(SUN.x + dx, SUN.y + dy, ch, dx || dy ? '#ffc08a' : '#ffe2c2', C.sun);
    }
    for (let y = HORIZON + 1; y < ROWS - 1; y++) {
      const k = y - HORIZON;
      const sway = 1.6 * Math.sin(t * TAU + k * 1.1) + 0.8 * Math.sin(2 * t * TAU - k * 0.7);
      const len = 2 + ((k * 7) % 4) + (k > 8 ? 2 : 0);
      const x0 = Math.round(SUN.x + 0.5 + sway - len / 2);
      for (let i = 0; i < len; i++) {
        const ch = i === 0 || i === len - 1 ? '-' : (k + i) % 3 ? '=' : '~';
        cv.set(x0 + i, y, ch, i === 0 || i === len - 1 ? C.sun2 : C.sun);
      }
    }
    // Two boats far off, bobbing; the rowing boat in front, rocking, its oar dipping.
    const bob = (p) => Math.round(0.6 * Math.sin(t * TAU + p));
    const far = (art, x, y, col) => art.forEach((line, j) => [...line].forEach((ch, i) => ch !== ' ' && cv.set(x + i, y + j, ch, col)));
    far(FAR[0], 46, 20 + bob(1), C.far);
    far(FAR[1], 27, 21 + bob(3), C.far);
    const pose = [0, 1, 2, 1][Math.floor(t * 4) % 4];
    const by = 25;
    BOAT[pose].forEach((line, j) => {
      // The hull is a dark mass: dense strokes fill it between its two ends.
      const from = line.search(/\S/);
      const to = line.trimEnd().length;
      [...line].forEach((ch, i) => {
        const hull = j >= 4 && i >= from && i < to;
        if (hull && (ch === '_' || ch === ' ')) cv.set(8 + i, by + j, j === 4 ? '#' : '=', C.boat);
        else if (ch !== ' ') cv.set(8 + i, by + j, ch, j < 3 ? C.boat2 : C.boat);
      });
    });
    // The oar of the standing rower, behind the stern, and the ripples it leaves.
    const dip = Math.sin(t * TAU);
    cv.set(6, by + 3 + (dip > 0 ? 1 : 0), dip > 0 ? '\\' : '/', C.boat);
    cv.set(5, by + 4 + (dip > 0 ? 1 : 0), '~', C.water2);
    for (let i = 0; i < 22; i++) cv.set(8 + i, by + 6, i % 3 === 1 ? '~' : '-', mix(C.boat2, C.water2, 0.5));
    return { ms: 130, cels: [cv] };
  });
  return { cols: COLS, rows: ROWS, font, layers: [{ name: 'Harbor' }], frames };
}
