// Conway's Game of Life: Gosper's glider gun firing, period 30. The board is simulated much
// larger than the view and far from its edges the cells are cleared, so the gliders fly out of
// the picture and never come back: once the stream fills the view, the view repeats every 30
// generations exactly, and the loop is those 30.
import { Canvas } from '../project-text.mjs';
import { BG, loop, mix } from '../glyph-kit.mjs';

export const meta = {
  title: "Conway's Game of Life",
  category: 'character',
  rights: 'free',
  note: 'Le canon à planeurs de Gosper tire toutes les 30 générations ; les planeurs filent en diagonale et sortent par le bord, les cellules mortes laissent une traînée qui s’éteint.',
};

const COLS = 64;
const ROWS = 36;
const PERIOD = 30;
// The simulated board, with the view at (OX, OY) inside it.
const SW = 140;
const SH = 110;
const OX = 10;
const OY = 10;
const GUN = [
  '........................O...........',
  '......................O.O...........',
  '............OO......OO............OO',
  '...........O...O....OO............OO',
  'OO........O.....O...OO..............',
  'OO........O...O.OO....O.O...........',
  '..........O.....O.......O...........',
  '...........O...O....................',
  '............OO......................',
];
const GX = 3;
const GY = 4;

const C = {
  born: '#d2ffb0', young: '#8be36b', old: '#3fb950', still: '#2ea0a0', trail: '#5a7a46', grid: '#1a222c',
  title: '#e6edf3', text: '#7d8590', number: '#ffd23f',
};

function step(cells) {
  const next = new Uint8Array(SW * SH);
  for (let y = 1; y < SH - 1; y++) {
    for (let x = 1; x < SW - 1; x++) {
      let n = 0;
      for (let dy = -1; dy <= 1; dy++) for (let dx = -1; dx <= 1; dx++) if (dx || dy) n += cells[(y + dy) * SW + x + dx];
      const alive = cells[y * SW + x];
      next[y * SW + x] = n === 3 || (alive && n === 2) ? 1 : 0;
    }
  }
  // The sink: far outside the view, gliders are wiped before they reach the edge.
  for (let y = 0; y < SH; y++) for (let x = 0; x < SW; x++) if (x > OX + COLS + 25 || y > OY + ROWS + 25) next[y * SW + x] = 0;
  return next;
}

/** The generations of one period, each with how long every cell has been alive or dead. */
function history() {
  let cells = new Uint8Array(SW * SH);
  GUN.forEach((line, y) => [...line].forEach((ch, x) => ch === 'O' && (cells[(OY + GY + y) * SW + OX + GX + x] = 1)));
  const age = new Uint16Array(SW * SH);
  const gens = [];
  // Long enough for the stream to cross the view and the ages to settle, then a whole number of periods.
  const warm = PERIOD * 12;
  for (let g = 0; g < warm + PERIOD; g++) {
    if (g >= warm) gens.push({ cells, age: age.slice() });
    const next = step(cells);
    for (let i = 0; i < next.length; i++) age[i] = next[i] === cells[i] ? Math.min(age[i] + 1, 40) : 0;
    cells = next;
  }
  return gens;
}

const LIVE = ['o', 'O', '0', '@', '#'];
const DEAD = ['*', '+', ';', ':', '.', '`'];

function write(cv, x, y, text, color) {
  [...text].forEach((ch, i) => cv.set(x + i, y, ch, color));
}

export function draw(font) {
  const gens = history();
  const frames = loop(PERIOD, (f) => {
    const { cells, age } = gens[f % PERIOD];
    const cv = new Canvas(COLS, ROWS, BG);
    for (let y = 0; y < ROWS; y++) {
      for (let x = 0; x < COLS; x++) {
        if (x % 4 === 0 && y % 4 === 0) cv.set(x, y, '·', C.grid);
        const i = (OY + y) * SW + OX + x;
        const a = age[i];
        if (cells[i]) {
          const k = a >= 30 ? 4 : a >= 6 ? 3 : a >= 3 ? 2 : a;
          cv.set(x, y, LIVE[k], k === 4 ? C.still : mix(C.born, C.old, k / 3));
        } else if (a < DEAD.length) {
          // A cell that died a few generations ago still glows, fainter each time.
          cv.set(x, y, DEAD[a], mix(C.trail, '#1c2618', a / DEAD.length));
        }
      }
    }
    write(cv, 30, 1, "CONWAY'S GAME OF LIFE", C.title);
    write(cv, 30, 2, 'Gosper glider gun', C.text);
    write(cv, 1, 33, 'generation', C.text);
    write(cv, 12, 33, String(f % PERIOD).padStart(2, '0'), C.number);
    write(cv, 15, 33, '/ period 30', C.text);
    return { ms: 110, cels: [cv] };
  });
  return { cols: COLS, rows: ROWS, font, layers: [{ name: 'life' }], frames };
}
