// Broadway Boogie Woogie (Mondrian, 1942-43), drawn from memory: a grid of yellow streets on a
// cream canvas, little squares of red, blue and grey running along them like cars, a few
// larger blocks parked between the streets.
import { Canvas } from '../project-text.mjs';
import { loop, rng } from '../glyph-kit.mjs';

export const meta = {
  title: 'Broadway Boogie Woogie',
  category: 'painting',
  rights: 'free',
  note: 'Les petits carrés rouges, bleus et gris roulent le long des rues jaunes comme des voitures dans la grille de Manhattan.',
};

const COLS = 64;
const ROWS = 36;
const FRAMES = 72;

const CREAM = '#ece6d6';
const CREAM_INK = '#d8d0bc';
const YELLOW = '#efc420';
const YELLOW_INK = '#a8820c';
const RED = '#c7322b';
const RED_INK = '#f2a69c';
const BLUE = '#2a4c9c';
const BLUE_INK = '#a9bdf0';
const GREY = '#b8b2a6';
const GREY_INK = '#5e584e';
const CARS = [[RED, RED_INK], [BLUE, BLUE_INK], [GREY, GREY_INK]];

// The streets: rows and columns of the grid. Two of the avenues stop short, as in the painting.
const STREETS_H = [{ y: 1, x0: 0, x1: 63 }, { y: 6, x0: 0, x1: 63 }, { y: 12, x0: 0, x1: 63 }, { y: 16, x0: 0, x1: 31 },
  { y: 21, x0: 0, x1: 63 }, { y: 27, x0: 21, x1: 63 }, { y: 31, x0: 0, x1: 63 }, { y: 34, x0: 0, x1: 63 }];
const STREETS_V = [{ x: 2, y0: 0, y1: 35 }, { x: 8, y0: 0, y1: 35 }, { x: 21, y0: 0, y1: 35 }, { x: 31, y0: 0, y1: 21 },
  { x: 41, y0: 0, y1: 35 }, { x: 50, y0: 0, y1: 35 }, { x: 58, y0: 0, y1: 35 }, { x: 61, y0: 12, y1: 35 }];

// Blocks parked between the streets: [x, y, w, h, color, inner color or null].
const BLOCKS = [
  [11, 8, 6, 3, BLUE, RED], [24, 2, 4, 3, RED, GREY], [44, 8, 4, 3, RED, null], [34, 14, 5, 6, BLUE, GREY],
  [12, 23, 5, 5, RED, YELLOW], [52, 23, 4, 3, GREY, BLUE], [44, 17, 3, 2, YELLOW, RED], [25, 29, 3, 2, BLUE, null],
  [4, 13, 2, 2, GREY, null], [53, 2, 3, 2, BLUE, RED],
];
const CAR_GLYPHS = ['o', '0', '@', '¤', 'ø', '°', '*', '®'];

// Cars: each runs along one street, one whole cell per frame. A street's loop is longer than
// the street (36 or 72 cells, both dividing the loop of 72 frames): past its end a car is out of
// sight, as if it had turned off, and comes back at the other end.
function makeCars() {
  const r = rng(11);
  const cars = [];
  const add = (street, horizontal) => {
    const len = horizontal ? street.x1 - street.x0 + 1 : street.y1 - street.y0 + 1;
    const lap = len > 36 ? 72 : 36;
    const n = Math.round(len / (horizontal ? 7 : 6));
    for (let i = 0; i < n; i++) {
      const [bg, fg] = CARS[Math.floor(r() * 3)];
      const size = horizontal && r() < 0.35 ? 2 : 1;
      cars.push({ street, horizontal, len, lap, p0: Math.round((i + r() * 0.6) * (lap / n)), dir: r() < 0.5 ? 1 : -1, size, bg, fg, ch: CAR_GLYPHS[Math.floor(r() * CAR_GLYPHS.length)] });
    }
  };
  STREETS_H.forEach((s) => add(s, true));
  STREETS_V.forEach((s) => add(s, false));
  return cars;
}

export function draw(font) {
  const cars = makeCars();
  const base = new Canvas(COLS, ROWS, CREAM);
  // A faint grain on the canvas.
  const r = rng(5);
  for (let y = 0; y < ROWS; y++) for (let x = 0; x < COLS; x++) if (r() < 0.05) base.set(x, y, r() < 0.5 ? '.' : "'", CREAM_INK);
  const isH = (x, y) => STREETS_H.some((s) => s.y === y && x >= s.x0 && x <= s.x1);
  const isV = (x, y) => STREETS_V.some((s) => s.x === x && y >= s.y0 && y <= s.y1);
  for (let y = 0; y < ROWS; y++) {
    for (let x = 0; x < COLS; x++) {
      const h = isH(x, y);
      const v = isV(x, y);
      if (h && v) base.set(x, y, '┼', YELLOW_INK, YELLOW);
      else if (h) base.set(x, y, '═', YELLOW_INK, YELLOW);
      else if (v) base.set(x, y, '║', YELLOW_INK, YELLOW);
    }
  }
  const inkOf = { [RED]: RED_INK, [BLUE]: BLUE_INK, [GREY]: GREY_INK, [YELLOW]: YELLOW_INK };
  for (const [bx, by, w, h, c, inner] of BLOCKS) {
    for (let y = by; y < by + h; y++) {
      for (let x = bx; x < bx + w; x++) {
        const corner = (x === bx || x === bx + w - 1) && (y === by || y === by + h - 1);
        const ch = corner ? (y === by ? (x === bx ? '┌' : '┐') : x === bx ? '└' : '┘') : y === by || y === by + h - 1 ? '─' : x === bx || x === bx + w - 1 ? '│' : ':';
        base.set(x, y, ch, inkOf[c], c);
      }
    }
    if (inner) {
      const ix = bx + Math.floor((w - 1) / 2);
      const iy = by + Math.floor((h - 1) / 2);
      base.set(ix, iy, '#', inkOf[inner], inner);
      if (w >= 5 && h >= 3) base.set(ix + 1, iy, '#', inkOf[inner], inner);
    }
  }

  const frames = loop(FRAMES, (f) => {
    const cv = base.clone();
    for (const car of cars) {
      const p = car.p0 + car.dir * f;
      for (let k = 0; k < car.size; k++) {
        const along = (((p + k) % car.lap) + car.lap) % car.lap;
        if (along >= car.len) continue;
        const x = car.horizontal ? car.street.x0 + along : car.street.x;
        const y = car.horizontal ? car.street.y : car.street.y0 + along;
        cv.set(x, y, car.ch, car.fg, car.bg);
      }
    }
    return { ms: 110, cels: [cv] };
  });
  return { cols: COLS, rows: ROWS, font, layers: [{ name: 'Broadway' }], frames };
}
