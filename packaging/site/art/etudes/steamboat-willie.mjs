// Steamboat Willie (1928, in the public domain), drawn from memory in the manner of the
// cartoons of the late twenties, not after any frame of the film: a mouse in shorts at the
// wheel of a riverboat, bouncing as he whistles, notes rising from his pursed mouth, big puffs
// of smoke rolling from the stacks, all in black and white with the specks of an old print.
//
// The mouse is a sprite: round head, two round ears, the light face with its pill eyes and the
// black ball of the nose. His rubber-hose arms are drawn each frame from his shoulders to two
// handles of the wheel, so his hands stay on them as it turns.
import { BG, TAU, art, loop, rng, trace } from '../glyph-kit.mjs';
import { Canvas } from '../project-text.mjs';

export const meta = {
  title: 'Steamboat whistle',
  category: 'meme',
  rights: 'free',
  note: 'La souris tient la barre à deux mains et rebondit en sifflant, les notes montent, la roue va et vient, les cheminées crachent de gros nuages et la pellicule grésille.',
};

const W = 64;
const H = 36;
const F = 48;
const MS = 90;

// Black and white, as a print: paper white, greys, and the black of the ink drawn as an even
// field of one glyph so that it reads as a filled mass on the dark background of the showcase.
const WHITE = '#f4f2ec';
const LIGHT = '#c9c6bd';
const GREY = '#8d8a83';
const INK = '#5a5852';
const DIM = '#3a3936';

// The mouse. '#' is the black of the drawing; 'n' over 'u' are his pill eyes. The head is
// rows 0 to 14, the body below; his shoulders are where the arms start.
const HEAD = art(String.raw`
  .---.         .---.
 /#####\       /#####\
|#######|     |#######|
|#######|_____|#######|
 \#####/#######\#####/
  '---'#########'---'
    /#############\
   |#####.-'-.#####|
   |###/ n   n \###|
   |##|  u   u  |##|
   |##|  .---.  |##|
    \#\ ( ### ) /#/
     \ '.'---'.' /
      '.       .'
        '-----'`);
const BODY = art(String.raw`
         |###|
      .-'#####'-.
     /###########\
     |###########|
     '-----------'
      |##o###o##|
      |####|####|
       \##/ \##/
        |#|  |#|
        |#|  |#|
       _|#|__|#|_
      (____)(____)`);
const MX = 4; // Left of the sprite.
const MY = 3; // Top of the head.
const SHOULDERS = [
  [MX + 16.2, MY + 17.2],
  [MX + 5.8, MY + 17.2],
];
const MOUTH = [MX + 11, MY + 13];

// The wheel stands in front of him: a fixed round rim, turning spokes and handles. His hands
// hold the handles at nine and three o'clock.
const CX = MX + 11;
const CY = MY + 22;
const WR = 5.3;
const SPOKES = 8;
const RIM = art(String.raw`
    .---.
  .'     '.
 /         \
|           |
|           |
|           |
|           |
|           |
 \         /
  '.     .'
    '---'`);
const GRIPS = [0, 4];

// Smoke puffs, from a wisp to a rolling cloud.
const PUFFS = [
  art(String.raw`
 ()`),
  art(String.raw`
 .-.
(   )
 '-'`),
  art(String.raw`
  .--.
 (    )
(      )
 '----'`),
  art(String.raw`
   .--. .-.
 .(    '   ).
(            )
 '-.______.-'`),
  art(String.raw`
    .--.  .--.
 .-(    ''    )-.
(                )
(                )
 '-.__________.-'`),
];

const NOTES = [
  art(String.raw`
|\
|
@`),
  art(String.raw`
|¯¯|
|  |
@  @`),
];

const hash = (a, b, c) => {
  let h = Math.imul(a + 3, 73856093) ^ Math.imul(b + 5, 19349663) ^ Math.imul(c + 7, 83492791);
  h = Math.imul(h ^ (h >>> 13), 1274126177);
  return (h ^ (h >>> 16)) >>> 0;
};

/** Writes a sprite: '#' becomes the even black of the ink, the rest is the white line. */
function sprite(cv, x0, y0, lines, line) {
  lines.forEach((row, r) => {
    [...row].forEach((ch, c) => {
      if (ch === ' ') return;
      cv.set(x0 + c, y0 + r, ch, ch === '#' ? INK : line);
    });
  });
}

/**
 * A rubber-hose arm from `a` to `b`, bowed out to the `side` (+1 right, -1 left) as cartoons of
 * the time drew them: one supple line, thin as his limbs were in 1928.
 */
function arm(cv, a, b, color, side) {
  const n = 60;
  const bow = 2.2;
  const len = Math.hypot(b[0] - a[0], b[1] - a[1]);
  const [tx, ty] = [(b[0] - a[0]) / len, (b[1] - a[1]) / len];
  const [px, py] = -ty * side >= 0 ? [-ty, tx] : [ty, -tx];
  const mid = (i) => {
    const s = i / (n - 1);
    const o = bow * Math.sin(Math.PI * s);
    return [a[0] + (b[0] - a[0]) * s + px * o, a[1] + (b[1] - a[1]) * s + py * o];
  };
  const pts = Array.from({ length: n }, (_, i) => mid(i));
  for (const c of trace(pts)) if (c.i > 2 && c.i < n - 3) cv.set(c.x, c.y, c.ch, color);
}

export function draw(font) {
  const r = rng(1928);
  // Scratches come and go, never on the first frame (the still of the gallery).
  const scratches = Array.from({ length: 3 }, () => ({ x: Math.floor(r() * W), from: 4 + Math.floor(r() * (F - 10)), len: 2 + Math.floor(r() * 3) }));
  const frames = loop(F, (f) => {
    const t = f % F;
    const u = t / F;
    const flicker = hash(t, 1, 1) % 6 === 0;
    const white = flicker ? LIGHT : WHITE;
    const back = new Canvas(W, H, BG);
    const front = new Canvas(W, H);
    const fx = new Canvas(W, H);

    // The river, its ripples sliding past the boat (a whole number of periods per loop).
    const WAVES = '~-~_.~~-_~-.~~_-';
    for (let y = 32; y < H; y++) {
      for (let x = 0; x < W; x++) {
        const ch = WAVES[(x + Math.round(u * WAVES.length * (y - 30)) + y * 5) % WAVES.length];
        if (ch !== '.' || (x + y) % 3 === 0) back.set(x, y, ch, y === 32 ? GREY : INK);
      }
    }
    // The deck and its rail, the hull.
    for (let x = 0; x < W; x++) {
      back.set(x, 30, '=', LIGHT);
      back.set(x, 31, x % 8 === 4 ? 'O' : '_', GREY);
    }
    // The pilothouse behind the mouse: its roof, a post, a life ring on the wall.
    for (let x = 0; x < 36; x++) back.set(x, 0, x === 35 ? '\\' : '_', LIGHT);
    for (let x = 0; x < 35; x++) back.set(x, 1, x % 2 ? '=' : '-', GREY);
    for (let y = 2; y < 30; y++) back.set(34, y, '|', GREY);
    sprite(back, 27, 21, art(String.raw`
 .-.
((O))
 '-'`), GREY);
    // Two stacks on the right, banded, with a rim at the top: the tall one smokes, the short
    // one carries the steam whistle.
    const STACKS = [
      [43, 15],
      [55, 19],
    ];
    for (const [sx, top] of STACKS) {
      for (const [dx, ch] of [[-2, '\\'], [-1, '_'], [0, '_'], [1, '_'], [2, '/']]) back.set(sx + dx, top, ch, LIGHT);
      back.set(sx - 2, top - 1, '_', LIGHT);
      back.set(sx + 2, top - 1, '_', LIGHT);
      for (let y = top + 1; y < 30; y++) {
        back.set(sx - 1, y, '|', LIGHT);
        back.set(sx, y, y % 5 === 0 ? '=' : '#', y % 5 === 0 ? LIGHT : INK);
        back.set(sx + 1, y, y % 3 === 0 ? '·' : '|', GREY);
      }
    }
    // The whistle on the short stack blows a jet of steam on each beat of his tune.
    const [wx, wtop] = STACKS[1];
    back.set(wx, wtop - 2, 'Y', LIGHT);
    back.set(wx, wtop - 3, '¤', WHITE);
    const blow = (2 * u) % 1;
    if (blow < 0.5) {
      for (let k = 0; k < 4; k++) {
        const y = wtop - 4 - k - Math.floor(blow * 6);
        if (y > 1) back.set(wx + (k % 2), y, ['|', '}', ')', '~'][k], k < 2 ? white : LIGHT);
      }
    }
    // The smoke: three puffs at a time leave the tall stack, swell as they rise and trail to the
    // right, then fade. The older puff is drawn first, the younger hides its lower edge.
    const [sx, top] = STACKS[0];
    const puffs = [0, 1, 2].map((p) => ({ age: (u + p / 3) % 1 })).sort((p, q) => q.age - p.age);
    for (const p of puffs) {
      const size = Math.min(PUFFS.length - 1, Math.floor(Math.sqrt(p.age) * PUFFS.length));
      const shape = PUFFS[size];
      const w = Math.max(...shape.map((l) => l.length));
      const x = Math.round(sx + p.age * 8 - w / 2 + 1);
      const y = Math.round(top - 1 - p.age * 12 - shape.length + 1);
      const ink = p.age < 0.5 ? white : p.age < 0.8 ? LIGHT : GREY;
      shape.forEach((row, rr) => {
        const first = row.search(/\S/);
        const last = row.length - 1 - [...row].reverse().join('').search(/\S/);
        for (let c = first; c <= last; c++) {
          if (y + rr < 2) continue;
          if (row[c] === ' ') back.set(x + c, y + rr, ' ');
          else back.set(x + c, y + rr, row[c], ink);
        }
      });
    }

    // Two gulls cross the sky once per loop, flapping.
    for (const [g, gy] of [[0, 4], [0.45, 7]]) {
      const gx = Math.round(W + 2 - ((u + g) % 1) * (W + 6));
      const up = Math.floor(u * F / 3 + g * 10) % 2 === 0;
      if (gx >= 37 && gx < W - 1) {
        back.set(gx, gy, up ? 'v' : '^', LIGHT);
        back.set(gx + 1, gy, up ? 'v' : '^', LIGHT);
      }
    }

    // He bounces twice per loop as he whistles; the wheel turns with him.
    const beat = Math.sin(TAU * 2 * u);
    const turn = 0.14 * beat;
    const lift = beat > 0.3 ? 1 : 0;
    const shift = beat > 0.5 ? 1 : beat < -0.5 ? -1 : 0;
    const handle = (k, rad) => {
      const a = turn + (TAU * k) / SPOKES;
      return [CX + Math.cos(a) * rad, CY + Math.sin(a) * rad];
    };
    // The mouse behind the wheel: body, then head (lifted on the beat).
    sprite(front, MX + shift, MY + 15, BODY, white);
    sprite(front, MX + shift, MY - lift, HEAD, white);
    // The wheel in front of him: the rim clears what it covers, then spokes, handles, hub.
    RIM.forEach((row, rr) => {
      const first = row.search(/\S/);
      const last = row.length - 1 - [...row].reverse().join('').search(/\S/);
      for (let c = first; c <= last; c++) {
        const x = Math.round(CX - 6) + c;
        const y = Math.round(CY - 5) + rr;
        if (row[c] === ' ') front.set(x, y, ' ');
        else front.set(x, y, row[c], white);
      }
    });
    for (let k = 0; k < SPOKES; k++) {
      // A straight spoke: one glyph for its slant, set in each cell it crosses.
      const a = (((turn + (TAU * k) / SPOKES) % Math.PI) + Math.PI) % Math.PI;
      const ch = a < Math.PI / 8 || a > (7 * Math.PI) / 8 ? '-' : a < (3 * Math.PI) / 8 ? '\\' : a < (5 * Math.PI) / 8 ? '|' : '/';
      for (let i = 0; i < 12; i++) {
        const [x, y] = handle(k, 1.6 + (i * (WR - 2.2)) / 11);
        front.set(Math.floor(x), Math.floor(y), ch, LIGHT);
      }
      const [hx, hy] = handle(k, WR + 1.5);
      front.set(Math.floor(hx), Math.floor(hy), 'o', white);
    }
    front.set(Math.floor(CX), Math.floor(CY), '@', white);
    front.set(Math.floor(CX) - 1, Math.floor(CY), '(', LIGHT);
    front.set(Math.floor(CX) + 1, Math.floor(CY), ')', LIGHT);
    // His rubber-hose arms reach down to the handles; his hands close on them.
    const grips = GRIPS.map((k) => handle(k, WR + 1.5));
    SHOULDERS.forEach((sh, i) => arm(front, [sh[0] + shift, sh[1]], grips[i], white, i === 0 ? 1 : -1));
    for (const [gx, gy] of grips) front.set(Math.floor(gx), Math.floor(gy), '@', white);
    // His mouth puckers on the note.
    front.set(MOUTH[0] + shift, MOUTH[1] - lift, beat > 0 ? 'o' : '°', white);

    // Notes leave his mouth, one every quarter loop, and rise up to the right.
    for (let p = 0; p < 4; p++) {
      const age = (u + p / 4) % 1;
      const x = Math.round(MOUTH[0] + 8 + age * 14 + Math.sin(TAU * age * 2) * 1.5);
      const y = Math.round(MOUTH[1] - 6 - age * 10);
      const ink = age < 0.6 ? white : age < 0.8 ? LIGHT : GREY;
      NOTES[p % 2].forEach((line, row) => {
        [...line].forEach((ch, col) => {
          if (ch !== ' ' && y + row > 2) fx.set(x + col, y + row, ch, ink);
        });
      });
    }

    // The old print: specks of dust and a scratch or two, different in every frame.
    for (let k = 0; k < 10; k++) {
      const h = hash(t, k, 9);
      const x = h % W;
      const y = (h >>> 8) % H;
      if (!fx.get(x, y).g && !front.get(x, y).g) fx.set(x, y, ["'", '.', '`', ',', '°', '*'][(h >>> 16) % 6], k % 3 ? GREY : WHITE);
    }
    for (const s of scratches) {
      if ((t - s.from + F) % F < s.len) {
        for (let y = 0; y < H; y++) if (hash(s.x, y, t) % 3) fx.set(s.x, y, '¦', DIM);
      }
    }
    // A vignette: the corners of the print darken.
    for (const [x, y] of [[0, 0], [1, 0], [0, 1], [W - 1, 0], [W - 2, 0], [W - 1, 1], [0, H - 1], [1, H - 1], [0, H - 2], [W - 1, H - 1], [W - 2, H - 1], [W - 1, H - 2]]) {
      fx.set(x, y, '%', DIM);
    }
    return { ms: MS, cels: [back, front, fx] };
  });
  return { cols: W, rows: H, font, layers: [{ name: 'Boat' }, { name: 'Mouse' }, { name: 'Film' }], frames };
}
