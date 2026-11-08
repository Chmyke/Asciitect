// Study: the pyramids of Giza and the Sphinx. The three pyramids under a hot sky, the Sphinx
// lying in front; sand blows across the desert and a caravan of camels walks by.
import { Canvas } from '../project-text.mjs';
import { TAU, art, loop, mix, stamp } from '../glyph-kit.mjs';

export const meta = {
  title: 'Pyramids of Giza',
  category: 'place',
  rights: 'free',
  note: 'Les trois pyramides et le Sphinx sous le soleil : le sable vole en traînées, une caravane de chameaux passe devant, le soleil miroite.',
};

const FRAMES = 80;
const HORIZON = 24;
const fract = (v) => v - Math.floor(v);
const hash = (x, y) => fract(Math.sin(x * 127.1 + y * 311.7) * 43758.5453);
/** A blend snapped to six steps, so that a frame keeps under the 256 colors of a GIF. */
const mixq = (a, b, t) => mix(a, b, Math.round(Math.max(0, Math.min(1, t)) * 5) / 5);

// --- Cell renderer (the same in each study of this batch) -----------------------------------
// The picture is a map of regions, `regionAt(x, y)` in cells. Each cell is sampled 4 x 4: a cell
// inside one region takes that region's fill; a cell on a border takes the outline glyph of the
// front region (higher in `order`), placed by where the region lies in the cell, over the
// ground of the region behind.

/** The outline glyph of a region covering `n` of a cell, its samples centered at (mx, my). */
function edgeGlyph(mx, my, n) {
  const ax = Math.abs(mx);
  const ay = Math.abs(my);
  if (n < 0.2 && ax > 0.15 && ay > 0.15) return my > 0 ? '.' : "'";
  if (ay > 2 * ax) {
    const yb = my > 0 ? 1 - n : n;
    return yb < 1 / 3 ? '¯' : yb < 2 / 3 ? '-' : '_';
  }
  if (ax > 2 * ay) return n > 0.4 ? '|' : mx > 0 ? '(' : ')';
  return mx * my > 0 ? '/' : '\\';
}

/** The glyph of `chars` at `v` in [0, 1]. */
const ramp = (chars, v) => [...chars][Math.max(0, Math.min([...chars].length - 1, Math.floor(v * [...chars].length)))];

/**
 * Renders a frame. `styles[id]` = { fill(cx, cy) => { ch, fg, bg }, edge: color or (cx, cy) =>
 * color, z }; a region without `edge` blends into its neighbours without an outline.
 */
function cells(cols, rows, regionAt, styles) {
  const cv = new Canvas(cols, rows);
  const N = 4;
  for (let cy = 0; cy < rows; cy++) {
    for (let cx = 0; cx < cols; cx++) {
      const hits = new Map();
      for (let j = 0; j < N; j++) {
        for (let i = 0; i < N; i++) {
          const id = regionAt(cx + (i + 0.5) / N, cy + (j + 0.5) / N);
          const h = hits.get(id) ?? { n: 0, x: 0, y: 0 };
          h.n += 1;
          h.x += (i + 0.5) / N - 0.5;
          h.y += (j + 0.5) / N - 0.5;
          hits.set(id, h);
        }
      }
      const ids = [...hits.keys()].sort((a, b) => styles[b].z - styles[a].z);
      const front = ids[0];
      const fs = styles[front];
      const put = (k) => cv.set(cx, cy, k.ch ?? ' ', k.ch && k.ch !== ' ' ? k.fg : null, k.bg);
      if (ids.length === 1 || !fs.edge) {
        // Without an outline, the region that holds most of the cell fills it.
        const most = [...hits.entries()].sort((a, b) => b[1].n - a[1].n)[0][0];
        put(styles[most].fill(cx, cy));
        continue;
      }
      const back = ids.slice(1).sort((a, b) => hits.get(b).n - hits.get(a).n)[0];
      const h = hits.get(front);
      const n = h.n / (N * N);
      const under = styles[back].fill(cx, cy);
      if (n > 0.8 && hits.get(back).n <= 2) {
        put(fs.fill(cx, cy));
        continue;
      }
      const ink = typeof fs.edge === 'function' ? fs.edge(cx, cy) : fs.edge;
      put({ ch: edgeGlyph(h.x / h.n, h.y / h.n, n), fg: ink, bg: n > 0.5 && fs.solid ? fs.fill(cx, cy).bg : under.bg });
    }
  }
  return cv;
}

const P = {
  skyTop: '#3a78b8', skyLow: '#f0c890', sun: '#fff4c8', glow: '#ffe0a0',
  lit: '#e8c486', litInk: '#a07a44', shade: '#9a6e44', shadeInk: '#6a4628', cap: '#f4e0b4',
  sand: '#d8b070', sandFar: '#c89e64', ripple: '#a87e48', blow: '#f8e4b8',
  sphinx: '#a06c38', camelBody: '#7a5230', sphinxInk: '#5a3c1c', camel: '#3a2614', rider: '#f0ece0',
};

// Apex (x, y) and half width of the base on the horizon; the lit face is on the right.
const PYRAMIDS = [
  { x: 21, y: 5, w: 15, z: 1 },
  { x: 40, y: 7.5, w: 13, z: 2, cap: true },
  { x: 55, y: 15, w: 7.5, z: 3 },
];

/** The pyramid in front at (x, y) and the side of its ridge, or null. */
function pyramidAt(x, y) {
  let hit = null;
  for (const p of PYRAMIDS) {
    const k = (y - p.y) / (HORIZON - p.y);
    if (k < 0 || y > HORIZON) continue;
    const half = p.w * k;
    // The near corner is a little right of the apex, so two faces show.
    const ridge = p.x + half * 0.3;
    if (x > p.x - half && x < p.x + half && (!hit || p.z > hit.p.z)) hit = { p, lit: x > ridge, k };
  }
  return hit;
}

const SPHINX = art(String.raw`
                     __..__
                    /||||||\
                   /|||||||'\
                   ||||||| __)
                   |||||||(o
                   |||||||  >
                   ||||||| _)
      _____________||||||/'
   .-'   .    .   '      \
  /  '    .     '    .    \______
 (____________________________)___)`);

const CAMEL = [
  art(String.raw`
         ,_
   _    / o)
 _/ \__/ /'
/       /
\_  ___/
  ||  ||
  ||  ||`),
  art(String.raw`
         ,_
   _    / o)
 _/ \__/ /'
/       /
\_  ___/
  /|  /|
 / | / |`),
];

function frame(t) {
  const regionAt = (x, y) => {
    const h = pyramidAt(x, y);
    if (h) return h.lit ? `lit${h.p.z}` : `shade${h.p.z}`;
    return y < HORIZON ? 'sky' : 'sand';
  };
  const face = (lit, z) => ({
    z: 1 + z,
    edge: lit ? P.litInk : P.shadeInk,
    solid: true,
    fill: (cx, cy) => {
      const h = pyramidAt(cx + 0.5, cy + 0.5);
      const capped = h && h.p.cap && h.k < 0.22;
      if (capped) return { ch: ramp(" .", hash(cx, cy)), fg: P.litInk, bg: lit ? P.cap : P.lit };
      // Courses of stone: a line every row, broken here and there.
      const r = hash(cx, cy);
      const ch = lit ? ramp("___--=.'", r) : ramp("___--=:.;", r);
      return { ch, fg: lit ? P.litInk : P.shadeInk, bg: lit ? P.lit : P.shade };
    },
  });
  const styles = {
    sky: {
      z: 0,
      fill: (cx, cy) => {
        const bg = mix(P.skyTop, P.skyLow, Math.round((cy / HORIZON) * 12) / 12);
        // Heat shimmer over the horizon.
        if (cy >= HORIZON - 2 && Math.sin(cx * 0.8 + TAU * t * 4) > 0.6) return { ch: '~', fg: P.glow, bg };
        return { ch: ' ', bg };
      },
    },
    sand: {
      z: 0.5,
      fill: (cx, cy) => {
        const v = (cy - HORIZON) / (36 - HORIZON);
        const dune = Math.sin(cx * 0.21 + cy * 0.9) + 0.5 * Math.sin(cx * 0.07 - cy * 0.4);
        const r = hash(cx, cy);
        const ch = dune > 1.1 ? '~' : dune > 0.8 ? '-' : dune < -1.2 ? '_' : r < 0.18 ? ramp(".,'`°:;", r / 0.18) : ' ';
        return { ch, fg: P.ripple, bg: mixq(P.sandFar, P.sand, v) };
      },
    },
  };
  for (const p of PYRAMIDS) {
    styles[`lit${p.z}`] = face(true, p.z);
    styles[`shade${p.z}`] = face(false, p.z);
  }
  const cel = cells(64, 36, regionAt, styles);
  // The sun, shimmering.
  const pulse = Math.round(t * FRAMES) % 4 < 2;
  stamp(cel, 56, 1, pulse ? ['\\ | /', '- O -', '/ | \\'] : [' \\|/ ', '--O--', ' /|\\ '], P.sun);
  // Blowing sand: streaks running right, one whole width every half loop.
  for (let i = 0; i < 26; i++) {
    const y = HORIZON + 1 + Math.floor(hash(i, 3) * 11);
    const len = 2 + Math.floor(hash(i, 4) * 4);
    const x0 = Math.floor(fract(hash(i, 5) + t * 2) * 64);
    for (let k = 0; k < len; k++) {
      const x = (x0 + k) % 64;
      cel.set(x, y, k === len - 1 ? '~' : k === 0 ? '.' : '-', P.blow);
    }
  }
  // The Sphinx: the headdress striped and lit, the body in the shade of its back.
  const SX = 0;
  const SY = 19;
  SPHINX.forEach((line, row) => {
    const chars = [...line];
    const first = chars.findIndex((c) => c !== ' ');
    const last = chars.length - 1 - [...chars].reverse().findIndex((c) => c !== ' ');
    for (let col = first; col <= last; col++) {
      const head = col >= 19 && row < 8;
      const bg = row === SPHINX.length - 1 ? P.shadeInk : head ? P.lit : P.sphinx;
      cel.set(SX + col, SY + row, chars[col], chars[col] === ' ' ? null : head && chars[col] === '|' ? P.litInk : row === SPHINX.length - 1 ? P.lit : P.sphinxInk, bg);
    }
  });
  // The caravan: three camels, one cell a frame, round the width and the margin once a loop.
  for (let i = 0; i < 3; i++) {
    const x = Math.round(fract(t + i * 0.2) * FRAMES) - 14;
    const gait = CAMEL[((Math.round(t * FRAMES) >> 1) + i) % 2];
    // The body filled in, the legs left thin.
    gait.forEach((line, row) => {
      const chars = [...line];
      const first = chars.findIndex((c) => c !== ' ');
      const last = chars.length - 1 - [...chars].reverse().findIndex((c) => c !== ' ');
      for (let col = first; col <= last && row >= 2 && row <= 4; col++) cel.set(x + col, 29 + row, null, null, P.camelBody);
    });
    stamp(cel, x, 29, gait, P.camel);
    // A rider on the first camel, in a white robe.
    if (i === 0) stamp(cel, x + 3, 27, ['o', '|>'], P.rider);
  }
  return cel;
}

export function draw(font) {
  const frames = loop(FRAMES, (f) => ({ ms: 100, cels: [frame(f / FRAMES)] }));
  return { cols: 64, rows: 36, font, palette: Object.values(P), layers: [{ name: 'Giza' }], frames };
}
