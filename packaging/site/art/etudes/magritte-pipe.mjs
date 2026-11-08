// The Treachery of Images (Magritte, 1929): the pipe on its flat beige ground, the line under it
// in real text; smoke curls out of the bowl, and a second line owns up to being text.
import { Canvas } from '../project-text.mjs';
import { TAU, clamp, loop, mix } from '../glyph-kit.mjs';

export const meta = {
  title: 'The Treachery of Images',
  category: 'painting',
  rights: 'protected',
  note: 'La fumée sort du fourneau en volutes ; sous « Ceci n\'est pas une pipe. », une seconde ligne se tape : « (and this is not text) ».',
};

const COLS = 64;
const ROWS = 36;
const FRAMES = 40;
const SUB = 4;
/** How far down the pipe sits, to leave the smoke room above it. */
const DY = 3;

/**
 * How much of cell (cx, cy) a shape covers, from SUB x SUB samples, and the glyph that draws
 * its edge there: the side the shape lies on gives the stroke.
 */
function cover(inside, cx, cy) {
  let n = 0;
  let sx = 0;
  let sy = 0;
  for (let j = 0; j < SUB; j++) {
    for (let i = 0; i < SUB; i++) {
      const x = (i + 0.5) / SUB;
      const y = (j + 0.5) / SUB;
      if (inside(cx + x, cy + y)) {
        n++;
        sx += x - 0.5;
        sy += y - 0.5;
      }
    }
  }
  const cov = n / (SUB * SUB);
  if (n === 0 || n === SUB * SUB) return { cov, ch: null };
  const a = Math.atan2(sy, sx) / (Math.PI / 4);
  const sector = ((Math.round(a) % 8) + 8) % 8;
  const level = (lo, mid, hi) => (cov < 0.35 ? lo : cov < 0.65 ? mid : hi);
  const ch = [
    '(', '/', level('_', '-', '¯'), '\\', ')', '/', level('¯', '-', '_'), '\\',
  ][sector];
  return { cov, ch };
}

// The pipe, in cells: a bowl on the left, the stem running right to a black mouthpiece.
const bowl = (x, y) => {
  if (y < 6 || y > 26) return false;
  const half = 6.4 + (26 - y) * 0.06 - Math.max(0, y - 20) ** 2 * 0.13;
  return Math.abs(x - 15) < half;
};
const stemTop = (x) => 15.2 - (x - 20) * 0.06 - Math.max(0, x - 42) * 0.05;
const stemBottom = (x) => 22.4 - (x - 20) * 0.15 - Math.max(0, x - 42) * 0.06;
const stem = (x, y) => x > 19 && x < 59 && y > stemTop(x) && y < stemBottom(x);
const mouth = (x) => x > 46;
const rim = (x, y) => ((x - 15) / 6.6) ** 2 + ((y - 6.3) / 1.6) ** 2 < 1;
const hole = (x, y) => ((x - 15) / 5.2) ** 2 + ((y - 6.4) / 1) ** 2 < 1;
const pipe = (x, y) => bowl(x, y) || stem(x, y) || rim(x, y);

const C = {
  ground: '#d9cb9c', ground2: '#cdbb86', ink: '#2a2116',
  wood: '#8a5328', wood2: '#5e3418', wood3: '#3a1f0e', shine: '#d8955a', glow: '#f2c48c',
  black: '#17130f', black2: '#2e2924', band: '#c9c6bd', smoke: '#fbf8f0', smoke2: '#8f8778', hole: '#1d120a',
};

export function draw(font) {
  const frames = loop(FRAMES, (f) => {
    const t = (f % FRAMES) / FRAMES;
    const cv = new Canvas(COLS, ROWS);
    // The flat ground of the painting, a shade lighter at the top.
    for (let y = 0; y < ROWS; y++) for (let x = 0; x < COLS; x++) cv.set(x, y, ' ', null, mix(C.ground, C.ground2, y / ROWS));
    // The pipe: wood lit from the upper left, grain in the bowl, a shine along the top.
    for (let cy = 0; cy < ROWS; cy++) {
      for (let cx = 0; cx < COLS; cx++) {
        const { cov, ch } = cover(pipe, cx, cy - DY);
        if (cov === 0) continue;
        const x = cx + 0.5;
        const y = cy + 0.5 - DY;
        const black = stem(x, y) && mouth(x);
        if (ch) {
          cv.set(cx, cy, ch, black ? C.black : C.wood3);
          continue;
        }
        let fg;
        let g;
        let bg;
        if (black) {
          bg = C.black;
          const top = y - stemTop(x) < 1.1;
          g = top ? '~' : x > 57 ? ']' : '=';
          fg = top ? '#8c867c' : C.black2;
          if (cx === 47) [g, fg] = ['|', C.band];
        } else {
          bg = C.wood;
          const light = clamp(0.5 - (x - 15) / 16 - (y - 14) / 24, 0, 1);
          const grain = Math.sin((x - 15) * 1.3 + Math.sin(y * 0.7) * 1.4);
          const shineRow = stem(x, y) && y - stemTop(x) < 1.1;
          if (shineRow) [g, fg] = ['-', C.shine];
          else if (bowl(x, y) && Math.abs(x - 11.5) < 0.6 && y > 9 && y < 22) [g, fg] = ['|', C.glow];
          else if (grain > 0.55) [g, fg] = [light > 0.4 ? ')' : '(', mix(C.wood2, C.shine, light)];
          else [g, fg] = [" .:;"[Math.floor(light * 3.99)], mix(C.wood2, C.shine, light)];
          if (x > 21 && y > stemBottom(x) - 1) [g, fg] = ['_', C.wood3];
        }
        cv.set(cx, cy, g, fg, bg);
      }
    }
    // The dark mouth of the bowl.
    for (let cy = 4 + DY; cy < 9 + DY; cy++) {
      for (let cx = 8; cx < 23; cx++) {
        const { cov, ch } = cover(hole, cx, cy - DY);
        if (!cov) continue;
        if (ch) cv.set(cx, cy, ch === '-' || ch === '_' || ch === '¯' ? ch : '°', C.hole);
        else cv.set(cx, cy, '*', '#5a2c12', C.hole);
      }
    }
    // Smoke: three wisps rising from the bowl, each a string of curls that climbs one full
    // spacing per loop, so that the loop is seamless.
    const curls = ['(', ')', 's', 'S', '~', '?', '@', '°'];
    for (let w = 0; w < 3; w++) {
      for (let k = -1; k < 6; k++) {
        const u = (k + t) / 6;
        const y = 5 + DY - u * 9;
        const x = 12 + w * 3 + 1.8 * Math.sin(u * 7 + w * 2 + t * TAU) + u * 6;
        if (u < 0 || y < 0) continue;
        const fade = 1 - u;
        cv.set(Math.round(x), Math.floor(y), curls[(Math.floor(u * 12) + w * 3) % curls.length], mix(C.ground, w === 1 ? C.smoke : C.smoke2, 0.3 + fade * 0.7));
      }
    }
    // The line of the painting, in real text, and the second one that types itself and goes.
    const line = 'Ceci n\'est pas une pipe.';
    [...line].forEach((ch, i) => cv.set(16 + i, 31, ch, C.ink));
    const more = '(and this is not text)';
    const n = f % FRAMES;
    const shown = n < 8 ? 0 : n < 30 ? Math.min(more.length, n - 8) : Math.max(0, more.length - (n - 30) * 3);
    [...more.slice(0, shown)].forEach((ch, i) => cv.set(17 + i, 33, ch, '#7d6f52'));
    return { ms: 120, cels: [cv] };
  });
  return { cols: COLS, rows: ROWS, font, layers: [{ name: 'Pipe' }], frames };
}
