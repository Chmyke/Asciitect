// Steamboat Bill, Jr. (Keaton, 1928): the front of the house falls on Buster, who does not
// move; the open window of the upper floor lands around him. Then the wall rises again, as if
// the film ran backward, and the loop starts over. The wall is drawn by projection: a point at
// height s on it, tipped forward by an angle, lands at row BASE - s (cos a - K sin a), so the
// wall shortens, turns edge on, then lies flat on the street seen from above.
import { Canvas } from '../project-text.mjs';
import { BG, clamp, loop, mix, rule, stamp } from '../glyph-kit.mjs';

export const meta = {
  title: 'Steamboat Bill, Jr.',
  category: 'character',
  rights: 'free',
  note: "La façade bascule et s'abat autour de Buster immobile, qui passe par la fenêtre ouverte ; la poussière retombe, puis le mur se relève.",
};

const COLS = 64;
const ROWS = 36;
const FRAMES = 40;
const BASE = 22; // the row where the wall stands on the street
const H = 21; // the height of the wall, in rows
const K = 0.55; // how short the street looks seen from the camera
const X0 = 13;
const X1 = 51;
const C = {
  board: '#d8b888', seam: '#a8804e', back: '#8c6c48', backSeam: '#6a4e32', frame: '#f2ead8', glass: '#6a8aa8', trim: '#c0c8d0',
  street: '#5a5048', street2: '#3e3832', far: '#3a4250', farWin: '#c8a040', dust: '#c8b8a0',
  hat: '#4a4a52', face: '#f0dcc0', shirt: '#e8e8e0', braces: '#8a6a4a', pants: '#7c8088', shoe: '#2a2a30',
};
// The openings of the wall, in its own coordinates: columns, and heights from its foot.
const HOLES = [
  { x0: 17, x1: 23, s0: 0, s1: 8, name: 'door' },
  { x0: 27, x1: 37, s0: 9.5, s1: 18, name: 'window' },
  { x0: 41, x1: 47, s0: 11, s1: 17, name: 'panes' },
  { x0: 41, x1: 47, s0: 2.5, s1: 7.5, name: 'panes' },
];

/** The angle of the wall at frame f: 0 standing, 90 flat on the street. */
function angle(f) {
  if (f < 6) return 0;
  if (f < 8) return 3 * (f - 5); // it wobbles
  if (f < 15) return 6 + 84 * ((f - 8) / 7) ** 2; // and falls, faster and faster
  if (f < 26) return 90;
  if (f < 37) {
    const u = (f - 26) / 11; // the film runs backward, slowly
    return 90 * (1 - u * u * (3 - 2 * u));
  }
  return 0;
}

/** The character of the wall at column x, height s, a screen row holding `ds` rows of it. */
function wallCell(x, s, ds, front) {
  const seam = front ? C.seam : C.backSeam;
  const board = front ? C.board : C.back;
  for (const h of HOLES) {
    if (x > h.x0 && x < h.x1 && s > h.s0 && s < h.s1) {
      // Glass panes behind a cross of bars; a knob on the door; the gag window is empty.
      if (h.name === 'panes') {
        const mid = (h.s0 + h.s1) / 2;
        const bar = Math.abs(s - mid) < Math.max(0.6, ds / 2);
        if (x === (h.x0 + h.x1) / 2) return { ch: bar ? '+' : '|', color: C.frame };
        if (bar) return { ch: '-', color: C.frame };
        return (x + Math.floor(s)) % 3 === 0 ? { ch: '/', color: C.glass } : null;
      }
      if (h.name === 'door' && x === h.x1 - 1 && Math.abs(s - 4) < Math.max(0.5, ds / 2)) return { ch: 'o', color: C.trim };
      return null;
    }
    const onSide = (x === h.x0 || x === h.x1) && s > h.s0 - ds / 2 && s < h.s1 + ds / 2;
    const onTop = x >= h.x0 && x <= h.x1 && (Math.abs(s - h.s1) < Math.max(0.5, ds / 2) || (h.s0 > 0 && Math.abs(s - h.s0) < Math.max(0.5, ds / 2)));
    if (onTop) return { ch: ds > 2 ? '=' : s > h.s1 - 0.01 ? '_' : '¯', color: C.frame };
    if (onSide) return { ch: ds > 2 ? '=' : '|', color: C.frame };
  }
  if (x === X0 || x === X1) return { ch: ds > 2 ? '=' : '|', color: C.trim };
  if (s > H - Math.max(1, ds)) return { ch: '=', color: C.trim };
  // Boards: a seam every two rows of the wall.
  const lo = s - ds / 2;
  const hi = s + ds / 2;
  const seams = Math.floor(hi / 2) - Math.floor(lo / 2);
  if (seams >= 2) return { ch: '=', color: seam };
  if (seams === 1) {
    const at = (Math.floor(hi / 2) * 2 - lo) / ds; // where the seam lies down the cell, 0 to 1
    return { ch: rule(front ? 1 - at : at).ch, color: seam };
  }
  return (x * 7 + Math.floor(s) * 3) % 11 === 0 ? { ch: '.', color: board } : null;
}

const BUSTER = [
  '  ___  ',
  ' |___| ',
  '=======',
  ' (._.) ',
  '  )-(  ',
  ' /|H|\\ ',
  '| |H| |',
  '| |H| |',
  "' |^| '",
  '  | |  ',
  '  | |  ',
  ' _| |_ ',
];

function drawBuster(cv, x, y) {
  stamp(cv, x, y, BUSTER, (ch, col, row) => {
    if (row < 3) return C.hat;
    if (row === 3) return C.face;
    if (row === 8 && (col === 0 || col === 6)) return C.face;
    if (row < 8) return ch === 'H' ? C.braces : C.shirt;
    if (row === 11) return C.shoe;
    return C.pants;
  });
}

export function draw(font) {
  const frames = loop(FRAMES, (f) => {
    const cv = new Canvas(COLS, ROWS, BG);
    const a = (angle(f) * Math.PI) / 180;
    const denom = Math.cos(a) - K * Math.sin(a);
    // The street, and the houses far down it on both sides.
    for (let y = BASE; y < ROWS; y++) {
      for (let x = 0; x < COLS; x++) {
        const k = (x * 13 + y * 7) % 9;
        if (k === 0) cv.set(x, y, y > 30 ? ',' : '.', C.street);
        else if (k === 4 && y % 3 === 0) cv.set(x, y, '_', C.street2);
      }
    }
    for (const [x0, x1, top] of [[0, 10, 9], [54, 63, 12]]) {
      for (let y = top; y < BASE; y++) {
        for (let x = x0; x <= x1; x++) {
          if (y === top) cv.set(x, y, '_', C.far);
          else if (x === x0 || x === x1) cv.set(x, y, '|', C.far);
          else if ((x - x0) % 4 === 2 && (y - top) % 4 === 2) cv.set(x, y, '#', C.farWin);
          else if ((x - x0) % 4 === 2 && (y - top) % 4 === 3) cv.set(x, y, '¯', C.far);
        }
      }
    }
    // The wall: every cell finds the height of the wall that lands on it.
    for (let y = 0; y < ROWS; y++) {
      const s = (BASE - (y + 0.5)) / denom;
      const ds = 1 / Math.abs(denom);
      if (s < 0 || s > H) continue;
      for (let x = X0; x <= X1; x++) {
        const cell = wallCell(x, s, ds, denom > 0);
        if (cell) cv.set(x, y, cell.ch, cell.color);
        else cv.set(x, y, ' ', null);
      }
    }
    // The dust of the landing.
    if (f >= 15 && f < 21) {
      const u = (f - 15) / 6;
      const puffs = ["'", '"', '~', '*', ',', '.'];
      for (let k = 0; k < 14; k++) {
        const side = k % 2 ? X1 + 1 + Math.round(u * 4 + (k % 3)) : X0 - 1 - Math.round(u * 4 + (k % 3));
        const y = BASE + 2 + ((k * 5) % 11) - Math.round(u * 2);
        cv.set(side, y, puffs[(k + f) % puffs.length], mix(C.dust, BG, u));
      }
    }
    drawBuster(cv, 29, 19);
    // While the wall lies on the street, the window frames him; for a beat his hat jumps.
    if (f === 15 || f === 16) {
      cv.set(31, 18, '^', C.dust);
      cv.set(33, 18, '^', C.dust);
    }
    return { ms: f >= 15 && f < 26 ? 140 : 100, cels: [cv] };
  });
  return { cols: COLS, rows: ROWS, font, layers: [{ name: 'street' }], frames };
}
