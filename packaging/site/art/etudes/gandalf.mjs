// "You shall not pass!", from memory: the grey wizard on the narrow stone bridge, staff raised
// and blazing, the fire of the chasm below, and across the bridge the demon of shadow and flame:
// a horned bulk, wings of smoke behind it, a whip of fire hanging from its claw. The hot wind of
// the fire blows the wizard's robe, beard and hair back. The line writes itself, holds, blinks
// out; everything that moves turns a whole number of times per loop.
import { Canvas } from '../project-text.mjs';
import { BG, TAU, art, clamp, loop, mix, rng, stamp, trace } from '../glyph-kit.mjs';

export const meta = {
  title: 'You shall not pass!',
  category: 'character',
  rights: 'protected',
  note: 'Le vent du feu fait claquer la robe, la barbe et les cheveux du magicien, son bâton flamboie, le démon cornu déploie ses ailes d\'ombre et fait onduler son fouet de flammes, la réplique s\'écrit.',
};

const COLS = 64;
const ROWS = 36;
const N = 48;
const LINE = 'YOU SHALL NOT PASS!';
const TYPE_FROM = 4;
const HOLD_TO = 40;
const BRIDGE = 27;

// The wizard and, letter for letter, what each character is part of.
const WIZARD = art(String.raw`
           _.
          ( \
           \ \
           /  \
          /    \
         /  .   \
        /        \          (|)
       /          \         /|
  ____/____________\____   / |
      |  _-    -_  |      /  |
      |  (o)  (o)  |     /   |
      |     /\     |    /    |
     /|\\  '--'  //|\  /     |
    / | \\\\||//// | \/      |
   /  |  \\\\|///  |  \      |
  /   |   \\\|//   |   \     |
 /    |    \\|/    |    \    |
 \_   |     \|     |   _/    |
   |  |      V     |  |      |
   |  |            |  |      |
   |  |            |  |      |
   |   \    ||    /   |      |
  /     \___||___/     \     |
 /__________||__________\    |`);
const PARTS = art(String.raw`
           hh
          hhh
           hhh
           hhhh
          hhhhhh
         hhhhhhhh
        hhhhhhhhhh          aSa
       hhhhhhhhhhhh         as
  hhhhhhhhhhhhhhhhhhhhhh   a s
      hffffffffffffh      a  s
      hfeeefffeeefh      a   s
      hffffffmfffffh    a    s
     rrbbbbbbbbbbbbrr  a     s
    rrrbbbbbbbbbbbbrrra      s
   rrrrrbbbbbbbbbbrrrrr      s
  rrrrrrrbbbbbbbbrrrrrrr     s
 rrrrrrrrrbbbbbbrrrrrrrrr    s
 rrrrrrrrrrbbbbrrrrrrrrrr    s
   rrrrrrrrrbbrrrrrrrrr      s
   rrrrrrrrrrrrrrrrrrrr      s
   rrrrrrrrrrrrrrrrrrrr      s
   rrrrrrrrrrrrrrrrrrrr      s
  rrrrrrrrrrrrrrrrrrrrrr     s
 rrrrrrrrrrrrrrrrrrrrrrrr    s`);
const WX = 4;
const WY = BRIDGE - WIZARD.length;
const STAFF_X = WX + 29;
const COLOR = {
  h: '#9ca3af', f: '#e7c9a9', e: '#e0f2fe', m: '#e5e7eb', b: '#f8fafc', r: '#8b95a5', s: '#a16207', a: '#9ca3af', S: '#e7c9a9',
};

/**
 * How far the hot wind pushes a character of the wizard to the left, in cells: nothing at the
 * shoulders and the arm, more and more down the beard and the robe, in waves running down him
 * twice per loop. The hat's tip nods once per loop.
 */
function windShift(part, row, col, u) {
  const gust = (r, len) => 0.5 + 0.5 * Math.sin(TAU * (2 * u - r / len));
  if (part === 'b') return Math.round(clamp((row - 12) / 6, 0, 1) * 2 * gust(row, 5));
  if (part === 'r') {
    const down = clamp((row - 11) / 12, 0, 1);
    const side = col < 12 ? 1 : row >= 17 ? 0.5 : 0;
    return Math.round(side * down * (0.6 + 1.8 * gust(row, 8)));
  }
  if (part === 'h' && row <= 3) return Math.round((0.5 + 0.5 * Math.sin(TAU * u)) * (4 - row) / 3);
  return 0;
}

// The demon, as a mask of its bulk: a small head low between huge hunched shoulders, long arms
// down to their claws, thick legs braced on the bridge. Its outline is drawn from the mask, its
// inside is shadow with cracks of fire; horns, eyes, wings, mane and whip are added on top.
const DEMON = [
  '           ######           ',
  '          ########          ',
  '     ##   ########   ##     ',
  '   #####   ######   #####   ',
  '  #########  ##  #########  ',
  ' ########################## ',
  '############################',
  '############################',
  '#####  ################  ###',
  '####   ################   ##',
  '###    ################    #',
  '###     ##############     #',
  '###     ##############    ##',
  '####    ##############    ##',
  '## ##   ##############   # #',
  '#   #    ############    #  ',
  '         ######  ######     ',
  '         #####    #####     ',
  '        ######    ######    ',
  '        #####      #####    ',
  '       ######      ######   ',
  '     ########      ######## ',
];
const DX = 35;
const DY = BRIDGE - DEMON.length;
const solid = (col, row) => DEMON[row]?.[col] === '#';
// Where the wings and the whip hang from: the shoulders and the left claw.
const SHOULDER_L = [DX + 6, DY + 5];
const SHOULDER_R = [DX + 22, DY + 5];
const CLAW = [DX + 1, DY + 15];

const hash = (x, y, f) => {
  let h = Math.imul(x * 374761393 + y * 668265263 + f * 2147483647, 1274126177) >>> 0;
  h ^= h >>> 13;
  return (Math.imul(h, 1103515245) >>> 0) / 4294967296;
};

function text(cv, x, y, s, fg) {
  [...s].forEach((ch, i) => { if (ch !== ' ') cv.set(x + i, y, ch, fg); });
}

const FIRE = ['#7f1d1d', '#b91c1c', '#ea580c', '#f59e0b', '#fde68a'];
const FLAME = ['.', ',', "'", '^', '(', ')', '*', '"'];
const SMOKE = ['~', ':', '.', '"', '~', ';', '`', '%'];

/** Height of the fire at column x, time u in [0, 1): whole cycles only. */
function flame(x, u, phase = 0) {
  return 0.5 + 0.3 * Math.sin(TAU * (u * 2 + x / 9 + phase)) + 0.2 * Math.sin(TAU * (u * 5 - x / 4 + phase * 2)) + 0.15 * Math.sin(TAU * (u * 3 + x / 2.3));
}

/**
 * One wing of shadow: a fan from the shoulder between two angles (degrees, screen axes), its
 * trailing edge scalloped between the fingers, beating once per loop.
 */
function wing(cv, [ax, ay], from, to, reach, u, side) {
  const beat = 9 * Math.sin(TAU * u) * side;
  const a0 = from + beat;
  const a1 = to + beat;
  const span = (a) => reach * (0.72 + 0.28 * Math.abs(Math.sin(((a - a0) / (a1 - a0)) * Math.PI * 3)));
  for (let y = 0; y < BRIDGE; y++) {
    for (let x = 0; x < COLS; x++) {
      const dx = x - ax;
      const dy = y - ay;
      const r = Math.hypot(dx, dy);
      if (r < 1) continue;
      let a = (Math.atan2(dy, dx) * 180) / Math.PI;
      if (a < 0) a += 360;
      if (a < a0 || a > a1) continue;
      const edge = span(a);
      if (r > edge) continue;
      const k = r / edge;
      const n = hash(x, y, 0);
      if (k > 0.9) cv.set(x, y, n < 0.5 ? '`' : ',', mix('#7c2d12', '#ea580c', 0.5 + 0.5 * Math.sin(TAU * (2 * u + a / 40))));
      else if (n < 0.42 - 0.12 * k) cv.set(x, y, SMOKE[Math.floor(n * 97) % SMOKE.length], k < 0.5 ? '#3b1414' : '#2c1010');
    }
  }
  // The fingers of the wing, from the shoulder to the points of the edge.
  for (let i = 0; i <= 3; i++) {
    const a = ((a0 + ((a1 - a0) * i) / 3) * Math.PI) / 180;
    const len = reach * 0.98;
    const pts = Array.from({ length: 120 }, (_, j) => [ax + 0.5 + Math.cos(a) * len * (0.3 + 0.7 * (j / 119)), ay + 0.5 + Math.sin(a) * len * (0.3 + 0.7 * (j / 119))]);
    for (const c of trace(pts)) if (c.x >= 0 && c.x < COLS && c.y >= 0 && c.y < BRIDGE) cv.set(c.x, c.y, c.ch, mix('#4a1515', '#9a3412', c.i / 119));
  }
}

/** The character that outlines the mask at a cell of its edge, from which sides are open. */
function outline(col, row) {
  const up = !solid(col, row - 1);
  const down = !solid(col, row + 1);
  const left = !solid(col - 1, row);
  const right = !solid(col + 1, row);
  if (up && left) return '/';
  if (up && right) return '\\';
  if (down && left) return '\\';
  if (down && right) return '/';
  if (up) return '¯';
  if (down) return '_';
  if (left) return '|';
  if (right) return '|';
  return null;
}

function demon(cv, t, u) {
  wing(cv, SHOULDER_L, 226, 282, 13, u, 1);
  wing(cv, SHOULDER_R, 262, 328, 18, u, -1);

  // The bulk: its outline glowing like iron in a forge, its inside shadow with embers and
  // cracks of fire that run up it twice per loop.
  const EMBER = ['.', ':', ' ', "'", ' ', ',', '·', ' '];
  DEMON.forEach((line, row) => [...line].forEach((ch, col) => {
    if (ch !== '#') return;
    const x = DX + col;
    const y = DY + row;
    const edge = outline(col, row);
    if (edge) {
      cv.set(x, y, edge, mix('#9a3412', '#f97316', 0.5 + 0.5 * Math.sin(TAU * (u * 3 + row / 5 + col / 7))));
      return;
    }
    const crack = Math.sin(col * 0.9 + row * 0.35) + Math.sin(col * 0.3 - row * 0.8 + TAU * u * 2);
    if (Math.abs(crack) < 0.1) cv.set(x, y, (col + row) % 2 ? '/' : '\\', '#c2410c');
    else cv.set(x, y, EMBER[Math.floor(hash(col, row, 1) * EMBER.length)], mix('#2b0a0a', '#6b1717', 0.3 + 0.35 * (1 + Math.sin(TAU * (u * 2 + row / 4)))));
  }));

  // Horns sweeping out from the head and up, with their tips turned in.
  for (const side of [-1, 1]) {
    const x0 = DX + 14 + side * 3.5;
    const y0 = DY + 1;
    const pts = Array.from({ length: 160 }, (_, i) => {
      const p = i / 159;
      return [x0 + side * (7 * p - 2 * p * p), y0 - 3.4 * Math.sin(p * 2.3)];
    });
    for (const c of trace(pts)) cv.set(c.x, c.y, c.ch, mix('#57534e', '#d6d3d1', c.i / 159));
  }
  // Burning eyes under a heavy brow, a mouth of fire.
  const eye = t % 12 < 10 ? '#fef08a' : '#f97316';
  text(cv, DX + 11, DY + 1, '\\', '#ea580c');
  text(cv, DX + 16, DY + 1, '/', '#ea580c');
  text(cv, DX + 11, DY + 2, '@', eye);
  text(cv, DX + 16, DY + 2, '@', eye);
  text(cv, DX + 12, DY + 3, 'vVVv', '#fbbf24');
  text(cv, DX + 13, DY + 4, t % 6 < 3 ? '~~' : '--', '#ef4444');

  // A mane of fire along the head, the shoulders and the back.
  for (let col = 0; col < DEMON[0].length; col++) {
    const row = DEMON.findIndex((line) => line[col] === '#');
    if (row < 0 || row > 6) continue;
    const h = flame(DX + col, u, 0.6);
    const height = Math.round(h * (col > 9 && col < 18 ? 3 : 2));
    for (let k = 1; k <= height; k++) {
      const ch = k === height ? (h > 0.75 ? '^' : "'") : col % 2 ? ')' : '(';
      cv.set(DX + col, DY + row - k, ch, FIRE[Math.max(1, 4 - k)]);
    }
  }
  // Flames licking off its arms and flanks.
  for (let row = 6; row < 16; row++) {
    const line = DEMON[row];
    const a = line.indexOf('#');
    const b = line.lastIndexOf('#');
    for (const [x, dir] of [[DX + a - 1, -1], [DX + b + 1, 1]]) {
      const h = flame(x + row, u, 0.3);
      if (h > 0.72) cv.set(x, DY + row, h > 0.92 ? '*' : dir < 0 ? '(' : ')', FIRE[Math.min(4, 1 + Math.floor(h * 3))]);
    }
  }

  // The whip of flame, from the claw down over the edge of the bridge, writhing twice per loop.
  const [cx, cy] = CLAW;
  const pts = Array.from({ length: 260 }, (_, i) => {
    const p = i / 259;
    return [cx + 0.5 - 2 * p - 2.6 * p * Math.sin(TAU * (2 * u - 1.3 * p)), cy + 0.5 + 12 * p];
  });
  for (const c of trace(pts)) {
    const p = c.i / 259;
    cv.set(c.x, c.y, c.ch, FIRE[Math.max(1, 4 - Math.floor(p * 4))]);
    if (hash(c.x, c.y, t) < 0.25) cv.set(c.x + (hash(c.y, c.x, t) < 0.5 ? -1 : 1), c.y, hash(c.x, t, c.y) < 0.5 ? '*' : '`', FIRE[3]);
  }
}

function wizard(cv, u) {
  // The beard last, over the robe it blows across.
  for (const beard of [false, true]) {
    WIZARD.forEach((line, row) => [...line].forEach((ch, col) => {
      if (ch === ' ') return;
      const part = PARTS[row]?.[col];
      if ((part === 'b') !== beard) return;
      cv.set(WX + col - windShift(part, row, col, u), WY + row, ch, COLOR[part] ?? '#9ca3af');
    }));
  }
  // Long hair streaming back from under the hat, each lock rippling.
  for (let k = 0; k < 4; k++) {
    const y = WY + 9 + k;
    const len = 3 + ((k * 2 + Math.round(2 + 2 * Math.sin(TAU * (2 * u - k / 4)))) % 4);
    for (let i = 1; i <= len; i++) {
      const w = Math.sin(TAU * (2 * u + i / 4 - k / 3));
      cv.set(WX + 6 - i, y, w > 0.4 ? '~' : w < -0.4 ? '_' : '-', i === len ? '#6b7280' : '#c7cdd6');
    }
  }
  // The hem of the robe frays into the wind.
  for (let row = 17; row < WIZARD.length; row++) {
    const left = WIZARD[row].search(/\S/);
    const x = WX + left - windShift('r', row, left, u);
    const len = Math.round(1 + 1.5 * (0.5 + 0.5 * Math.sin(TAU * (2 * u - row / 8))));
    for (let i = 1; i <= len; i++) cv.set(x - i, WY + row, i === len ? '`' : '~', '#6b7280');
  }
}

function frame(f) {
  const t = (f + 24) % N; // the poster frame shows the line written
  const u = t / N;
  const cv = new Canvas(COLS, ROWS, BG);
  const sparks = rng(17 + t);

  // Embers rising in the dark.
  for (let i = 0; i < 14; i++) {
    const x = Math.floor(sparks() * COLS);
    const y = 6 + Math.floor(sparks() * 20);
    if (x > WX - 1 && x < WX + 30) continue;
    cv.set(x, y, sparks() < 0.5 ? '.' : '`', FIRE[2 + Math.floor(sparks() * 2)]);
  }

  demon(cv, t, u);
  wizard(cv, u);

  // The light at the head of the staff, turning, and the staff up to it.
  const top = WY + 4;
  for (let y = top; y < WY + 6; y++) cv.set(STAFF_X, y, '|', COLOR.s);
  const rays = t % 4 < 2 ? ['\\ | /', '--(*)--', '/ | \\'] : ['.  :  .', ' -(@)- ', "'  :  '"];
  const glow = t % 4 < 2 ? '#fffbeb' : '#bae6fd';
  text(cv, STAFF_X - (rays[0].length >> 1), top - 3, rays[0], glow);
  text(cv, STAFF_X - 3, top - 2, rays[1], glow);
  text(cv, STAFF_X - (rays[2].length >> 1), top - 1, rays[2], glow);

  // The bridge: a thin span of stone over the chasm.
  for (let x = 0; x < COLS; x++) {
    cv.set(x, BRIDGE, '=', '#78716c');
    cv.set(x, BRIDGE + 1, x % 6 === 3 ? 'v' : '¯', '#57534e');
  }
  // The fire of the chasm.
  for (let x = 0; x < COLS; x++) {
    const h = flame(x, u);
    const height = Math.round(1 + h * 6);
    for (let k = 0; k < height; k++) {
      const y = ROWS - 1 - k;
      if (y <= BRIDGE + 1) break;
      const heat = 1 - k / height;
      const ch = k === height - 1 ? (h > 0.7 ? '^' : "'") : FLAME[Math.floor(sparks() * FLAME.length)];
      cv.set(x, y, ch, FIRE[Math.max(0, Math.min(4, Math.floor(heat * 4.5)))]);
    }
  }
  // The end of the whip, down in the fire, drawn over it.
  const [cx, cy] = CLAW;
  const tip = Array.from({ length: 80 }, (_, i) => {
    const p = 0.7 + (0.3 * i) / 79;
    return [cx + 0.5 - 2 * p - 2.6 * p * Math.sin(TAU * (2 * u - 1.3 * p)), cy + 0.5 + 12 * p];
  });
  for (const c of trace(tip)) if (c.y > BRIDGE) cv.set(c.x, c.y, c.ch, FIRE[4]);

  // The line, typed then held, then blinking out.
  let shown = 0;
  if (t >= TYPE_FROM) shown = Math.min(LINE.length, t - TYPE_FROM + 1);
  const visible = t < HOLD_TO || (t - HOLD_TO) % 2 === 1 && t < N - 2;
  for (let x = 37; x < 39 + LINE.length; x++) cv.set(x, 1, ' ');
  if (visible) text(cv, 38, 1, LINE.slice(0, shown), '#f8fafc');
  if (visible && shown && shown < LINE.length) cv.set(38 + shown, 1, '_', '#94a3b8');
  return { ms: 100, cels: [cv] };
}

export function draw(font) {
  return { cols: COLS, rows: ROWS, font, layers: [{ name: 'bridge' }], frames: loop(N, frame) };
}
