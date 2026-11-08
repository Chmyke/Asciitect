// The white dress over the subway grate, from memory and as an evocation (no portrait): a
// pleated halter dress lifted by the draught of a passing train, the hands pressing it down,
// curls of hair, the grate breathing. The gust swells and falls on whole cycles of the loop.
import { Canvas } from '../project-text.mjs';
import { BG, TAU, loop, mix, rng, trace } from '../glyph-kit.mjs';

export const meta = {
  title: 'Dress over the grate',
  category: 'character',
  rights: 'protected',
  note: 'La robe plissée se soulève et retombe au souffle de la grille, les plis ondulent, les mains la retiennent, des bouffées montent du métro.',
};

const COLS = 64;
const ROWS = 36;
const N = 32;
const CX = 32;
const WAIST = 15;
const GRATE = 31;

const P = {
  dress: '#f8fafc', dressShade: '#cbd5e1', dressDeep: '#94a3b8', skin: '#f2c9a5', skinShade: '#c99a74',
  hair: '#fde68a', hairDeep: '#d9a93a', lips: '#e11d48', shoe: '#f1f5f9', grate: '#64748b', grateDim: '#334155',
  air: '#7dd3fc', bulb: '#fde047', bulbOff: '#713f12', street: '#1e293b',
};

function text(cv, x, y, s, fg) {
  [...s].forEach((ch, i) => { if (ch !== ' ') cv.set(x + i, y, ch, fg); });
}

/** A straight stroke, one cell per row where it climbs, one per column where it runs. */
function line(cv, a, b, color, flat = null) {
  const [dx, dy] = [b[0] - a[0], b[1] - a[1]];
  if (Math.abs(dy) >= Math.abs(dx)) {
    const n = Math.max(1, Math.round(Math.abs(dy)));
    const s = dx / (dy || 1e-9);
    const ch = Math.abs(s) < 0.3 ? '|' : s > 0 ? '\\' : '/';
    for (let i = 0; i <= n; i++) cv.set(Math.round(a[0] + (dx * i) / n), Math.round(a[1] + (dy * i) / n), ch, color);
  } else {
    const n = Math.max(1, Math.round(Math.abs(dx)));
    const s = dy / dx;
    for (let i = 0; i <= n; i++) {
      const y = a[1] + (dy * i) / n;
      const ch = Math.abs(s) > 0.45 ? (s > 0 ? '\\' : '/') : flat ?? (y - Math.floor(y) < 0.5 ? '-' : '_');
      cv.set(Math.round(a[0] + (dx * i) / n), Math.round(y), ch, color);
    }
  }
}

function frame(f) {
  const t = (f + 4) % N; // the poster frame shows the dress at its highest
  const u = t / N;
  const cv = new Canvas(COLS, ROWS, BG);
  // The gust: swells twice per loop.
  const g = 0.5 + 0.5 * Math.sin(TAU * u * 2);

  // Marquee bulbs far behind, chasing.
  for (let x = 2; x < COLS - 2; x += 2) {
    const on = (x / 2 + t) % 4 === 0;
    cv.set(x, 0, on ? '*' : '·', on ? P.bulb : P.bulbOff);
  }
  for (let x = 1; x < COLS - 1; x++) cv.set(x, 1, '¯', P.street);
  // The pavement and the grate.
  for (let x = 0; x < COLS; x++) cv.set(x, GRATE - 1, '_', P.street);
  for (let y = GRATE; y < GRATE + 3; y++) {
    for (let x = 14; x < 50; x++) {
      const edge = x === 14 || x === 49;
      cv.set(x, y, edge ? '|' : (x - 14) % 3 === 0 ? '|' : y === GRATE + 1 ? '=' : '-', edge ? P.grate : P.grateDim);
    }
  }
  for (let x = 0; x < COLS; x++) if (x < 14 || x > 49) cv.set(x, GRATE + 1, x % 7 === 3 ? '.' : ' ', P.street);

  // Draught rising out of the grate.
  const air = rng(5);
  for (let i = 0; i < 26; i++) {
    const x0 = 15 + air() * 34;
    const speed = 1 + Math.floor(air() * 2);
    const phase = air();
    const life = 12;
    const k = ((t * speed) / N * 2 + phase) % 1; // whole turns per loop
    const y = GRATE - 1 - k * life;
    const x = x0 + Math.sin(TAU * (k + phase)) * 1.5 + (x0 - CX) * k * 0.4;
    const ch = k < 0.3 ? "'" : k < 0.6 ? (x > CX ? ')' : '(') : k < 0.85 ? '~' : '.';
    cv.set(Math.round(x), Math.round(y), ch, mix(P.air, BG, 0.3 + k * 0.6));
  }

  // The legs, under the dress: one straight, one knee turned in.
  line(cv, [CX - 2, 19], [CX - 2, GRATE - 2], P.skin);
  line(cv, [CX + 2, 19], [CX + 1, 24], P.skin);
  line(cv, [CX + 1, 25], [CX + 3, GRATE - 2], P.skin);
  text(cv, CX - 4, GRATE - 1, '_/|', P.shoe);
  text(cv, CX + 3, GRATE - 1, '|\\_', P.shoe);

  // The skirt, blown up into a tulip: sides lifted toward the shoulders, front held down.
  const W = 7 + 7 * g;
  const flutter = (s) => 0.5 * Math.sin(TAU * (u * 4 + s * 2));
  const front = (s) => {
    const yf = WAIST + 6.5;
    const ys = WAIST + 4 - 10 * g;
    return [CX + s * W, yf + (ys - yf) * Math.abs(s) ** 1.5 + flutter(s)];
  };
  // The back of the skirt, lifted behind her: its edge is an arc above the waist.
  const back = (s) => {
    const yb = WAIST + 2 - 6 * g;
    const ys = WAIST + 4 - 10 * g;
    return [CX + s * (W + 1), yb + (ys - yb) * Math.abs(s) ** 2 + flutter(-s)];
  };
  const fan = (edge, colors, n) => {
    for (let i = 0; i <= n; i++) {
      const s = -1 + (2 * i) / n;
      const a = [CX + s * 2.4, WAIST + 0.5];
      const h = edge(s);
      const pts = Array.from({ length: 60 }, (_, k) => [a[0] + (h[0] - a[0]) * (k / 59), a[1] + (h[1] - a[1]) * (k / 59)]);
      for (const c of trace(pts)) cv.set(c.x, c.y, c.ch, colors[i % colors.length]);
    }
    const pts = Array.from({ length: 240 }, (_, i) => edge(-1 + (2 * i) / 239));
    for (const c of trace(pts)) cv.set(c.x, c.y, c.ch === '-' || c.ch === '¯' || c.ch === '_' ? '~' : c.ch, colors[0]);
  };
  if (g > 0.2) fan(back, [P.dressShade, P.dressDeep], 10);
  fan(front, [P.dress, P.dressShade, P.dress, P.dressDeep], 14);

  // The bodice: a halter tied at the neck.
  for (let y = 10; y < WAIST; y++) {
    const half = [2, 3, 3, 2, 2][y - 10];
    for (let x = CX - half; x <= CX + half; x++) {
      const edge = x === CX - half || x === CX + half;
      cv.set(x, y, edge ? (x < CX ? '(' : ')') : y === 10 ? 'v' : (x + y) % 2 ? ':' : '.', edge ? P.dress : P.dressShade);
    }
  }
  text(cv, CX - 3, WAIST, '`-===-´', P.dress);
  // Shoulders and arms, bare, reaching down to press the front of the dress.
  line(cv, [CX - 1, 9], [CX - 4, 9.6], P.skin, '_');
  line(cv, [CX + 1, 9], [CX + 4, 9.6], P.skin, '_');
  const reach = 1.5 * g;
  const hands = [[CX - 2, 18 + reach], [CX + 2, 18 + reach]];
  line(cv, [CX - 4, 10], [CX - 6, 14], P.skin);
  line(cv, [CX + 4, 10], [CX + 6, 14], P.skin);
  line(cv, [CX - 6, 15], hands[0], P.skin);
  line(cv, [CX + 6, 15], hands[1], P.skin);
  hands.forEach(([x, y]) => cv.set(Math.round(x), Math.round(y) + 1, 'w', P.skin));

  // The head, no portrait: a crown of blonde curls round an open face, eyes half shut under
  // arched brows, the beauty mark, a red mouth open in a laugh. Each line has its paint below
  // it: h hair, d deep hair, b brow, e eye, s skin, m mark, l lips.
  const HEAD = [
    '  .@o@o@.  ', '  hdhdhdh  ',
    ' @6~   ~9@ ', ' hhb   bhh ',
    '@o -   - o@', 'dh e   e hd',
    '@6(  , .)9@', 'dhs  s mshd',
    ' @ \\ o / @ ', ' d s l s d ',
    '    `-´    ', '    sss    ',
  ];
  const HEAD_PAINT = { h: P.hair, d: P.hairDeep, b: P.hairDeep, e: '#8b5e3c', s: P.skin, m: '#a0522d', l: P.lips };
  // The curls stir with the draught, one curl at a time, a whole turn of them per loop.
  const stir = Math.floor(u * 8);
  for (let r = 0; r < HEAD.length; r += 2) {
    [...HEAD[r]].forEach((ch, i) => {
      if (ch === ' ') return;
      const paint = HEAD[r + 1][i];
      const curl = (paint === 'h' || paint === 'd') && (i + r) % 8 === stir;
      cv.set(CX - 5 + i, 2 + r / 2, curl ? (ch === '@' ? 'o' : '@') : ch, HEAD_PAINT[paint]);
    });
  }
  cv.set(CX, 8, '|', P.skin);
  // A curl lifted by the draught.
  cv.set(CX + 6, 3 + (t % 16 < 8 ? 0 : 1), '~', P.hair);
  return { ms: 90, cels: [cv] };
}

export function draw(font) {
  return { cols: COLS, rows: ROWS, font, layers: [{ name: 'grate' }], frames: loop(N, frame) };
}
