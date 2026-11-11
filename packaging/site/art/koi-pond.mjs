// The koi pond, animated: two koi circle the pond nose to tail under the lily pads, their
// tails beating, while the ripples drift and a few petals turn in the middle. It is the pond
// of the creation timelapse (koi.mjs) made into a loop, one layer per thing that moves on its
// own, so that the showcase can film its layers and frames and export it alone.
// Like the timelapse, every cell carries a character a shade apart from its background, never
// a block (check-glyph-art.mjs --on-color).
import { C, LEAF, WATER, hash, noise, ray, shade } from './koi.mjs';
import { loop } from './glyph-kit.mjs';
import { Canvas } from './project-text.mjs';

const W = 48;
const H = 28;
const FRAMES = 36;
const MS = 110;
const TAU = Math.PI * 2;
const clamp = (v, lo, hi) => Math.max(lo, Math.min(hi, v));

/** The path the koi follow: an ellipse round the middle of the pond, walked clockwise. */
const PATH = (() => {
  const [cx, cy, rx, ry] = [24, 14, 14, 8.3];
  const M = 2400;
  const pts = [];
  const len = [0];
  for (let i = 0; i <= M; i++) {
    const a = (TAU * i) / M;
    pts.push([cx + rx * Math.cos(a), cy + ry * Math.sin(a)]);
    if (i) len.push(len[i - 1] + Math.hypot(pts[i][0] - pts[i - 1][0], pts[i][1] - pts[i - 1][1]));
  }
  const total = len[M];
  /** The point at arc length `l` and the direction the path runs there. */
  const at = (l) => {
    l = ((l % total) + total) % total;
    let lo = 0;
    let hi = M;
    while (hi - lo > 1) {
      const mid = (lo + hi) >> 1;
      if (len[mid] <= l) lo = mid;
      else hi = mid;
    }
    const t = (l - len[lo]) / (len[hi] - len[lo] || 1);
    const [ax, ay] = pts[lo];
    const [bx, by] = pts[hi];
    return { x: ax + (bx - ax) * t, y: ay + (by - ay) * t, a: Math.atan2(by - ay, bx - ax) };
  };
  return { at, total };
})();

const KOI = [
  { start: 0, phase: 0, length: 15, width: 2.8, body: C.white, patches: [[0.03, 0.2, 0.75, 0], [0.36, 0.56, 1, 0.3], [0.68, 0.8, 1, -0.4]], patch: C.red },
  { start: 0.5, phase: 1.7, length: 14.5, width: 2.7, body: C.gold, patches: [[0.05, 0.22, 0.9, 0], [0.45, 0.6, 1, -0.5]], patch: C.orange },
];

/** Tail beats per turn of the pond: a whole number, so that the loop closes. */
const BEATS = 6;

const PADS = [
  { cx: 5, cy: 4.5, r: 5, notch: 0.9 },
  { cx: 41.5, cy: 23.5, r: 5.6, notch: 3.6 },
  { cx: 44, cy: 3.5, r: 2.8, notch: 2.2 },
  { cx: 3, cy: 23, r: 2.6, notch: 5.2 },
  { cx: 31, cy: 3, r: 2.2, notch: 1.4 },
];

const onPad = ({ cx, cy, r, notch }, x, y) => {
  const dx = x - cx;
  const dy = y - cy;
  const d = Math.hypot(dx, dy) / r;
  let a = Math.atan2(dy, dx) - notch;
  a = ((a % TAU) + TAU) % TAU;
  return d <= 1 && !(a < 0.55 && d > 0.15) ? { d, dx, dy, a } : null;
};

const depth = (x, y) => {
  const light = Math.hypot((x - 10) / 46, (y - 4) / 28);
  const rim = Math.max(0, 1 - Math.min(x, W - 1 - x, y, H - 1 - y) / 5);
  return clamp(0.12 + light * 0.9 + rim * 0.25 + (noise(x * 0.16, y * 0.22, 2) - 0.5) * 0.3, 0, 1);
};

/** The water of frame `f`: its depth stays, its ripples drift round a small circle. */
function water(f) {
  const cv = new Canvas(W, H);
  const p = (TAU * f) / FRAMES;
  for (let y = 0; y < H; y++) {
    for (let x = 0; x < W; x++) {
      const [ch, fg, bg] = shade(C.water, depth(x, y), x, y, WATER);
      cv.set(x, y, ch, fg, bg);
      const n = noise(x * 0.32 + 1.6 * Math.cos(p), y * 0.75 + 1.6 * Math.sin(p), 8);
      if (n > 0.76) cv.set(x, y, '~', C.ripple, null);
      else if (n < 0.09) cv.set(x, y, '-', bg === C.water[0] ? C.ripple : C.water[0], null);
      else if (depth(x, y) < 0.3 && hash(x, y, 3) < 0.05 && (f + Math.floor(hash(x, y, 5) * FRAMES)) % 12 < 6) {
        cv.set(x, y, ['·', '*', '°'][Math.floor(hash(x, y, 4) * 3)], C.glint, null);
      }
    }
  }
  return cv;
}

/** The lily pads, a lotus in bloom, and petals turning slowly in the middle of the pond. */
function pads(f) {
  const cv = new Canvas(W, H);
  const put = (x, y, [ch, fg, bg]) => cv.set(x, y, ch, fg, bg);
  for (const p of PADS) {
    for (let y = Math.floor(p.cy - p.r); y <= p.cy + p.r; y++) {
      for (let x = Math.floor(p.cx - p.r); x <= p.cx + p.r; x++) {
        const at = onPad(p, x, y);
        if (!at) continue;
        const lit = Math.hypot(at.dx + p.r * 0.45, at.dy + p.r * 0.45) / (p.r * 1.7);
        if (at.d > 0.84) cv.set(x, y, ray(Math.atan2(at.dy, at.dx) + Math.PI / 2), C.pad[0], C.padRim);
        else put(x, y, shade([C.pad[2], C.pad[1], C.pad[0]], lit, x, y, LEAF));
        if (at.d >= 0.22 && at.d <= 0.8 && Math.abs(Math.sin((at.a + 0.55) * 3)) <= 0.16) cv.set(x, y, ray(Math.atan2(at.dy, at.dx)), C.vein, null);
      }
    }
  }
  const [fx, fy] = [5, 4];
  for (let y = fy - 3; y <= fy + 3; y++) {
    for (let x = fx - 3; x <= fx + 3; x++) {
      const dx = x - fx;
      const dy = y - fy;
      const d = Math.hypot(dx, dy);
      if (d > 3.2) continue;
      const a = Math.atan2(dy, dx);
      const petal = Math.cos(6 * (a + 0.25));
      if (d < 0.5) cv.set(x, y, '@', C.heart, C.lotus[3]);
      else if (d < 1.6) cv.set(x, y, '*', C.lotus[0], C.lotus[1]);
      else if (d < 2.5 && petal > -0.3) cv.set(x, y, ray(a), C.lotus[0], dx + dy < 0 ? C.lotus[1] : C.lotus[2]);
      else if (d >= 2.5 && petal > 0.2 && cv.get(x, y)) cv.set(x, y, ray(a), C.lotus[2], null);
    }
  }
  // Petals carried round the middle by the current, a turn per loop.
  const turn = (TAU * f) / FRAMES;
  for (const [r, a0, ch, color] of [[4.5, 0, "'", C.lotus[1]], [3, 2.1, ',', C.lotus[2]], [5.5, 4.2, "'", C.lotus[2]], [2, 5, '.', C.lotus[1]]]) {
    const x = Math.round(24 + r * 1.7 * Math.cos(a0 + turn));
    const y = Math.round(14 + r * Math.sin(a0 + turn));
    if (!cv.get(x, y)?.bg) cv.set(x, y, ch, color, null);
  }
  return cv;
}

const isPatch = (k, { s, side }) => k.patches.some(([a, b, reach, lean]) => s >= a && s <= b && Math.abs(side - lean) <= reach);

/** The scale of a cell whose tail lies along `a`: an arc whose round side faces the tail. */
function scale(a) {
  const [c, s] = [Math.cos(a), Math.sin(a)];
  if (Math.abs(c) >= Math.abs(s)) return c < 0 ? '(' : ')';
  return s > 0 ? 'v' : '^';
}

/** Koi `k` in frame `f`, with its shadow on the bottom of the pond (`below` is the water). */
function koi(k, f, below) {
  const cv = new Canvas(W, H);
  const N = 120;
  const beat = (TAU * BEATS * f) / FRAMES + k.phase;
  const head = PATH.total * (k.start + f / FRAMES);
  // Head first; the body follows the path, waving more and more towards the tail.
  const pts = Array.from({ length: N }, (_, i) => {
    const s = i / (N - 1);
    const p = PATH.at(head - s * k.length);
    const wave = 0.95 * s ** 1.6 * Math.sin(TAU * 0.85 * s - beat);
    return [p.x - Math.sin(p.a) * wave, p.y + Math.cos(p.a) * wave];
  });
  // Towards the tail, as in koi.mjs.
  const dir = (i) => {
    const [ax, ay] = pts[Math.max(0, i - 3)];
    const [bx, by] = pts[Math.min(N - 1, i + 3)];
    return Math.atan2(by - ay, bx - ax);
  };
  const profile = (s) => (s < 0.24 ? Math.sqrt(Math.max(0, 1 - ((0.24 - s) / 0.26) ** 2)) : 1 - 0.78 * ((s - 0.24) / 0.76) ** 1.25);
  const cells = new Map();
  for (let y = 0; y < H; y++) {
    for (let x = 0; x < W; x++) {
      let best = [1e9, 0, 0];
      pts.forEach(([px, py], i) => {
        const d = Math.hypot(x - px, y - py);
        if (d < best[0]) best = [d, i / (N - 1), i];
      });
      const [d, s, i] = best;
      const w = k.width * profile(s);
      if (d >= w || s > 0.995) continue;
      const a = dir(i);
      const side = Math.sign(-(x - pts[i][0]) * Math.sin(a) + (y - pts[i][1]) * Math.cos(a)) * (d / w);
      cells.set(y * W + x, { x, y, d, s, i, w, side });
    }
  }
  const fins = new Set();
  // Near the body a fin is a pale membrane; further out only its rays show, over the water.
  const fin = (x, y, ch, membrane) => {
    if (cells.has(y * W + x) || fins.has(y * W + x) || !cv.get(x, y)) return;
    fins.add(y * W + x);
    cv.set(x, y, ch, membrane ? C.ray : C.fin, membrane ? C.fin : null);
  };
  // Pectoral fins, fluttering out of step with the tail; then the tail, fanned.
  const fi = Math.round(N * 0.26);
  const [fx, fy] = pts[fi];
  for (const side of [-1, 1]) {
    const a = dir(fi) + side * (2.2 + 0.25 * Math.sin(beat + side));
    for (let j = 0; j < 2; j++) {
      for (const off of [-0.5, 0.5]) {
        fin(Math.round(fx + Math.cos(a) * (k.width * 0.95 + j) - Math.sin(a) * off * (j + 1) * 0.6), Math.round(fy + Math.sin(a) * (k.width * 0.95 + j) + Math.cos(a) * off * (j + 1) * 0.6), ray(a), j === 0);
      }
    }
  }
  const [tx, ty] = pts[N - 1];
  const ta = dir(N - 1);
  for (let j = 0; j <= 3; j++) {
    const spread = 0.3 + j * 0.45;
    for (let o = -spread; o <= spread + 1e-6; o += 0.5) {
      fin(Math.round(tx + Math.cos(ta) * j - Math.sin(ta) * o), Math.round(ty + Math.sin(ta) * j + Math.cos(ta) * o), ray(ta + (o / (spread + 0.5)) * 0.9), j < 2);
    }
  }
  // The shadow on the bottom: the water's own characters, darker, a little below and right.
  for (const { x, y } of cells.values()) {
    const [sx, sy] = [x + 1, y + 2];
    const key = sy * W + sx;
    if (cells.has(key) || fins.has(key) || !cv.get(sx, sy)) continue;
    cv.set(sx, sy, below.get(sx, sy).g, C.water[4], C.shadow);
  }
  // The body: its colors, scales a shade darker, a smooth head, a darker side along the edge;
  // lighter scales along the back.
  for (const c of cells.values()) {
    const tones = isPatch(k, c) ? k.patch : k.body;
    if (c.d > c.w * 0.72) cv.set(c.x, c.y, ray(dir(c.i)), tones[1], tones[2]);
    else if (Math.abs(c.side) < 0.4 && c.s > 0.27 && c.s < 0.85) cv.set(c.x, c.y, scale(dir(c.i)), tones[0], tones[1]);
    else cv.set(c.x, c.y, c.s < 0.2 ? '-' : scale(dir(c.i)), tones[2], tones[1]);
  }
  const ei = Math.round(N * 0.07);
  const [ex, ey] = pts[ei];
  for (const side of [-1, 1]) {
    const a = dir(ei) + (side * Math.PI) / 2;
    const [x, y] = [Math.round(ex + Math.cos(a) * k.width * 0.55), Math.round(ey + Math.sin(a) * k.width * 0.55)];
    if (cells.has(y * W + x)) cv.set(x, y, '·', C.eye, null);
  }
  // A bubble rising from the mouth now and then, ahead of the fish.
  const h = dir(0) + Math.PI;
  const [mx, my] = pts[0];
  const rise = (f + Math.round(k.phase * 3)) % 6;
  if (rise < 4) {
    const d = 1.4 + rise * 0.8;
    const [x, y] = [Math.round(mx + Math.cos(h) * (k.width * 0.4 + d)), Math.round(my + Math.sin(h) * (k.width * 0.4 + d))];
    if (!cv.get(x, y)?.bg) cv.set(x, y, ['o', 'o', '°', '.'][rise], C.glint, null);
  }
  return cv;
}

/** The pond: water at the bottom, the koi, the lily pads on top of them. */
export function koiPond(font) {
  const frames = loop(FRAMES, (f) => {
    const below = water(f);
    return { ms: MS, cels: [below, koi(KOI[1], f, below), koi(KOI[0], f, below), pads(f)] };
  });
  return {
    cols: W,
    rows: H,
    font,
    layers: [{ name: 'Water' }, { name: 'Koi 2' }, { name: 'Koi 1' }, { name: 'Lily pads' }],
    frames,
  };
}
