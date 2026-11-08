// Sudden Shower over Shin-Ohashi Bridge and Atake (Hiroshige, 1857), drawn from memory: a black
// cloud, the far bank lost in the rain, the river, a log raft with its boatman, and the wooden
// bridge crossing the picture with people hurrying under umbrellas and straw coats. The rain
// falls in fine oblique lines over everything.
import { Canvas } from '../project-text.mjs';
import { TAU, loop, mix, rule } from '../glyph-kit.mjs';
import { noise } from '../glyph-paint.mjs';

export const meta = {
  title: 'Sudden Shower over Shin-Ohashi',
  category: 'painting',
  rights: 'free',
  note: 'La pluie tombe en traits obliques, les passants courbés sous leurs parapluies traversent le pont, le radeau tangue sur le fleuve.',
};

const COLS = 64;
const ROWS = 36;
const FRAMES = 72;

const SKY = ['#16181c', '#2a2e33', '#4a5056', '#7c837f', '#a9b0a6'];
const RIVER = '#3f6f7c';
const RIVER_DEEP = '#2d5866';
const RIVER_INK = ['#7fa8b0', '#5d8e9a', '#a9c6c4'];
const BANK = '#34423a';
const BANK_INK = '#56665a';
const DECK = '#a8854f';
const DECK_INK = '#d8b678';
const SIDE = '#5e4630';
const SIDE_INK = '#8a6a48';
const POST = '#3a2c20';
const RAIL = '#2a1e14';
const RAIN = '#e2e8ec';
const RAIN_DIM = '#a6b2b8';

/** The top of the bridge deck at column x: it rises from the bottom left to the right in a
 * gentle arc, bowed up in the middle. */
const deckY = (x) => 30 - x * 0.13 - 2.2 * Math.sin((Math.PI * x) / 80);
const PLANKS = 1.6; // the thickness of the deck, then of the beam under it, in cells
const BEAM = 1;
/** The far bank, a dark line of trees and roofs lost in the rain. */
const bankTop = (x) => (x > 46 ? 99 : 10 - 1.8 * noise(x / 2.5, 0, 5) - (x < 14 ? 1 : 0));

// Masks of the people, walking right, bent under the rain, in two steps. Letters are filled
// cells (U umbrella, B body, C straw coat, H straw hat, S skin, D dark umbrella); other
// characters are strokes.
const UMBRELLA = [String.raw`
  _.---._
 /UUUUUUU\
'UUUUUUUUU'
    |SB
    BBBB
   BBBB
    /  >`, String.raw`
  _.---._
 /UUUUUUU\
'UUUUUUUUU'
    |SB
    BBBB
   BBBB
     |>`];
const STRAW = [String.raw`
   _H_
  HHHHH
 CCCCC
CCCCCC
CCCCC>
  / >`, String.raw`
   _H_
  HHHHH
 CCCCC
CCCCCC
CCCCC>
   |>`];
const FILL = {
  U: { bg: '#d9bf7e', fg: '#9a7e42', ch: (x) => (x % 2 ? '|' : "'") },
  D: { bg: '#3e4046', fg: '#6a6c72', ch: (x) => (x % 2 ? '|' : "'") },
  B: { bg: '#283252', fg: '#45507a', ch: (x, y) => ((x + y) % 2 ? ':' : ';') },
  R: { bg: '#5a2a38', fg: '#8a4a58', ch: (x, y) => ((x + y) % 2 ? ':' : ';') },
  C: { bg: '#8a6c38', fg: '#c8a462', ch: (x, y) => ((x + y) % 2 ? '/' : '\\') },
  H: { bg: '#b8944e', fg: '#e0c07a', ch: () => '^' },
  S: { bg: '#d8b088', fg: '#8a5a3a', ch: () => 'o' },
  L: { bg: '#7a5a34', fg: '#c09a5a', ch: () => '=' },
};
const STROKE = { '.': '#1c1c22', '-': '#1c1c22', '/': '#1c1c22', '\\': '#1c1c22', "'": '#1c1c22', '|': '#2a2018', _: '#1c1c22', '>': '#1c1c22' };
const WALKERS = [
  { art: UMBRELLA, x0: 0, swap: {} },
  { art: STRAW, x0: 17, swap: {} },
  { art: UMBRELLA, x0: 33, swap: { U: 'D', B: 'R' } },
  { art: UMBRELLA, x0: 52, swap: {} },
];
// The raft: logs, and the boatman leaning on his pole.
const RAFT = String.raw`
               _H_
               HHH
               CC\
               CC \
               /\  \
 LLLLLLLLLLLLLLLLLLL\
 ~ ~ ~ ~ ~ ~ ~ ~ ~ ~ ~`;

/** Draws a mask at (ox, oy), its letters filled, its strokes inked. */
function place(cv, art, ox, oy, swap = {}) {
  art.split('\n').slice(1).forEach((line, r) => [...line].forEach((ch, c) => {
    if (ch === ' ') return;
    const x = ox + c;
    const y = oy + r;
    const fill = FILL[swap[ch] ?? ch];
    if (fill) cv.set(x, y, fill.ch(x, y), fill.fg, fill.bg);
    else if (ch === '~') cv.set(x, y, '~', '#cfe0de');
    else cv.set(x, y, ch, STROKE[ch] ?? '#1c1c22');
  }));
}

export function draw(font) {
  const base = new Canvas(COLS, ROWS);
  for (let y = 0; y < ROWS; y++) {
    for (let x = 0; x < COLS; x++) {
      if (y >= bankTop(x) && y < 13 && bankTop(x) < 99) {
        // The far bank: dark trees, a few roofs.
        base.set(x, y, y < bankTop(x) + 1 ? '^' : (x * 7 + y) % 5 ? ':' : '"', BANK_INK, BANK);
      } else if (y < 12) {
        // The sky: a black cloud on top, paler toward the water.
        const k = Math.min(SKY.length - 1, Math.floor((y + 1.5 * noise(x / 6, y, 2)) / 2.4));
        const ink = mix(SKY[k], '#000000', 0.35);
        const n = noise(x / 3, y / 1.2, 3);
        base.set(x, y, n > 0.72 ? '=' : n > 0.62 ? '~' : n > 0.45 ? '-' : n > 0.3 ? '_' : n > 0.24 ? '`' : ' ', ink, SKY[k]);
      } else {
        const bg = y > 24 ? RIVER_DEEP : RIVER;
        const n = noise(x / 4, y * 1.3, 4);
        const ch = n > 0.74 ? '^' : n > 0.68 ? '~' : n > 0.55 ? '-' : n > 0.42 ? '_' : n > 0.36 ? '.' : n > 0.32 ? ',' : ' ';
        base.set(x, y, ch, RIVER_INK[(x + y) % 3], bg);
      }
    }
  }
  // The bridge: posts down to the water, then the deck and the beam under it. Each cell they
  // cross takes the share of deck, beam and river it holds as its color (in quarters), and the
  // three edges are drawn where they lie in the cell (¯ high, - middle, _ low, / where the arc
  // climbs a row), so the arc runs smoothly instead of in steps.
  const share = (a0, a1, y) => Math.max(0, Math.min(a1, y + 1) - Math.max(a0, y));
  const q = (v) => Math.round(v * 4) / 4;
  for (let x = 0; x < COLS; x++) {
    const yt = deckY(x);
    const top = Math.floor(yt);
    for (let y = top + 3; y < ROWS; y++) if (x % 7 === 2 || x % 7 === 3) base.set(x, y, x % 7 === 2 ? '|' : y % 3 ? '¦' : '!', '#1a140e', POST);
    for (let y = top + 4; y < ROWS; y++) if (x % 14 === 9) base.set(x, y, (y + x) % 2 ? '\\' : '/', '#2e241a', null);
    const edges = [[yt, SIDE], [yt + PLANKS, SIDE_INK], [yt + PLANKS + BEAM, '#1a140e']];
    for (let y = top; y <= Math.floor(yt + PLANKS + BEAM); y++) {
      const river = base.get(x, y)?.bg ?? RIVER;
      const deck = q(share(yt, yt + PLANKS, y));
      const side = q(share(yt + PLANKS, yt + PLANKS + BEAM, y));
      const bg = mix(mix(river, DECK, deck / Math.max(0.01, 1 - side)), SIDE, side);
      // The edge in this cell, if any; where the arc climbs into the next row, a slash.
      const edge = edges.find(([e]) => Math.floor(e) === y);
      let ch;
      let fg;
      if (edge) {
        const [e, ink] = edge;
        const climbs = Math.floor(e + deckY(x + 1) - yt) < y;
        ch = climbs ? '/' : rule(e).ch;
        fg = ink;
      } else if (deck >= side) {
        ch = x % 3 ? '=' : '-';
        fg = DECK_INK;
      } else {
        ch = x % 7 === 2 ? '|' : ':';
        fg = SIDE_INK;
      }
      base.set(x, y, ch, fg, bg);
    }
  }

  const frames = loop(FRAMES, (f) => {
    const t = f / FRAMES;
    const cv = base.clone();
    // The raft rocks on the swell, two whole turns per loop.
    place(cv, RAFT, 3, 12 + Math.round(0.6 * Math.sin(2 * TAU * t)));
    // The walkers advance one cell a frame and come round after the width of the picture.
    for (const w of WALKERS) {
      const x = ((w.x0 + f) % FRAMES) - 8;
      const art = w.art[Math.floor(f / 2) % 2];
      const height = art.split('\n').length - 1;
      const feet = Math.floor(deckY(x + 4) - 0.6); // the row just above the planks
      place(cv, art, x, feet - height + 1, w.swap);
    }
    // The rail, in front of the walkers' legs: a handrail along the same arc, posts every six
    // columns down to the planks.
    for (let x = 0; x < COLS; x++) {
      const yr = deckY(x) - 1.3;
      const rail = rule(yr);
      const climbs = Math.floor(deckY(x + 1) - 1.3) < rail.row;
      if (x % 6 === 0) {
        for (let y = rail.row + 1; y < Math.floor(deckY(x)); y++) cv.set(x, y, '|', RAIL, null);
        cv.set(x, rail.row, '+', RAIL, null);
      } else cv.set(x, rail.row, climbs ? '/' : rail.ch, RAIL, null);
    }
    // Rain: two veils of fine oblique lines falling at different paces, a whole number of
    // periods per loop.
    for (let y = 0; y < ROWS; y++) {
      for (let x = 0; x < COLS; x++) {
        const u = y - 2 * f + 720;
        const v = y - f + 720;
        const k = cv.get(x, y);
        if ((x + Math.floor(u / 4)) % 6 === 0 && u % 9 < 7) {
          cv.set(x, y, u % 4 === 3 ? '/' : '|', u % 9 < 2 ? RAIN : RAIN_DIM, k.bg ?? null);
        } else if ((x + Math.floor(v / 3) + 5) % 8 === 0 && v % 6 < 3) {
          cv.set(x, y, v % 6 === 0 ? "'" : v % 6 === 1 ? ',' : '/', RAIN_DIM, k.bg ?? null);
        }
      }
    }
    return { ms: 100, cels: [cv] };
  });
  return { cols: COLS, rows: ROWS, font, layers: [{ name: 'Shower' }], frames };
}
