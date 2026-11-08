// This is fine: the dog in the bowler hat at its table, a room on fire around it, coffee in
// hand, and on the wall a window of the editor that says the export failed.
import { Canvas } from '../project-text.mjs';
import { BG, TAU, art, loop, stamp } from '../glyph-kit.mjs';

export const meta = {
  title: 'This is fine',
  category: 'meme',
  rights: 'protected',
  note: 'Les flammes montent et vacillent, la fumée roule au plafond, l’alerte « export failed » clignote, la vapeur du café ondule et le chien reste calme.',
};

const N = 16;
const COLS = 64;
const ROWS = 36;

const hash = (x, y, f) => {
  let h = Math.imul(x * 374761393 + y * 668265263 + f * 2147483647, 1274126177) >>> 0;
  h ^= h >>> 13;
  return (Math.imul(h, 1103515245) >>> 0) / 4294967296;
};

const text = (cv, x, y, s, fg) => [...s].forEach((ch, i) => cv.set(x + i, y, ch, fg));

// Fire: tiers of glyphs from a faint lick to the white heart, each with its color.
const TIERS = [
  { chars: ['.', '`', "'"], fg: '#6e1d10' },
  { chars: [',', ':', ';'], fg: '#a52a14' },
  { chars: ['^', '~', '"'], fg: '#d8441a' },
  { chars: ['(', ')', '/', '\\', '|'], fg: '#ef7a1f' },
  { chars: ['{', '}', '(', ')', '*'], fg: '#f7a530' },
  { chars: ['*', '%', '&'], fg: '#ffd447' },
  { chars: ['#', '@'], fg: '#fff1b8' },
];

// Where the room burns: the floor, both walls, a lick along the top of the wall picture.
function fuel(x, y) {
  const floor = (y - 28) / 7;
  const left = (9 - x) / 9 - (30 - y) * 0.015;
  const right = (x - 54) / 9 - (30 - y) * 0.015;
  return Math.max(floor, left, right);
}

function flames(cv, f) {
  const t = f / N;
  for (let y = 3; y < ROWS; y++) {
    for (let x = 0; x < COLS; x++) {
      const base = fuel(x, y);
      if (base < -0.35) continue;
      // Waves that climb: two whole turns and one whole turn per loop.
      const a = Math.sin(y * 0.9 + TAU * 2 * t + Math.sin(x * 0.7) * 2);
      const b = Math.sin(y * 0.45 - x * 0.35 + TAU * t);
      const v = base + 0.3 * a + 0.2 * b + 0.15;
      if (v < 0.12) continue;
      const tier = TIERS[Math.min(TIERS.length - 1, Math.floor(v * 4.2))];
      const ch = tier.chars[Math.floor(hash(x, y, f % N) * tier.chars.length)];
      cv.set(x, y, ch, tier.fg);
    }
  }
}

// Smoke rolls along the ceiling, from right to left, one whole period per loop.
function smoke(cv, f) {
  const t = f / N;
  for (let y = 0; y < 4; y++) {
    for (let x = 0; x < COLS; x++) {
      const v = Math.sin(x * (TAU / 16) + TAU * t + y * 1.3) + Math.sin(x * (TAU / 32) - TAU * t * 2) * 0.6 - y * 0.45;
      if (v < 0.1) continue;
      const ch = v > 1.1 ? '~' : v > 0.6 ? '-' : v > 0.3 ? '.' : '°';
      cv.set(x, y, ch, y === 0 ? '#6b6f78' : y === 1 ? '#555963' : '#41444c');
    }
  }
}

const DOG = art(String.raw`
          _________
         /         \
         |_________|
     ___/___________\___
    '-------------------'
      .-'''''''''''''-.
    .'                 '.
   /|    .-.     .-.    |\
  | |   ( o )   ( o )   | |
  | |    '-'     '-'    | |
  |  \       ___       /  |
   \  \     (___)     /  /
    \_/\      Y      /\_/
         \   \_/   /
      ____'-.___.-'____
     /                 \
`);

const TABLE = art(String.raw`
_______________________________
|=============================|
  ||                       ||
  ||                       ||
`);

// Colors by part: hat and its band, droopy ears, eyes, nose, mouth, the shirt.
function dogColor(ch, col, row) {
  if (row === 2) return '#5e3a20';
  if (row <= 4) return '#8a5a2b';
  if (row >= 14) return '#5aa0c8';
  if (row >= 7 && row <= 9 && ((col >= 6 && col <= 10) || (col >= 14 && col <= 18))) return ch === 'o' ? '#ffffff' : '#d8d8d8';
  if (row >= 10 && row <= 11 && col >= 9 && col <= 15) return '#c8784a';
  if (row >= 12 && col >= 9 && col <= 15) return '#d0523f';
  if (row >= 7 && row <= 12 && (col <= 4 || col >= 20)) return '#b07a2a';
  return '#e8b04a';
}

export function draw(font) {
  const frames = loop(N, (f) => {
    const cv = new Canvas(COLS, ROWS, BG);
    flames(cv, f);
    smoke(cv, f);

    // The editor on the wall, its export failing again and again.
    const wx = 12, wy = 5;
    const win = art(String.raw`
┌───────────────────┐
│ Asciitect     _ x │
├───────────────────┤
│                   │
│                   │
│     [  OK  ]      │
└───────────────────┘
`);
    for (let y = 0; y < win.length; y++) for (let x = 0; x < 21; x++) cv.set(wx + x, wy + y, ' ');
    stamp(cv, wx, wy, win, (ch, col, row) => (row === 1 && col > 1 && col < 11 ? '#9fb3c8' : row === 5 && col > 4 ? '#c8d0d8' : '#9aa8b6'));
    const blink = f % 4 < 2;
    text(cv, wx + 2, wy + 3, '/!\\', blink ? '#ff4b3a' : '#7a2018');
    text(cv, wx + 6, wy + 3, 'export failed', blink ? '#ff6b5a' : '#c0453a');

    // The table, the dog, its mug.
    const tx = 18, ty = 26;
    for (let y = 0; y < TABLE.length; y++) for (let x = 0; x < 31; x++) if (TABLE[y][x] && TABLE[y][x] !== ' ') cv.set(tx + x, ty + y, ' ');
    stamp(cv, tx, ty, TABLE, (ch) => (ch === '=' ? '#7a4a22' : '#a8703a'));
    const dx = 26, dy = 10;
    for (let y = 0; y < DOG.length; y++) {
      const line = DOG[y];
      const a = line.search(/\S/);
      const b = line.length - 1 - [...line].reverse().join('').search(/\S/);
      for (let x = a; x <= b; x++) cv.set(dx + x, dy + y, ' ');
    }
    stamp(cv, dx, dy, DOG, dogColor);
    // The mug, lifted in the paw at the end of a blue sleeve that comes from the shoulder.
    // Each line has its paint below it: m mug, c coffee, p paw, s sleeve.
    const MUG = [
      '  _____      ',
      '  mmmmm      ',
      ' |~~~~~|     ',
      ' mcccccm     ',
      'c|    (((    ',
      'mm    ppp    ',
      ' |    (((\\   ',
      ' m    pppsk  ',
      " '----'\\  \\  ",
      ' mmmmmms  s  ',
      '        \\  \\ ',
      '        s  s ',
      '         \\__\\',
      '         ssss',
    ];
    const MUG_PAINT = { m: '#e6e1d6', c: '#7a4a22', p: '#e8b04a', s: '#5aa0c8', k: '#5aa0c8' };
    for (let r = 0; r < MUG.length; r += 2) {
      [...MUG[r]].forEach((ch, x) => {
        if (ch !== ' ') cv.set(19 + x, 19 + r / 2, ch, MUG_PAINT[MUG[r + 1][x]]);
      });
    }
    // Steam: one sway per loop.
    for (let k = 0; k < 3; k++) {
      const sx = 23 + Math.round(Math.sin(TAU * (f / N) + k * 1.4) * 0.8);
      cv.set(sx, 18 - k, k === 1 ? ')' : '(', '#9aa4ae');
    }

    // The speech bubble.
    const bx = 44, by = 4;
    const bubble = art(String.raw`
╭───────────────╮
│ This is fine. │
╰──╮────────────╯
   │
  ╱
`);
    for (let y = 0; y < 3; y++) for (let x = 0; x < 17; x++) cv.set(bx + x, by + y, ' ');
    for (let y = 3; y < 5; y++) for (let x = 0; x < 6; x++) cv.set(bx + x, by + y, ' ');
    stamp(cv, bx, by, bubble, '#e8ecf0');
    text(cv, bx + 2, by + 1, 'This is fine.', '#ffffff');
    return { ms: 90, cels: [cv] };
  });
  return { cols: COLS, rows: ROWS, font, layers: [{ name: 'room' }], frames };
}
