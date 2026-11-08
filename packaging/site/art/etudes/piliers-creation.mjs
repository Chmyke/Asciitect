// Study: the Pillars of Creation (Hubble, NASA, 1995). Three dark columns of gas rise through
// a glowing nebula, their tops lit and boiling off into wisps; stars twinkle; the gas drifts.
import { Canvas } from '../project-text.mjs';
import { TAU, loop, mix } from '../glyph-kit.mjs';
import { fbm, looped, noise } from '../glyph-paint.mjs';

export const meta = {
  title: 'Pillars of Creation',
  category: 'place',
  rights: 'free',
  note: 'Les trois colonnes de gaz montent dans la nébuleuse, leurs sommets éclairés s\'effilochent en volutes, le gaz dérive, les étoiles scintillent.',
};

const FRAMES = 24;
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
  deep: '#081418', teal: '#0f2c32', blue: '#12203a', gas: '#3f8a86', gasLit: '#8cc8a8', gold: '#c8a060',
  pillar: '#2a160c', pillarMid: '#6a3a1c', pillarLit: '#d08a40', rim: '#ffd27a', wisp: '#f0b860',
  star: '#e8eef8', starBlue: '#a8c8ff',
};

// The three pillars: a center line and a half width, from the base (y = 36) to the top.
const PILLARS = [
  { base: [22, 36], top: [19, 6.5], w0: 7.5, w1: 2.6 },
  { base: [37, 36], top: [36, 13], w0: 4.5, w1: 2.2 },
  { base: [51, 36], top: [52, 20.5], w0: 3.6, w1: 1.8 },
];

/** Which pillar holds (x, y), and how far up it (0 base, 1 top), or null. */
function pillarAt(x, y) {
  for (const p of PILLARS) {
    if (y < p.top[1] - p.w1 - 3) continue;
    const s = Math.max(0, Math.min(1, (p.base[1] - y) / (p.base[1] - p.top[1])));
    const cx = p.base[0] + (p.top[0] - p.base[0]) * s + 1.2 * Math.sin(y * 0.5 + p.base[0]);
    const w = p.w0 + (p.w1 - p.w0) * s + 3 * (noise(x * 0.18, y * 0.22, 4) - 0.5) + 0.8 * Math.sin(y * 0.9 + p.base[0]);
    if (Math.abs(x - cx) < w && y >= p.top[1] + 1) return { p, s, side: (x - cx) / w };
    // A lumpy head on each top, wider than the neck under it.
    const r = p.w1 + 1.4 + 1.2 * (noise(Math.atan2(y - p.top[1], x - p.top[0]) * 2 + 9, p.base[0], 6) - 0.5);
    if (Math.hypot((x - p.top[0]) / 1.25, (y - p.top[1] - 1) * 1.1) < r) return { p, s: 1, side: (x - p.top[0]) / (r * 1.25) };
  }
  return null;
}

function frame(t) {
  const regionAt = (x, y) => (pillarAt(x, y) ? 'pillar' : 'nebula');
  const styles = {
    nebula: {
      z: 0,
      fill: (cx, cy) => {
        const g = fbm(cx / 14, cy / 10, 2);
        const bg = mixq(P.blue, P.teal, Math.min(1, g * 1.6 - 0.2));
        // Gas drifting slowly, brighter between the pillars.
        const drift = looped(t, (u) => noise(cx / 6 + u * 2, cy / 4 - u, 7));
        const glow = drift * 0.7 + g * 0.5;
        const r = hash(cx, cy);
        if (r < 0.04) {
          const tw = Math.sin(TAU * (t * 2 + hash(cy, cx)));
          return { ch: tw > 0.4 ? '*' : tw > -0.4 ? '+' : '·', fg: hash(cy, cx) < 0.5 ? P.star : P.starBlue, bg };
        }
        if (glow < 0.62) return { ch: r < 0.08 ? '.' : ' ', fg: P.gas, bg };
        // Near the lit tops the gas turns gold.
        const gold = Math.max(0, 1 - Math.hypot(cx - 30, cy - 4) / 22);
        return { ch: ramp(".,'`:;~-=", (glow - 0.62) / 0.45 + 0.2 * (r - 0.5)), fg: mixq(mixq(P.gas, P.gasLit, (glow - 0.62) * 2.5), P.gold, gold), bg };
      },
    },
    pillar: {
      z: 1,
      edge: (cx, cy) => {
        const h = pillarAt(cx + 0.5, cy + 0.5);
        return h && h.s > 0.6 ? P.rim : P.pillarLit;
      },
      fill: (cx, cy) => {
        const h = pillarAt(cx + 0.5, cy + 0.5) ?? { s: 0, side: 0 };
        // Lit from the top right: the light runs down the right flank and over the head.
        const light = Math.max(0, h.s * 0.8 + h.side * 0.5 - 0.3) + 0.25 * (noise(cx * 0.5, cy * 0.3, 9) - 0.5);
        const fiber = Math.sin(cx * 1.7 + cy * 0.2);
        const r = hash(cx, cy);
        if (fiber > 0.75 && r < 0.6) return { ch: r < 0.3 ? '|' : '!', fg: mixq(P.pillarMid, P.pillarLit, light), bg: P.pillar };
        return { ch: ramp(" .,:;=+*%", Math.min(1, light * 1.1 + 0.25 * r)), fg: mixq(P.pillarMid, P.pillarLit, Math.min(1, light * 1.5)), bg: P.pillar };
      },
    },
  };
  const cel = cells(64, 36, regionAt, styles);
  // Wisps boiling off the tops: each rises and fades, and starts again where it began.
  PILLARS.forEach((p, k) => {
    for (let i = 0; i < 12; i++) {
      const ph = fract(hash(k, i) + t);
      const x = Math.round(p.top[0] + (hash(i, k) - 0.5) * 5 + Math.sin(TAU * ph) * 1.5 + ph * 3);
      const y = Math.round(p.top[1] - p.w1 - 1 - ph * 7);
      const ch = ph < 0.25 ? 'o' : ph < 0.45 ? '°' : ph < 0.65 ? '~' : ph < 0.85 ? "'" : '.';
      if (y >= 0 && !pillarAt(x + 0.5, y + 0.5)) cel.set(x, y, ch, mixq(P.rim, P.gas, ph));
    }
  });
  // Bright stars with spikes.
  [[8, 6], [58, 9], [44, 28]].forEach(([x, y], i) => {
    const on = Math.sin(TAU * (t + i / 3)) > -0.2;
    cel.set(x, y, '*', P.star);
    if (on) {
      cel.set(x - 1, y, '-', P.starBlue);
      cel.set(x + 1, y, '-', P.starBlue);
      cel.set(x, y - 1, '|', P.starBlue);
      cel.set(x, y + 1, '|', P.starBlue);
    }
  });
  return cel;
}

export function draw(font) {
  const frames = loop(FRAMES, (f) => ({ ms: 150, cels: [frame(f / FRAMES)] }));
  return { cols: 64, rows: 36, font, palette: Object.values(P), layers: [{ name: 'Nebula' }], frames };
}
