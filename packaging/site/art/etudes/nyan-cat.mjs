// Nyan Cat: the cat with a toaster pastry for a body flies to the right, its rainbow behind it
// rippling in characters, the stars streaming past.
import { Canvas } from '../project-text.mjs';
import { BG, art as rawArt, loop, stamp } from '../glyph-kit.mjs';

const art = (t) => rawArt(t).filter((l) => l.length);

export const meta = {
  title: 'Nyan Cat',
  category: 'meme',
  rights: 'protected',
  note: 'Les étoiles filent vers la gauche en scintillant, l’arc-en-ciel ondule par marches, le chat sautille, pédale des pattes et remue la queue.',
};

const N = 16;
const COLS = 64;
const ROWS = 36;

// Each band of the rainbow: its color and the characters of its two rows.
const BANDS = [
  ['#ff3b3b', '^', '~'],
  ['#ff9a2e', '=', '-'],
  ['#ffe03a', '-', '~'],
  ['#4fe04a', '+', '+'],
  ['#3aa8ff', '~', '-'],
  ['#8a5cff', ':', '.'],
];

const STARS = [
  [3, 3, 0], [17, 6, 1], [29, 2, 2], [44, 5, 3], [58, 2, 1], [9, 28, 2], [23, 31, 0], [38, 27, 3],
  [51, 32, 1], [61, 25, 2], [13, 16, 3], [56, 10, 0], [34, 33, 2], [6, 9, 1], [47, 29, 0], [26, 9, 3],
];

const BODY = art(String.raw`
 .-----------------.
( .   *   ,  ' .  * )
(  *  .  '   *    . )
( '   ,  *  .   '   )
(  .   *   '  ,  *  )
( *  '   .   *   .  )
(   .   *  ,   '  * )
 '-----------------'
`);

const HEAD = art(String.raw`
 /\     /\
/  \___/  \
|  o   o  |
| °  w  ° |
 \_______/
`);

// The tail: a grey stub with a dark rim, raised and lowered in turn.
const TAILS = [
  [" .--.", "(__.-'"],
  [" ___", "(___'-.", "        "],
];

// The four paws paddle: each leg leans back, stands, leans forward, stands, its paw following.
const POSES = [
  { ch: '/', dx: -1 },
  { ch: '|', dx: 0 },
  { ch: '\\', dx: 1 },
  { ch: '|', dx: 0 },
];

const text = (cv, x, y, s, fg) => [...s].forEach((ch, i) => ch !== ' ' && cv.set(x + i, y, ch, fg));

function stars(cv, f) {
  for (const [x0, y, phase] of STARS) {
    const x = (((x0 - 4 * f) % COLS) + COLS) % COLS;
    const stage = (Math.floor(f / 2) + phase) % 4;
    if (stage === 0) cv.set(x, y, phase % 2 ? '.' : '·', '#8090b0');
    else if (stage === 1) cv.set(x, y, '+', '#c8d4f0');
    else if (stage === 3) cv.set(x, y, 'o', '#c8d4f0');
    else {
      cv.set(x, y, '*', '#ffffff');
      cv.set(x - 1, y, '-', '#a0b0d8');
      cv.set(x + 1, y, '-', '#a0b0d8');
      cv.set(x, y - 1, "'", '#a0b0d8');
      cv.set(x, y + 1, '.', '#a0b0d8');
    }
  }
}

function rainbow(cv, f, top, right) {
  // Steps of four columns, every other one a row lower; the steps scroll left one column every
  // two frames, eight columns (one whole period) per loop.
  const shift = Math.floor(f / 2);
  for (let x = 0; x < right; x++) {
    const low = Math.floor((x + shift) / 4) % 2;
    BANDS.forEach(([fg, a, b], i) => {
      cv.set(x, top + low + i * 2, a, fg);
      cv.set(x, top + low + i * 2 + 1, b, fg);
    });
  }
}

export function draw(font) {
  const frames = loop(N, (f) => {
    const cv = new Canvas(COLS, ROWS, BG);
    stars(cv, f);
    const bob = Math.floor(f / 2) % 2;
    const bx = 26, by = 11 + bob;
    rainbow(cv, f, 11, bx + 1);
    // The body: crust, frosting and sprinkles.
    stamp(cv, bx, by, BODY, (ch, col, row) => {
      if (row === 0 || row === BODY.length - 1 || col === 0 || col === BODY[row].length - 1) return '#f2c48a';
      if (ch === '*') return (col + row) % 2 ? '#ff3b8b' : '#ffffff';
      if (ch === ',' || ch === "'") return '#c86bff';
      if (ch === '.') return '#7fe0ff';
      return '#ff9fd6';
    });
    // Pink frosting between the sprinkles, inside the crust.
    for (let y = 1; y < BODY.length - 1; y++) for (let x = 2; x < BODY[y].length - 2; x++) if (!cv.get(bx + x, by + y).g || BODY[y][x] === ' ') cv.set(bx + x, by + y, (x + y) % 2 ? '·' : ' ', '#d86aa8');
    // Legs paddle, two pairs in opposite step; the tail wags.
    const step = Math.floor(f / 2);
    [[2, 0], [6, 1], [17, 2], [21, 3]].forEach(([lx, phase]) => {
      const pose = POSES[(step + phase) % 4];
      const x = bx + lx;
      const y = by + BODY.length;
      cv.set(x, y, pose.ch, '#a8a8b4');
      cv.set(x + pose.dx, y + 1, 'o', '#8c8c98');
    });
    const tail = TAILS[step % 2];
    const ty = by + 2 + (step % 2) * 2;
    for (let y = -1; y <= 2; y++) for (let x = -7; x < 0; x++) cv.set(bx + x, ty + y, ' ');
    stamp(cv, bx - 6, ty, tail, (ch) => (ch === '(' ? '#d8d8e4' : '#a8a8b4'));
    // The head, over the front of the body.
    const hx = bx + 15, hy = by + 3;
    for (let y = 2; y < HEAD.length; y++) for (let x = 0; x < 11; x++) cv.set(hx + x, hy + y, ' ');
    for (let x = 2; x < 9; x++) cv.set(hx + x, hy + 1, ' ');
    stamp(cv, hx, hy, HEAD, (ch) => (ch === 'o' ? '#ffffff' : ch === '°' ? '#ff8fb0' : ch === 'w' ? '#f0f0f0' : '#a8a8b4'));
    return { ms: 70, cels: [cv] };
  });
  return { cols: COLS, rows: ROWS, font, layers: [{ name: 'sky' }], frames };
}
