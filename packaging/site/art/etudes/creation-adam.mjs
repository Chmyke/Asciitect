// The Creation of Adam (Michelangelo, about 1512), the two hands only, drawn from memory in
// line art on a dark ground: Adam's hand on the left, limp, its finger drooping; God's hand on
// the right, out of a rose sleeve, its finger straight. Each finger, palm and arm is a capsule
// whose outline is traced in / \ ( ) _ - and the like, its inside stippled; painted one over
// the other, the outlines of the fingers stay drawn over the palm.
import { Canvas } from '../project-text.mjs';
import { BG, TAU, loop, trace } from '../glyph-kit.mjs';

export const meta = {
  title: 'The Creation of Adam',
  category: 'painting',
  rights: 'free',
  note: 'Les deux mains se rapprochent, une étincelle jaillit entre les doigts, puis elles s’éloignent.',
};

const COLS = 64;
const ROWS = 36;
const FRAMES = 24;

const LINE = { skin: '#f2d0a4', robe: '#f0a8b8' };
const FILL = { skin: ['#b88660', '#d8a47a', '#8a5a3c'], robe: ['#a8506a', '#c87890', '#6e2c44'] };
// The ground of the inside of each shape: mid, lit, shaded.
const GROUND = { skin: ['#5a3e2c', '#6e4c36', '#3e2a1e'], robe: ['#5a2438', '#702e46', '#3e1828'] };
const SPARK =['#fff8d0', '#ffe070', '#f0a830'];

// Arms and palms are capsules in cells: [ax, ay, bx, by, ra, rb, kind], painted in this order.
const ADAM = [
  [-8, 21.5, 10.5, 18.4, 3.4, 2.6, 'skin'],
  [10, 18.2, 16.8, 17.6, 2.4, 2.1, 'skin'],
];
const GOD = [
  [74, 4, 56, 10, 6, 5, 'robe'],
  [56, 10.5, 47, 13.2, 2.8, 2.4, 'skin'],
  [62, 6, 54, 10, 6, 5.6, 'robe'],
  [47, 13.4, 43, 14.4, 2.4, 2.2, 'skin'],
];
// Fingers are thin: a curve from the knuckle to the tip, [base, bend, tip], drawn as its two
// contours, so a finger is a single row of cells. The two forefingers reach out to each other:
// Adam's droops a little at the tip, God's is straight.
const ADAM_FINGERS = [
  { pts: [[16.6, 15.6], [19.4, 14.2], [21.8, 14.9]], w: 0.8 }, // thumb
  { pts: [[18.2, 16.4], [24, 16], [29.6, 17]], w: 0.8 }, // forefinger
  { pts: [[18.6, 17.7], [22, 18], [24.5, 19.2]], w: 0.75 }, // the others fan out under it, relaxed
  { pts: [[18.2, 18.9], [21, 19.3], [23, 20.4]], w: 0.75 },
  { pts: [[17.4, 19.9], [19.5, 20.3], [21, 21.3]], w: 0.7 },
];
const GOD_FINGERS = [
  { pts: [[44.6, 12.2], [41.8, 11.2], [39.8, 11.9]], w: 0.8 }, // thumb
  { pts: [[42.6, 13.6], [38, 13.5], [33.4, 13.9]], w: 0.8 }, // forefinger
  { pts: [[42.8, 15], [39.6, 15.3], [37.6, 16.3]], w: 0.75 }, // the others bent a little
  { pts: [[43.2, 16.2], [41, 16.6], [39.4, 17.5]], w: 0.75 },
  { pts: [[43.8, 17.3], [42.2, 17.7], [41, 18.5]], w: 0.7 },
];

/** Signed distance from (x, y) to the edge of a capsule (negative inside), and its radius there. */
function capsule(x, y, [ax, ay, bx, by, ra, rb]) {
  const dx = bx - ax;
  const dy = by - ay;
  const h = Math.max(0, Math.min(1, ((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy)));
  const r = ra + (rb - ra) * h;
  return [Math.hypot(ax + dx * h - x, ay + dy * h - y) - r, r, ay + dy * h];
}

/** The outline of a capsule: its two sides and the round of its far end, as close points. */
function outline([ax, ay, bx, by, ra, rb]) {
  const len = Math.hypot(bx - ax, by - ay);
  const ux = (bx - ax) / len;
  const uy = (by - ay) / len;
  const n = Math.ceil(len * 10);
  const side = (s) => Array.from({ length: n + 1 }, (_, i) => {
    const h = i / n;
    const r = ra + (rb - ra) * h;
    return [ax + (bx - ax) * h - uy * r * s, ay + (by - ay) * h + ux * r * s];
  });
  // The round end goes from one side to the other through the tip.
  const a0 = Math.atan2(ux, -uy);
  const arc = Array.from({ length: 61 }, (_, i) => {
    const a = a0 - (Math.PI * i) / 60;
    return [bx + rb * Math.cos(a), by + rb * Math.sin(a)];
  });
  return [side(1), arc, side(-1).reverse()];
}

/** A uniform pseudo-random number in [0, 1) for a cell and a key. */
function hash(x, y, k) {
  let h = Math.imul(x + 11, 374761393) ^ Math.imul(y + 7, 668265263) ^ Math.imul(k + 3, 1274126177);
  h = Math.imul(h ^ (h >>> 13), 1103515245);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
}

/** Paints the capsules of a hand moved by (dx, dy): each fills its inside, then draws its edge. */
function hand(cv, shapes, dx, dy) {
  for (const s of shapes) {
    const c = [s[0] + dx, s[1] + dy, s[2] + dx, s[3] + dy, s[4], s[5]];
    const kind = s[6];
    for (let y = 0; y < ROWS; y++) {
      for (let x = 0; x < COLS; x++) {
        const [d, r, axisY] = capsule(x + 0.5, y + 0.5, c);
        if (d > -0.15) continue;
        // Light from above: sparse on top, thicker in the shade underneath.
        const below = (y + 0.5 - axisY) / r;
        const n = hash(x - Math.round(dx), y - Math.round(dy), kind === 'robe' ? 9 : 5);
        let ch = ' ';
        let ink = FILL[kind][0];
        if (below > 0.35) {
          ch = n < 0.3 ? ':' : n < 0.5 ? '.' : n < 0.65 ? ';' : n < 0.75 ? '¸' : ' ';
          ink = FILL[kind][2];
        } else if (below < -0.4) {
          ch = n < 0.2 ? "'" : n < 0.32 ? '`' : n < 0.4 ? '¨' : n < 0.45 ? '°' : ' ';
          ink = FILL[kind][1];
        } else {
          ch = n < 0.15 ? '.' : n < 0.25 ? ',' : n < 0.3 ? '"' : ' ';
        }
        if (kind === 'robe' && n > 0.8) ch = n > 0.95 ? '{' : n > 0.9 ? '(' : n > 0.85 ? ')' : '}';
        cv.set(x, y, ch, ch === ' ' ? null : ink, GROUND[kind][below < -0.4 ? 1 : below > 0.35 ? 2 : 0]);
      }
    }
    for (const run of outline(c)) for (const { x, y, ch } of trace(run)) if (cv.inside(x, y)) cv.set(x, y, ch, LINE[kind]);
  }
}

/** The point at u in [0, 1] of the curve through [base, bend, tip]. */
function bezier([a, b, c], u) {
  const v = 1 - u;
  return [v * v * a[0] + 2 * v * u * b[0] + u * u * c[0], v * v * a[1] + 2 * v * u * b[1] + u * u * c[1]];
}

/**
 * Draws a finger moved by (dx, dy): its two contours, half its width on each side of the curve,
 * traced in ¯ - _; a cell where both pass gets an = (the finger seen as a single stroke). Where
 * the finger slants, its two contours would make a double slash: one is enough. The finger is
 * line art, open on the ground under it (the palm, or the dark), the tip a round ( or ).
 */
function finger(cv, { pts, w }, dx, dy) {
  const moved = pts.map(([x, y]) => [x + dx, y + dy]);
  const N = 80;
  const axis = Array.from({ length: N + 1 }, (_, i) => bezier(moved, i / N));
  const side = (sgn) => axis.map(([x, y], i) => {
    const [ax, ay] = axis[Math.max(0, i - 1)];
    const [bx, by] = axis[Math.min(N, i + 1)];
    const len = Math.hypot(bx - ax, by - ay) || 1;
    return [x - ((by - ay) / len) * (w / 2) * sgn, y + ((bx - ax) / len) * (w / 2) * sgn];
  });
  const cells = new Map();
  const flat = (c) => '¯-_'.includes(c);
  for (const [n, run] of [side(1), side(-1)].entries()) {
    for (const traced of trace(run)) {
      const { x, y, i } = traced;
      let { ch } = traced;
      // Where the curve turns, trace puts a dot or a tick, too faint for a finger: a slash.
      if (ch === "'" || ch === '.') {
        const [ax, ay] = run[Math.max(0, i - 2)];
        const [bx, by] = run[Math.min(run.length - 1, i + 2)];
        ch = (by - ay) / (bx - ax || 1e-9) > 0 ? '\\' : '/';
      }
      if (n === 1 && !flat(ch)) continue;
      const key = `${x},${y}`;
      const prev = cells.get(key);
      cells.set(key, { x, y, ch: prev && prev.ch !== ch && flat(prev.ch) && flat(ch) ? '=' : prev ? prev.ch : ch });
    }
  }
  for (const { x, y, ch } of cells.values()) if (cv.inside(x, y)) cv.set(x, y, ch, LINE.skin, null);
  const [tx, ty] = axis[N];
  const [px] = axis[N - 8];
  if (cv.inside(Math.floor(tx), Math.floor(ty))) cv.set(Math.floor(tx), Math.floor(ty), tx > px ? ')' : '(', LINE.skin, null);
}

export function draw(font) {
  const back = new Canvas(COLS, ROWS, BG);
  // Behind God, a rose cloud; under Adam, the slope of the earth.
  for (let y = 0; y < ROWS; y++) {
    for (let x = 0; x < COLS; x++) {
      const n = hash(x, y, 1);
      if (y > 27 - x * 0.2 && x < 34 && n < 0.35) back.set(x, y, n < 0.12 ? '"' : n < 0.24 ? ',' : '.', n < 0.2 ? '#3e5a34' : '#2c4026');
      else if (((x - 56) / 12) ** 2 + ((y - 24) / 8) ** 2 < 1 && n < 0.3) back.set(x, y, n < 0.1 ? '~' : n < 0.2 ? '-' : '.', '#5a3040');
      else if (n < 0.02) back.set(x, y, '.', '#3a3428');
    }
  }
  const frames = loop(FRAMES, (f) => {
    const t = f / FRAMES;
    const cv = back.clone();
    // Closeness: 0 apart, 1 nearly touching, held a moment at each end.
    const c0 = 0.5 - 0.5 * Math.cos(TAU * t);
    const close = c0 * c0 * (3 - 2 * c0);
    const reach = 4.5 * (1 - close);
    hand(cv, ADAM, -reach, reach * 0.25);
    for (const k of ADAM_FINGERS) finger(cv, k, -reach, reach * 0.25);
    hand(cv, GOD, reach, -reach * 0.15);
    for (const k of GOD_FINGERS) finger(cv, k, reach, -reach * 0.15);
    // The spark between the fingertips, when they are nearly touching.
    if (close > 0.93) {
      const gx = 31;
      const gy = 15;
      const k = f % 2;
      cv.set(gx, gy, '*', SPARK[0]);
      cv.set(gx - 1, gy, k ? '-' : '~', SPARK[1]);
      cv.set(gx + 1, gy, k ? '-' : '~', SPARK[1]);
      cv.set(gx, gy - 1, k ? '|' : "'", SPARK[1]);
      cv.set(gx, gy + 1, k ? '|' : ',', SPARK[1]);
      cv.set(gx - 1, gy - 1, k ? '\\' : '.', SPARK[2]);
      cv.set(gx + 1, gy + 1, k ? '\\' : "'", SPARK[2]);
      cv.set(gx + 1, gy - 1, k ? '/' : '.', SPARK[2]);
      cv.set(gx - 1, gy + 1, k ? '/' : "'", SPARK[2]);
    }
    return { ms: 110, cels: [cv] };
  });
  return { cols: COLS, rows: ROWS, font, layers: [{ name: 'Creation' }], frames };
}
