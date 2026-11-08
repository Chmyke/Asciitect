// Vitruvian Man (Leonardo da Vinci, about 1490), drawn from memory in pen strokes on parchment:
// the circle and the square, the man inside them, and lines of mirror writing in the margins.
// The arms and legs swing from the pose of the square to the pose of the circle and back, the
// two poses left faintly on the page as in the drawing.
import { Canvas } from '../project-text.mjs';
import { TAU, loop, trace } from '../glyph-kit.mjs';

export const meta = {
  title: 'Vitruvian Man',
  category: 'painting',
  rights: 'free',
  note: 'Les bras et les jambes basculent de la pose du carré à celle du cercle ; une plume écrit en miroir dans les marges.',
};

const COLS = 64;
const ROWS = 36;
const FRAMES = 32;

const PAPER = '#e8d8b0';
const INK = '#4a3018';
const INK2 = '#7a5634';
const FAINT = '#b89a6c';
const WRITE = '#8a6a44';

const CX = 32;
const CY = 17.5;
const R = 16;
const SQ = { x0: 19, x1: 45, y0: 7.6, y1: 33.5 };

/** Points every tenth of a cell from a to b. */
function seg([ax, ay], [bx, by]) {
  const n = Math.max(2, Math.ceil(Math.hypot(bx - ax, by - ay) * 10));
  return Array.from({ length: n + 1 }, (_, i) => [ax + ((bx - ax) * i) / n, ay + ((by - ay) * i) / n]);
}
const lerp = (a, b, p) => [a[0] + (b[0] - a[0]) * p, a[1] + (b[1] - a[1]) * p];

/** Draws a curve with the stroke characters of `trace`, in `color`. */
function ink(cv, points, color, keep = false) {
  for (const { x, y, ch } of trace(points)) {
    const k = cv.get(x, y);
    if (!k || (keep && k.g !== null)) continue;
    cv.set(x, y, ch, color);
  }
}

/** A limb from `a` to `b` as two edges `w` apart, and a mark at its end. */
function limb(cv, a, b, w, color, end) {
  const dx = b[0] - a[0];
  const dy = b[1] - a[1];
  const len = Math.hypot(dx, dy);
  const nx = (-dy / len) * (w / 2);
  const ny = (dx / len) * (w / 2);
  const tip = 0.35;
  ink(cv, seg([a[0] + nx, a[1] + ny], [b[0] + nx * tip, b[1] + ny * tip]), color);
  ink(cv, seg([a[0] - nx, a[1] - ny], [b[0] - nx * tip, b[1] - ny * tip]), color);
  const e = cv.get(Math.floor(b[0]), Math.floor(b[1]));
  if (e) cv.set(Math.floor(b[0]), Math.floor(b[1]), end, color);
}

// The two poses: arms level and legs together (the square), arms raised and legs apart (the
// circle). Each limb: [from, to].
const POSE_SQUARE = {
  armL: [[28.6, 13.2], [19.3, 13.1]], armR: [[35.4, 13.2], [44.7, 13.1]],
  legL: [[30.6, 21.5], [30.4, 33.2]], legR: [[33.4, 21.5], [33.6, 33.2]],
};
const POSE_CIRCLE = {
  armL: [[28.6, 13.2], [19.8, 6.3]], armR: [[35.4, 13.2], [44.2, 6.3]],
  legL: [[30.6, 21.5], [24.2, 31.4]], legR: [[33.4, 21.5], [39.8, 31.4]],
};

// Mirror writing: lines of English written right to left, as Leonardo wrote.
const NOTES_LEFT = ['the length of', "a man's arms", 'is equal to', 'his height.'];
const NOTES_RIGHT = ['the navel is', 'the centre of', 'the circle', 'of the body.'];
const mirror = (s) => [...s].reverse().join('');

function figure(cv, pose, color) {
  limb(cv, ...pose.armL, 1.1, color, pose === POSE_CIRCLE ? '<' : '{');
  limb(cv, ...pose.armR, 1.1, color, pose === POSE_CIRCLE ? '>' : '}');
  limb(cv, ...pose.legL, 1.3, color, '_');
  limb(cv, ...pose.legR, 1.3, color, '_');
}

export function draw(font) {
  const page = new Canvas(COLS, ROWS, PAPER);
  // Stains and the grain of the parchment.
  for (let y = 0; y < ROWS; y++) {
    for (let x = 0; x < COLS; x++) {
      const h = Math.sin(x * 12.9898 + y * 78.233) * 43758.5453;
      const r = h - Math.floor(h);
      if (r < 0.035) page.set(x, y, r < 0.015 ? '.' : '`', '#d4c08e');
    }
  }
  // The circle and the square, with the marks of measure along the bottom.
  const circle = Array.from({ length: 1200 }, (_, i) => [CX + R * Math.cos((TAU * i) / 1200), CY + R * Math.sin((TAU * i) / 1200)]);
  ink(page, circle, INK2);
  ink(page, seg([SQ.x0, SQ.y0], [SQ.x1, SQ.y0]), INK2);
  ink(page, seg([SQ.x0, SQ.y1], [SQ.x1, SQ.y1]), INK2);
  for (let y = Math.ceil(SQ.y0); y < SQ.y1; y++) {
    page.set(SQ.x0, y, '|', INK2);
    page.set(SQ.x1, y, '|', INK2);
  }
  for (let x = SQ.x0; x <= SQ.x1; x += 2) page.set(x, 34, x % 4 === 3 ? '+' : "'", FAINT);
  // The ghosts of the two poses.
  figure(page, POSE_SQUARE, FAINT);
  figure(page, POSE_CIRCLE, FAINT);

  const frames = loop(FRAMES, (f) => {
    const t = f / FRAMES;
    const cv = page.clone();
    // The swing: a pause in each pose, a smooth turn between them.
    const s = 0.5 - 0.5 * Math.cos(TAU * t);
    const p = s * s * (3 - 2 * s);
    const pose = {};
    for (const k of Object.keys(POSE_SQUARE)) pose[k] = [lerp(POSE_SQUARE[k][0], POSE_CIRCLE[k][0], p), lerp(POSE_SQUARE[k][1], POSE_CIRCLE[k][1], p)];
    // The torso, drawn over the limbs.
    figure(cv, pose, INK);
    const torso = [[28.6, 12.8], [28.9, 15], [29.6, 18], [29.7, 20], [30.2, 22], [31.5, 22.6], [32.5, 22.6], [33.8, 22], [34.3, 20], [34.4, 18], [35.1, 15], [35.4, 12.8]];
    for (let x = 29; x <= 35; x++) for (let y = 13; y <= 21; y++) cv.set(x, y, ' ');
    for (let i = 0; i + 1 < torso.length; i++) ink(cv, seg(torso[i], torso[i + 1]), INK);
    ink(cv, seg([28.6, 12.8], [35.4, 12.8]), INK);
    // Chest and belly in a few hatched strokes, the navel at the centre of the circle.
    cv.set(31, 14, '~', INK2);
    cv.set(33, 14, '~', INK2);
    cv.set(32, 15, '|', INK2);
    cv.set(31, 16, '-', INK2);
    cv.set(33, 16, '-', INK2);
    cv.set(30, 15, '/', FAINT);
    cv.set(34, 15, '\\', FAINT);
    cv.set(32, 17, 'o', INK);
    cv.set(31, 19, '(', FAINT);
    cv.set(33, 19, ')', FAINT);
    cv.set(32, 21, 'v', INK2);
    // The head: curls of hair, the face looking out.
    const head = Array.from({ length: 300 }, (_, i) => [32 + 2.3 * Math.cos((TAU * i) / 300), 9.6 + 2.4 * Math.sin((TAU * i) / 300)]);
    ink(cv, head, INK);
    cv.set(31, 9, '°', INK);
    cv.set(33, 9, '°', INK);
    cv.set(32, 10, 'l', INK2);
    cv.set(32, 11, '=', INK2);
    cv.set(30, 7, '@', INK2);
    cv.set(34, 7, '@', INK2);
    cv.set(29, 9, '§', INK2);
    cv.set(35, 9, '§', INK2);
    cv.set(31, 12, '|', INK);
    cv.set(33, 12, '|', INK);
    // The quill writes the margins right to left over most of the loop, then the page is
    // wiped for the next pass, so the loop starts on a blank margin.
    const total = [...NOTES_LEFT, ...NOTES_RIGHT].join('').length;
    const written = Math.floor(Math.min(1, t / 0.8) * total);
    const wiped = t > 0.9;
    let n = 0;
    let nib = null;
    const write = (lines, right, y0) => {
      lines.forEach((line, r) => {
        const m = mirror(line);
        const x1 = right ? 62 : 14;
        for (let i = m.length - 1; i >= 0; i--) {
          if (n >= written || wiped) return;
          n++;
          const x = x1 - (m.length - 1 - i);
          if (m[i] !== ' ') cv.set(x, y0 + r * 2, m[i], WRITE);
          nib = [x - 1, y0 + r * 2];
        }
      });
    };
    write(NOTES_LEFT, false, 2);
    write(NOTES_RIGHT, true, 26);
    // The nib, just left of the last letter, while it writes.
    if (nib && written < total) cv.set(nib[0], nib[1], '/', INK);
    return { ms: 120, cels: [cv] };
  });
  return { cols: COLS, rows: ROWS, font, layers: [{ name: 'Vitruvian Man' }], frames };
}
