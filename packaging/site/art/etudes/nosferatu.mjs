// Nosferatu (Murnau, 1922), drawn from memory in the spirit of the film: the shadow of Count
// Orlok climbs the stairs on a lit wall, his clawed hand reaching ahead of him. The wall is a
// regular plaster of light characters lit by a lamp; the shadow is a hole in that light, its
// outline drawn by the glyphs that follow it. In front of the wall run the real banister and
// its balusters; above them, their own shadow, in the expressionist manner.
//
// The camera climbs with him: the stairs, the wall and the shadow of the banister slide down
// to the left by four steps per loop (a whole number of periods of each), while he stays in
// the middle of the frame, bobbing at each step, his fingers curling and opening once.
import { Canvas } from '../project-text.mjs';
import { BG, TAU, clamp, loop, mix, rule } from '../glyph-kit.mjs';
import { inside, nearest, spline } from '../glyph-paint.mjs';

export const meta = {
  title: 'Nosferatu',
  category: 'character',
  rights: 'free',
  note: "L'ombre d'Orlok, crâne chauve, oreille pointue, nez crochu, dos voûté et main griffue tendue, monte l'escalier le long du mur éclairé.",
};

const COLS = 64;
const ROWS = 36;
const FRAMES = 64;
const SUB = 4;
// One step of the stairs: STEP columns across, one row up. The loop climbs STEPS of them.
const STEP = 4;
const STEPS = 4;
const C = {
  hot: '#fff0c8', lit: '#e8c27c', warm: '#a8803f', dim: '#5c4122', dark: '#2a1d10',
  rail: '#5a3c22', railTop: '#8a6038', stair: '#3a2816', stairEdge: '#6e4c2c',
};

// --- The shadow of Orlok, in cells, hip at (0, 0), facing right, y down -----------------------

// The head in profile, one outline from the nape: the pointed ear sticking up behind the bald
// crown, the brow, the long hooked nose, thin lips, a weak chin.
const HEAD = [
  [2.2, -15.4], [1.2, -17.0], [0.9, -18.6], [0.4, -19.6], [-3.4, -23.4], [1.4, -21.6], [2.4, -23.2], [3.8, -24.3], [5.2, -24.1],
  [6.2, -23.3], [6.8, -21.8], [7.0, -20.6], [7.3, -20.0], [6.3, -19.6], [7.4, -19.0], [10.5, -18.2], [12.4, -17.0], [11.6, -15.8],
  [9.0, -16.2], [7.3, -15.8], [7.9, -15.1], [7.0, -14.6], [7.4, -13.9], [6.2, -13.2], [4.8, -13.8], [3.8, -14.6],
];

/** The thin neck, the hunched back and the long coat; `sway` swings the hem. */
function outline(sway) {
  return [
    [3.9, -14.4], [3.6, -12.6], [4.8, -10.2], [4.6, -6.0], [4.2, -1.0], [5.0 + sway, 4.0], [5.8 + 1.5 * sway, 8.0], [-4.4 + sway, 8.0],
    [-5.2, 3.0], [-6.4, -3.0], [-7.4, -7.0], [-6.8, -10.5], [-5.0, -12.8], [-2.6, -13.4], [-0.4, -13.4], [1.2, -14.6], [2.2, -15.6],
  ];
}

/** The arm and the hand: `curl` closes the fingers into claws (0 open, 1 curled). */
function limbs(curl, reach) {
  const wrist = [18.5 + reach, -16.8 - 0.4 * reach];
  const arm = spline([[2.0, -10.8], [9.6, -9.4], wrist], 8);
  const knuckles = [wrist[0] + 2.2, wrist[1] - 1.8];
  // Each finger: a direction from the knuckles, a length, and how much its tip bends down.
  const finger = (ang, len, bend, from) => {
    const pts = [from];
    const n = 12;
    for (let i = 1; i <= n; i++) {
      const s = i / n;
      const a = ang + (bend + 0.6 * curl) * s * s;
      const [px, py] = pts[i - 1];
      pts.push([px + Math.cos(a) * (len / n), py + Math.sin(a) * (len / n)]);
    }
    return pts;
  };
  const fingers = [
    finger(-1.15, 7.5, 0.45, [knuckles[0] - 0.4, knuckles[1] - 0.6]),
    finger(-0.7, 9.0, 0.5, [knuckles[0], knuckles[1]]),
    finger(-0.25, 8.6, 0.55, [knuckles[0] + 0.1, knuckles[1] + 0.7]),
    finger(0.2, 7.0, 0.55, [knuckles[0] - 0.2, knuckles[1] + 1.3]),
    finger(-1.9, 5.0, 0.35, [wrist[0] + 0.2, wrist[1] - 1.0]),
  ];
  return { arm, wrist, knuckles, fingers };
}

const lengthOf = (pts) => pts.slice(1).reduce((v, p, i) => v + Math.hypot(p[0] - pts[i][0], p[1] - pts[i][1]), 0);

/** Whether (x, y) lies within a stroke along `pts` that thins from r0 to r1. */
function stroke(pts, total, x, y, r0, r1) {
  const { d, s } = nearest(pts, x, y);
  return d < r0 + (r1 - r0) * clamp(s / total, 0, 1);
}

/** Whether (x, y), in figure coordinates, lies in the shadow of Orlok. */
function figure(x, y, pose) {
  if (x < -9 || x > 34 || y < -28 || y > 9) return false;
  if (inside(pose.outline, x, y) || inside(HEAD, x, y)) return true;
  if (x < 1) return false;
  if (stroke(pose.arm, pose.armLength, x, y, 1.35, 0.95)) return true;
  if (Math.hypot((x - pose.knuckles[0] + 1.3) / 1.3, y - pose.knuckles[1] - 0.2) < 1.6) return true;
  return pose.fingers.some((f, i) => stroke(f, pose.fingerLengths[i], x, y, 0.72, 0.22));
}

// --- The scene ------------------------------------------------------------------------------

// Where Orlok's hip stands on the screen, and the lamp that lights the wall.
const HIP = [16, 27.8];
const LAMP = [30, 15];
// The top of the handrail: it runs along the climb, so it stays put while the balusters slide.
const railY = (x) => 33.2 - x / STEP;

// A regular plaster: a 4 x 4 ordered threshold, glyphs from faint to full.
const ORDER = [
  [0, 8, 2, 10],
  [12, 4, 14, 6],
  [3, 11, 1, 9],
  [15, 7, 13, 5],
];
// Each tone of plaster alternates two glyphs in a fixed checker, so the wall stays even.
const PLASTER = [["'", '`'], ['.', ','], ['·', '.'], ['·', ':']];

/** A fixed hash of a few integers, for the dust of the old print. */
const hash = (a, b, c) => {
  let h = Math.imul(a + 3, 73856093) ^ Math.imul(b + 5, 19349663) ^ Math.imul(c + 7, 83492791);
  h = Math.imul(h ^ (h >>> 13), 1274126177);
  return (h ^ (h >>> 16)) >>> 0;
};

/** How bright the wall is at (x, y): the pool of the lamp, darker toward the corners. */
function light(x, y) {
  const d = Math.hypot((x - LAMP[0]) / 1.35, y - LAMP[1]);
  return clamp(1.25 - d / 22, 0, 1);
}

/** Whether a point of the wall is in Orlok's shadow. */
function shadowed(x, y, pose) {
  return figure(x - pose.hip[0], y - pose.hip[1], pose);
}

/**
 * The glyph that draws the edge of a shadow in a lit cell, from the gradient (gx, gy) that
 * points toward the shadow: a stroke on the side of the cell the shadow lies on.
 */
function edgeGlyph(gx, gy) {
  const ax = Math.abs(gx);
  const ay = Math.abs(gy);
  if (ay > 2.2 * ax) return gy > 0 ? '_' : '¯';
  if (ax > 2.2 * ay) return gx > 0 ? ')' : '(';
  return gx * gy > 0 ? '/' : '\\';
}

export function draw(font) {
  const frames = loop(FRAMES, (f) => {
    const t = (f % FRAMES) / FRAMES;
    const cv = new Canvas(COLS, ROWS, BG);
    // The camera climbs STEPS steps per loop: the world slides by STEP * STEPS columns.
    const scroll = t * STEP * STEPS;
    const gait = TAU * (STEPS / 2) * t;
    const bob = 0.6 * Math.sin(TAU * (STEPS / 2) * t) ** 2;
    const curl = 0.35 - 0.35 * Math.cos(TAU * t);
    const pose = limbs(curl, 0.7 * Math.sin(TAU * t));
    pose.outline = outline(0.8 * Math.sin(gait));
    pose.armLength = lengthOf(pose.arm);
    pose.fingerLengths = pose.fingers.map(lengthOf);
    pose.hip = [HIP[0], HIP[1] - bob];
    // The lamp of an old print flickers now and then.
    const flicker = hash(f % FRAMES, 1, 2) % 5 === 0 ? 0.9 : 1;

    // How much of each cell lies in shadow.
    const cover = Array.from({ length: ROWS }, (_, y) => Array.from({ length: COLS }, (_, x) => {
      let n = 0;
      for (let j = 0; j < SUB; j++) for (let i = 0; i < SUB; i++) if (shadowed(x + (i + 0.5) / SUB, y + (j + 0.5) / SUB, pose)) n++;
      return n / (SUB * SUB);
    }));
    const at = (x, y) => (x < 0 || y < 0 || x >= COLS || y >= ROWS ? 0 : cover[y][x]);
    for (let y = 0; y < ROWS; y++) {
      for (let x = 0; x < COLS; x++) {
        const c = cover[y][x];
        // The light in a dozen tones, so that the picture keeps to a short palette.
        const b = Math.round(light(x + 0.5, y + 0.5) * flicker * 12) / 12;
        if (c >= 0.5 || b < 0.05) continue;
        const color = b > 0.75 ? mix(C.lit, C.hot, (b - 0.75) / 0.25) : b > 0.4 ? mix(C.warm, C.lit, (b - 0.4) / 0.35) : b > 0.15 ? mix(C.dim, C.warm, (b - 0.15) / 0.25) : mix(C.dark, C.dim, b / 0.15);
        // A lit cell touching the shadow draws its outline, turned by where the shadow lies.
        const gx = at(x + 1, y - 1) + 2 * at(x + 1, y) + at(x + 1, y + 1) - at(x - 1, y - 1) - 2 * at(x - 1, y) - at(x - 1, y + 1);
        const gy = at(x - 1, y + 1) + 2 * at(x, y + 1) + at(x + 1, y + 1) - at(x - 1, y - 1) - 2 * at(x, y - 1) - at(x + 1, y - 1);
        const touching = c > 0.1 || Math.max(at(x - 1, y), at(x + 1, y), at(x, y - 1), at(x, y + 1)) >= 0.5;
        if (touching && Math.hypot(gx, gy) > 0.4) {
          cv.set(x, y, edgeGlyph(gx, gy), b > 0.3 ? C.hot : color);
          continue;
        }
        // The plaster slides with the wall: its pattern is read in wall coordinates.
        const wx = (((x + Math.round(scroll)) % 4) + 4) % 4;
        const wy = (((y - Math.round(scroll / STEP)) % 4) + 4) % 4;
        const level = b * (PLASTER.length + 0.6) - ORDER[wy][wx] / 16;
        if (level < 0.3) continue;
        cv.set(x, y, PLASTER[clamp(Math.floor(level), 0, PLASTER.length - 1)][(wx + wy) % 2], color);
      }
    }

    // The banister in front of the wall: the handrail, its balusters, the steps below.
    for (let x = 0; x < COLS; x++) {
      const r = rule(railY(x + 0.5));
      cv.set(x, r.row, r.ch, C.railTop);
      cv.set(x, r.row + 1, r.ch === '_' ? '¯' : '=', C.rail);
      const bx = (((x + Math.round(scroll)) % STEP) + STEP) % STEP;
      const tread = Math.floor(railY(x - bx + STEP - 0.01)) + 6;
      if (bx === 1) for (let y = r.row + 2; y < tread; y++) cv.set(x, y, y === r.row + 2 ? 'Y' : y === tread - 1 ? 'I' : '|', C.railTop);
      // The steps: a tread, a riser at its left end, the dark side of the stairs below.
      cv.set(x, tread, bx === 0 ? '|' : '_', C.stairEdge);
      for (let y = tread + 1; y < ROWS; y++) {
        const k = (x + Math.round(scroll) + 3 * y) % 6;
        if (k === 0) cv.set(x, y, '/', C.stair);
        else if (k === 3 && y % 2) cv.set(x, y, ';', C.stair);
      }
    }
    // The dust and the scratches of the film, different in every frame.
    for (let k = 0; k < 6; k++) {
      const h = hash(f % FRAMES, k, 9);
      const x = h % COLS;
      const y = (h >>> 8) % ROWS;
      cv.set(x, y, ['°', '*', "'", ',', '°', '`'][(h >>> 16) % 6], k % 2 ? C.warm : C.hot);
    }
    if (hash(f % FRAMES, 7, 7) % 4 === 0) {
      const x = hash(f % FRAMES, 8, 8) % COLS;
      for (let y = 0; y < ROWS; y++) if (hash(x, y, f % FRAMES) % 3) cv.set(x, y, '¦', C.dim);
    }
    return { ms: 90, cels: [cv] };
  });
  return { cols: COLS, rows: ROWS, font, layers: [{ name: 'Wall' }], frames };
}
