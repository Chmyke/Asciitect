// The koi pond of the creation timelapse, painted pass by pass. Each pass ends a frame of the
// project: frame 0 is the empty canvas, every next frame is the canvas once a pass is done,
// and a frame's duration is the screen time the timelapse gives to that pass (the whole clip
// lasts about 6.7 s, as Mickaël asked for the first image of the showcase).
// The pond keeps colored cells, but every cell carries a character a shade apart from its
// background, never a block: the texture of the water, the leaves and the scales is in the
// characters (check-glyph-art.mjs --on-color).
import { pick } from './glyph-kit.mjs';
import { Canvas } from './project-text.mjs';

const W = 46;
const H = 31;
const TAU = Math.PI * 2;
const clamp = (v, lo, hi) => Math.max(lo, Math.min(hi, v));

export function hash(x, y, seed = 0) {
  let h = (x * 374761393 + y * 668265263 + seed * 2147483647) | 0;
  h = Math.imul(h ^ (h >>> 13), 1274126177);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
}

/** Smooth value noise in [0, 1]. */
export function noise(x, y, seed = 0) {
  const xi = Math.floor(x);
  const yi = Math.floor(y);
  const s = (t) => t * t * (3 - 2 * t);
  const u = s(x - xi);
  const v = s(y - yi);
  const a = hash(xi, yi, seed);
  const b = hash(xi + 1, yi, seed);
  const c = hash(xi, yi + 1, seed);
  const d = hash(xi + 1, yi + 1, seed);
  return a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v;
}

const BAYER = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5].map((v) => (v + 0.5) / 16);

/** Characters from the lightest to the densest, to shade water and leaves. */
export const WATER = ['.', ',', '-', '~', '='];
export const LEAF = ["'", '.', ':', ';', '"', '+'];

/**
 * The cell of a ramp of colors at `t`: the nearer step as background, and a character in the
 * next step, denser the nearer `t` lies to that step. Every cell has its character.
 */
export function shade(colors, t, x, y, glyphs) {
  const n = colors.length - 1;
  const p = clamp(clamp(t, 0, 1) * n + (BAYER[(y % 4) * 4 + (x % 4)] - 0.5) * 0.3, 0, n);
  const i = Math.min(Math.floor(p), n - 1);
  const f = p - i;
  const [lo, hi] = [colors[i], colors[i + 1]];
  return f < 0.5 ? [pick(glyphs, f * 2), hi, lo] : [pick(glyphs, (1 - f) * 2), lo, hi];
}

/** The glyph of a ray pointing along angle `a` (screen axes, y down). */
export function ray(a) {
  const c = Math.abs(Math.cos(a));
  const s = Math.abs(Math.sin(a));
  if (s > 2 * c) return '|';
  if (c > 2 * s) return '-';
  return Math.cos(a) * Math.sin(a) > 0 ? '\\' : '/';
}

export const C = {
  water: ['#2c9d90', '#21877f', '#19716d', '#135b5d', '#0e464c', '#0a343c'],
  ripple: '#3fb0a0',
  glint: '#8fe3cf',
  shadow: '#062229',
  padRim: '#1f5e2a',
  pad: ['#2f7d32', '#4ea03c', '#7cc24a'],
  vein: '#a6dd6b',
  lotus: ['#fff0f5', '#ffb3cc', '#f07aa3', '#b8456f'],
  heart: '#ffd54f',
  fin: '#9fd8c8',
  ray: '#f4fbf8',
  eye: '#141414',
  white: ['#ffffff', '#f4ece0', '#cdbda6'],
  red: ['#ff8a5c', '#e8441f', '#a3270e'],
  gold: ['#fff0a8', '#ffc43d', '#c98a12'],
  orange: ['#ffb066', '#ff8a1f', '#c25a0c'],
};

/** The palette in the order of the swatches, eight to a row. */
export const PALETTE = [
  ...C.water, C.ripple, C.glint,
  C.shadow, C.padRim, ...C.pad, C.vein, C.fin, C.ray,
  ...C.lotus, C.heart, C.eye, ...C.white.slice(0, 2),
  C.white[2], ...C.red, ...C.gold.slice(0, 2), C.gold[2],
  ...C.orange,
];

export function koiTimelapse(font) {
  const cv = new Canvas(W, H);
  const frames = [{ ms: 300, cels: [cv.clone()] }];
  const pass = (ms, paint) => {
    paint();
    frames.push({ ms, cels: [cv.clone()] });
  };
  const put = (x, y, [ch, fg, bg]) => cv.set(x, y, ch, fg, bg);
  const waterAt = (x, y) => {
    const light = Math.hypot((x - 10) / 44, (y - 5) / 30);
    const rim = Math.max(0, 1 - Math.min(x, W - 1 - x, y, H - 1 - y) / 5);
    return clamp(0.12 + light * 0.9 + rim * 0.25 + (noise(x * 0.16, y * 0.22, 2) - 0.5) * 0.3, 0, 1);
  };

  // 1. The whole pond in one color, waves a shade paler.
  pass(220, () => {
    for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) cv.set(x, y, '~', C.water[1], C.water[2]);
  });

  // 2. Depth: light from the upper left, dark along the banks.
  pass(720, () => {
    for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) put(x, y, shade(C.water, waterAt(x, y), x, y, WATER));
  });

  // 3. Ripples and glints on the surface.
  pass(380, () => {
    for (let y = 0; y < H; y++) {
      for (let x = 0; x < W; x++) {
        const n = noise(x * 0.32, y * 0.75, 8);
        if (n > 0.76) cv.set(x, y, '~', C.ripple, null);
        else if (n < 0.09) cv.set(x, y, '-', cv.get(x, y).bg === C.water[0] ? C.ripple : C.water[0], null);
        else if (waterAt(x, y) < 0.3 && hash(x, y, 3) < 0.05) cv.set(x, y, pick(['·', '*', '°'], hash(x, y, 4)), C.glint, null);
      }
    }
  });

  // 4. Lily pads, each with its notch, a lit side and a darker rim.
  const pads = [
    { cx: 5.5, cy: 5.5, r: 5.2, notch: 0.9 },
    { cx: 40.5, cy: 25.5, r: 5.5, notch: 3.6 },
    { cx: 41, cy: 4, r: 2.6, notch: 2.2 },
    { cx: 2.5, cy: 21, r: 2.4, notch: 5.2 },
  ];
  const onPad = ({ cx, cy, r, notch }, x, y) => {
    const dx = x - cx;
    const dy = y - cy;
    const d = Math.hypot(dx, dy) / r;
    let a = Math.atan2(dy, dx) - notch;
    a = ((a % TAU) + TAU) % TAU;
    return d <= 1 && !(a < 0.55 && d > 0.15) ? { d, dx, dy, a } : null;
  };
  pass(600, () => {
    for (const p of pads) {
      for (let y = Math.floor(p.cy - p.r); y <= p.cy + p.r; y++) {
        for (let x = Math.floor(p.cx - p.r); x <= p.cx + p.r; x++) {
          const at = onPad(p, x, y);
          if (!at) continue;
          const lit = Math.hypot(at.dx + p.r * 0.45, at.dy + p.r * 0.45) / (p.r * 1.7);
          // The rim drawn round the leaf, the leaf stippled.
          if (at.d > 0.84) cv.set(x, y, ray(Math.atan2(at.dy, at.dx) + Math.PI / 2), C.pad[0], C.padRim);
          else put(x, y, shade([C.pad[2], C.pad[1], C.pad[0]], lit, x, y, LEAF));
        }
      }
    }
  });

  // 5. Veins, and a lotus in bloom on the big pad.
  pass(420, () => {
    for (const p of pads) {
      for (let y = Math.floor(p.cy - p.r); y <= p.cy + p.r; y++) {
        for (let x = Math.floor(p.cx - p.r); x <= p.cx + p.r; x++) {
          const at = onPad(p, x, y);
          if (!at || at.d < 0.22 || at.d > 0.8) continue;
          if (Math.abs(Math.sin((at.a + 0.55) * 3)) > 0.16) continue;
          cv.set(x, y, ray(Math.atan2(at.dy, at.dx)), C.vein, null);
        }
      }
    }
    // Six petals around a golden heart, the lit ones paler, a darker tip on each.
    const [fx, fy] = [6, 5];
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
        else if (d >= 2.5 && petal > 0.2) cv.set(x, y, ray(a), C.lotus[2], null);
      }
    }
  });

  // The koi: a body along a curved spine, head first.
  const koi = [
    { spine: [[31, 8], [25, 3.5], [18, 6], [14, 12]], width: 2.9, body: C.white, patches: [[0.03, 0.2, 0.75, 0], [0.36, 0.56, 1, 0.3], [0.68, 0.8, 1, -0.4]], patch: C.red },
    { spine: [[16, 22], [20, 28], [28, 27.5], [32, 20.5]], width: 2.7, body: C.gold, patches: [[0.05, 0.22, 0.9, 0], [0.45, 0.6, 1, -0.5]], patch: C.orange },
  ].map((k) => {
    const N = 140;
    const bez = (t) => {
      const [p0, p1, p2, p3] = k.spine;
      const u = 1 - t;
      return [0, 1].map((i) => u * u * u * p0[i] + 3 * u * u * t * p1[i] + 3 * u * t * t * p2[i] + t * t * t * p3[i]);
    };
    const pts = Array.from({ length: N }, (_, i) => bez(i / (N - 1)));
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
        // Which side of the spine: negative on the left of the swimming direction.
        const a = dir(i);
        const side = Math.sign(-(x - pts[i][0]) * Math.sin(a) + (y - pts[i][1]) * Math.cos(a)) * (d / w);
        cells.set(y * W + x, { x, y, d, s, i, w, side });
      }
    }
    // Swimming to the right, the scales open to the left: ( ( (
    const heading = -Math.cos(dir(0));
    return { ...k, pts, dir, cells, N, scale: heading > 0 ? '(' : ')' };
  });

  // 6. Their shadows on the bottom of the pond: dark water, its waves still showing.
  pass(260, () => {
    for (const k of koi) for (const { x, y } of k.cells.values()) cv.set(x + 1, y + 2, null, C.water[5], C.shadow);
  });

  const isPatch = (k, { s, side }) => k.patches.some(([a, b, reach, lean]) => s >= a && s <= b && Math.abs(side - lean) <= reach);

  const paint = (k) => {
    // The body: its colors, scales a shade darker, a smooth head, a darker rounded side drawn
    // along the body.
    pass(560, () => {
      for (const c of k.cells.values()) {
        const tones = isPatch(k, c) ? k.patch : k.body;
        if (c.d > c.w * 0.72) cv.set(c.x, c.y, ray(k.dir(c.i)), tones[1], tones[2]);
        else cv.set(c.x, c.y, c.s < 0.2 ? '-' : k.scale, tones[2], tones[1]);
      }
    });
    // Fins and tail, translucent with white rays; scales along the back; the eyes.
    pass(460, () => {
      const fi = Math.round(k.N * 0.26);
      const [fx, fy] = k.pts[fi];
      for (const side of [-1, 1]) {
        const a = k.dir(fi) + side * 2.2;
        for (let j = 0; j < 3; j++) {
          for (const off of [-0.5, 0.5]) {
            const x = Math.round(fx + Math.cos(a) * (k.width + j) - Math.sin(a) * off * (j + 1) * 0.6);
            const y = Math.round(fy + Math.sin(a) * (k.width + j) + Math.cos(a) * off * (j + 1) * 0.6);
            if (!k.cells.has(y * W + x)) cv.set(x, y, ray(a), C.ray, C.fin);
          }
        }
      }
      const [tx, ty] = k.pts[k.N - 1];
      const ta = k.dir(k.N - 1);
      for (let j = 0; j <= 4; j++) {
        const spread = 0.5 + j * 0.55;
        for (let o = -spread; o <= spread + 1e-6; o += 0.5) {
          const x = Math.round(tx + Math.cos(ta) * j - Math.sin(ta) * o);
          const y = Math.round(ty + Math.sin(ta) * j + Math.cos(ta) * o);
          if (k.cells.has(y * W + x)) continue;
          cv.set(x, y, ray(ta + (o / (spread + 0.5)) * 0.9), C.ray, C.fin);
        }
      }
      for (const c of k.cells.values()) {
        if (Math.abs(c.side) < 0.4 && c.s > 0.27 && c.s < 0.85) {
          const tones = isPatch(k, c) ? k.patch : k.body;
          cv.set(c.x, c.y, k.scale, tones[0], tones[1]);
        }
      }
      const ei = Math.round(k.N * 0.07);
      const [ex, ey] = k.pts[ei];
      for (const side of [-1, 1]) {
        const a = k.dir(ei) + (side * Math.PI) / 2;
        cv.set(Math.round(ex + Math.cos(a) * k.width * 0.55), Math.round(ey + Math.sin(a) * k.width * 0.55), '·', C.eye, null);
      }
      // Bubbles rising from the mouth, ahead of the fish.
      const h = k.dir(0) + Math.PI;
      const [mx, my] = k.pts[0];
      for (const [d, ch] of [[1.6, 'o'], [2.9, '°'], [4, '.']]) {
        cv.set(Math.round(mx + Math.cos(h) * (k.width * 0.4 + d)), Math.round(my + Math.sin(h) * (k.width * 0.4 + d)), ch, C.glint, null);
      }
    });
  };
  paint(koi[0]);
  paint(koi[1]);

  // 7. A few fallen petals drifting on the water.
  pass(220, () => {
    const spots = [[15, 2], [24, 14], [44, 13], [9, 26], [8, 15], [36, 30], [36, 4], [29, 16], [21, 19]];
    spots.forEach(([x, y], i) => {
      const k = cv.get(x, y);
      if (k && k.g === null) cv.set(x, y, i % 2 ? ',' : '\'', i % 3 ? C.lotus[1] : C.lotus[2], null);
    });
  });

  // The finished pond stays on screen.
  frames.push({ ms: 1500, cels: [cv.clone()] });
  return { cols: W, rows: H, font, palette: PALETTE, layers: [{ name: 'Pond' }], frames };
}
