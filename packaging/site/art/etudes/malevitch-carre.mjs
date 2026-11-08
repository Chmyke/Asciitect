// Black Square (Malevich, 1915): the square, all of one glyph, on a cracked cream canvas in a
// frame; under it a caption types itself, then a footnote, then both are erased.
import { Canvas } from '../project-text.mjs';
import { BG, loop, mix, rng, clamp } from '../glyph-kit.mjs';

export const meta = {
  title: 'Black Square',
  category: 'painting',
  rights: 'free',
  note: 'Le carré tient en un seul glyphe ; la légende se tape, avoue le glyphe, puis s\'efface, un reflet glisse sur le carré.',
};

const COLS = 64;
const ROWS = 36;
const FRAMES = 80;
const CANVAS = { x: 16, y: 2, w: 32, h: 25 };
const SQUARE = { x: 22, y: 6, w: 20, h: 17 };
const CREAM = '#ddd3bb';
const LINES = [
  { y: 30, text: 'Kazimir Malevich, Black Square, 1915.', fg: '#e8e2d4', from: 4, speed: 1.5 },
  { y: 32, text: 'Redrawn with exactly 1 glyph: #', fg: '#9aa3ad', from: 34, speed: 1.5 },
];

/** The cracks of the old paint: a fixed web of short strokes, cream on cream, black on black. */
function cracks() {
  const r = rng(1915);
  const marks = [];
  for (let i = 0; i < 90; i++) {
    const x = CANVAS.x + 1 + Math.floor(r() * (CANVAS.w - 2));
    const y = CANVAS.y + 1 + Math.floor(r() * (CANVAS.h - 2));
    marks.push({ x, y, ch: "`.,'-~_/\\;:"[Math.floor(r() * 11)] });
  }
  return marks;
}

export function draw(font) {
  const web = cracks();
  const frames = loop(FRAMES, (f) => {
    const n = f % FRAMES;
    const cv = new Canvas(COLS, ROWS, BG);
    // The frame: a double line of box glyphs in old gold.
    const gold = '#a8874d';
    const { x: fx, y: fy, w: fw, h: fh } = CANVAS;
    for (let x = fx - 1; x <= fx + fw; x++) {
      cv.set(x, fy - 1, '═', gold);
      cv.set(x, fy + fh, '═', gold);
    }
    for (let y = fy - 1; y <= fy + fh; y++) {
      cv.set(fx - 1, y, '║', gold);
      cv.set(fx + fw, y, '║', gold);
    }
    cv.set(fx - 1, fy - 1, '╔', gold);
    cv.set(fx + fw, fy - 1, '╗', gold);
    cv.set(fx - 1, fy + fh, '╚', gold);
    cv.set(fx + fw, fy + fh, '╝', gold);
    // The canvas, cream, a little darker toward the edges, its cracks.
    for (let y = fy; y < fy + fh; y++) {
      for (let x = fx; x < fx + fw; x++) {
        const edge = Math.min(x - fx, fx + fw - 1 - x, y - fy, fy + fh - 1 - y);
        cv.set(x, y, ' ', null, mix('#b9ab8c', CREAM, clamp(edge / 3, 0, 1)));
      }
    }
    for (const m of web) cv.set(m.x, m.y, m.ch, '#a99a7a');
    // The square, every cell the one glyph. A sheen sweeps
    // across it once, when the footnote names the glyph.
    const sweep = (n - 56) * 3;
    for (let y = SQUARE.y; y < SQUARE.y + SQUARE.h; y++) {
      for (let x = SQUARE.x; x < SQUARE.x + SQUARE.w; x++) {
        const d = Math.abs(x - SQUARE.x + (y - SQUARE.y) - sweep);
        const lit = n >= 56 && n < 70 ? clamp(1 - d / 3, 0, 1) : 0;
        cv.set(x, y, '#', mix('#25272b', '#9da2aa', lit), '#0d0d0e');
      }
    }
    // The caption types, the footnote follows, a cursor blinks, then all goes in a few frames.
    let cursor = null;
    for (const line of LINES) {
      const typed = clamp(Math.floor((n - line.from) * line.speed), 0, line.text.length);
      const shown = n >= 72 ? 0 : typed;
      [...line.text.slice(0, shown)].forEach((ch, i) => cv.set(5 + i, line.y, ch, line.fg));
      if (n >= line.from && n < 72) cursor = { x: 5 + shown, y: line.y };
    }
    if (cursor && Math.floor(n / 3) % 2 === 0) cv.set(cursor.x, cursor.y, '_', '#e8e2d4');
    return { ms: 100, cels: [cv] };
  });
  return { cols: COLS, rows: ROWS, font, layers: [{ name: 'Square' }], frames };
}
