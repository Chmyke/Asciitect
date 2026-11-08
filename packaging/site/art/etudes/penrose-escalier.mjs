// An endless staircase in the manner of the Penrose stairs (an original drawing, not a copy of
// Escher): a square ring of big stone steps, seen in isometric view, that climbs on all four
// sides and still comes back to where it started. Four little figures walk up it forever.
//
// How it closes: the ring is really a helix. In this isometric view a move of (1, 1, 2) in the
// world (one unit along X, one along Y, two rows up) projects to nothing on the screen, so a
// ring that climbs 24 rows while drifting 12 units along X and Y lands exactly where it began.
// The steps are drawn by casting a ray through each sample of each cell into that helix of
// boxes; where the end of the helix meets its start, the start is lifted by one turn so that
// it hides and is hidden as its neighbours expect.
import { Canvas } from '../project-text.mjs';
import { BG, clamp, loop, mix } from '../glyph-kit.mjs';

export const meta = {
  title: 'Endless Stairs',
  category: 'painting',
  rights: 'free',
  note: "Quatre petits personnages montent sans fin un grand escalier carré qui revient toujours à son point de départ, en boucle parfaite.",
};

const COLS = 64;
const ROWS = 36;
const SUB = 4;
// A straight step is RUN units long, the stair is WIDE units across, each step rises RISE rows;
// LONG steps on each of the two long sides, SHORT on each of the short ones, a landing at each
// corner. The helix drifts (LONG - SHORT) * RUN units per turn and climbs twice that.
const RUN = 4;
const WIDE = 3;
const RISE = 2;
const LONG = 3;
const SHORT = 1;
const DRIFT = (LONG - SHORT) * RUN;
const DEPTH = 6; // How far the walls hang below each tread, in rows, fading out.
// The screen origin: half a cell across and a quarter down, so that vertical edges run through
// the middle of a column and slanted ones cross each column at a quarter or three quarters.
const OX = 24.5;
const OY = 4.25;
const STEPS_PER_TILE = 8;

const C = {
  edge: '#f4ead2',
  crease: '#8c7e62',
  landing: '#cfc09c',
  top: ['#eadfc2', '#b09f7c'],
  lit: '#9a8a6c',
  shade: '#6a5c48',
  fade: '#3c342a',
  star: '#283240',
  walkers: ['#ef6a55', '#5eb4ef', '#f1cc4f', '#86d06e'],
};

/** The tiles of the helix, in walking order: boxes [X0, X1] x [Y0, Y1], tread at Z (rows). */
function tiles() {
  const list = [];
  let z = 0;
  const add = (x0, y0, w, h, rise) => {
    z += rise;
    list.push({ x0, x1: x0 + w, y0, y1: y0 + h, z });
  };
  const far = WIDE + LONG * RUN;
  add(0, 0, WIDE, WIDE, 0);
  for (let i = 0; i < LONG; i++) add(WIDE + i * RUN, 0, RUN, WIDE, RISE);
  add(far, 0, WIDE, WIDE, 0);
  for (let i = 0; i < LONG; i++) add(far, WIDE + i * RUN, WIDE, RUN, RISE);
  add(far, far, WIDE, WIDE, 0);
  for (let i = 0; i < SHORT; i++) add(far - (i + 1) * RUN, far, RUN, WIDE, RISE);
  const back = far - SHORT * RUN - WIDE;
  add(back, far, WIDE, WIDE, 0);
  for (let i = 0; i < SHORT; i++) add(back, far - (i + 1) * RUN, WIDE, RUN, RISE);
  return list;
}

const TILES = tiles();
const N = TILES.length;
// The tile after the last is the first, one turn higher.
const lifted = (t) => ({ x0: t.x0 + DRIFT, x1: t.x1 + DRIFT, y0: t.y0 + DRIFT, y1: t.y1 + DRIFT, z: t.z + 2 * DRIFT });
if (TILES[N - 1].z !== 2 * DRIFT) throw new Error('the helix does not close');

/** Screen position (cells) of a world point. */
const project = (x, y, z) => [2 * (x - y) + OX, x + y - z + OY];

/**
 * What the eye sees through screen point (sx, sy): the nearest face of the nearest box, as
 * { k, face, depth, below }, or null. `below` is how far under its tread a wall point lies.
 */
function see(sx, sy) {
  const a = (sx - OX) / 2;
  const b = sy - OY;
  const px = (a + b) / 2;
  const py = (b - a) / 2;
  const hits = [];
  TILES.forEach((t, k) => {
    // The ray is (px + l, py + l, 2 l); the viewer is toward large l.
    const outs = [t.x1 - px, t.y1 - py, t.z / 2];
    const ins = [t.x0 - px, t.y0 - py, (t.z - DEPTH) / 2];
    const lout = Math.min(...outs);
    const lin = Math.max(...ins);
    if (lin >= lout) return;
    const face = outs.indexOf(lout);
    hits.push({ k, face, depth: lout, below: t.z - 2 * lout });
  });
  if (!hits.length) return null;
  // Where the start of the helix meets its end, the start stands for the tile after the end.
  if (hits.some((h) => h.k >= N - 3) && hits.some((h) => h.k <= 2)) for (const h of hits) if (h.k <= 2) h.depth += DRIFT;
  return hits.reduce((m, h) => (h.depth > m.depth ? h : m));
}

const OUTER = WIDE + LONG * RUN + WIDE;
/** How far down a face shows before it fades into the dark: the outer walls deep, the walls
 * of the well in the middle and the risers only a little, so the well reads as a hole. */
function reach(h) {
  const t = TILES[h.k];
  return (h.face === 0 && t.x1 === OUTER) || (h.face === 1 && t.y1 === OUTER) ? DEPTH : 3;
}

/** A name for the flat surface a hit lies on: treads at one height and walls in one plane merge. */
function surface(h) {
  if (!h || (h.face !== 2 && h.below > reach(h) - 1.5)) return 'void';
  const t = TILES[h.k];
  // Heights and planes are taken modulo one turn of the helix, so the start meets the end.
  return h.face === 2 ? `top${t.z % (2 * DRIFT)}` : h.face === 0 ? `x${t.x1 % DRIFT}` : `y${t.y1 % DRIFT}`;
}

/** The height of tile `k` seen from tile `ref`: across the seam, the start is a turn higher. */
const heightNear = (k, ref) => TILES[k].z + (Math.abs(k - ref) > N / 2 && k < ref ? 2 * DRIFT : 0);

/**
 * The edge across a cell, from the samples of its two main surfaces, as { ch, strong }, or
 * null. Only the edges of the treads are drawn: the walls read by their shading alone. The
 * edges the eye needs most (the outline, the nose of each step, a tread standing out against
 * what lies behind it) are strong; the fold where a tread meets the step rising from it is
 * faint.
 */
function edgeOf(samples) {
  const count = new Map();
  for (const s of samples) count.set(s.id, (count.get(s.id) || 0) + 1);
  const ids = [...count.entries()].sort((p, q) => q[1] - p[1]);
  if (ids.length < 2 || ids[1][1] < 2) return null;
  const [ida, idb] = [ids[0][0], ids[1][0]];
  if (!ida.startsWith('top') && !idb.startsWith('top')) return null;
  const hitOf = (id) => samples.find((s) => s.id === id).hit;
  let strong = true;
  if (ida !== 'void' && idb !== 'void') {
    const [top, wall] = ida.startsWith('top') ? [hitOf(ida), hitOf(idb)] : [hitOf(idb), hitOf(ida)];
    if (wall.face !== 2 && wall.k !== top.k && heightNear(wall.k, top.k) > TILES[top.k].z) strong = false;
  }
  // The centroid of each side: the edge runs across the line joining them.
  const mid = (id) => {
    const pts = samples.filter((s) => s.id === id);
    return [pts.reduce((v, s) => v + s.x, 0) / pts.length, pts.reduce((v, s) => v + s.y, 0) / pts.length];
  };
  const [ax, ay] = mid(ida);
  const [bx, by] = mid(idb);
  const nx = bx - ax;
  const ny = by - ay;
  // Normals: vertical edge (1, 0); edge running down to the right (-1, 2); down to the left (1, 2).
  const score = [Math.abs(nx), Math.abs(-nx + 2 * ny) / Math.sqrt(5), Math.abs(nx + 2 * ny) / Math.sqrt(5)];
  const kind = score.indexOf(Math.max(...score));
  if (kind === 0) return { ch: '|', strong };
  // How much of the cell lies above the edge is where the edge crosses the middle column.
  const upper = ay < by ? ida : idb;
  const f = samples.filter((s) => s.id === upper).length / samples.length;
  if (f < 0.15) return { ch: '¯', strong };
  if (kind === 1) return { ch: f < 0.5 ? '\\' : '_', strong };
  return { ch: f < 0.5 ? '/' : '_', strong };
}

const grain = (x, y) => {
  let h = Math.imul(x + 11, 73856093) ^ Math.imul(y + 7, 19349663);
  h = Math.imul(h ^ (h >>> 13), 1274126177);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
};

/** The texture of a face: lit treads, a lit left wall and a shaded right one, fading below. */
function texture(h, x, y) {
  if (h.face === 2) {
    // The treads: worn stone, a fine sprinkle of grain, every other step a shade apart.
    const g = grain(x, y);
    const t = TILES[h.k];
    if (t.x1 - t.x0 === WIDE && t.y1 - t.y0 === WIDE) {
      // The landings at the corners: square paving.
      return [(x + 2 * y) % 4 === 0 && y % 2 === 0 ? '+' : g < 0.8 ? '·' : ',', C.landing];
    }
    const even = h.k % 2 === 0;
    const ch = even ? (g < 0.88 ? '=' : ':') : g < 0.88 ? '-' : '~';
    return [ch, C.top[h.k % 2]];
  }
  const fade = clamp((h.below - 0.5) / (reach(h) - 0.5), 0, 1);
  if (h.face === 1) {
    // The wall facing left and down, in the light: courses of stone, joints staggered.
    const course = Math.floor(y / 2);
    const joint = (x + course * 3) % 6 === 0;
    const g = grain(x, y);
    const ch = fade > 0.7 ? (g < 0.3 ? '.' : g < 0.4 ? "'" : ' ') : y % 2 === 0 ? (joint ? '+' : '-') : joint ? '¦' : g < 0.12 ? '`' : ':';
    return [ch, mix(C.lit, C.fade, fade)];
  }
  // The wall facing right, in the shade: a slanting hatch.
  const deep = fade < 0.35;
  const ch = fade > 0.7 ? (grain(x, y) < 0.25 ? ',' : ' ') : (x + y) % 3 === 0 ? '/' : (x + y) % 3 === 1 ? ';' : deep ? '%' : grain(x, y) < 0.35 ? 'x' : ' ';
  return [ch, mix(C.shade, C.fade, fade * 0.8)];
}

/** The stairs, without the walkers: one still picture shared by every frame. */
function stairs() {
  const cv = new Canvas(COLS, ROWS, BG);
  for (let i = 0; i < 70; i++) {
    const x = (i * 29 + 7) % COLS;
    const y = (i * 17 + 3) % ROWS;
    cv.set(x, y, ".'`,°+*·"[i % 8], C.star);
  }
  for (let y = 0; y < ROWS; y++) {
    for (let x = 0; x < COLS; x++) {
      const samples = [];
      for (let j = 0; j < SUB; j++) {
        for (let i = 0; i < SUB; i++) {
          const sx = x + (i + 0.5) / SUB;
          const sy = y + (j + 0.5) / SUB;
          const hit = see(sx, sy);
          samples.push({ x: sx, y: sy, id: surface(hit), hit });
        }
      }
      const center = see(x + 0.5, y + 0.5);
      const edge = edgeOf(samples);
      if (edge) {
        cv.set(x, y, edge.ch, edge.strong ? C.edge : C.crease);
        continue;
      }
      if (!center) continue;
      cv.set(x, y, ' ');
      if (surface(center) === 'void') {
        if (center.below < reach(center) + 1 && grain(x, y) < 0.18) cv.set(x, y, '.', C.fade);
        continue;
      }
      const [ch, color] = texture(center, x, y);
      if (ch !== ' ') cv.set(x, y, ch, color);
    }
  }
  return cv;
}

// The middle of each tile and its tread height, the first one again (a turn higher) at the end.
const PATH = [...TILES, lifted(TILES[0])].map((t) => ({ x: (t.x0 + t.x1) / 2, y: (t.y0 + t.y1) / 2, z: t.z }));
const smooth = (e0, e1, v) => {
  const u = clamp((v - e0) / (e1 - e0), 0, 1);
  return u * u * (3 - 2 * u);
};

// A walker, three cells wide, four high; two strides, facing left or right.
const FIGURE = {
  right: [[' o ', '/H\\', ' H ', '/ >'], [' o ', '/H\\', ' H ', ' |>']],
  left: [[' o ', '/H\\', ' H ', '< \\'], [' o ', '/H\\', ' H ', '<| ']],
};

function drawWalker(cv, u, color) {
  const k = Math.floor(u);
  const f = u - k;
  const a = PATH[k];
  const b = PATH[k + 1];
  const x = a.x + (b.x - a.x) * f;
  const y = a.y + (b.y - a.y) * f;
  const z = a.z + (b.z - a.z) * smooth(0.4, 0.6, f) + (b.z > a.z ? 1.2 * Math.sin(Math.PI * smooth(0.3, 0.7, f)) : 0);
  const [sx, sy] = project(x, y, z);
  const goingRight = 2 * ((b.x - a.x) - (b.y - a.y)) >= 0;
  const sprite = FIGURE[goingRight ? 'right' : 'left'][Math.floor(f * 4) % 2];
  const left = Math.floor(sx) - 1;
  const top = Math.floor(sy) - 4;
  sprite.forEach((line, row) => {
    [...line].forEach((ch, col) => {
      if (ch !== ' ') cv.set(left + col, top + row, ch, row === 0 ? mix(color, '#ffffff', 0.35) : color);
    });
  });
}

export function draw(font) {
  const still = stairs();
  const frames = N * STEPS_PER_TILE;
  const WALKERS = 4;
  const all = loop(frames, (f) => {
    const cv = still.clone();
    const t = (f % frames) / frames;
    // Walkers far up the screen first, so the nearer ones stand in front.
    const list = Array.from({ length: WALKERS }, (_, i) => ({ u: (t * N + (i * N) / WALKERS) % N, color: C.walkers[i] }));
    const height = (w) => {
      const k = Math.floor(w.u);
      return PATH[k].x + PATH[k].y;
    };
    for (const w of list.sort((p, q) => height(p) - height(q))) drawWalker(cv, w.u, w.color);
    return { ms: 80, cels: [cv] };
  });
  return { cols: COLS, rows: ROWS, font, layers: [{ name: 'Stairs' }], frames: all };
}
