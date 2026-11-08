// A gentle painter with a great round head of curls paints a happy little tree on his easel,
// glyph by glyph, then sweeps the canvas clean to paint it again. An evocation, not a portrait.
import { Canvas } from '../project-text.mjs';
import { BG, art as rawArt, loop, stamp, trace } from '../glyph-kit.mjs';

export const meta = {
  title: 'Happy little glyphs',
  category: 'meme',
  rights: 'protected',
  note: 'Le pinceau suit l’arbre qui pousse sur la toile, tronc puis étages d’aiguilles et étoile, puis un grand coup de brosse efface tout pour recommencer.',
};

const N = 32;
const COLS = 64;
const ROWS = 36;
const art = (t) => rawArt(t).filter((l) => l.length);
const text = (cv, x, y, s, fg) => [...s].forEach((ch, i) => cv.set(x + i, y, ch, fg));
const hash = (x, y) => {
  let h = Math.imul(x * 374761393 + y * 668265263, 1274126177) >>> 0;
  h ^= h >>> 13;
  return (Math.imul(h, 1103515245) >>> 0) / 4294967296;
};

// The easel's canvas: its frame, and where the ground of the painting lies.
const CX0 = 37, CX1 = 62, CY0 = 5, CY1 = 27;
const GROUND = 23;

// The tree, top down; the trunk comes first, then the tiers from the bottom up, the star last.
const TREE = art(String.raw`
     *
    /^\
   /^*^\
   /^^^\
  /^^^^^\
 /^^*^^^^\
  /^^^^^\
 /^^^^^*^\
/^^^^^^^^^\
    |||
    |||
`);
const TX = 47, TY = GROUND - TREE.length;

const PALETTE = art(String.raw`
  .-~~~~~-.
 / o  *  ° \
|  °  o   ()|
 \ *  °  o /
  '-.___.-'
`);
const DABS = ['#e84a3a', '#ffd447', '#3a8ae8', '#4ac860', '#f4f4f4', '#8a4ac8'];

function painting(cv, g) {
  // Sky and two soft mountains, always there.
  for (let x = CX0 + 1; x < CX1; x++) {
    const h = Math.min(11 + Math.abs(x - 44) * 0.7, 13 + Math.abs(x - 56) * 0.8);
    const top = Math.round(h);
    for (let y = top; y < GROUND; y++) {
      if (y === top) {
        const slope = Math.min(11 + Math.abs(x + 1 - 44) * 0.7, 13 + Math.abs(x + 1 - 56) * 0.8) - h;
        cv.set(x, y, slope < -0.3 ? '/' : slope > 0.3 ? '\\' : '^', y < 15 ? '#f0f4ff' : '#8aa0c0');
      } else if ((x + y) % 3 === 0) cv.set(x, y, y < 16 ? ':' : '.', '#4a5a78');
    }
    cv.set(x, GROUND, (x % 4) === 1 ? ',' : '_', '#5aa04a');
    if ((x * 7) % 5 === 0) cv.set(x, GROUND + 1, '"', '#3a7a3a');
  }
  text(cv, CX0 + 3, CY0 + 2, '~~', '#c8d4e8');
  text(cv, CX0 + 15, CY0 + 3, '~~~', '#c8d4e8');

  // How much of the tree is painted at step g, from the trunk up.
  const order = [9, 10, 8, 7, 6, 5, 4, 3, 2, 1, 0];
  const grown = g < 4 ? 0 : g < 20 ? Math.min(order.length, Math.floor((g - 4) * 0.75) + 1) : order.length;
  const wipe = g >= 26 ? (g - 25) * 5 : -1; // columns of the canvas wiped so far
  let tip = null;
  for (let k = 0; k < grown; k++) {
    const row = order[k];
    [...TREE[row]].forEach((ch, col) => {
      if (ch === ' ') return;
      const x = TX + col, y = TY + row;
      if (wipe >= 0 && x - CX0 <= wipe) return;
      const fg = ch === '|' ? '#8a5a2b' : ch === '*' ? (row === 0 ? '#ffe066' : '#c8f0a0') : row < 4 ? '#7ad070' : row < 6 ? '#4ab05a' : '#2e8a48';
      cv.set(x, y, ch, fg);
    });
    tip = [TX + 5, TY + row];
  }
  if (row10(g)) tip = [TX + 5, TY + 10];
  if (wipe >= 0) {
    // The sweep of the big brush, top to bottom of the canvas.
    const sx = CX0 + wipe;
    for (let y = CY0 + 1; y < CY1; y++) {
      for (let x = CX0 + 1; x < Math.min(sx, CX1); x++) {
        if (y > GROUND + 1) continue;
      }
      if (sx < CX1) cv.set(sx, y, y % 2 ? '\\' : '|', '#c8b8a0');
      if (sx - 1 > CX0 && sx - 1 < CX1) cv.set(sx - 1, y, '~', '#7a6a5a');
    }
    tip = [Math.min(sx, CX1 - 1), 14];
  }
  return tip ?? [TX + 5, GROUND - 1];
}
const row10 = (g) => g >= 4 && g < 5;

function painter(cv) {
  // The curls: an oval of round glyphs, the face left open.
  const curls = ['@', 'o', 'O', '&', '%', '8', 'c', 'e', '°', 'Q'];
  const browns = ['#6a3a1c', '#8a4e26', '#a8622e', '#5a3018'];
  for (let y = 4; y < 22; y++) {
    for (let x = 0; x < 30; x++) {
      const hair = ((x - 14) / 12.5) ** 2 + ((y - 11) / 7.2) ** 2 < 1;
      const face = ((x - 14) / 5.8) ** 2 + ((y - 13) / 4.6) ** 2 < 1 && y >= 9;
      const beard = ((x - 14) / 6.5) ** 2 + ((y - 15.5) / 3.2) ** 2 < 1 && y >= 14;
      if ((hair && !face) || (beard && !(y === 15 && x >= 12 && x <= 16))) {
        if (hash(x, y) < 0.18) continue;
        cv.set(x, y, curls[Math.floor(hash(y, x) * curls.length)], browns[Math.floor(hash(x + 3, y) * browns.length)]);
      }
    }
  }
  const SKIN = '#e8b48a';
  stamp(cv, 9, 10, art(String.raw`
 _       _
 ^       ^
     )
    (_
  '.___.'
`), (ch, col, row) => (row === 0 ? '#a8622e' : row === 1 ? '#fff0e0' : row === 4 ? '#c0504a' : SKIN));
  cv.set(8, 12, '(', SKIN);
  cv.set(20, 12, ')', SKIN);
  // Shirt and shoulders.
  stamp(cv, 3, 19, art(String.raw`
       \  \_/  /
   .----\     /----.
  /      \   /      \
 /    .   \ /   .    \
|    /|    V    |\    |
|   / |         | \   |
`), '#8ab8e0');
  stamp(cv, 4, 25, art(String.raw`
  |  |         |  |
  |  |   . .   |  |
  |  |         |  |
  |  |_________|  |
`), '#8ab8e0');
  stamp(cv, 0, 26, PALETTE, (ch, col, row) => ('o*°()'.includes(ch) ? DABS[(col + row * 3) % DABS.length] : '#c8a070'));
}

export function draw(font) {
  const frames = loop(N, (f) => {
    const cv = new Canvas(COLS, ROWS, BG);
    const g = f % N;
    // The easel: legs and frame.
    for (let y = CY1 + 1; y < ROWS; y++) {
      cv.set(CX0 + 3 - Math.floor((y - CY1) / 3), y, '/', '#8a6a4a');
      cv.set(CX1 - 3 + Math.floor((y - CY1) / 3), y, '\\', '#8a6a4a');
    }
    cv.set((CX0 + CX1) >> 1, CY0 - 1, '|', '#8a6a4a');
    for (let x = CX0; x <= CX1; x++) {
      cv.set(x, CY0, '─', '#b08a5a');
      cv.set(x, CY1, '─', '#b08a5a');
    }
    for (let y = CY0; y <= CY1; y++) {
      cv.set(CX0, y, '│', '#b08a5a');
      cv.set(CX1, y, '│', '#b08a5a');
    }
    cv.set(CX0, CY0, '┌', '#b08a5a');
    cv.set(CX1, CY0, '┐', '#b08a5a');
    cv.set(CX0, CY1, '└', '#b08a5a');
    cv.set(CX1, CY1, '┘', '#b08a5a');
    const tip = painting(cv, g);

    painter(cv);
    // His arm reaches from the shoulder to the brush on the canvas.
    const sh = [21, 21];
    const hand = [tip[0] - 3, tip[1] + 1];
    const pts = [];
    for (let i = 0; i <= 60; i++) {
      const u = i / 60;
      pts.push([sh[0] + (hand[0] - sh[0]) * u, sh[1] + (hand[1] - sh[1]) * u - Math.sin(u * Math.PI) * 2]);
    }
    for (const c of trace(pts)) if (c.x < CX0 || c.x > CX1) cv.set(c.x, c.y, c.ch, '#8ab8e0');
    for (const c of trace(pts)) if (c.x > CX0 && c.x < CX1 && !cv.get(c.x, c.y).g) cv.set(c.x, c.y, c.ch, '#e8b48a');
    cv.set(hand[0] + 1, hand[1] - 1, '/', '#d8c8a8');
    cv.set(hand[0] + 2, hand[1] - 1, '=', '#d8c8a8');
    cv.set(tip[0], tip[1], g >= 26 ? '#' : '*', g >= 26 ? '#7a6a5a' : '#4ab05a');

    // The speech bubble.
    const say = 'No mistakes, just happy little glyphs.';
    for (let x = 0; x < say.length + 4; x++) for (let y = 0; y < 3; y++) cv.set(x, y, ' ');
    cv.set(0, 0, '╭', '#e8ecf0');
    cv.set(say.length + 3, 0, '╮', '#e8ecf0');
    cv.set(0, 2, '╰', '#e8ecf0');
    cv.set(say.length + 3, 2, '╯', '#e8ecf0');
    for (let x = 1; x < say.length + 3; x++) {
      cv.set(x, 0, '─', '#e8ecf0');
      cv.set(x, 2, '─', '#e8ecf0');
    }
    cv.set(0, 1, '│', '#e8ecf0');
    cv.set(say.length + 3, 1, '│', '#e8ecf0');
    text(cv, 2, 1, say, '#ffffff');
    cv.set(24, 3, '╱', '#e8ecf0');
    return { ms: 120, cels: [cv] };
  });
  return { cols: COLS, rows: ROWS, font, layers: [{ name: 'studio' }], frames };
}
