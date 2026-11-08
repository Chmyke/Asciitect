// Tools to draw with characters rather than with cell backgrounds: every piece drawn with them
// sits on one plain background, and only its glyphs and their colors change.

/** The one background of every glyph piece: the color the showcase puts behind its art. */
export const BG = '#090c10';

/** Deterministic pseudo-random numbers in [0, 1). */
export function rng(seed) {
  let s = seed >>> 0;
  return () => {
    s = (Math.imul(s, 1664525) + 1013904223) >>> 0;
    return s / 4294967296;
  };
}

export const TAU = Math.PI * 2;
export const clamp = (v, lo, hi) => Math.max(lo, Math.min(hi, v));
/** The item of `list` at `t` in [0, 1]. */
export const pick = (list, t) => list[clamp(Math.floor(t * list.length), 0, list.length - 1)];

/**
 * The `count` frames of a loop, from `frameAt(f)` ({ ms, cels }). The frame after the last is
 * drawn too: it must be the first again, or the loop shows a seam each time it starts over, and
 * this throws.
 */
export function loop(count, frameAt) {
  const frames = Array.from({ length: count + 1 }, (_, f) => frameAt(f));
  const seams = frames[0].cels.flatMap((cel, l) => {
    const after = frames[count].cels[l].cells;
    const n = cel.cells.filter((k, i) => JSON.stringify(k) !== JSON.stringify(after[i])).length;
    return n ? [`layer ${l}: ${n} cells`] : [];
  });
  if (seams.length) throw new Error(`the frame after the last is not the first, the loop has a seam (${seams.join(', ')})`);
  return frames.slice(0, count);
}

/** Linear blend of two `#rrggbb` colors. */
export function mix(a, b, t) {
  const p = (c) => [1, 3, 5].map((i) => parseInt(c.slice(i, i + 2), 16));
  const [x, y] = [p(a), p(b)];
  return '#' + x.map((v, i) => Math.round(v + (y[i] - v) * clamp(t, 0, 1)).toString(16).padStart(2, '0')).join('');
}

/**
 * Writes the lines of `art` with their top left corner at (x, y). Spaces are transparent.
 * `color` is a color, or a function (ch, col, row) => color (null skips the character).
 */
export function stamp(cv, x, y, art, color) {
  const lines = Array.isArray(art) ? art : art.split('\n');
  lines.forEach((line, row) => {
    [...line].forEach((ch, col) => {
      if (ch === ' ') return;
      const c = typeof color === 'function' ? color(ch, col, row) : color;
      if (c) cv.set(Math.round(x) + col, Math.round(y) + row, ch, c);
    });
  });
}

/** The lines of a drawing written as a raw template literal, the first (empty) line dropped. */
export const art = (text) => text.split('\n').slice(1);

/** A wavy line at height `y` (in cells, fractional), drawn by where its glyph sits in the
 * cell: ~ high, - in the middle, _ at the bottom. Returns the row and the character. */
export function edge(y) {
  const row = Math.floor(y);
  const t = y - row;
  return { row, ch: t < 1 / 3 ? '~' : t < 2 / 3 ? '-' : '_' };
}

/** The same for a straight line: a macron high in the cell, a dash, an underscore. */
export function rule(y) {
  const row = Math.floor(y);
  const t = y - row;
  return { row, ch: t < 1 / 3 ? '¯' : t < 2 / 3 ? '-' : '_' };
}

/**
 * The cells a curve goes through, each with the character that draws it there: ¯ - _ where it
 * runs flat (by its height in the cell), / or \ where it slants, | where it climbs. `points`
 * are [x, y] in cells, close together (a quarter of a cell or less). Each cell comes with the
 * index of its point, for the caller's colors.
 */
export function trace(points) {
  const nearest = new Map();
  points.forEach(([px, py], i) => {
    const x = Math.floor(px);
    const y = Math.floor(py);
    const d = Math.hypot(px - x - 0.5, py - y - 0.5);
    const key = `${x},${y}`;
    if (!nearest.has(key) || d < nearest.get(key).d) nearest.set(key, { x, y, d, i });
  });
  return [...nearest.values()].map(({ x, y, i }) => {
    const a = points[Math.max(0, i - 2)];
    const b = points[Math.min(points.length - 1, i + 2)];
    const slope = (b[1] - a[1]) / (b[0] - a[0] || 1e-9);
    const s = Math.abs(slope);
    // Where a flat run turns, a dot or a tick at the height of the curve rounds it.
    const turn = (py) => (py - Math.floor(py) < 0.5 ? "'" : '.');
    const ch = s < 0.3 ? rule(points[i][1]).ch : s < 0.7 ? turn(points[i][1]) : s > 2.4 ? '|' : slope > 0 ? '\\' : '/';
    return { x, y, ch, i, d: nearest.get(`${x},${y}`).d };
  });
}

/** Mirrors ASCII art left to right, turning the characters that have a direction. */
export function mirror(art) {
  const flip = { '/': '\\', '\\': '/', '(': ')', ')': '(', '<': '>', '>': '<', '[': ']', ']': '[', '{': '}', '}': '{', '`': "'", "'": '`' };
  const lines = Array.isArray(art) ? art : art.split('\n');
  const w = Math.max(...lines.map((l) => [...l].length));
  return lines.map((l) => [...l.padEnd(w)].reverse().map((c) => flip[c] ?? c).join(''));
}
