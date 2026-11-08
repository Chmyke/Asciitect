// An endless staircase in the manner of the Penrose stairs (an original drawing, not a copy of
// Escher): a square ring of steps seen from above that climbs on all four sides and still comes
// back to where it started. Little figures walk up it forever.
//
// How it closes: one step along a side moves 6 cells across and 3 rows down or up (the slant of
// the drawing) and always rises 1 row. Four steps on each of the two long sides, two on each of
// the two short ones: 4 x (6, 2) + 4 x (-6, 2) + 2 x (-6, -4) + 2 x (6, -4) = (0, 0).
import { Canvas } from '../project-text.mjs';
import { BG, clamp, loop, mix } from '../glyph-kit.mjs';

export const meta = {
  title: 'Endless Stairs',
  category: 'painting',
  rights: 'free',
  note: 'Quatre petits personnages montent un escalier impossible qui revient à son départ, en boucle parfaite.',
};

const COLS = 64;
const ROWS = 36;
const FRAMES = 72;
const SUB = 4;
const ORIGIN = [28, 7];
const DROP = 2;
const RISE = 1;

/**
 * How much of cell (cx, cy) a shape covers, from SUB x SUB samples, and the glyph that draws
 * its edge there: the side the shape lies on gives the stroke.
 */
function cover(inside, cx, cy) {
  let n = 0;
  let sx = 0;
  let sy = 0;
  for (let j = 0; j < SUB; j++) {
    for (let i = 0; i < SUB; i++) {
      const x = (i + 0.5) / SUB;
      const y = (j + 0.5) / SUB;
      if (inside(cx + x, cy + y)) {
        n++;
        sx += x - 0.5;
        sy += y - 0.5;
      }
    }
  }
  const cov = n / (SUB * SUB);
  if (n === 0 || n === SUB * SUB) return { cov, ch: null };
  const a = Math.atan2(sy, sx) / (Math.PI / 4);
  const sector = ((Math.round(a) % 8) + 8) % 8;
  const level = (lo, mid, hi) => (cov < 0.35 ? lo : cov < 0.65 ? mid : hi);
  return { cov, ch: ['[', '/', level('_', '-', '¯'), '\\', ']', '/', level('¯', '-', '_'), '\\'][sector] };
}

/** Whether (x, y) lies in the convex polygon `poly` (points in order). */
function inPoly(poly, x, y) {
  let sign = 0;
  for (let i = 0; i < poly.length; i++) {
    const [ax, ay] = poly[i];
    const [bx, by] = poly[(i + 1) % poly.length];
    const c = (bx - ax) * (y - ay) - (by - ay) * (x - ax);
    if (c !== 0) {
      if (sign && Math.sign(c) !== sign) return false;
      sign = Math.sign(c);
    }
  }
  return true;
}

// The four sides: how many steps, the slant of a step, the width of the stair toward the inside
// of the ring, and the world direction (for depth).
const SIDES = [
  { n: 4, d: [6, 3], w: [-4, 2], world: [1, 0] },
  { n: 4, d: [-6, 3], w: [-4, -2], world: [0, 1] },
  { n: 2, d: [-6, -3], w: [4, -2], world: [-1, 0] },
  { n: 2, d: [6, -3], w: [4, 2], world: [0, -1] },
];

/** Every step: its tread (a parallelogram), its depth for the painter, where a walker stands. */
function steps() {
  const list = [];
  let p = [...ORIGIN];
  let world = [0, 0];
  for (const side of SIDES) {
    for (let i = 0; i < side.n; i++) {
      const q = [p[0], p[1] - RISE];
      const tread = [q, [q[0] + side.d[0], q[1] + side.d[1]], [q[0] + side.d[0] + side.w[0], q[1] + side.d[1] + side.w[1]], [q[0] + side.w[0], q[1] + side.w[1]]];
      const stand = [q[0] + side.d[0] / 2 + side.w[0] / 2, q[1] + side.d[1] / 2 + side.w[1] / 2];
      list.push({ tread, stand, depth: world[0] + world[1] + 0.5 * (side.world[0] + side.world[1]), side: SIDES.indexOf(side) });
      p = [q[0] + side.d[0], q[1] + side.d[1]];
      world = [world[0] + side.world[0], world[1] + side.world[1]];
    }
  }
  return list;
}

const C = {
  top: '#e7dcc4', top2: '#c9bb9c', left: '#8a7c66', right: '#5d5244', line: '#2b241c', sky: '#121820',
  walker: ['#e0584a', '#58a6e0', '#e8c048', '#7cc46a'],
};

export function draw(font) {
  const all = steps();
  const order = all.map((s, k) => ({ ...s, k })).sort((a, b) => a.depth - b.depth);
  const N = all.length;
  const WALKERS = 4;
  const frames = loop(FRAMES, (f) => {
    const t = (f % FRAMES) / FRAMES;
    const cv = new Canvas(COLS, ROWS, BG);
    // Faint stars of the void the stairs float in.
    for (let i = 0; i < 40; i++) cv.set((i * 37) % COLS, (i * 23) % ROWS, ".+`*'°"[i % 6], '#2a3340');
    // Where the walkers are: evenly spaced on the ring, each going once round it per loop; a
    // walker spends a few frames on a step, then hops to the next.
    const spacing = N / WALKERS;
    const walkers = Array.from({ length: WALKERS }, (_, i) => {
      const s = (i * spacing + t * N) % N;
      const k = Math.floor(s);
      const frac = s - k;
      return { k, frac, color: C.walker[i] };
    });
    for (const st of order) {
      // The block under the tread: its two faces toward us, dropped down to the base.
      const [a, b, c, d] = st.tread;
      const faces = [];
      const pts = [a, b, c, d];
      for (let i = 0; i < 4; i++) {
        const p0 = pts[i];
        const p1 = pts[(i + 1) % 4];
        // An edge faces us when the inside of the tread lies above it (smaller y on screen).
        const my = (p0[1] + p1[1]) / 2;
        const cy = (a[1] + c[1]) / 2;
        if (my > cy + 0.01) faces.push({ poly: [p0, p1, [p1[0], p1[1] + DROP], [p0[0], p0[1] + DROP]], right: (p1[0] - p0[0]) * (p1[1] - p0[1]) < 0 });
      }
      const paintPoly = (poly, bg, fg, glyph) => {
        const xs = poly.map((p) => p[0]);
        const ys = poly.map((p) => p[1]);
        for (let y = Math.floor(Math.min(...ys)); y <= Math.ceil(Math.max(...ys)); y++) {
          for (let x = Math.floor(Math.min(...xs)); x <= Math.ceil(Math.max(...xs)); x++) {
            const { cov, ch } = cover((px, py) => inPoly(poly, px, py), x, y);
            if (!cov) continue;
            if (ch) cv.set(x, y, ch, C.line, cov > 0.5 ? bg : null);
            else cv.set(x, y, glyph(x, y), fg, bg);
          }
        }
      };
      for (const face of faces) {
        const right = face.right;
        paintPoly(face.poly, right ? C.right : C.left, mix(right ? C.right : C.left, C.line, 0.4), (x, y) => (right ? (y % 2 ? ':' : (x % 3 ? '|' : '!')) : y % 2 ? '=' : (x % 4 ? '_' : '|')));
      }
      paintPoly(st.tread, st.k % 2 ? C.top : C.top2, '#b3a585', (x, y) => ((x * 3 + y) % 7 ? ' ' : (x % 2 ? ',' : '.')));
      // The walkers on this step: a head and a body, legs that alternate, a little hop.
      for (const w of walkers) {
        if (w.k !== st.k) continue;
        const next = all[(st.k + 1) % N];
        const x = Math.round(st.stand[0] + (next.stand[0] - st.stand[0]) * clamp((w.frac - 0.6) / 0.4, 0, 1));
        const y = Math.round(st.stand[1] + (next.stand[1] - st.stand[1]) * clamp((w.frac - 0.6) / 0.4, 0, 1)) - (w.frac > 0.6 && w.frac < 0.9 ? 1 : 0);
        const stride = Math.floor(w.frac * 6) % 2;
        cv.set(x, y - 3, 'o', w.color);
        cv.set(x, y - 2, stride ? 'Y' : 'T', w.color);
        cv.set(x, y - 1, stride ? 'A' : '|', w.color);
      }
    }
    return { ms: 100, cels: [cv] };
  });
  return { cols: COLS, rows: ROWS, font, layers: [{ name: 'Stairs' }], frames };
}
