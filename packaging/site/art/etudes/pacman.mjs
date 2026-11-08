// Pac-Man: the C chomps along the long corridor of a maze in box lines, the four ghosts on his
// heels. The maze scrolls by two of its periods per loop, so the dots ahead keep coming and the
// loop has no seam; a power pellet turns the ghosts blue for a while, once per period.
import { Canvas } from '../project-text.mjs';
import { BG, loop, mix, stamp } from '../glyph-kit.mjs';

export const meta = {
  title: 'Pac-Man',
  category: 'character',
  rights: 'protected',
  note: 'Pac-Man avance en croquant les pastilles du long couloir, les quatre fantômes à ses trousses ; une super pastille les fait virer au bleu.',
};

const COLS = 64;
const ROWS = 36;
const PERIOD = 32; // the maze repeats every 32 cells
const FRAMES = PERIOD * 2;
const MID = 17; // the middle row of the main corridor

const C = {
  wall: '#2848ff', wallHi: '#5a78ff', dot: '#ffb8ae', pellet: '#ffd0c8', pac: '#ffe100', pacIn: '#8a7a00', eye: '#f4f4ff', pupil: '#2a40c0',
  scared: '#3050ff', scaredFace: '#ffd0c8', text: '#f4f4ff', red: '#ff3a3a', fruit: '#ff4040', stem: '#40c060',
};
const GHOSTS = [['#ff3a3a', 26], ['#ffa0d8', 15], ['#30e0ff', 4]];
// Clyde trails behind, half out of the picture on the left.
const CLYDE = ['#ffb040', -7];

/** Whether the cell of the maze at world column wx, row y is open floor. */
function open(wx, y) {
  const x = ((wx % PERIOD) + PERIOD) % PERIOD;
  if (y >= 13 && y <= 21) return true; // the long corridor
  if (y >= 4 && y <= 6) return true; // the corridor along the top
  if (y >= 28 && y <= 30) return true; // the corridor along the bottom
  if (y > 6 && y < 13 && ((x >= 6 && x <= 8) || (x >= 22 && x <= 24))) return true;
  if (y > 21 && y < 28 && ((x >= 13 && x <= 15) || x >= 30 || x === 0)) return true;
  return false;
}

const WALL = { 0b1100: '║', 0b0011: '═', 0b0101: '╔', 0b0110: '╗', 0b1001: '╚', 0b1010: '╝', 0b0111: '╦', 0b1011: '╩', 0b1101: '╠', 0b1110: '╣', 0b1111: '╬', 0b0001: '═', 0b0010: '═', 0b0100: '║', 0b1000: '║' };

function drawMaze(cv, s) {
  const inMaze = (y) => y >= 3 && y <= 31;
  const solid = (x, y) => inMaze(y) && !open(x + s, y);
  const outline = (x, y) => {
    if (!solid(x, y)) return false;
    for (let dy = -1; dy <= 1; dy++) for (let dx = -1; dx <= 1; dx++) if (inMaze(y + dy) && !solid(x + dx, y + dy)) return true;
    return false;
  };
  for (let y = 3; y <= 31; y++) {
    for (let x = 0; x < COLS; x++) {
      if (!outline(x, y)) continue;
      const bits = (outline(x, y - 1) ? 8 : 0) | (outline(x, y + 1) ? 4 : 0) | (outline(x - 1, y) ? 2 : 0) | (outline(x + 1, y) ? 1 : 0);
      const ch = WALL[bits];
      if (ch) cv.set(x, y, ch, y === 3 || y === 31 ? C.wallHi : C.wall);
    }
  }
  // Small dots along the narrow corridors.
  for (let y = 2; y <= 32; y++) {
    for (let x = 0; x < COLS; x++) {
      const wx = x + s;
      const px = ((wx % PERIOD) + PERIOD) % PERIOD;
      const lane = (y === 5 || y === 29) ? wx % 2 === 0 : y > 6 && y < 28 && (y < 13 || y > 21) && (px === 7 || px === 23 || px === 14 || px === 31) && y % 2 === 0;
      if (lane && open(wx, y)) cv.set(x, y, '·', C.dot);
    }
  }
}

/** Pac-Man as a disk of radius 4.4 cells around (cx, cy), its mouth open by `a` radians each
 * side: an outline that follows the edge, a dotted inside for the volume. */
function drawPac(cv, cx, cy, a) {
  const R = 4.4;
  const inside = (x, y) => {
    const dx = x - cx;
    const dy = y - cy;
    return Math.hypot(dx, dy) < R && !(dx > 0 && Math.abs(Math.atan2(dy, dx)) < a);
  };
  for (let y = Math.floor(cy - R); y <= Math.ceil(cy + R); y++) {
    for (let x = Math.floor(cx - R); x <= Math.ceil(cx + R); x++) {
      if (!inside(x, y)) continue;
      let gx = 0;
      let gy = 0;
      for (const [dx, dy] of [[1, 0], [-1, 0], [0, 1], [0, -1], [1, 1], [-1, -1], [1, -1], [-1, 1]]) if (!inside(x + dx, y + dy) && (Math.abs(dx) + Math.abs(dy) === 1 || !inside(x + dx, y) || !inside(x, y + dy))) { gx += dx; gy += dy; }
      if (!gx && !gy) {
        cv.set(x, y, x === Math.round(cx) && y === Math.round(cy) - 2 ? 'o' : ':', x === Math.round(cx) && y === Math.round(cy) - 2 ? C.pupil : C.pacIn);
        continue;
      }
      const ch = Math.abs(gy) > 2 * Math.abs(gx) ? '-' : Math.abs(gx) > 2 * Math.abs(gy) ? '|' : gx * gy < 0 ? String.raw`\ `.trim() : '/';
      cv.set(x, y, ch, C.pac);
    }
  }
}

const GHOST = (legs) => [
  '  .--.',
  String.raw` /::::\ `,
  '|(o)(o)|',
  '|::::::|',
  '|::::::|',
  legs ? String.raw`|/\/\/\|` : String.raw`|\/\/\/|`,
];

function drawGhost(cv, x, y, color, legs, scared, f) {
  const sprite = GHOST(legs);
  const flash = scared && scared < 6 && f % 2 === 0;
  const body = scared ? (flash ? C.text : C.scared) : color;
  stamp(cv, x, y, sprite, (ch, col, row) => {
    if (ch === ':') return mix(body, BG, 0.65);
    if (row === 2 && col > 0 && col < 7) return scared ? null : ch === 'o' ? C.pupil : C.eye;
    return body;
  });
  if (scared) {
    // Frightened: little eyes and a wavy mouth.
    cv.set(x + 2, y + 2, '°', C.scaredFace);
    cv.set(x + 5, y + 2, '°', C.scaredFace);
    [...'~^~^'].forEach((ch, i) => cv.set(x + 2 + i, y + 3, ch, C.scaredFace));
  }
}

function write(cv, x, y, text, color) {
  [...text].forEach((ch, i) => cv.set(x + i, y, ch, color));
}

export function draw(font) {
  const PACX = 38;
  const frames = loop(FRAMES, (f) => {
    const s = f;
    const cv = new Canvas(COLS, ROWS, BG);
    drawMaze(cv, s);
    // The dots of the long corridor: ahead of Pac-Man, still there; behind him, eaten.
    for (let x = PACX + 7; x < COLS; x++) {
      const wx = x + s;
      const k = ((wx % PERIOD) + PERIOD) % PERIOD;
      if (k === 20) {
        if (f % 4 < 3) cv.set(x, MID, '@', C.pellet);
      } else if (wx % 4 === 0) cv.set(x, MID, '·', C.dot);
    }
    // The pellet reaches the mouth when (PACX + 7 + s) % PERIOD = 20; the ghosts stay blue 18 frames.
    const since = (((f - (20 - PACX - 7)) % PERIOD) + PERIOD) % PERIOD;
    const scared = since < 18 ? 18 - since : 0;
    const bob = (k) => Math.round(Math.sin(((f / FRAMES) * 4 + k) * Math.PI * 2) * 0.6);
    drawGhost(cv, CLYDE[1], MID - 3 + bob(0.75), CLYDE[0], f % 2, scared, f);
    GHOSTS.forEach(([color, x], i) => drawGhost(cv, x, MID - 3 + bob(i / 4), color, (f + i) % 2, scared, f));
    drawPac(cv, PACX + 4, MID, [0.7, 0.4, 0.06, 0.4][f % 4]);
    // The score line, the lives and the fruit.
    write(cv, 2, 0, '1UP', f % 16 < 8 ? C.text : C.red);
    write(cv, 2, 1, '2450', C.text);
    write(cv, 24, 0, 'HIGH SCORE', C.text);
    write(cv, 27, 1, '10000', C.text);
    for (let i = 0; i < 3; i++) cv.set(2 + i * 2, 34, 'C', C.pac);
    cv.set(58, 34, '%', C.fruit);
    cv.set(59, 33, '/', C.stem);
    write(cv, 46, 34, 'LEVEL 1', C.text);
    return { ms: 80, cels: [cv] };
  });
  return { cols: COLS, rows: ROWS, font, layers: [{ name: 'maze' }], frames };
}
