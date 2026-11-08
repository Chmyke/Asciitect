// Draft study: green rain of characters, the effect alone. Columns of glyphs fall without end;
// once per loop, drops land on the hidden word ASCIITECT, lock its letters in bright green, and
// the word holds before it crumbles back into the rain.
import { BG, loop, rng } from '../glyph-kit.mjs';
import { Canvas } from '../project-text.mjs';

export const meta = {
  title: 'Digital rain',
  category: 'meme',
  rights: 'free',
  note: 'Les colonnes de caractères tombent sans fin ; des gouttes écrivent ASCIITECT lettre par lettre, le mot tient puis se défait dans la pluie.',
};

const W = 64;
const H = 36;
const F = 80;
const MS = 80;

// Digits, capitals and Latin-1 signs: the rain of a machine that only knows its own font.
const RAIN = [...'0123456789ZXKEJ<>=*+:¦|ÆÐØÞßðþ¥£¢§µ¶±×÷¿¡¤«»Ç'];

// The word, in a five by seven dot matrix: each dot is one cell of the rain.
const LETTERS = {
  A: ['.###.', '#...#', '#...#', '#####', '#...#', '#...#', '#...#'],
  S: ['.####', '#....', '#....', '.###.', '....#', '....#', '####.'],
  C: ['.####', '#....', '#....', '#....', '#....', '#....', '.####'],
  I: ['#####', '..#..', '..#..', '..#..', '..#..', '..#..', '#####'],
  T: ['#####', '..#..', '..#..', '..#..', '..#..', '..#..', '..#..'],
  E: ['#####', '#....', '#....', '####.', '#....', '#....', '#####'],
};
const WORD = 'ASCIITECT';
const X0 = 2;
const Y0 = 14;

// Greens from the head of a drop to the end of its tail.
const TAIL = ['#f0fff2', '#a6ffbc', '#5bea86', '#3cc768', '#2a9e50', '#1e7a3d', '#155a2e', '#0f4021'];
const WORD_INK = ['#e9fff0', '#b9ffcb'];

const hash = (a, b, c) => {
  let h = Math.imul(a + 1, 73856093) ^ Math.imul(b + 1, 19349663) ^ Math.imul(c + 1, 83492791);
  h = Math.imul(h ^ (h >>> 13), 1274126177);
  return (h ^ (h >>> 16)) >>> 0;
};
const glyph = (x, y, c) => RAIN[hash(x, y, c) % RAIN.length];
// The dots of the word take the heavy glyphs of the rain, so that the letters read as strokes.
const HEAVY = [...'#@&%8BÆØ¶$'];

export function draw(font) {
  const r = rng(1999);
  // Drops: each comes back to its place after the loop (speed times F is a multiple of F).
  const drops = [];
  for (let x = 0; x < W; x++) {
    const n = r() < 0.35 ? 1 : r() < 0.8 ? 2 : 3;
    for (let k = 0; k < n; k++) drops.push({ x, o: Math.floor(r() * F), s: r() < 0.7 ? 1 : 2, len: 5 + Math.floor(r() * 11) });
  }
  // The cells of the word, each with the frame its writer drop reaches it and the frame it falls.
  const dots = new Map();
  const start = [];
  [...WORD].forEach((ch, i) => {
    LETTERS[ch].forEach((line, row) => {
      [...line].forEach((d, col) => {
        if (d !== '#') return;
        const x = X0 + i * 7 + col;
        dots.set(`${x},${Y0 + row}`, { x, y: Y0 + row, fall: 58 + Math.floor(r() * 14) });
      });
    });
  });
  for (let x = 0; x < W; x++) start[x] = 16 + Math.floor(r() * 12);

  const frames = loop(F, (f) => {
    const t = f % F;
    const rain = new Canvas(W, H, BG);
    const word = new Canvas(W, H);
    const shown = (x, y) => {
      const d = dots.get(`${x},${y}`);
      return d && t > start[x] + (y - Y0) && t < d.fall;
    };
    const wordUp = t > 20 && t < 66;
    for (const d of drops) {
      const head = ((d.o + d.s * t) % F) - 20;
      for (let k = 0; k <= d.len; k++) {
        const y = head - k;
        if (y < 0 || y >= H) continue;
        if (wordUp && y >= Y0 - 1 && y <= Y0 + 7) continue;
        const ink = TAIL[Math.min(TAIL.length - 1, Math.floor((k * TAIL.length) / (d.len + 1)))];
        const ch = k === 0 ? glyph(d.x, y, t) : glyph(d.x, y, 1000 + Math.floor(t / 4));
        rain.set(d.x, y, ch, k === 0 ? TAIL[0] : ink);
      }
    }
    // The writer drops: one per column of the word, its head reaching each dot in turn.
    for (let x = 0; x < W; x++) {
      const ys = [...dots.values()].filter((d) => d.x === x).map((d) => d.y);
      if (!ys.length) continue;
      const head = Y0 + (t - start[x]);
      if (head < 0 || head - 8 > H) continue;
      for (let k = 0; k <= 8; k++) {
        const y = head - k;
        if (y < 0 || y >= H || shown(x, y)) continue;
        rain.set(x, y, k === 0 ? glyph(x, y, t + 7) : glyph(x, y, 2000 + Math.floor(t / 3)), TAIL[Math.min(7, k)]);
      }
    }
    for (const d of dots.values()) {
      if (shown(d.x, d.y)) {
        const fresh = t - (start[d.x] + (d.y - Y0)) < 2;
        word.set(d.x, d.y, HEAVY[hash(d.x, d.y, 77) % HEAVY.length], fresh ? TAIL[0] : WORD_INK[(d.x + d.y) % 2]);
      } else if (t >= d.fall && t < d.fall + 4) {
        word.set(d.x, d.y, glyph(d.x, d.y, t), TAIL[3 + (t - d.fall)]);
      }
    }
    return { ms: MS, cels: [rain, word] };
  });
  return { cols: W, rows: H, font, layers: [{ name: 'Rain' }, { name: 'Word' }], frames };
}
