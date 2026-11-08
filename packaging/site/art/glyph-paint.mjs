// Paints pictures in glyphs, the way an ASCII artist does: a picture is a function of the pixel,
// and each cell of the canvas takes the glyph of the font whose pixels best follow it, inked in
// one color over a ground of another. Strokes become / \ ( ) ~, dots become . ' °, and the
// density of the glyph carries the light. Also the small drawing kit the pictures are made with.
import { Canvas, glyphBits } from './project-text.mjs';

// --- Colors --------------------------------------------------------------------------------

export const rgb = (hex) => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16));
const toHex = (c) => '#' + c.map((v) => Math.round(Math.max(0, Math.min(255, v))).toString(16).padStart(2, '0')).join('');
export const mix = (a, b, t) => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
export const lum = (c) => 0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2];
/** The color of a list of colors at `t` in [0, 1], blended between stops. */
export function ramp(stops, t) {
  const x = Math.max(0, Math.min(1, t)) * (stops.length - 1);
  const i = Math.min(stops.length - 2, Math.floor(x));
  return mix(stops[i], stops[i + 1], x - i);
}

// --- Numbers and shapes --------------------------------------------------------------------

export const TAU = Math.PI * 2;
export const clamp = (v, lo, hi) => Math.max(lo, Math.min(hi, v));
export const smooth = (e0, e1, x) => {
  const t = clamp((x - e0) / (e1 - e0), 0, 1);
  return t * t * (3 - 2 * t);
};
export const fract = (x) => x - Math.floor(x);

function hash(i, j, seed) {
  let h = Math.imul(i, 374761393) ^ Math.imul(j, 668265263) ^ Math.imul(seed, 1274126177);
  h = Math.imul(h ^ (h >>> 13), 1103515245);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
}

/** Smooth value noise in [0, 1). With a period, it wraps every `px` cells in x (`py` in y). */
export function noise(x, y, seed = 0, px = 0, py = 0) {
  const i = Math.floor(x);
  const j = Math.floor(y);
  const fx = x - i;
  const fy = y - j;
  const wrap = (v, p) => (p ? ((v % p) + p) % p : v);
  const at = (a, b) => hash(wrap(a, px), wrap(b, py), seed);
  const sx = fx * fx * (3 - 2 * fx);
  const sy = fy * fy * (3 - 2 * fy);
  const top = at(i, j) + (at(i + 1, j) - at(i, j)) * sx;
  const bottom = at(i, j + 1) + (at(i + 1, j + 1) - at(i, j + 1)) * sx;
  return top + (bottom - top) * sy;
}

/** Noise summed over octaves, in [0, 1). The periods double with each octave. */
export function fbm(x, y, seed = 0, octaves = 4, px = 0, py = 0) {
  let sum = 0;
  let amp = 0.5;
  let total = 0;
  for (let o = 0; o < octaves; o++) {
    const f = 1 << o;
    sum += amp * noise(x * f, y * f, seed + o, px * f, py * f);
    total += amp;
    amp /= 2;
  }
  return sum / total;
}

/**
 * A value that moves with time and loops: `f(u)` is any field of a time `u` that never repeats
 * (noise drifting with `u`, say), and the result at `t` in [0, 1] blends `f(t)` into `f(t - 1)`
 * so that it is the same at t = 1 as at t = 0. For a field in [0, 1) of mean 0.5, the blend is
 * spread back to the contrast of a single field, so that thresholds keep cutting as much.
 */
export function looped(t, f) {
  const blend = (1 - t) * f(t) + t * f(t - 1);
  return 0.5 + (blend - 0.5) / Math.hypot(1 - t, t);
}

/** Deterministic pseudo-random numbers in [0, 1). */
export function rng(seed) {
  let s = seed >>> 0;
  return () => {
    s = (Math.imul(s, 1664525) + 1013904223) >>> 0;
    return s / 4294967296;
  };
}

/** The points of a Catmull-Rom spline through `pts` ([x, y] pairs), `n` per segment. */
export function spline(pts, n = 10, closed = false) {
  const out = [];
  const count = closed ? pts.length : pts.length - 1;
  const at = (i) => (closed ? pts[(i + pts.length) % pts.length] : pts[clamp(i, 0, pts.length - 1)]);
  for (let i = 0; i < count; i++) {
    const [p0, p1, p2, p3] = [at(i - 1), at(i), at(i + 1), at(i + 2)];
    for (let k = 0; k < n; k++) {
      const t = k / n;
      const t2 = t * t;
      const t3 = t2 * t;
      out.push([0, 1].map((d) => 0.5 * (2 * p1[d] + (p2[d] - p0[d]) * t + (2 * p0[d] - 5 * p1[d] + 4 * p2[d] - p3[d]) * t2 + (3 * p1[d] - p0[d] - 3 * p2[d] + p3[d]) * t3)));
    }
  }
  if (!closed) out.push(pts[pts.length - 1]);
  return out;
}

/** Whether (x, y) is inside the closed polygon `poly`. */
export function inside(poly, x, y) {
  let hit = false;
  for (let i = 0, j = poly.length - 1; i < poly.length; j = i++) {
    const [xi, yi] = poly[i];
    const [xj, yj] = poly[j];
    if (yi > y !== yj > y && x < ((xj - xi) * (y - yi)) / (yj - yi) + xi) hit = !hit;
  }
  return hit;
}

/**
 * The distance from (x, y) to the polyline `pts`, and how far along it the nearest point
 * lies (`s`, in pixels from the first point).
 */
export function nearest(pts, x, y) {
  let best = Infinity;
  let bestS = 0;
  let s = 0;
  for (let i = 0; i + 1 < pts.length; i++) {
    const [ax, ay] = pts[i];
    const [bx, by] = pts[i + 1];
    const dx = bx - ax;
    const dy = by - ay;
    const len2 = dx * dx + dy * dy || 1;
    const t = clamp(((x - ax) * dx + (y - ay) * dy) / len2, 0, 1);
    const ex = ax + dx * t - x;
    const ey = ay + dy * t - y;
    const d = ex * ex + ey * ey;
    const len = Math.sqrt(len2);
    if (d < best) {
      best = d;
      bestS = s + t * len;
    }
    s += len;
  }
  return { d: Math.sqrt(best), s: bestS };
}

/** A bounding box test that keeps the costly shape tests away from most pixels. */
export function bounds(pts, pad = 0) {
  const xs = pts.map((p) => p[0]);
  const ys = pts.map((p) => p[1]);
  const [x0, x1, y0, y1] = [Math.min(...xs) - pad, Math.max(...xs) + pad, Math.min(...ys) - pad, Math.max(...ys) + pad];
  return (x, y) => x >= x0 && x <= x1 && y >= y0 && y <= y1;
}

// --- Glyphs --------------------------------------------------------------------------------

/** A light blur of a cell's pixels: the eye judges a glyph by its weight, not pixel by pixel. */
function soften(v, w, h) {
  const k = [0.25, 0.5, 0.25];
  const a = new Float32Array(w * h);
  const b = new Float32Array(w * h);
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      let s = 0;
      for (let d = -1; d <= 1; d++) s += k[d + 1] * v[y * w + clamp(x + d, 0, w - 1)];
      a[y * w + x] = s;
    }
  }
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      let s = 0;
      for (let d = -1; d <= 1; d++) s += k[d + 1] * a[clamp(y + d, 0, h - 1) * w + x];
      b[y * w + x] = s;
    }
  }
  return b;
}

/** The glyphs a picture may use, from the characters of `chars`. The blank cell always is one. */
export function glyphs(font, chars) {
  const list = [' ', ...new Set([...chars].filter((c) => c !== ' '))];
  return list.map((ch, order) => {
    const bits = new Float32Array(font.w * font.h);
    if (ch !== ' ') {
      const rows = glyphBits(font, ch.codePointAt(0));
      if (!rows) throw new Error(`the font has no glyph ${ch}`);
      rows.forEach((r, y) => r.forEach((on, x) => (bits[y * font.w + x] = on ? 1 : 0)));
    }
    return { ch, bits, soft: soften(bits, font.w, font.h), order };
  });
}

/** The nearest color of `palette` (rgb arrays), weighted the way the eye weighs them. */
function snap(palette, c) {
  let best = palette[0];
  let bestD = Infinity;
  for (const p of palette) {
    const d = 2 * (p[0] - c[0]) ** 2 + 4 * (p[1] - c[1]) ** 2 + 3 * (p[2] - c[2]) ** 2;
    if (d < bestD) {
      bestD = d;
      best = p;
    }
  }
  return best;
}

/**
 * Caches a costly function of the pixel that does not change from frame to frame: the samples
 * of `paint` fall on the same points every frame. For a canvas of `w` x `h` pixels.
 */
export function memo(fn, w, h, aa = 2) {
  const values = new Float64Array(w * h * aa * aa).fill(NaN);
  return (x, y) => {
    const i = Math.floor(y * aa) * w * aa + Math.floor(x * aa);
    if (i < 0 || i >= values.length) return fn(x, y);
    if (Number.isNaN(values[i])) values[i] = fn(x, y);
    return values[i];
  };
}

/**
 * Paints `picture(x, y)` (an rgb array at each pixel of a canvas of `cols` x `rows` cells of
 * the font) into a new Canvas. `ground(x, y)` is the flat color under the strokes, read at the
 * middle of each cell; the ink is what the cell holds that differs from it most. A cell whose
 * ink would cover more than `cover` of it is a fill rather than a stroke: its ink is pushed
 * further from the ground and its glyph thinned to that share, so light becomes density.
 * `cover` may be a pair [lo, hi]: the share then grows with how far the ink stands from the
 * ground, so a faint fill gets a sparse glyph and a bright one a dense glyph.
 * Colors are snapped to `palette`; `set(cx, cy)` names the glyph set of a cell among `sets`;
 * `aa` samples per pixel and axis smooth the edges.
 */
export function paint({ cols, rows, font, picture, ground, palette, sets, set = () => 'main', cover = 0.5, aa = 2 }) {
  const W = font.w;
  const H = font.h;
  const pal = palette.map(rgb);
  const cv = new Canvas(cols, rows);
  const patch = Array.from({ length: W * H }, () => [0, 0, 0]);
  const alpha = new Float32Array(W * H);
  for (let cy = 0; cy < rows; cy++) {
    for (let cx = 0; cx < cols; cx++) {
      for (let y = 0; y < H; y++) {
        for (let x = 0; x < W; x++) {
          const p = patch[y * W + x];
          p[0] = p[1] = p[2] = 0;
          for (let sy = 0; sy < aa; sy++) {
            for (let sx = 0; sx < aa; sx++) {
              const c = picture(cx * W + x + (sx + 0.5) / aa, cy * H + y + (sy + 0.5) / aa);
              p[0] += c[0];
              p[1] += c[1];
              p[2] += c[2];
            }
          }
          for (let i = 0; i < 3; i++) p[i] /= aa * aa;
        }
      }
      const g = snap(pal, ground((cx + 0.5) * W, (cy + 0.5) * H));
      // The ink: the pixels of the cell, each weighed by how far it stands from the ground.
      const raw = [0, 0, 0];
      let weight = 0;
      for (const p of patch) {
        const w = (p[0] - g[0]) ** 2 + (p[1] - g[1]) ** 2 + (p[2] - g[2]) ** 2;
        for (let i = 0; i < 3; i++) raw[i] += p[i] * w;
        weight += w;
      }
      if (weight / (W * H) < 120) {
        cv.set(cx, cy, ' ', null, toHex(g));
        continue;
      }
      for (let i = 0; i < 3; i++) raw[i] /= weight;
      const project = (k) => {
        const d = [k[0] - g[0], k[1] - g[1], k[2] - g[2]];
        const dd = d[0] * d[0] + d[1] * d[1] + d[2] * d[2] || 1;
        let sum = 0;
        for (let i = 0; i < W * H; i++) {
          const p = patch[i];
          alpha[i] = clamp(((p[0] - g[0]) * d[0] + (p[1] - g[1]) * d[1] + (p[2] - g[2]) * d[2]) / dd, 0, 1);
          sum += alpha[i];
        }
        return sum / (W * H);
      };
      const share = project(raw);
      const far = Math.sqrt((raw[0] - g[0]) ** 2 + (raw[1] - g[1]) ** 2 + (raw[2] - g[2]) ** 2) / 441;
      const most = Array.isArray(cover) ? cover[0] + (cover[1] - cover[0]) * clamp(far * 2, 0, 1) : cover;
      const k = snap(pal, share > most ? mix(g, raw, share / most) : raw);
      if (k === g) {
        cv.set(cx, cy, ' ', null, toHex(g));
        continue;
      }
      project(k);
      const soft = soften(alpha, W, H);
      let best = null;
      let bestE = Infinity;
      for (const glyph of sets[set(cx, cy)]) {
        let e = glyph.order * 0.004;
        for (let i = 0; i < W * H; i++) {
          const s = soft[i] - glyph.soft[i];
          const b = alpha[i] - glyph.bits[i];
          e += s * s + 0.25 * b * b;
        }
        if (e < bestE) {
          bestE = e;
          best = glyph;
        }
      }
      cv.set(cx, cy, best.ch, best.ch === ' ' ? null : toHex(k), toHex(g));
    }
  }
  return cv;
}

/**
 * How much a pixel lying at `v` across a family of parallel lines, `gap` apart and `width`
 * wide, is covered by them: 1 on a line, 0 between two. Lines `gap` = 8 apart fall one per row
 * of cells, which is what makes a glyph of each.
 */
export function lines(v, gap, width = 1.6) {
  const d = Math.abs(fract(v / gap + 0.5) - 0.5) * gap;
  return smooth(width / 2 + 0.5, width / 2 - 0.5, d);
}
