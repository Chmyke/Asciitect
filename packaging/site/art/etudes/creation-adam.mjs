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

// Capsules in cells: [ax, ay, bx, by, ra, rb, kind], painted in this order.
const ADAM = [
  [-8, 21.5, 11, 18.2, 4.4, 3.6, 'skin'],
  [10, 18, 18.5, 17.6, 3.5, 3, 'skin'],
  [19, 21.2, 22.2, 23.4, 0.9, 0.8, 'skin'],
  [19.8, 19.8, 24, 22.2, 1, 0.9, 'skin'],
  [20.2, 18.2, 25.6, 20.4, 1.05, 0.95, 'skin'],
  [20.2, 16.4, 28.6, 17.4, 1.1, 0.95, 'skin'],
  [15.5, 15, 20.8, 14.6, 1.05, 0.9, 'skin'],
];
const GOD = [
  [74, 4, 56, 10, 6, 5, 'robe'],
  [56, 10.5, 46.5, 13.2, 3.4, 3, 'skin'],
  [62, 6, 54, 10, 6, 5.6, 'robe'],
  [46.5, 13.4, 42, 14, 3.3, 3, 'skin'],
  [43.6, 19.2, 40.4, 20.2, 0.85, 0.8, 'skin'],
  [43, 17.6, 38.8, 18.6, 0.95, 0.9, 'skin'],
  [42.4, 15.8, 37.4, 16.6, 1.05, 0.95, 'skin'],
  [42, 13.6, 35, 13.9, 1.1, 0.95, 'skin'],
  [44.5, 11.4, 39.6, 11.2, 1, 0.9, 'skin'],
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
    hand(cv, GOD, reach, -reach * 0.15);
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
