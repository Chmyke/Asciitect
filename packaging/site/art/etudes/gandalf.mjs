// "You shall not pass!", from memory: the grey wizard on the narrow stone bridge, staff raised
// and blazing, the fire of the chasm below, the shadow of the demon of flame across the bridge.
// The line writes itself, holds, blinks out; the fire flickers on whole cycles of the loop.
import { Canvas } from '../project-text.mjs';
import { BG, TAU, art, loop, mix, rng, stamp } from '../glyph-kit.mjs';

export const meta = {
  title: 'You shall not pass!',
  category: 'character',
  rights: 'protected',
  note: 'Le magicien lève son bâton qui flamboie sur le pont, le feu monte du gouffre, l\'ombre de flammes gronde en face et la réplique s\'écrit.',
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

// The demon: a shape of shadow with horns and eyes, fringed with flame.
const DEMON = art(String.raw`
 /\                     /\
 \ \     __     __     / /
  \ \   /  \___/  \   / /
   \ \  \ (>   <) /  / /
    \ \  \  \_/  /  / /
     \ \_/'-----'\_/ /
      \   :::::::   /
      /  :::::::::  \
     /  ::::'V'::::  \
    (  :::::::::::::  )
     \_ :::::::::::: _/
       \ ::::::::::: /
        ):::::::::::(
       / :::/   \::: \
      /  ::/     \::  \
         :/       \:
         /         \
       _/           \_ `);
const DX = 36;
const DY = 9;

function text(cv, x, y, s, fg) {
  [...s].forEach((ch, i) => { if (ch !== ' ') cv.set(x + i, y, ch, fg); });
}

const FIRE = ['#7f1d1d', '#b91c1c', '#ea580c', '#f59e0b', '#fde68a'];
const FLAME = ['.', ',', "'", '^', '(', ')', '*', '"'];

/** Height of the fire at column x, time u in [0, 1): whole cycles only. */
function flame(x, u, phase = 0) {
  return 0.5 + 0.3 * Math.sin(TAU * (u * 2 + x / 9 + phase)) + 0.2 * Math.sin(TAU * (u * 5 - x / 4 + phase * 2)) + 0.15 * Math.sin(TAU * (u * 3 + x / 2.3));
}

function frame(f) {
  const t = (f + 24) % N; // the poster frame shows the line written
  const u = t / N;
  const cv = new Canvas(COLS, ROWS, BG);
  const sparks = rng(17 + t);

  // The glow of the fire on the dark, high up: a few embers rising.
  for (let i = 0; i < 14; i++) {
    const x = Math.floor(sparks() * COLS);
    const y = 6 + Math.floor(sparks() * 20);
    if (x > WX - 1 && x < WX + 30) continue;
    cv.set(x, y, sparks() < 0.5 ? '.' : '`', FIRE[2 + Math.floor(sparks() * 2)]);
  }

  // The demon, its fringe of flame flickering.
  stamp(cv, DX, DY, DEMON, (ch, col, row) => {
    if (ch === '>' || ch === '<') return t % 12 < 10 ? '#fde047' : '#f97316';
    if (ch === ':') return mix('#3f0d0d', '#7f1d1d', 0.5 + 0.5 * Math.sin(TAU * (u * 2 + row / 4)));
    return mix('#7c2d12', '#ef4444', 0.5 + 0.5 * Math.sin(TAU * (u * 3 + row / 5 + col / 7)));
  });
  // The smouldering inside of the demon.
  const EMBER = [':', ';', '.', ':', "'", ','];
  DEMON.forEach((line, row) => [...line].forEach((ch, col) => {
    if (ch === ':') cv.set(DX + col, DY + row, EMBER[(row * 3 + col * 5 + Math.floor(t / 4)) % EMBER.length], null);
  }));
  for (let row = 0; row < DEMON.length; row++) {
    const line = DEMON[row];
    const a = line.search(/\S/);
    const b = line.length - 1 - [...line].reverse().join('').search(/\S/);
    if (a < 0) continue;
    for (const [x, dir] of [[DX + a - 1, -1], [DX + b + 1, 1]]) {
      const h = flame(x + row, u, 0.3);
      if (h > 0.45) cv.set(x, DY + row, h > 0.8 ? '*' : dir < 0 ? '(' : ')', FIRE[Math.min(4, 1 + Math.floor(h * 3))]);
      if (h > 0.75) cv.set(x + dir, DY + row, "'", FIRE[1]);
    }
  }

  // The wizard.
  stamp(cv, WX, WY, WIZARD, (ch, col, row) => COLOR[PARTS[row]?.[col]] ?? '#9ca3af');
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

  // The line, typed then held, then blinking out.
  let shown = 0;
  if (t >= TYPE_FROM) shown = Math.min(LINE.length, t - TYPE_FROM + 1);
  const visible = t < HOLD_TO || (t - HOLD_TO) % 2 === 1 && t < N - 2;
  if (visible) text(cv, 38, 2, LINE.slice(0, shown), '#f8fafc');
  if (visible && shown && shown < LINE.length) cv.set(38 + shown, 2, '_', '#94a3b8');
  return { ms: 100, cels: [cv] };
}

export function draw(font) {
  return { cols: COLS, rows: ROWS, font, layers: [{ name: 'bridge' }], frames: loop(N, frame) };
}
