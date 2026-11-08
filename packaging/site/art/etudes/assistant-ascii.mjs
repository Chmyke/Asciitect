// Draft study: an office assistant of our own, a paperclip with big eyes, that pops up while
// someone draws a cat in characters. It blinks, its bubble types its offer letter by letter,
// the answer is "Just let me draw", and it shrinks back, a little hurt, until next time.
import { BG, art, loop } from '../glyph-kit.mjs';
import { Canvas } from '../project-text.mjs';

export const meta = {
  title: 'Helpful paperclip',
  category: 'meme',
  rights: 'free',
  note: "Le trombone cligne des yeux, sa bulle s'écrit lettre à lettre, deux boutons apparaissent, « Just let me draw » est cliqué et il repart vexé.",
};

const W = 64;
const H = 36;
const F = 120;
const MS = 70;

const MESSAGE = ["It looks like you're drawing", 'ASCII art. Would you like help?'];
const YES = '[ Yes, please ]';
const NO = '[ Just let me draw ]';
const TYPE_FROM = 12;
const TYPED = MESSAGE.join('').length;
const BUTTONS = TYPE_FROM + TYPED + 3;
const CLICK = BUTTONS + 22;
const GONE = CLICK + 7;
// The loop starts with the offer typed and both buttons out, so that its first image shows
// the paperclip at work.
const START = BUTTONS + 8;

// The paperclip: an outer loop of wire, an inner one, the end of the wire inside.
const CLIP = art(String.raw`
     .-------.
    / .-----. \
   / /       \ \
  | |         | |
  | |   .-.   | |
  | |   | |   | |
  | |   | |   | |
  | |   | |   | |
  | |   | |   | |
  | |   | |   | |
  | |   | |   | |
  | |    \_/  | |
  | |         | |
  |  \       /  |
  |   '-----'   |
   \           /
    '---------'`);
const CX = 46;
const CY = 17;

// The cat being drawn, bottom left, with the caret of whoever draws it.
const CAT = art(String.raw`
 /\_/\
( o.o )
 > ^ <
  " "`);

function text(cv, x, y, s, ink) {
  [...s].forEach((ch, i) => ch !== ' ' && cv.set(x + i, y, ch, ink));
}

function box(cv, x0, y0, x1, y1, ink) {
  for (let x = x0 + 1; x < x1; x++) {
    cv.set(x, y0, '─', ink);
    cv.set(x, y1, '─', ink);
  }
  for (let y = y0 + 1; y < y1; y++) {
    cv.set(x0, y, '│', ink);
    cv.set(x1, y, '│', ink);
  }
  cv.set(x0, y0, '╭', ink);
  cv.set(x1, y0, '╮', ink);
  cv.set(x0, y1, '╰', ink);
  cv.set(x1, y1, '╯', ink);
}

/** The face of the paperclip at frame t: two eyes of three rows (open, shut, where they
 * look) and the brows above them. */
function face(t) {
  const blink = [5, 6, 40, 41, CLICK + 12, CLICK + 13, F - 8, F - 7].includes(t);
  const hurt = t >= CLICK + 3 && t < F - 10;
  const hopeful = t >= 8 && t < CLICK;
  const look = hurt ? 3 : t >= TYPE_FROM && t < CLICK ? 0 : 2;
  const pupil = hurt ? 'o' : '@';
  const mid = blink ? '(----)' : '(' + ' '.repeat(look) + pupil + ' '.repeat(3 - look) + ')';
  const eye = [' .--. ', mid, " '--' "];
  if (blink) eye[0] = '      ';
  const brows = hurt ? ['\\__', '__/'] : hopeful && t % 12 < 6 ? ['/~~\\', '/~~\\'] : [' -- ', ' -- '];
  return { eye, brows, lift: hopeful && t % 12 < 6 ? 1 : 0 };
}

export function draw(font) {
  const frames = loop(F, (f) => {
    const t = (f + START) % F;
    const cv = new Canvas(W, H, BG);
    // The drawing in progress and its caret.
    CAT.forEach((line, row) => {
      [...line].forEach((ch, col) => {
        if (ch !== ' ') cv.set(4 + col, 27 + row, ch, ch === 'o' ? '#7ee787' : ch === '^' ? '#ff7b72' : '#e3b341');
      });
    });
    if (t % 10 < 5) cv.set(12, 30, '_', '#c9d1d9');
    text(cv, 3, 33, 'cat.asciitect', '#484f58');

    // The paperclip, lit from the left.
    CLIP.forEach((line, row) => {
      [...line].forEach((ch, col) => {
        if (ch === ' ') return;
        const lit = col < 5 ? '#e6edf3' : col < 9 ? '#b8c4d6' : '#7d8ba1';
        cv.set(CX + col, CY + row, ch, lit);
      });
    });
    // Its eyes sit on top of the wire.
    const { eye, brows, lift } = face(t);
    eye.forEach((line, row) => {
      for (const ex of [CX + 2, CX + 9]) {
        [...line].forEach((ch, col) => {
          if (ch !== ' ') cv.set(ex + col, CY - 2 + row, ch, ch === '@' || ch === 'o' ? '#ffffff' : '#9fb0c4');
          else cv.set(ex + col, CY - 2 + row, ' ');
        });
      }
    });
    text(cv, CX + 3, CY - 3 - lift, brows[0], '#c9d1d9');
    text(cv, CX + 10, CY - 3 - lift, brows[1], '#c9d1d9');

    // The bubble, from its pop to the click that sends it away.
    if (t >= 8 && t < GONE) {
      const ink = '#e3b341';
      box(cv, 2, 3, 44, 15, ink);
      // Its tail points down to the paperclip.
      cv.set(39, 15, ' ', null);
      cv.set(40, 15, ' ', null);
      cv.set(38, 15, '╯', ink);
      cv.set(41, 15, '╰', ink);
      cv.set(40, 16, '\\', ink);
      cv.set(42, 16, '\\', ink);
      cv.set(41, 17, '\\', ink);
      cv.set(43, 17, '`', ink);
      cv.set(44, 18, '.', ink);
      cv.set(4, 4, '?', '#58a6ff');
      text(cv, 6, 4, 'Assistant', '#58a6ff');
      let left = Math.max(0, t - TYPE_FROM + 1);
      MESSAGE.forEach((line, i) => {
        const shown = line.slice(0, left);
        left -= shown.length;
        text(cv, 5, 6 + i * 2, shown, '#f0f6fc');
        if (shown.length && shown.length < line.length && left === 0 && t < BUTTONS) cv.set(5 + shown.length, 6 + i * 2, '_', '#58a6ff');
      });
      if (t >= BUTTONS) {
        const pressed = t >= CLICK;
        text(cv, 6, 12, YES, '#8b949e');
        text(cv, 23, 12, NO, pressed ? '#3fb950' : '#c9d1d9');
        if (pressed) {
          cv.set(22, 12, '>', '#3fb950');
          cv.set(23 + NO.length, 12, '<', '#3fb950');
        }
        // The pointer of the one who answers, coming to the second button.
        const k = Math.min(1, (t - BUTTONS) / 18);
        const px = Math.round(30 + (34 - 30) * k);
        const py = Math.round(26 - (26 - 13) * k);
        cv.set(px, py, '^', '#ffffff');
        cv.set(px, py + 1, '|', '#ffffff');
      }
    }
    return { ms: MS, cels: [cv] };
  });
  return { cols: W, rows: H, font, layers: [{ name: 'Screen' }], frames };
}
