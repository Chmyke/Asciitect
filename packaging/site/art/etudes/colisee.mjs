// Study: the Colosseum, Rome. A whole day in one loop: the sun crosses the sky and the shadows
// in the arcades swing from one side to the other, then night comes with its moon and stars;
// swallows wheel over the ruin.
import { Canvas } from '../project-text.mjs';
import { TAU, loop, mix } from '../glyph-kit.mjs';

export const meta = {
  title: 'Colosseum',
  category: 'place',
  rights: 'free',
  note: 'Une journée par boucle : le soleil traverse le ciel, les ombres des arcades passent d\'un côté à l\'autre, puis la nuit, la lune et les étoiles ; des hirondelles tournent.',
};

const FRAMES = 40;
const DAY = 0.65;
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
  night: '#0a1022', dusk: '#e0895a', dawn: '#f0b27a', day: '#7fb4e0', dayHigh: '#4a86c8',
  sun: '#fff0b0', moon: '#e8e8f4', star: '#c0c8e0',
  stoneDay: '#d8bf8e', stoneWarm: '#d09a68', stoneNight: '#3a3e52', ink: '#4a3420', shade: '#5a4430', shadeNight: '#151826',
  lightIn: '#c8a070', inner: '#a88c66', grass: '#5a7a3a', path: '#b8a07a', bird: '#2a2018',
};

const X0 = 5;
const X1 = 59;
const TOP = 8;
const TIERS = [[8, 12], [12, 18.5], [18.5, 25], [25, 31.5]];
const GROUND = 31.5;
/** The facade curves away at both ends: its rows sink toward the sides. */
const sag = (x) => ((x - 32) / 27) ** 2 * 2.5;
/** Where along the facade (in bays) the column x falls, the bays narrowing toward the ends. */
const bay = (x) => Math.asin(Math.max(-1, Math.min(1, (x - 32) / 28))) * 5.2 + 0.5;
const jag = (x) => hash(Math.floor(x), 1) * 1.4;
/** The top of the outer wall, broken down on the right where the inner ring shows. */
function wallTop(x) {
  if (x > 51) return TIERS[2][0] + 1 + jag(x);
  if (x > 45) return TIERS[1][0] + 1.5 + jag(x);
  if (x > 41) return TOP + 1.5 + jag(x);
  return TOP;
}

/** The sun (by day) or the moon (by night): position in cells and height in [0, 1]. */
function sky(t) {
  const day = t < DAY;
  const p = day ? t / DAY : (t - DAY) / (1 - DAY);
  return { day, x: 3 + 58 * p, y: 11 - 9.5 * Math.sin(Math.PI * p), h: Math.sin(Math.PI * p), az: 2 * p - 1 };
}

function frame(time) {
  const t = fract(time);
  const s = sky(t);
  // The light: warm and low at both ends of the day, full at noon, none at night.
  const sunUp = s.day ? s.h : 0;
  const skyColor = (cy) => {
    const v = cy / TOP;
    if (!s.day) return mixq(P.night, '#1a2440', v);
    const low = 1 - Math.min(1, s.h * 2.2);
    return mixq(mixq(P.dayHigh, P.day, v), s.az < 0 ? P.dawn : P.dusk, low * (0.4 + 0.6 * v));
  };
  const stone = s.day ? mixq(P.stoneWarm, P.stoneDay, Math.min(1, s.h * 2)) : P.stoneNight;
  const regionAt = (x, y) => {
    if (y >= GROUND + sag(x) * 0.3) return 'ground';
    if (x < X0 || x > X1) return 'sky';
    const yy = y - sag(x);
    if (yy < wallTop(x)) {
      // The inner ring shows through the broken end, lower and darker, with its own arches.
      if (x > 41 && yy > TOP + 2 + (x - 41) * 0.35) {
        const w = (fract(bay(x) * 1.3) - 0.5) / 0.28;
        return Math.abs(w) < 1 && fract(yy / 4) > 0.35 ? 'innerArch' : 'inner';
      }
      return 'sky';
    }
    // Arcades: an arched opening in each bay of the three lower tiers, square windows above.
    const tier = TIERS.findIndex(([a, b]) => yy >= a && yy < b);
    const u = fract(bay(x));
    if (tier === 0) return Math.abs(u - 0.5) < 0.12 && yy > 9.4 && yy < 10.8 ? 'arch' : 'wall';
    const [a, b] = TIERS[tier];
    const w = (u - 0.5) / 0.3;
    if (Math.abs(w) < 1 && yy > a + 1.2 + (1 - Math.sqrt(1 - w * w)) * 1.8 && yy < b - 0.3) return 'arch';
    return 'wall';
  };
  const styles = {
    sky: {
      z: 0,
      fill: (cx, cy) => {
        const bg = skyColor(cy);
        if (!s.day && hash(cx, cy) < 0.05 && cy < 9) return { ch: Math.sin(TAU * (t * 3 + hash(cy, cx))) > 0 ? '+' : '.', fg: P.star, bg };
        // Clouds drifting across, one whole width per loop.
        if (s.day) {
          for (const [x0, y0, rx] of [[10, 3, 6], [40, 5, 5], [58, 2, 4]]) {
            const dx = ((cx - x0 - 64 * t) % 64 + 96) % 64 - 32;
            const v = 1 - (dx / rx) ** 2 - ((cy - y0) / 1.3) ** 2;
            if (v > 0) return { ch: ramp(".-~=", v * 1.3), fg: '#f8f8fc', bg };
          }
        }
        return { ch: ' ', bg };
      },
    },
    innerArch: {
      z: 2,
      edge: P.ink,
      fill: (cx, cy) => ({ ch: ramp(" .", hash(cx, cy)), fg: P.shade, bg: s.day ? P.shade : P.shadeNight }),
    },
    inner: {
      z: 1,
      edge: P.ink,
      fill: (cx, cy) => ({ ch: fract(cy / 4) < 0.3 ? '=' : ramp(" .:", hash(cx, cy)), fg: P.ink, bg: s.day ? mixq(P.inner, stone, 0.3) : P.shadeNight }),
    },
    wall: {
      z: 3,
      edge: P.ink,
      solid: true,
      fill: (cx, cy) => {
        const yy = cy + 0.5 - sag(cx);
        const tier = TIERS.findIndex(([a, b]) => yy >= a && yy < b);
        const u = fract(bay(cx + 0.5));
        // Cornices between the tiers, half columns between the arches, the stone pitted.
        if (tier > 0 && yy - TIERS[tier][0] < 1) return { ch: '=', fg: P.ink, bg: stone };
        if (tier === 0 && yy > 11) return { ch: '_', fg: P.ink, bg: stone };
        if (u < 0.1 || u > 0.9) return { ch: '|', fg: P.ink, bg: stone };
        const r = hash(cx, cy);
        return { ch: r < 0.14 ? ramp(".,:'°;", r / 0.14) : ' ', fg: P.ink, bg: stone };
      },
    },
    arch: {
      z: 4,
      edge: P.ink,
      solid: true,
      fill: (cx, cy) => {
        const yy = cy + 0.5 - sag(cx);
        const tier = TIERS.findIndex(([a, b]) => yy >= a && yy < b);
        const w = (fract(bay(cx + 0.5)) - 0.5) / 0.32;
        // The sun through the arch: the pillar on its side and the vault cast shadow inside.
        const depth = yy - (TIERS[tier]?.[0] ?? 0) - 1;
        const shaded = !s.day || w * Math.sign(-s.az) > 1 - Math.abs(s.az) * 1.4 || depth < (1 - s.h) * 2.2;
        if (shaded) return { ch: ramp("  .`", hash(cx, cy)), fg: s.day ? P.lightIn : P.stoneNight, bg: s.day ? P.shade : P.shadeNight };
        return { ch: ramp(";:,.", hash(cx, cy)), fg: P.stoneDay, bg: mixq(P.shade, P.lightIn, 0.4 + 0.6 * sunUp) };
      },
    },
    ground: {
      z: 5,
      fill: (cx, cy) => {
        const r = hash(cx, cy);
        const lit = s.day ? 0.4 + 0.6 * s.h : 0.1;
        const pathway = Math.abs(cx - 32) < 4 + (cy - GROUND) * 3;
        return { ch: pathway ? ramp(" .,_", r) : ramp("\"',.;wv", r), fg: pathway ? P.ink : mixq(P.ink, '#a8c878', lit), bg: mixq(P.shadeNight, pathway ? P.path : P.grass, lit) };
      },
    },
  };
  const cel = cells(64, 36, regionAt, styles);
  // The sun with its rays, or the crescent moon.
  const sx = Math.round(s.x);
  const sy = Math.round(s.y);
  const behind = (x, y) => regionAt(x + 0.5, y + 0.5) !== 'sky';
  const put = (x, y, ch, c) => {
    if (y >= 0 && !behind(x, y)) cel.set(x, y, ch, c);
  };
  if (s.day) {
    put(sx - 1, sy, '(', P.sun);
    put(sx, sy, 'O', P.sun);
    put(sx + 1, sy, ')', P.sun);
    const ray = Math.round(t * FRAMES) % 2 === 0;
    put(sx - 2, sy, ray ? '-' : '~', P.sun);
    put(sx + 2, sy, ray ? '-' : '~', P.sun);
    put(sx - 1, sy - 1, '\\', P.sun);
    put(sx + 1, sy - 1, '/', P.sun);
    put(sx, sy - 1, '|', P.sun);
    put(sx - 1, sy + 1, '/', P.sun);
    put(sx + 1, sy + 1, '\\', P.sun);
  } else {
    put(sx, sy, ')', P.moon);
    put(sx - 1, sy, '(', P.stoneNight);
  }
  // Swallows: each wheels round its loop a whole number of times.
  [[20, 6, 9, 2.5, 2, 0], [40, 8, 12, 3, -1, 0.3], [30, 4, 6, 2, 3, 0.6]].forEach(([x, y, rx, ry, laps, ph], i) => {
    const a = TAU * (ph + laps * t);
    const bx = Math.round(x + rx * Math.cos(a));
    const by = Math.round(y + ry * Math.sin(a));
    const wing = (Math.round(t * FRAMES) + i) % 2 === 0;
    put(bx - 1, by, wing ? '\\' : '-', s.day ? P.bird : P.star);
    put(bx, by, 'v', s.day ? P.bird : P.star);
    put(bx + 1, by, wing ? '/' : '-', s.day ? P.bird : P.star);
  });
  return cel;
}

export function draw(font) {
  const frames = loop(FRAMES, (f) => ({ ms: 180, cels: [frame(f / FRAMES)] }));
  return { cols: 64, rows: 36, font, palette: Object.values(P), layers: [{ name: 'Colosseum' }], frames };
}
