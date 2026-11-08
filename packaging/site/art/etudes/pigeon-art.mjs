// Is this a pigeon?, with a glyph for the butterfly: the young man in glasses holds out his hand
// toward a # that flutters by and wonders, in subtitles, whether it is art.
import { Canvas } from '../project-text.mjs';
import { BG, TAU, art as rawArt, loop, stamp } from '../glyph-kit.mjs';

export const meta = {
  title: 'Is this art?',
  category: 'meme',
  rights: 'protected',
  note: 'Le # bat des ailes et décrit un huit en laissant des étincelles, un reflet passe sur les lunettes, le sous-titre reste.',
};

const N = 24;
const COLS = 64;
const ROWS = 36;
const art = (t) => rawArt(t).filter((l) => l.length);
const text = (cv, x, y, s, fg) => [...s].forEach((ch, i) => cv.set(x + i, y, ch, fg));

function put(cv, x, y, lines, color) {
  lines.forEach((line, row) => {
    const a = line.search(/\S/);
    if (a < 0) return;
    for (let c = a; c < line.trimEnd().length; c++) cv.set(x + c, y + row, ' ');
  });
  stamp(cv, x, y, lines, color);
}

const MAN = art(String.raw`
            ___________
        _.-'///////////'-._
      .'///////////////////'.
     /////////////////////////\
    |///'   '/////' '/////////|
    |/'                 '/////|
    |  .-----.  .-----.   '///|
    |--| o   |--| o   |    \//|
    |  '-----'  '-----'     |/
    |       \               |
     \      _>              |
      \                    /
       \    .-~~-.        /
        '.              .'
          '-.________.-'
             |      |
        _____|      |______
      .'     \      /      '.
     /        \.__./         \
    /    |     |  |     |     \
   |     |     |  |     |      |
   |     |     |  |     |      |
`);

// The arm held out to the left, palm up.
const ARM = art(String.raw`
   ___
 _(_  '-._ ____________
(___.-'   |____________\
`);

// The wings open, half open, closed and half open again.
const WINGS = [
  rawArt(String.raw`
 .-. .-.
( \ V / )
 >--#--<
( / ^ \ )
 '-' '-'
`),
  rawArt(String.raw`

  (\ /)
  -=#=-
  (/ \)
`),
  rawArt(String.raw`

   \ /
  --#--
   / \
`),
];
const FLAP = [0, 1, 2, 1];

function manColor(ch, col, row) {
  if (row <= 5 && ch === '/') return '#3a4a78';
  if (row <= 5 && (ch === '_' || ch === '.' || ch === "'" || ch === '-')) return row <= 3 ? '#3a4a78' : '#f0c8a0';
  if (row >= 6 && row <= 8 && col >= 7 && col <= 21) return ch === 'o' ? '#ffffff' : '#a8b4c0';
  if (row >= 6 && row <= 8 && ch === '/') return '#3a4a78';
  if (row === 12 && col >= 12 && col <= 17) return '#c0605a';
  if (row <= 14) return '#f0c8a0';
  if (row === 15) return '#f0c8a0';
  return '#b08a5a';
}

export function draw(font) {
  const frames = loop(N, (f) => {
    const cv = new Canvas(COLS, ROWS, BG);
    const t = f / N;

    // The man, his arm out.
    const mx = 33, my = 7;
    put(cv, mx, my, MAN, manColor);
    put(cv, mx - 14, my + 17, ARM, (ch, col) => (col < 9 ? '#f0c8a0' : '#b08a5a'));
    // A glint runs across his glasses once per loop.
    const g = f % N;
    if (g < 12) {
      const gx = mx + 7 + g;
      if (gx !== mx + 12 && gx !== mx + 13) cv.set(gx, my + 6 + (g % 2), '*', '#ffffff');
    }

    // The butterfly: a figure of eight, wings beating.
    const bx = 13 + 9 * Math.sin(TAU * t);
    const by = 14 + 5 * Math.sin(TAU * 2 * t);
    // A trail of sparks along the path just behind it.
    for (let k = 1; k <= 5; k++) {
      const u = t - k * 0.025;
      const sx = Math.round(13 + 9 * Math.sin(TAU * u) + 1);
      const sy = Math.round(14 + 5 * Math.sin(TAU * 2 * u) + 1);
      cv.set(sx, sy, ['*', '+', '°', '.', '·'][k - 1], ['#fff1b8', '#ffd447', '#e8a838', '#a87828', '#6a5020'][k - 1]);
    }
    stamp(cv, Math.round(bx) - 4, Math.round(by) - 2, WINGS[FLAP[f % 4]], (ch) => (ch === '#' ? '#ffe066' : '=-'.includes(ch) ? '#ffc04a' : '#ff8a3a'));

    // The subtitle.
    const caption = 'Is this art?';
    const cx = Math.floor((COLS - caption.length) / 2);
    text(cv, cx, 33, caption, '#ffffff');
    return { ms: 90, cels: [cv] };
  });
  return { cols: COLS, rows: ROWS, font, layers: [{ name: 'scene' }], frames };
}
