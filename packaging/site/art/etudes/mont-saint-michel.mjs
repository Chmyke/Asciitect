// Study: Le Mont-Saint-Michel at dusk. The tide comes in over the sands of the bay and goes out
// again, the mount mirrored in the water, gulls wheeling round the abbey.
import { Canvas } from '../project-text.mjs';
import { TAU, loop, mix } from '../glyph-kit.mjs';

export const meta = {
  title: 'Mont-Saint-Michel',
  category: 'place',
  rights: 'free',
  note: 'La marée monte sur les sables puis redescend, le mont se reflète dans l\'eau, des mouettes tournent autour de l\'abbaye.',
};

const FRAMES = 32;
const HORIZON = 24;
const MX = 30;
const fract = (v) => v - Math.floor(v);
const hash = (x, y) => fract(Math.sin(x * 127.1 + y * 311.7) * 43758.5453);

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
  sky0: '#141a33', sky1: '#2c2f5a', sky2: '#6a4a72', sky3: '#c0705a', sky4: '#eaa868', glow: '#ffd890',
  cloud: '#f0b48a', cloudDark: '#8a5a78', star: '#c8c8e8',
  rock: '#3e3848', rockLit: '#7a6470', stone: '#5a5262', abbey: '#4a4458', lit: '#e0a070', window: '#ffd080',
  ink: '#1a1622', roof: '#2a2434',
  sand: '#a8906c', sandWet: '#7a6a5a', ripple: '#6a5a46', water: '#3a4a72', waterDeep: '#2a3458', foam: '#e8e0d0',
  shine: '#f0b878', refl: '#2a2840', gull: '#f4f0ea',
};

const skyStops = [P.sky0, P.sky0, P.sky1, P.sky2, P.sky3, P.sky4];
/** The sky color of row `cy`, blended between stops. */
function skyAt(cy) {
  const v = Math.min(0.999, cy / (HORIZON - 1)) * (skyStops.length - 1);
  const i = Math.floor(v);
  return mix(skyStops[i], skyStops[Math.min(skyStops.length - 1, i + 1)], v - i);
}

/** The mount: rock, ramparts, abbey, church and spire, in cells. */
function mount(x, y) {
  const d = Math.abs(x - MX);
  if (d < 0.45 && y > 0.8 && y < 4) return 'spire';
  if (d < 1.6 - (y < 5 ? (5 - y) * 0.5 : 0) && y >= 4 && y < 8) return 'abbey';
  if (d < 3.2 + (y - 8) * 0.9 && y >= 8 && y < 10.5) return 'abbey';
  if (x > MX - 7.5 && x < MX + 6.5 && y >= 10.5 && y < 14.5 - (x > MX + 3 ? (x - MX - 3) * 0.6 : 0)) return 'abbey';
  const top = HORIZON - 11.5 * (1 - Math.min(1, (d / 16) ** 1.4)) + (x > MX ? 0.8 : 0);
  if (y >= 21 && y < HORIZON && d < 17 && (y >= 21.6 || Math.floor(x) % 3 !== 0)) return 'rampart';
  if (y >= top && y < HORIZON) return 'rock';
  return null;
}

function frame(t) {
  const level = 6.5 + 4.6 * Math.sin(TAU * t);
  const shore = (x) => HORIZON + level + 0.7 * Math.sin(x * 0.45 + TAU * t) + 0.5 * Math.sin(x * 0.17 - TAU * t);
  const regionAt = (x, y) => {
    if (y < HORIZON) return mount(x, y) ?? 'sky';
    if (y < shore(x)) return mount(x, 2 * HORIZON - y) ? 'refl' : 'water';
    return 'sand';
  };
  const wave = (cx, cy) => Math.sin(cx * 0.9 + cy * 2.1 - TAU * t * 2) + 0.6 * Math.sin(cx * 0.31 - cy + TAU * t);
  const styles = {
    sky: {
      z: 0,
      fill: (cx, cy) => {
        const bg = skyAt(cy);
        // Bands of cloud lit from below, drifting one whole period per loop.
        const band = Math.sin((cx + t * 64) * (TAU / 32) + cy * 1.3) + Math.sin((cx - t * 64) * (TAU / 16) * 0.5 + cy);
        if (cy > 9 && cy < 20 && band > 1.2) return { ch: ramp("-~=^", (band - 1.2) / 0.8), fg: cy > 15 ? P.cloud : P.cloudDark, bg };
        // Stars, a few of them twinkling.
        if (cy < 9 && hash(cx, cy) < 0.06) {
          const tw = Math.sin(TAU * (t * 2 + hash(cy, cx)));
          return { ch: hash(cy, cx) < 0.25 ? (tw > 0.3 ? '*' : '+') : tw > 0.6 ? '·' : '.', fg: P.star, bg };
        }
        if (cy >= 21 && Math.abs(cx - 52) < 6 - (23 - cy) * 2) return { ch: cy === 23 ? '_' : '-', fg: P.glow, bg };
        return { ch: ' ', bg };
      },
    },
    sand: {
      z: 1,
      fill: (cx, cy) => {
        const wet = cy - shore(cx) < 1.5;
        const r = hash(cx * 2, cy);
        // Ripples of the sand, wider apart toward the front.
        const rip = Math.sin(cx * 0.7 + cy * (cy - HORIZON) * 0.15);
        return { ch: wet ? (r < 0.6 ? '~' : r < 0.8 ? ',' : '°') : rip > 0.7 ? '_' : rip < -0.8 ? '-' : ramp(".,`';", r), fg: wet ? P.foam : P.ripple, bg: wet ? P.sandWet : P.sand };
      },
    },
    water: {
      z: 2,
      edge: P.foam,
      fill: (cx, cy) => {
        const w = wave(cx, cy);
        const sun = Math.abs(cx - 52) < 3 + (cy - HORIZON) * 0.4;
        return { ch: w > 0.9 ? '~' : w > 0.2 ? '-' : w > -0.5 ? '_' : ' ', fg: sun ? P.shine : mix(P.foam, P.water, 0.4), bg: cy < HORIZON + 3 ? P.water : P.waterDeep };
      },
    },
    refl: {
      z: 3,
      fill: (cx, cy) => {
        const w = wave(cx, cy);
        return { ch: w > 0.3 ? '~' : w > -0.4 ? '-' : '=', fg: P.stone, bg: P.refl };
      },
    },
    rock: {
      z: 4,
      edge: (cx) => (cx > MX ? P.lit : P.ink),
      solid: true,
      fill: (cx, cy) => {
        const r = hash(cx, cy);
        // Roofs of the village on the slope, granite above.
        if (cy > 15 && cy < 21 && r < 0.45) return { ch: ramp('^^n#', r / 0.45), fg: cx > MX ? P.lit : P.rockLit, bg: P.rock };
        if (cy > 15 && cy < 21 && r < 0.6) return { ch: "'", fg: P.window, bg: P.rock };
        return { ch: ramp(".,:;", r), fg: cx > MX + 2 ? P.rockLit : P.stone, bg: P.rock };
      },
    },
    rampart: {
      z: 5,
      edge: P.lit,
      solid: true,
      fill: (cx, cy) => ({ ch: cy === 21 ? '¯' : cx % 4 === 0 ? '|' : '=', fg: cx > MX ? P.lit : P.rockLit, bg: P.roof }),
    },
    spire: {
      z: 7,
      fill: (cx, cy) => ({ ch: cy < 2 ? '!' : '|', fg: P.lit, bg: skyAt(cy) }),
    },
    abbey: {
      z: 6,
      edge: (cx) => (cx >= MX ? P.lit : P.rockLit),
      solid: true,
      fill: (cx, cy) => {
        // Rows of tall windows, a few of them lit.
        const win = cy >= 11 && cy <= 13 && cx % 2 === 0;
        if (win) return { ch: cy === 11 ? 'n' : cy === 12 ? '|' : 'U', fg: hash(cx, cy) < 0.4 ? P.window : P.rockLit, bg: P.abbey };
        if (cy < 10 && cx === MX) return { ch: cy < 6 ? '#' : 'H', fg: P.rockLit, bg: P.abbey };
        return { ch: ramp(' .:[]', hash(cx, cy)), fg: P.stone, bg: P.abbey };
      },
    },
  };
  const cel = cells(64, 36, regionAt, styles);
  // The archangel on the spire catches the last light.
  cel.set(MX, 0, '+', P.glow);
  // Gulls wheeling: each goes round its loop a whole number of times, flapping as it goes.
  const gulls = [
    { cx: 30, cy: 7, rx: 14, ry: 4, laps: 1, ph: 0 },
    { cx: 36, cy: 10, rx: 10, ry: 3, laps: -1, ph: 0.4 },
    { cx: 44, cy: 5, rx: 6, ry: 2, laps: 2, ph: 0.7 },
    { cx: 18, cy: 12, rx: 7, ry: 3, laps: -1, ph: 0.2 },
  ];
  gulls.forEach((g, i) => {
    const a = TAU * (g.ph + g.laps * t);
    const x = Math.round(g.cx + g.rx * Math.cos(a));
    const y = Math.round(g.cy + g.ry * Math.sin(a));
    const flap = (Math.round(t * FRAMES) + i * 2) % 4;
    const wings = ['\\v/','-v-', '_v_', '-v-'][flap];
    [...wings].forEach((ch, k) => cel.set(x - 1 + k, y, ch, P.gull));
  });
  return cel;
}

export function draw(font) {
  const frames = loop(FRAMES, (f) => ({ ms: 150, cels: [frame(f / FRAMES)] }));
  return { cols: 64, rows: 36, font, palette: Object.values(P), layers: [{ name: 'Bay' }], frames };
}
