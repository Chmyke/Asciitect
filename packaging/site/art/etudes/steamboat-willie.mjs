// Draft study: Steamboat Willie (1928, in the public domain), drawn from memory in the manner of
// the cartoons of the late twenties: a mouse in shorts at the wheel of a riverboat, swaying as
// he whistles, notes rising from his snout, smoke puffing from the stacks, all in black and
// white with the specks and scratches of an old print.
import { BG, TAU, art, loop, rng, trace } from '../glyph-kit.mjs';
import { Canvas } from '../project-text.mjs';

export const meta = {
  title: 'Steamboat whistle',
  category: 'meme',
  rights: 'free',
  note: 'La souris se balance à la barre en sifflant, les notes montent, la roue va et vient, les cheminées fument et la pellicule grésille.',
};

const W = 64;
const H = 36;
const F = 32;
const MS = 90;

// Black and white, as a print: paper white, greys, and the "black" of the ink drawn as a
// texture of light glyphs so that it reads on the dark background of the showcase.
const WHITE = '#f2f0ea';
const LIGHT = '#c9c6bd';
const GREY = '#8d8a83';
const INK = '#4e4c48';
const DIM = '#3a3936';

// The mouse, facing right. '#' is the black of the drawing, filled with a hatching of glyphs.
const MOUSE = art(String.raw`
    .--.
   (####)   .--.
   (####)  (####)
    '--'.--(####)
      .'####'--'#'.
     /####.----.###\
    |####/ .-. .-.##'.
    |###| ( @| |@ ) '-.____
    |###|  '-' '-'      '.##)
     \###\      ,o.   __.-'
      '.##'.    '-'.-'
        '-._'-----'
          /####\
        .'######'.
       /##########\
      |###o####o###|
       \##########/
        '.######.'
          |#|  |#|
          |#|  |#|
          | |  | |
        __| |  | |__
       (____)  (____)`);
// Where the drawing of the mouse starts, and the cells where his arms reach the wheel.
const MX = 9;
const MY = 7;
const HATCH = ['%', '#', '&', '8', '#', '%', 'B'];

const CX = 39;
const CY = 24;
const WR = 5;

const hash = (a, b, c) => {
  let h = Math.imul(a + 3, 73856093) ^ Math.imul(b + 5, 19349663) ^ Math.imul(c + 7, 83492791);
  h = Math.imul(h ^ (h >>> 13), 1274126177);
  return (h ^ (h >>> 16)) >>> 0;
};

function stampMouse(cv, x0, y0) {
  MOUSE.forEach((line, row) => {
    [...line].forEach((ch, col) => {
      if (ch === ' ') return;
      const x = x0 + col;
      const y = y0 + row;
      if (ch === '#') cv.set(x, y, HATCH[(x * 3 + y * 5) % HATCH.length], INK);
      else if (ch === '@') cv.set(x, y, '@', WHITE);
      else cv.set(x, y, ch, WHITE);
    });
  });
}

/** The glyph of a straight stroke going in direction `a` (radians, y down). */
function strokeGlyph(a) {
  const d = (((a % Math.PI) + Math.PI) % Math.PI) / Math.PI;
  return d < 0.125 || d >= 0.875 ? '-' : d < 0.375 ? '\\' : d < 0.625 ? '|' : '/';
}

export function draw(font) {
  const r = rng(1928);
  const scratches = Array.from({ length: 3 }, () => ({ x: Math.floor(r() * W), from: Math.floor(r() * F), len: 3 + Math.floor(r() * 4) }));
  const frames = loop(F, (f) => {
    const t = f % F;
    const flicker = hash(t, 1, 1) % 5 === 0;
    const white = flicker ? LIGHT : WHITE;
    const back = new Canvas(W, H, BG);
    const front = new Canvas(W, H);
    const fx = new Canvas(W, H);

    // The river, its ripples sliding past the boat.
    const WAVES = '~-~_.~~-_~-.~~_-';
    for (let y = 32; y < H; y++) {
      for (let x = 0; x < W; x++) {
        const ch = WAVES[(x + t * (y - 30) + y * 5) % WAVES.length];
        if (ch !== '.' || (x + y) % 3 === 0) back.set(x, y, ch, y === 32 ? GREY : INK);
      }
    }
    // The deck and its rail, the hull.
    for (let x = 0; x < W; x++) {
      back.set(x, 30, '=', LIGHT);
      back.set(x, 31, x % 6 === 0 ? 'o' : '_', GREY);
      if (x % 4 === 0) back.set(x, 27, '|', GREY);
      back.set(x, 26, x % 4 === 0 ? '+' : '-', GREY);
    }
    // The pilothouse behind the mouse: its roof and posts.
    for (let x = 4; x < 46; x++) back.set(x, 5, x === 4 ? '/' : x === 45 ? '\\' : '_', LIGHT);
    for (let x = 5; x < 45; x++) back.set(x, 6, x % 2 ? '=' : '-', GREY);
    for (let y = 7; y < 26; y++) {
      back.set(5, y, '|', GREY);
      back.set(44, y, '|', GREY);
    }
    // Two stacks on the right, each puffing a cloud every eight frames.
    for (const [sx, top] of [
      [50, 9],
      [57, 12],
    ]) {
      back.set(sx - 1, top - 1, '_', LIGHT);
      back.set(sx, top - 1, '_', LIGHT);
      back.set(sx + 1, top - 1, '_', LIGHT);
      back.set(sx - 2, top, '\\', LIGHT);
      back.set(sx + 2, top, '/', LIGHT);
      back.set(sx - 1, top, '#', INK);
      back.set(sx, top, '#', INK);
      back.set(sx + 1, top, '#', INK);
      for (let y = top + 1; y < 26; y++) {
        back.set(sx - 1, y, '|', LIGHT);
        back.set(sx, y, y % 4 === 0 ? '=' : ':', INK);
        back.set(sx + 1, y, '|', GREY);
      }
      for (let p = 0; p < 4; p++) {
        const age = (t + p * 8 + (sx === 57 ? 4 : 0)) % F;
        const px = sx - age * 0.55;
        const py = top - 2 - age * 0.32;
        const size = age < 6 ? 0 : age < 14 ? 1 : 2;
        const ink = age < 16 ? LIGHT : age < 24 ? GREY : INK;
        const puff = [['o'], ['(O)'], ['.--.', '(    )', "'--'"]][size];
        puff.forEach((line, row) => {
          [...line].forEach((ch, col) => {
            const y = Math.round(py) + row - Math.floor(puff.length / 2);
            if (ch !== ' ' && y > 0) back.set(Math.round(px) + col - Math.floor(line.length / 2), y, ch, ink);
          });
        });
      }
    }

    // The mouse sways from side to side, twice per loop, as he whistles.
    const sway = Math.round(Math.sin((TAU * 2 * t) / F));
    stampMouse(front, MX + sway, MY);
    // The wheel turns back and forth with him; his arms hold its handles.
    const turn = 0.45 * Math.sin((TAU * 2 * t) / F);
    const ox = CX + 0.5;
    const oy = CY + 0.5;
    const circle = Array.from({ length: 240 }, (_, i) => [ox + Math.cos((TAU * i) / 240) * WR, oy + Math.sin((TAU * i) / 240) * WR]);
    for (const c of trace(circle)) front.set(c.x, c.y, c.ch, white);
    for (let k = 0; k < 6; k++) {
      const a = turn + (TAU * k) / 6;
      const spoke = Array.from({ length: 30 }, (_, i) => [ox + Math.cos(a) * (0.8 + (i * (WR - 1.6)) / 29), oy + Math.sin(a) * (0.8 + (i * (WR - 1.6)) / 29)]);
      for (const c of trace(spoke)) if (front.get(c.x, c.y).g === null) front.set(c.x, c.y, c.ch, LIGHT);
      front.set(Math.floor(ox + Math.cos(a) * (WR + 1.3)), Math.floor(oy + Math.sin(a) * (WR + 1.3)), 'o', white);
    }
    front.set(CX, CY, '@', white);
    // The arms: from the shoulder to the two handles at the left of the wheel.
    const shoulder = [MX + sway + 14.5, MY + 14.5];
    for (const k of [0, 1]) {
      const a = turn + Math.PI * (k ? 0.83 : 1.17);
      const g = [ox + Math.cos(a) * (WR + 1.3), oy + Math.sin(a) * (WR + 1.3)];
      const arm = Array.from({ length: 60 }, (_, i) => [shoulder[0] + ((g[0] - shoulder[0]) * i) / 59, shoulder[1] + ((g[1] - shoulder[1]) * i) / 59 + Math.sin((Math.PI * i) / 59) * 1.2]);
      for (const c of trace(arm).filter((c) => c.i < 57)) front.set(c.x, c.y, c.ch, white);
      front.set(Math.floor(g[0]), Math.floor(g[1]), 'O', white);
    }

    // Notes leave his puckered lips, one every eight frames, and rise to the right.
    const mouth = [MX + sway + 16, MY + 8];
    for (let p = 0; p < 4; p++) {
      const age = (t + p * 8) % F;
      const x = Math.round(mouth[0] + 3 + age * 0.7 + Math.sin(age * 0.6) * 1.2);
      const y = Math.round(mouth[1] - 1 - age * 0.45);
      const note = p % 2 ? ['|¯¯|', '|  |', 'o  o'] : ['|\\', '| ', 'o '];
      const ink = age < 20 ? white : age < 26 ? LIGHT : GREY;
      note.forEach((line, row) => {
        [...line].forEach((ch, col) => {
          if (ch !== ' ' && y + row - 2 > 0) fx.set(x + col, y + row - 2, ch, ink);
        });
      });
    }

    // The old print: specks of dust and a scratch or two, different in every frame.
    for (let k = 0; k < 14; k++) {
      const h = hash(t, k, 9);
      const x = h % W;
      const y = (h >>> 8) % H;
      if (!fx.get(x, y).g && !front.get(x, y).g) fx.set(x, y, ["'", '.', '`', ',', '°'][(h >>> 16) % 5], k % 3 ? GREY : WHITE);
    }
    for (const s of scratches) {
      if ((t - s.from + F) % F < s.len) {
        for (let y = 0; y < H; y++) if (hash(s.x, y, t) % 3) fx.set(s.x, y, '¦', DIM);
      }
    }
    // A vignette: the corners of the print darken.
    for (const [x, y] of [
      [0, 0],
      [1, 0],
      [0, 1],
      [W - 1, 0],
      [W - 2, 0],
      [W - 1, 1],
      [0, H - 1],
      [1, H - 1],
      [0, H - 2],
      [W - 1, H - 1],
      [W - 2, H - 1],
      [W - 1, H - 2],
    ]) fx.set(x, y, '%', DIM);
    return { ms: MS, cels: [back, front, fx] };
  });
  return { cols: W, rows: H, font, layers: [{ name: 'Boat' }, { name: 'Mouse' }, { name: 'Film' }], frames };
}
