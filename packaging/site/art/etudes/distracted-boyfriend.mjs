// Distracted boyfriend: he turns to stare at the one walking by while the one at his arm glares.
// Here the one walking by is ASCII art, he is Me, and the one left fuming is pixel art.
import { Canvas } from '../project-text.mjs';
import { BG, art as rawArt, loop, stamp } from '../glyph-kit.mjs';

export const meta = {
  title: 'Distracted boyfriend',
  category: 'meme',
  rights: 'protected',
  note: 'Il se retourne vers « ASCII art » en sifflotant puis revient vers « Pixel art », qui fulmine et fume ; la passante marche, cheveux au vent.',
};

const N = 16;
const COLS = 64;
const ROWS = 36;
const art = (t) => rawArt(t).filter((l) => l.length);
const text = (cv, x, y, s, fg) => [...s].forEach((ch, i) => cv.set(x + i, y, ch, fg));

// Clears the cells inside each line of a sprite (from its first to its last character), so what
// is behind does not show through, then draws it.
function put(cv, x, y, lines, color) {
  lines.forEach((line, row) => {
    const a = line.search(/\S/);
    if (a < 0) return;
    const b = line.trimEnd().length;
    for (let c = a; c < b; c++) cv.set(x + c, y + row, ' ');
  });
  stamp(cv, x, y, lines, color);
}

// She walks away to the left, seen from behind: long hair, red dress.
const WALKER_TOP = art(String.raw`
     .----.
   .'''''''.
  /''''''''''\
  |'''''''''''|
  \''''''''''/
   ''''''''''
    '.''''.'
     _)  (_
   .'      '.
  /|        |\
 / |        | \
'  |        |  '
  /          \
 /            \
/              \
'--------------'
`);
const WALKER_LEGS = [
  art(String.raw`
    |      |
    |       \
   _|        \_
`),
  art(String.raw`
     |    |
    /     |
  _/      |_
`),
];

// He stands in the middle; his head turns.
const HEADS = {
  left: art(String.raw`
   .,,,,,.
  /,,,,,,,\
 | o  o   |
 <        |
  \ (o)  /
   '----'
`),
  front: art(String.raw`
   .,,,,,.
  /,,,,,,,\
 |  o   o  |
 |    ^    |
  \  ---  /
   '-----'
`),
  right: art(String.raw`
   .,,,,,.
  /,,,,,,,\
  |   o  o |
  |        >
   \  __  /
    '----'
`),
};
const BOY = art(String.raw`
     _|   |_
   .'  \_/  '.
  /  |     |  \
 /  /|     |\  \
|  / |     | \  |
 \/  |_____|  \/
     |  |  |
     |  |  |
     |  |  |
     |  |  |
    _|  |  |_
   (___) (___)
`);

// She stands to the right, facing him, and fumes.
const GIRL = art(String.raw`
   .~~~~~~.
  /~~~~~~~~\
 |~ \    / ~|
 |~ o    o ~|
 |~   <    ~|
  \   /¯\   /
   '-.__.-'
     |  |
  .-'    '-.
 /|        |\
/ |        | \
  |        |
  |________|
   |  ||  |
   |  ||  |
   |  ||  |
  _|  ||  |_
 (___)  (___)
`);

function walkerColor(ch, col, row) {
  if (row <= 6) return ch === '.' && row === 0 ? '#8a4a24' : '#8a4a24';
  if (row === 7) return '#e8b48a';
  return '#e0353a';
}

function boyColor(ch, col, row) {
  if (row === 0) return '#e0a878';
  if (row >= 6) return row === 11 ? '#5a3a24' : '#34486e';
  if (col <= 3 || col >= 13) return '#e0a878';
  return '#5a8ad0';
}

function headColor(ch, col, row) {
  if (row <= 1) return '#4a3020';
  if (ch === 'o' && row === 2) return '#ffffff';
  if (row === 4 && '(o)_-'.includes(ch)) return '#c0504a';
  return '#e0a878';
}

function girlColor(ch, col, row) {
  if (ch === '~' || row <= 1 || (row <= 6 && (col <= 2 || col >= 10))) return '#c89a4a';
  if (row === 2 && (ch === '\\' || ch === '/')) return '#6a4020';
  if (ch === 'o') return '#ffffff';
  if (row === 5 && col >= 5 && col <= 7) return '#c0504a';
  if (row <= 7) return '#f0c09a';
  if (row <= 12) return (col <= 1 || col >= 11) && row <= 10 ? '#f0c09a' : '#4ab0c8';
  return row === 17 ? '#e8e0d0' : '#d8cfc0';
}

export function draw(font) {
  const frames = loop(N, (f) => {
    const cv = new Canvas(COLS, ROWS, BG);
    // The pavement and a few trees far behind.
    for (let x = 0; x < COLS; x++) cv.set(x, 34, x % 7 === 3 ? '.' : '_', '#4a525c');
    // A street behind them: building fronts, their windows.
    for (const [x0, w, top] of [[0, 12, 6], [12, 9, 3], [21, 14, 8], [35, 8, 4], [43, 13, 7], [56, 8, 2]]) {
      for (let x = x0; x < x0 + w; x++) cv.set(x, top, '_', '#3a4452');
      for (let y = top + 1; y < 34; y++) {
        cv.set(x0, y, '|', '#2c3440');
        for (let x = x0 + 2; x < x0 + w - 1; x += 3) if ((y - top) % 3 === 2) cv.set(x, y, (x + y) % 5 ? ':' : '#', (x + y) % 5 ? '#3e4a5a' : '#6a5a3a');
      }
    }
    // Where he looks: back at her for the first half, at his girlfriend for the second.
    const g = f % N;
    const look = g === 7 || g === 15 ? 'front' : g < 7 ? 'left' : 'right';

    // The walker, stepping.
    const wx = 1, wy = 13;
    put(cv, wx, wy, WALKER_TOP, walkerColor);
    put(cv, wx + 1, wy + WALKER_TOP.length, WALKER_LEGS[Math.floor(f / 4) % 2], '#e8b48a');
    // Her hair swings.
    const swing = Math.floor(f / 4) % 2;
    cv.set(wx + (swing ? 1 : 14), wy + 4, swing ? '(' : ')', '#8a4a24');
    text(cv, wx + 4, wy + 12, 'ASCII art', '#ffffff');

    // Him.
    const bx = 22, by = 11;
    put(cv, bx + 1, by, HEADS[look], headColor);
    put(cv, bx, by + 6, BOY, boyColor);
    text(cv, bx + 7, by + 9, 'Me', '#ffffff');
    if (look === 'left') {
      // A whistle drifting toward her.
      const k = f % 4;
      text(cv, bx - 2 - k, by + 3 - Math.floor(k / 2), k % 2 ? '~' : '°', '#9ad0ff');
      text(cv, bx - 1, by + 1, '~', '#6a90c0');
    }

    // Her, fuming when he looks away.
    const gx = 47, gy = 10;
    put(cv, gx, gy, GIRL, girlColor);
    text(cv, gx + 1, gy + 11, 'Pixel art', '#ffffff');
    if (look !== 'right') {
      const puff = f % 2;
      text(cv, gx + 1, gy - 2 + puff, puff ? '~' : '°', '#a0a8b0');
      text(cv, gx + 10, gy - 1 - puff, puff ? '°' : '~', '#a0a8b0');
      text(cv, gx + 5, gy - 3, f % 4 < 2 ? '!?' : '?!', '#ff6b5a');
    } else {
      // He looks back: she raises one eyebrow, and he tries a smile.
      text(cv, gx + 4, gy - 3, '...', '#a0a8b0');
    }
    return { ms: 125, cels: [cv] };
  });
  return { cols: COLS, rows: ROWS, font, layers: [{ name: 'street' }], frames };
}
