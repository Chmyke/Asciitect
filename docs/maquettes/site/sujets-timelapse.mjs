// Throwaway sketches of three subjects for the creation timelapse, written as real Asciitect
// projects so asciitect-cli renders them with the built-in font.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const REPO = 'C:/Users/micka/Desktop/Asciitect';
const { Canvas, readFontFile, writeProject } = await import(
  pathToFileURL(path.join(REPO, 'packaging/site/art/project-text.mjs')).href
);
const FONT = readFontFile(fs.readFileSync(path.join(REPO, 'crates/asciitect_io/assets/default.asciifont'), 'utf8'));
const HERE = path.dirname(fileURLToPath(import.meta.url));

const W = 80;
const H = 45;
const TAU = Math.PI * 2;
const clamp = (v, lo, hi) => Math.max(lo, Math.min(hi, v));

function rng(seed) {
  let s = seed >>> 0;
  return () => {
    s = (Math.imul(s, 1664525) + 1013904223) >>> 0;
    return s / 4294967296;
  };
}

function hash(x, y, seed = 0) {
  let h = (x * 374761393 + y * 668265263 + seed * 2147483647) | 0;
  h = Math.imul(h ^ (h >>> 13), 1274126177);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
}

/** Smooth value noise in [0, 1]. */
function noise(x, y, seed = 0) {
  const xi = Math.floor(x);
  const yi = Math.floor(y);
  const xf = x - xi;
  const yf = y - yi;
  const s = (t) => t * t * (3 - 2 * t);
  const a = hash(xi, yi, seed);
  const b = hash(xi + 1, yi, seed);
  const c = hash(xi, yi + 1, seed);
  const d = hash(xi + 1, yi + 1, seed);
  return a + (b - a) * s(xf) + (c - a) * s(yf) + (a - b - c + d) * s(xf) * s(yf);
}

const BAYER = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5].map((v) => (v + 0.5) / 16);

/**
 * Paints the background of a cell along a ramp of palette colors, the ANSI way: the cell takes
 * the nearer step as background and shades toward the next one with a density glyph.
 */
function ramp(cv, x, y, colors, t, jitter = 0.25) {
  const n = colors.length - 1;
  let p = clamp(t, 0, 1) * n + (BAYER[(y % 4) * 4 + (x % 4)] - 0.5) * jitter;
  p = clamp(p, 0, n);
  const i = Math.min(Math.floor(p), n - 1 < 0 ? 0 : n - 1);
  const f = p - i;
  const lo = colors[i];
  const hi = colors[Math.min(i + 1, n)];
  if (f < 0.18) cv.set(x, y, ' ', null, lo);
  else if (f < 0.42) cv.set(x, y, '░', hi, lo);
  else if (f < 0.6) cv.set(x, y, '▒', hi, lo);
  else if (f < 0.82) cv.set(x, y, '░', lo, hi);
  else cv.set(x, y, ' ', null, hi);
}

function text(cv, x, y, s, fg, bg) {
  [...s].forEach((ch, i) => cv.set(x + i, y, ch, fg, bg));
}

// --- A. Jellyfish over a reef ---------------------------------------------------------------

function reef() {
  const water = ['#46b3d1', '#2a86b4', '#1f6297', '#17467a', '#12315d', '#0c2143', '#08152d'];
  const cv = new Canvas(W, H);
  const rays = [8, 27, 47, 66];
  for (let y = 0; y < H; y++) {
    for (let x = 0; x < W; x++) {
      let t = y / (H - 1);
      let light = 0;
      for (const r of rays) {
        const cx = r + y * 0.42;
        const half = 1.2 + y * 0.09;
        const d = Math.abs(x - cx) / half;
        if (d < 1) light = Math.max(light, (1 - d) * (1 - y / 38));
      }
      t = t * 0.95 - light * 0.22 + (noise(x * 0.15, y * 0.15, 3) - 0.5) * 0.08;
      ramp(cv, x, y, water, t);
    }
  }
  // The surface, seen from below.
  for (let x = 0; x < W; x++) {
    const n = noise(x * 0.4, 0, 9);
    cv.set(x, 0, n > 0.55 ? '~' : n > 0.35 ? '-' : '¯', '#e2fbff', '#5cc6df');
    if (hash(x, 1) > 0.6) cv.set(x, 1, '~', '#a8eef6', null);
  }
  // Floating dust in the light.
  const r = rng(11);
  for (let k = 0; k < 70; k++) {
    const x = Math.floor(r() * W);
    const y = 2 + Math.floor(r() * 32);
    cv.set(x, y, r() < 0.7 ? '·' : '.', y < 16 ? '#a8eef6' : '#4f8fbf', null);
  }

  // Rocks along the bottom.
  const rockTop = (x) => 37 + Math.round(4 * noise(x * 0.09, 0, 5) + 2 * noise(x * 0.3, 0, 6)) - (x > 52 && x < 70 ? 3 : 0);
  for (let x = 0; x < W; x++) {
    const top = rockTop(x);
    for (let y = top; y < H; y++) {
      const n = noise(x * 0.35, y * 0.5, 7);
      if (y === top) cv.set(x, y, '▄', '#10263d', null);
      else cv.set(x, y, n > 0.62 ? '▓' : n > 0.45 ? '▒' : ' ', '#1a3650', '#0b1a2b');
    }
  }

  // Seaweed: strands that sway.
  for (const [x0, len, c] of [[4, 14, '#2fbf71'], [7, 10, '#1b8f5f'], [36, 9, '#2fbf71'], [39, 13, '#1b8f5f'], [75, 15, '#2fbf71'], [77, 9, '#1b8f5f']]) {
    const base = rockTop(x0);
    for (let i = 0; i < len; i++) {
      const y = base - i;
      const sway = Math.sin(i * 0.55 + x0) * 1.3;
      const slope = Math.cos(i * 0.55 + x0);
      cv.set(Math.round(x0 + sway), y, i === len - 1 ? '\'' : slope > 0.35 ? '(' : slope < -0.35 ? ')' : '|', i > len - 3 ? '#7ee8a6' : c, null);
    }
  }

  // Branching coral.
  function branch(x, y, angle, len, depth, color) {
    for (let i = 0; i < len; i++) {
      x += Math.cos(angle);
      y -= Math.sin(angle);
      const a = ((angle % TAU) + TAU) % TAU;
      const ch = Math.abs(a - Math.PI / 2) < 0.4 ? '|' : a < Math.PI / 2 ? '/' : '\\';
      cv.set(x, y, ch, color, null);
    }
    if (depth > 0) {
      branch(x, y, angle + 0.55, len * 0.75, depth - 1, color);
      branch(x, y, angle - 0.5, len * 0.7, depth - 1, color);
    } else cv.set(x, y - 1, 'o', '#ffd2a6', null);
  }
  branch(17, rockTop(17), Math.PI / 2, 4, 2, '#ff7a59');
  branch(26, rockTop(26), Math.PI / 2 + 0.2, 3, 2, '#ffb347');
  branch(61, rockTop(61), Math.PI / 2 - 0.1, 4, 2, '#ff6f91');
  // Brain coral and anemones.
  for (const [cx, rx, c1, c2] of [[46, 4, '#ff9f43', '#d9663a'], [70, 3, '#c86bfa', '#8a46c9']]) {
    const top = rockTop(cx);
    for (let dx = -rx; dx <= rx; dx++) {
      const hgt = Math.round(Math.sqrt(1 - (dx / (rx + 0.5)) ** 2) * (rx * 0.7));
      for (let dy = 0; dy <= hgt; dy++) cv.set(cx + dx, top - dy, (dx + dy) % 2 ? '§' : '@', dy === hgt ? c1 : c2, '#3a1f3a');
    }
  }
  for (const x of [11, 31, 54]) {
    const top = rockTop(x) - 1;
    text(cv, x - 1, top, '\\|/', '#ff5fa2', null);
    text(cv, x - 1, top + 1, '-*-', '#ffd166', null);
  }

  // Jellyfish: bell, glow, frilly arms and long tentacles.
  function jelly(cx, cy, rx, ry, tones, len) {
    const [core, mid, edge, deep] = tones;
    // Glow.
    for (let y = cy - ry - 3; y <= cy + len; y++) {
      for (let x = cx - rx - 4; x <= cx + rx + 4; x++) {
        const d = Math.hypot((x - cx) / (rx + 4), (y - cy + 1) / (ry + 5));
        const k = cv.get(x, y);
        if (k && d < 1 && k.g === null && hash(x, y, 4) < (1 - d) * 0.9) cv.set(x, y, '░', deep, null);
      }
    }
    // Tentacles.
    for (let i = 0; i < 7; i++) {
      const x0 = cx - rx + 1 + (i * (2 * rx - 2)) / 6;
      const n = len - 2 + Math.round(hash(i, cy) * 5);
      for (let j = 1; j <= n; j++) {
        const sway = Math.sin(j * 0.45 + i) * 1.1;
        const slope = Math.cos(j * 0.45 + i);
        const u = j / n;
        const ch = u > 0.85 ? '.' : u > 0.65 ? ':' : slope > 0.4 ? '(' : slope < -0.4 ? ')' : '|';
        cv.set(Math.round(x0 + sway), cy + j, ch, u < 0.4 ? mid : edge, null);
      }
    }
    // Frilly arms.
    for (const off of [-2, 0, 2]) {
      for (let j = 1; j < len * 0.6; j++) {
        const x = Math.round(cx + off + Math.sin(j * 0.8 + off) * 0.8);
        cv.set(x, cy + j, j % 2 ? '§' : '}', j < 4 ? core : mid, null);
      }
    }
    // Bell.
    for (let y = cy - ry; y <= cy; y++) {
      for (let x = cx - rx; x <= cx + rx; x++) {
        const d = Math.hypot((x - cx) / rx, (y - cy) / ry);
        if (d > 1) continue;
        const lit = Math.hypot((x - cx + rx * 0.3) / rx, (y - cy + ry * 0.55) / ry);
        if (d > 0.82) cv.set(x, y, '▓', edge, deep);
        else if (lit < 0.35) cv.set(x, y, '▒', '#fff0fa', core);
        else if (lit < 0.7) cv.set(x, y, '░', core, mid);
        else cv.set(x, y, '▒', mid, edge);
      }
    }
    for (let x = cx - rx; x <= cx + rx; x++) cv.set(x, cy, (x - cx) % 2 ? '▀' : 'v', mid, null);
  }
  jelly(50, 13, 9, 6, ['#ffc4e6', '#ff8fcf', '#d65db1', '#5b3a8f'], 18);
  jelly(20, 20, 5, 4, ['#d8c4ff', '#b18cff', '#8a5ed6', '#3f3a8f'], 11);
  jelly(71, 25, 3, 2, ['#ffc4e6', '#ff8fcf', '#d65db1', '#2f3a7a'], 7);

  // Bubbles and a little school of fish.
  for (const [x, y0] of [[18, 33], [47, 31], [62, 30]]) {
    for (let j = 0; j < 9; j++) {
      const y = y0 - j * 3;
      cv.set(x + Math.round(Math.sin(j) * 0.6), y, j % 3 === 0 ? 'O' : j % 3 === 1 ? 'o' : '°', '#bff4fa', null);
    }
  }
  for (const [x, y, c] of [[30, 30, '#ffd84d'], [34, 28, '#ffd84d'], [28, 27, '#ffb347'], [33, 32, '#ffd84d'], [69, 33, '#7ee8fa']]) {
    text(cv, x, y, '><>', c, null);
  }
  return cv;
}

// --- B. Koi pond, seen from above ------------------------------------------------------------

function koi() {
  const water = ['#1f8a82', '#187270', '#125a5d', '#0d444b', '#083038'];
  const cv = new Canvas(W, H);
  for (let y = 0; y < H; y++) {
    for (let x = 0; x < W; x++) {
      const d = Math.hypot((x - 42) / 48, (y - 20) / 34);
      ramp(cv, x, y, water, d * 0.85 + (noise(x * 0.12, y * 0.2, 2) - 0.5) * 0.35);
      const n = noise(x * 0.3, y * 0.6, 8);
      if (n > 0.74) cv.set(x, y, '~', '#3a9e93', null);
      else if (n < 0.1) cv.set(x, y, '-', '#2a8a81', null);
    }
  }
  // Ripples, faint.
  for (const [cx, cy, rr] of []) {
    for (const rad of rr) {
      for (let a = 0; a < TAU; a += 0.04) {
        const x = Math.round(cx + Math.cos(a) * rad * 1.15);
        const y = Math.round(cy + Math.sin(a) * rad * 0.85);
        cv.set(x, y, Math.abs(Math.sin(a)) > 0.6 ? '~' : Math.cos(a) < 0 ? '(' : ')', rad > 3 ? '#3fa597' : '#8fe0cf', null);
      }
    }
  }

  // Lily pads with a notch and veins, some with a lotus.
  function pad(cx, cy, rad, notch, flower) {
    for (let y = Math.floor(cy - rad); y <= cy + rad; y++) {
      for (let x = Math.floor(cx - rad); x <= cx + rad; x++) {
        const dx = x - cx;
        const dy = y - cy;
        const d = Math.hypot(dx, dy) / rad;
        if (d > 1) continue;
        let a = Math.atan2(dy, dx) - notch;
        a = ((a % TAU) + TAU) % TAU;
        if (a < 0.5 && d > 0.12) continue;
        const shade = Math.hypot(dx + rad * 0.4, dy + rad * 0.4) / (rad * 1.6);
        const vein = Math.abs(Math.sin((Math.atan2(dy, dx) - notch) * 4)) < 0.2 && d > 0.2 && d < 0.85;
        const bg = d > 0.86 ? '#1f5e2a' : shade < 0.45 ? '#7cc24a' : shade < 0.8 ? '#4ea03c' : '#2f7d32';
        if (vein) cv.set(x, y, Math.abs(dy) > 2 * Math.abs(dx) ? '|' : Math.abs(dx) > 2 * Math.abs(dy) ? '-' : dx * dy > 0 ? '\\' : '/', '#a6dd6b', bg);
        else cv.set(x, y, d > 0.86 ? '▒' : ' ', '#2f7d32', bg);
      }
    }
    if (flower) {
      const [fx, fy] = [Math.round(cx), Math.round(cy)];
      text(cv, fx - 2, fy - 2, '_\\|/_', '#ffc1d6', null);
      text(cv, fx - 3, fy - 1, '(\\(@)/)', '#ff8fb1', null);
      cv.set(fx, fy - 1, '@', '#ffd54f', '#e86a92');
      text(cv, fx - 2, fy, '\\_|_/', '#ffc1d6', null);
    }
  }
  pad(9, 34, 7, 0.6, true);
  pad(22, 41, 4, 2.2, false);
  pad(71, 8, 6.5, 3.5, true);
  pad(58, 3, 3.5, 1.2, false);
  pad(74, 22, 3.5, 4.5, false);

  // Koi: a body along a curved spine, a shadow beneath, fins, a fanned tail, spots and scales.
  function fish(points, width, base, spotColor, seed) {
    const bez = (t) => {
      const [p0, p1, p2, p3] = points;
      const u = 1 - t;
      return [0, 1].map((k) => u * u * u * p0[k] + 3 * u * u * t * p1[k] + 3 * u * t * t * p2[k] + t * t * t * p3[k]);
    };
    const N = 120;
    const spine = Array.from({ length: N }, (_, i) => bez(i / (N - 1)));
    const near = (x, y) => {
      let best = [1e9, 0];
      spine.forEach(([sx, sy], i) => {
        const d = Math.hypot(x - sx, y - sy);
        if (d < best[0]) best = [d, i / (N - 1)];
      });
      return best;
    };
    const profile = (s) => (s < 0.28 ? Math.sqrt(Math.max(0, 1 - ((0.28 - s) / 0.3) ** 2)) : 1 - 0.82 * ((s - 0.28) / 0.72) ** 1.4);
    const dir = (i) => {
      const [ax, ay] = spine[Math.max(0, i - 2)];
      const [bx, by] = spine[Math.min(N - 1, i + 2)];
      return Math.atan2(by - ay, bx - ax);
    };
    const box = spine.reduce((b, [x, y]) => [Math.min(b[0], x), Math.min(b[1], y), Math.max(b[2], x), Math.max(b[3], y)], [1e9, 1e9, -1e9, -1e9]);
    const m = width + 8;
    const cells = [];
    for (let y = Math.floor(box[1] - m); y <= box[3] + m; y++) for (let x = Math.floor(box[0] - m); x <= box[2] + m; x++) cells.push([x, y, ...near(x, y)]);
    const body = (d, s) => d < width * profile(s) && s < 0.999;
    // Shadow.
    for (const [x, y, d, s] of cells) if (body(d, s)) cv.set(x + 2, y + 2, '▒', '#062229', null);
    // Tail: a fan past the end of the spine.
    const [tx, ty] = spine[N - 1];
    const ta = dir(N - 1);
    for (let j = 0; j <= 6; j++) {
      const spread = 0.5 + j * 0.45;
      for (let k = -spread; k <= spread; k += 0.5) {
        const x = Math.round(tx + Math.cos(ta) * j - Math.sin(ta) * k);
        const y = Math.round(ty + Math.sin(ta) * j + Math.cos(ta) * k);
        const edge = Math.abs(k) > spread - 0.6 || j === 6;
        cv.set(x, y, edge ? '▓' : '░', edge ? '#f4ece0' : base, edge ? null : '#2a7a74');
      }
    }
    // Pectoral fins.
    const fi = Math.round(N * 0.27);
    const [fx, fy] = spine[fi];
    for (const side of [-1, 1]) {
      const a = dir(fi) + side * 2.2;
      for (let j = 1; j <= 4; j++) {
        for (let k = -0.6; k <= 0.6; k += 0.6) {
          const x = Math.round(fx + Math.cos(a) * (width + j - 1) - Math.sin(a) * k * (j / 2));
          const y = Math.round(fy + Math.sin(a) * (width + j - 1) + Math.cos(a) * k * (j / 2));
          cv.set(x, y, j === 4 ? '▒' : '░', '#f4ece0', '#2a7a74');
        }
      }
    }
    // Body, with patches and a light stripe of scales along the back.
    for (const [x, y, d, s] of cells) {
      if (!body(d, s)) continue;
      const w = width * profile(s);
      const spot = spotColor && noise(s * 7 + seed, x * 0.1 + y * 0.1 + seed, seed) > 0.52 && s > 0.05;
      const c = spot ? spotColor : base;
      if (d > w * 0.75) cv.set(x, y, '▓', c, '#0d444b');
      else if (d < w * 0.3 && s > 0.3) cv.set(x, y, (x + y) % 2 ? ')' : '(', spot ? '#ff8a5c' : '#ffffff', c);
      else cv.set(x, y, ' ', null, c);
    }
    // Eyes.
    for (const side of [-1, 1]) {
      const i = Math.round(N * 0.08);
      const [ex, ey] = spine[i];
      const a = dir(i) + (side * Math.PI) / 2;
      cv.set(Math.round(ex + Math.cos(a) * width * 0.55), Math.round(ey + Math.sin(a) * width * 0.55), '·', '#101010', null);
    }
  }
  fish([[31, 9], [42, 4], [54, 12], [56, 24]], 3.2, '#f7f1e6', '#ef4a24', 1);
  fish([[45, 36], [35, 38], [27, 31], [31, 21]], 2.8, '#ff8a1f', '#ffe0a3', 4);
  fish([[68, 33], [60, 29], [65, 21], [60, 15]], 2.6, '#ffd23f', '#fff3b0', 7);

  // Fallen petals.
  const r = rng(5);
  for (let k = 0; k < 26; k++) cv.set(Math.floor(r() * W), Math.floor(r() * H), r() < 0.5 ? ',' : '\'', r() < 0.6 ? '#ffc1d6' : '#ff8fb1', null);
  return cv;
}

// --- C. Aurora over a lake ------------------------------------------------------------------

function aurora() {
  const sky = ['#04060e', '#080d20', '#0f1636', '#18204a', '#262a5c', '#352f66'];
  const horizon = 29;
  const cv = new Canvas(W, H);
  for (let y = 0; y < horizon; y++) for (let x = 0; x < W; x++) ramp(cv, x, y, sky, y / horizon);
  const r = rng(21);
  for (let k = 0; k < 80; k++) {
    const x = Math.floor(r() * W);
    const y = Math.floor(r() * (horizon - 8));
    const v = r();
    cv.set(x, y, v > 0.94 ? '*' : v > 0.82 ? '+' : v > 0.4 ? '·' : '.', v > 0.7 ? '#ffffff' : '#9fb3e8', null);
  }
  // Ribbons of light: a bright lower edge, glow fading upward from green into violet.
  const green = ['#0d2a3a', '#0f4a4a', '#13755f', '#1fae78', '#5fe8a4', '#c8ffe2'];
  const violet = ['#14193e', '#2a2266', '#4b2f8f', '#7a4fd0'];
  const light = new Map();
  for (const [seed, base, amp, hgt, power] of [[2.2, 8, 3, 8, 0.6], [0, 15, 4, 12, 1]]) {
    for (let x = 0; x < W; x++) {
      const edge = base + amp * Math.sin(x * 0.075 + seed) + 2 * Math.sin(x * 0.19 + seed * 2);
      const height = hgt + 4 * noise(x * 0.12, seed, 3);
      const streak = 0.45 + 0.55 * noise(x * 0.55, seed * 3, 4);
      for (let y = 0; y < horizon - 2; y++) {
        const above = edge - y;
        const u = above / height;
        const b = above >= 0 ? streak * Math.exp(-u * 2.6) * power : streak * Math.exp(above * 1.4) * power;
        if (b < 0.08) continue;
        const key = y * W + x;
        const prev = light.get(key);
        if (!prev || prev.b < b) light.set(key, { b, u: Math.max(0, u), x, y });
      }
    }
  }
  for (const { b, u, x, y } of light.values()) {
    const t = clamp(b, 0, 1);
    if (u > 0.55) {
      ramp(cv, x, y, violet, t * 1.2);
    } else {
      ramp(cv, x, y, green, t);
      if (t > 0.45 && hash(x, y, 9) < t * 0.7) cv.set(x, y, t > 0.75 ? '|' : t > 0.6 ? '!' : ':', t > 0.7 ? '#e6fff2' : '#9af5c6', null);
    }
  }

  // Mountains with snow on their lit side.
  const ridge = (x) => horizon - 1 - Math.round(14 * Math.max(0, 1 - Math.abs(x - 24) / 20) ** 1.2 + 10 * Math.max(0, 1 - Math.abs(x - 55) / 16) ** 1.1 + 2.5 * noise(x * 0.3, 0, 12));
  for (let x = 0; x < W; x++) {
    const top = ridge(x);
    const left = ridge(x - 1);
    const right = ridge(x + 1);
    const lit = right > left; // the face that turns to the aurora on the left
    for (let y = top; y < horizon; y++) {
      const depth = y - top;
      const snowy = horizon - top > 7 && depth < 2 + (horizon - top - 7) * 0.35;
      if (snowy) {
        const n = noise(x * 0.5, y * 0.7, 16);
        cv.set(x, y, depth === 0 ? (right > top ? '\\' : left > top ? '/' : '^') : n > 0.55 ? '▓' : '▒', lit ? '#eef4ff' : '#a9b8dc', depth === 0 ? null : lit ? '#7b8bb8' : '#4a5884');
      } else {
        const n = noise(x * 0.3, y * 0.4, 13);
        cv.set(x, y, n > 0.58 ? '▒' : n < 0.2 ? '░' : ' ', lit ? '#2f3b62' : '#1e2746', lit ? '#222c4d' : '#151b33');
      }
    }
  }
  // Pine forest along the shore.
  for (let x = 0; x < W; x++) {
    const tall = 1 + Math.round(2.5 * noise(x * 0.6, 1, 14));
    for (let j = 0; j < tall; j++) cv.set(x, horizon - 1 - j, j === tall - 1 ? '^' : 'A', '#03060c', j === tall - 1 ? null : '#060a12');
  }
  // Cabin with a warm window.
  text(cv, 62, horizon - 5, ' /\\ ', '#6a4535', null);
  text(cv, 62, horizon - 4, '/__\\', '#8a5a40', null);
  for (const dy of [3, 2]) {
    cv.set(62, horizon - dy, '|', '#6a4535', '#2a1d1a');
    cv.set(63, horizon - dy, dy === 3 ? '▄' : '█', '#ffcc66', '#2a1d1a');
    cv.set(64, horizon - dy, ' ', null, '#2a1d1a');
    cv.set(65, horizon - dy, '|', '#6a4535', '#2a1d1a');
  }
  text(cv, 65, horizon - 7, '°o', '#6c718c', null);

  // The lake mirrors the sky, broken by ripples.
  const lakeDim = new Map([
    ['#c8ffe2', '#5fe8a4'], ['#5fe8a4', '#1fae78'], ['#1fae78', '#13755f'], ['#13755f', '#0f4a4a'], ['#0f4a4a', '#0d2a3a'],
    ['#e6fff2', '#5fe8a4'], ['#9af5c6', '#1fae78'], ['#7a4fd0', '#4b2f8f'], ['#4b2f8f', '#2a2266'],
  ]);
  for (let y = horizon; y < H; y++) {
    for (let x = 0; x < W; x++) {
      const my = 2 * horizon - y - 1 - Math.round((y - horizon) * 0.5);
      const src = cv.get(x + Math.round((noise(x * 0.2, y * 0.8, 15) - 0.5) * 2), my);
      const far = (y - horizon) / (H - horizon);
      const bg = src && src.bg ? (lakeDim.get(src.bg) || (far > 0.5 ? '#050813' : '#0a0f24')) : '#050813';
      const wave = noise(x * 0.25, y * 1.1, 17);
      cv.set(x, y, ' ', null, bg);
      if (src && src.g !== null && src.fg && lakeDim.has(src.fg) && wave > 0.3) cv.set(x, y, '-', lakeDim.get(src.fg), null);
      else if (wave > 0.78) cv.set(x, y, '~', far > 0.5 ? '#1a2550' : '#26346a', null);
    }
  }
  for (let j = 0; j < 10; j++) cv.set(63 + (j % 2), horizon + j, j < 4 ? '|' : j < 7 ? ':' : '.', j < 3 ? '#ffcc66' : '#ff9f43', null);
  for (let x = 0; x < W; x++) cv.set(x, horizon, hash(x, 3) > 0.5 ? '▀' : '-', '#03060c', null);
  return cv;
}

const SCENES = { reef, koi, aurora };
for (const [name, make] of Object.entries(SCENES)) {
  const cel = make();
  const text = writeProject({ cols: W, rows: H, font: FONT, layers: [{ name: 'Art' }], frames: [{ ms: 100, cels: [cel] }] });
  fs.writeFileSync(path.join(HERE, `${name}.asciitect`), text);
  console.log(`wrote ${name}.asciitect, ${new Set(cel.cells.flatMap((k) => [k.fg, k.bg]).filter(Boolean)).size} colors`);
}
