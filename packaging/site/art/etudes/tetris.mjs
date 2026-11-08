// Tetris in the spirit of the first text version: blocks drawn as [] in a well of <! !>.
// Five pieces fall, the last completes two rows, they flash and vanish, the stack drops back to
// where it started, so the loop has no seam.
import { Canvas } from '../project-text.mjs';
import { BG, loop, mix } from '../glyph-kit.mjs';

export const meta = {
  title: 'Tetris',
  category: 'character',
  rights: 'protected',
  note: 'Cinq pièces en [] tombent dans le puits <! !>, la dernière complète deux lignes qui clignotent et s\'effacent, la pile redescend.',
};

const COLS = 64;
const ROWS = 36;
const W = 10;
const H = 20;
const WX = 6; // screen column of well column 0 (each block is two cells)
const WY = 7; // screen row of well row 0

const COLORS = {
  I: '#67e8f9', O: '#fde047', T: '#c084fc', S: '#4ade80', Z: '#f87171', J: '#60a5fa', L: '#fb923c',
};
// Lower case: the old stack, the same colors sunk into the dark.
for (const [k, c] of Object.entries(COLORS)) COLORS[k.toLowerCase()] = mix(c, BG, 0.45);

// The stack at rest, from row 12 down (row 19 is the floor). '.' is empty; letters are colors.
// Rows 14 and 15 hold a 4-wide block at the left; the five pieces fill the rest.
const START = [
  '..........',
  '..........',
  'JLLL......', // row 14
  'JJJL......', // row 15
  'zz.tttso.o',
  'izzt.ssooj',
  'i.lttszz.j',
  'illlt.zzjj',
];
const START_ROW = 12;

// Each piece: kind, its cells relative to its anchor, the column it lands at, the row its anchor
// lands at, and the column it is spawned at.
const PIECES = [
  { k: 'J', cells: [[0, 0], [0, 1], [1, 1], [2, 1]], x: 0, y: 12 },
  { k: 'L', cells: [[1, 0], [2, 0], [3, 0], [3, 1]], x: 0, y: 12 },
  { k: 'L', cells: [[0, 0], [0, 1], [1, 1], [2, 1]], x: 4, y: 14 },
  { k: 'J', cells: [[1, 0], [2, 0], [3, 0], [3, 1]], x: 4, y: 14 },
  { k: 'O', cells: [[0, 0], [1, 0], [0, 1], [1, 1]], x: 8, y: 14 },
];

const SPAWN_X = 3;
const FALL_FROM = 0;
// Frames for each piece: one row per frame, plus two frames resting.
const durations = PIECES.map((p) => p.y - FALL_FROM + 3);
const FLASH = 8;
const DROP = 2;
const N = durations.reduce((a, b) => a + b, 0) + FLASH + DROP;

function stackAfter(count) {
  const g = Array.from({ length: H }, () => Array(W).fill('.'));
  START.forEach((row, i) => [...row].forEach((c, x) => { g[START_ROW + i][x] = c; }));
  for (let i = 0; i < count; i++) {
    const p = PIECES[i];
    for (const [a, b] of p.cells) g[p.y + b][p.x + a] = p.k;
  }
  return g;
}

function text(cv, x, y, s, fg) {
  [...s].forEach((ch, i) => cv.set(x + i, y, ch, fg));
}

function block(cv, x, y, color, glyphs = '[]') {
  cv.set(WX + x * 2, WY + y, glyphs[0], color);
  cv.set(WX + x * 2 + 1, WY + y, glyphs[1], color);
}

function frame(f) {
  let t = f % N;
  const cv = new Canvas(COLS, ROWS, BG);
  const wall = '#94a3b8';
  // The well: <! on the left, !> on the right, the floor and its teeth.
  for (let y = 0; y < H; y++) {
    text(cv, WX - 2, WY + y, '<!', wall);
    text(cv, WX + W * 2, WY + y, '!>', wall);
    for (let x = 0; x < W; x++) cv.set(WX + x * 2 + 1, WY + y, '.', '#1e293b');
  }
  text(cv, WX - 2, WY + H, '<!' + '='.repeat(W * 2) + '!>', wall);
  text(cv, WX, WY + H + 1, '\\/'.repeat(W), '#475569');

  // Which piece is falling, and where.
  let piece = -1;
  let k = t;
  for (let i = 0; i < PIECES.length; i++) {
    if (k < durations[i]) { piece = i; break; }
    k -= durations[i];
  }
  const placed = piece === -1 ? PIECES.length : piece;
  const g = stackAfter(placed);
  const clearing = piece === -1 ? t - durations.reduce((a, b) => a + b, 0) : -1;
  const full = [14, 15];

  if (clearing >= FLASH) {
    // The two rows are gone; the block above has dropped back to where it started.
    const back = stackAfter(0);
    back.forEach((row, y) => row.forEach((c, x) => { if (c !== '.') block(cv, x, y, COLORS[c]); }));
  } else {
    g.forEach((row, y) => row.forEach((c, x) => {
      if (c === '.') return;
      if (clearing >= 0 && full.includes(y)) {
        const on = clearing % 2 === 0;
        block(cv, x, y, on ? '#f8fafc' : COLORS[c], clearing >= FLASH - 2 ? ['-', '-'] : on ? '==' : '[]');
        return;
      }
      block(cv, x, y, COLORS[c]);
    }));
  }

  if (piece >= 0) {
    const p = PIECES[piece];
    const y = Math.min(p.y, FALL_FROM + k);
    // Slides one column a frame from the spawn column to its own.
    const dx = p.x - SPAWN_X;
    const x = SPAWN_X + Math.sign(dx) * Math.min(Math.abs(dx), k);
    // Ghost where it will land.
    if (y < p.y) for (const [a, b] of p.cells) cv.set(WX + (p.x + a) * 2, WY + p.y + b, ':', '#334155'), cv.set(WX + (p.x + a) * 2 + 1, WY + p.y + b, ':', '#334155');
    for (const [a, b] of p.cells) block(cv, x + a, y + b, COLORS[p.k]);
  }

  // The panel on the right.
  const px = 33;
  const pc = '#cbd5e1';
  const dim = '#64748b';
  text(cv, px, WY - 3, 'T E T R I S', '#f8fafc');
  text(cv, px, WY - 2, '¯¯¯¯¯¯¯¯¯¯¯', '#475569');
  text(cv, px, WY + 1, 'NEXT', pc);
  const next = PIECES[(piece === -1 ? 0 : piece + 1) % PIECES.length];
  text(cv, px, WY + 2, '+--------+', dim);
  for (let r = 0; r < 2; r++) text(cv, px, WY + 3 + r, '|        |', dim);
  text(cv, px, WY + 5, '+--------+', dim);
  for (const [a, b] of next.cells) text(cv, px + 1 + a * 2 - (next.cells.some(([q]) => q === 3) ? 1 : 0), WY + 3 + b, '[]', COLORS[next.k]);
  text(cv, px, WY + 8, 'LINES:   42', pc);
  text(cv, px, WY + 9, 'LEVEL:    5', pc);
  text(cv, px, WY + 10, 'SCORE: 3170', pc);
  if (clearing >= 0) {
    const msg = clearing % 2 === 0 ? 'DOUBLE!' : 'double!';
    text(cv, px, WY + 12, msg, '#fde047');
  }
  text(cv, px, WY + 15, '7: LEFT    9: RIGHT', dim);
  text(cv, px, WY + 16, '   8: ROTATE', dim);
  text(cv, px, WY + 17, '4: SPEED UP', dim);
  text(cv, px, WY + 18, '5: SHOW NEXT', dim);
  text(cv, px, WY + 19, '1: CLEAR SCREEN', dim);
  text(cv, px, WY + 20, 'SPACE: DROP', dim);
  return { ms: 70, cels: [cv] };
}

export function draw(font) {
  return { cols: COLS, rows: ROWS, font, layers: [{ name: 'well' }], frames: loop(N, frame) };
}
