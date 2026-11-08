// The typewriter of The Shining, from memory: the sheet fills with the one sentence, typed a
// letter at a time in three layouts that repeat. At the end of a line the bell rings, the lever
// throws the carriage back and the sheet climbs one row. After three lines the page shows what
// it showed at the start, so the loop has no seam.
import { Canvas } from '../project-text.mjs';
import { BG, art, loop, stamp } from '../glyph-kit.mjs';

export const meta = {
  title: 'All work and no play',
  category: 'character',
  rights: 'protected',
  note: 'La phrase se tape lettre à lettre sur trois mises en page, la touche frappée s\'enfonce, la cloche sonne, le levier ramène le chariot et la feuille monte.',
};

const COLS = 64;
const ROWS = 36;
const SENTENCE = 'All work and no play makes Jack a dull boy.';
// Three layouts that repeat down the page.
const LINES = [
  { indent: 0, text: SENTENCE },
  { indent: 6, text: SENTENCE.toUpperCase() },
  { indent: 2, text: 'All  work and no play makes  Jack a dull boy.' },
];
const RETURN = 4; // frames of the carriage return at the end of a line
const lineFrames = LINES.map((l) => [...l.text].length + RETURN);
const N = lineFrames.reduce((a, b) => a + b, 0);

const PAPER_X = 4;
const PAPER_W = 56;
const TYPE_ROW = 20; // the row being typed, just above the platen
const INK = '#e5e7eb';
const PAPER_EDGE = '#9ca3af';
const METAL = '#94a3b8';
const BODY = '#64748b';
const KEY = '#cbd5e1';
const HOT = '#fde68a';

const KEYS = ['1234567890-', 'QWERTYUIOP', 'ASDFGHJKL;', 'ZXCVBNM,./'];
const KEY_X = [9, 11, 12, 14];
const KEY_Y = 27;

function text(cv, x, y, s, fg) {
  [...s].forEach((ch, i) => cv.set(x + i, y, ch, fg));
}

/** Where the loop stands at t: which line (counting from 0 at the start), how many letters. */
function at(t) {
  let k = t;
  for (let i = 0; i < LINES.length; i++) {
    if (k < lineFrames[i]) return { line: i, typed: Math.min(k + 1, [...LINES[i].text].length), back: k - [...LINES[i].text].length };
    k -= lineFrames[i];
  }
  throw new Error('past the loop');
}

function frame(f) {
  const t = f % N;
  const cv = new Canvas(COLS, ROWS, BG);
  const { line, typed, back } = at(t);
  // The sheet climbs one row when a carriage return starts; lines above the type row are the
  // finished ones, from the most recent upward, in the repeating order.
  const done = back >= 1; // the line already went up
  const current = done ? (line + 1) % LINES.length : line;
  const shown = done ? 0 : typed;
  // The sheet: its edges and the finished lines.
  for (let y = 0; y <= TYPE_ROW; y++) {
    cv.set(PAPER_X - 1, y, '|', PAPER_EDGE);
    cv.set(PAPER_X + PAPER_W, y, '|', PAPER_EDGE);
  }
  for (let up = 1; up <= TYPE_ROW; up++) {
    const l = LINES[(((current - up) % LINES.length) + LINES.length) % LINES.length];
    const y = TYPE_ROW - up;
    // Older lines fade a little toward the top of the sheet.
    const ink = up > 14 ? '#6b7280' : up > 8 ? '#9ca3af' : INK;
    text(cv, PAPER_X + 2 + l.indent, y, l.text, ink);
  }
  // The line being typed.
  const cur = LINES[current];
  const chars = [...cur.text].slice(0, shown);
  chars.forEach((ch, i) => cv.set(PAPER_X + 2 + cur.indent + i, TYPE_ROW, ch, i === shown - 1 ? '#ffffff' : INK));
  const head = PAPER_X + 2 + cur.indent + shown;
  let struck;

  // The platen and its knobs.
  text(cv, 2, 21, '(@)', METAL);
  text(cv, 59, 21, '(@)', METAL);
  text(cv, 5, 21, '='.repeat(54), BODY);
  text(cv, 5, 22, '¯'.repeat(54), '#475569');
  // The type guide over the platen, hot when a letter strikes.
  struck = !done && shown > 0 ? chars[shown - 1] : null;
  if (struck && struck !== ' ') {
    cv.set(head - 1, TYPE_ROW + 1, '^', HOT);
  } else {
    cv.set(head, TYPE_ROW + 1, '^', METAL);
  }

  // The carriage return lever: lies flat while typing, swings when the carriage returns.
  const lever = back >= 0 ? ['/', '|', '\\', '-'][Math.min(3, back)] : '-';
  cv.set(1, 20, lever === '-' ? '_' : lever, '#e2e8f0');
  text(cv, 0, 21, lever === '/' ? '/(' : '=(', '#e2e8f0');
  // The bell, at the start of the return.
  if (back === 0 || back === 1) {
    text(cv, 52, 22, back === 0 ? '* DING *' : '  ding  ', HOT);
  }

  // The body of the machine and the basket of type bars.
  stamp(cv, 3, 23, art(String.raw`
  /''''''''''''''''''''''''''''''''''''''''''''''''''''\
 /  \\\\\\\\\\\\\\\\\\\\\\\|||||||/////////////////////  \ `), BODY);
  // The keys: the struck one goes down.
  const press = struck ? struck.toUpperCase() : null;
  KEYS.forEach((row, r) => {
    [...row].forEach((k, i) => {
      const x = KEY_X[r] + i * 4;
      const y = KEY_Y + r * 2;
      const hot = press === k;
      text(cv, x, y, hot ? '{' + k + '}' : '(' + k + ')', hot ? HOT : KEY);
    });
  });
  const spaceHot = struck === ' ';
  text(cv, 20, 35, spaceHot ? '(________________)' : '[________________]', spaceHot ? HOT : KEY);
  cv.set(1, 26, '/', BODY);
  cv.set(62, 26, '\\', BODY);
  for (let y = 27; y < 35; y++) {
    cv.set(1 + Math.floor((y - 26) / 3), y, '/', BODY);
    cv.set(62 - Math.floor((y - 26) / 3), y, '\\', BODY);
  }
  return { ms: 65, cels: [cv] };
}

export function draw(font) {
  return { cols: COLS, rows: ROWS, font, layers: [{ name: 'typewriter' }], frames: loop(N, frame) };
}
