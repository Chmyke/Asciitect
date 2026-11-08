// Space Invaders, from memory: the fleet marches left and right in two poses, the cannon slides
// under one alien, fires, the alien bursts, and comes back as a flicker of dots before the loop.
import { Canvas } from '../project-text.mjs';
import { BG, art, loop, rng, stamp } from '../glyph-kit.mjs';

export const meta = {
  title: 'Space Invaders',
  category: 'character',
  rights: 'protected',
  note: 'La flotte avance en marche sur deux poses, le canon glisse et tire, un alien explose puis revient en scintillant ; une soucoupe traverse le haut.',
};

const COLS = 64;
const ROWS = 36;
const N = 32;

const C = {
  squid: '#e879f9', crab: '#67e8f9', octo: '#a3e635', cannon: '#4ade80', bunker: '#22c55e',
  shot: '#f8fafc', bomb: '#fbbf24', boom: ['#fde68a', '#fb923c', '#ef4444', '#7f1d1d'],
  ufo: '#f87171', text: '#e2e8f0', dim: '#64748b', star: '#334155', ground: '#16a34a',
};

// Two poses per kind, 7 wide and 3 tall.
const ALIENS = {
  squid: [art(String.raw`
  ,^,
 (o.o)
 /'"'\ `), art(String.raw`
  ,^,
 (o.o)
  \"/  `)],
  crab: [art(String.raw`
 \,-,/
 {O_O}
 /' '\ `), art(String.raw`
 ,-^-,
\{O_O}/
  / \  `)],
  octo: [art(String.raw`
 .-=-.
{=o o=}
 ^/ \^ `), art(String.raw`
 .-=-.
{=o o=}
/^   ^\ `)],
};
const ROW_KINDS = ['squid', 'crab', 'crab', 'octo'];
const FLEET_COLS = 6;
const FLEET_X = 4;
const FLEET_Y = 5;

const CANNON = art(String.raw`
   |
 _/A\_
[=====]`);
const UFO = art(String.raw`
 _/^^\_
(_o_o_o)`);
const BUNKER = art(String.raw`
 .===.
/:::::\
|:/ \:|`);

// The march: right by one cell every two frames, then back. Never more than 8 cells.
const wrap = (f) => ((f % N) + N) % N;
const march = (f) => (wrap(f) < N / 2 ? Math.floor(wrap(f) / 2) : Math.floor((N - wrap(f)) / 2));
const pose = (f) => Math.floor(wrap(f) / 2) % 2;
const alienX = (f, col) => FLEET_X + march(f) + col * 8;
const alienY = (row) => FLEET_Y + row * 4;

// The target: bottom row, fourth alien. The shot leaves at SHOT and climbs two rows a frame.
const TARGET = { row: 3, col: 3 };
const SHOT = 6;
const CANNON_Y = 30;
const shotY = (f) => CANNON_Y - 1 - (f - SHOT) * 2;
const HIT = SHOT + Math.ceil((CANNON_Y - 1 - (alienY(TARGET.row) + 2)) / 2);
const AIM = alienX(HIT, TARGET.col) + 3;
const REBORN = 24;

function cannonX(f) {
  const home = 10;
  if (f <= SHOT) return Math.round(home + (AIM - home) * (f / SHOT));
  if (f < 20) return AIM;
  return Math.round(AIM + (home - AIM) * Math.min(1, (f - 20) / (N - 20)));
}

function text(cv, x, y, s, fg) {
  [...s].forEach((ch, i) => cv.set(x + i, y, ch, fg));
}

function frame(f) {
  const t = f % N;
  const cv = new Canvas(COLS, ROWS, BG);
  // Faint stars, fixed.
  const r = rng(7);
  for (let i = 0; i < 28; i++) cv.set(Math.floor(r() * COLS), 2 + Math.floor(r() * 24), r() < 0.5 ? '.' : '·', C.star);

  text(cv, 1, 0, 'SCORE<1>', C.text);
  text(cv, 1, 1, '0470', C.text);
  text(cv, 26, 0, 'HI-SCORE', C.text);
  text(cv, 28, 1, '1990', C.text);
  text(cv, 52, 0, 'SCORE<2>', C.dim);

  // The mystery ship crosses the top once per loop, off screen at both ends.
  const ux = -9 + Math.round((t / N) * (COLS + 10));
  stamp(cv, ux, 2, UFO, C.ufo);

  // The fleet.
  ROW_KINDS.forEach((kind, row) => {
    for (let col = 0; col < FLEET_COLS; col++) {
      const x = alienX(t, col);
      const y = alienY(row);
      if (row === TARGET.row && col === TARGET.col && t >= HIT) {
        const k = t - HIT;
        if (k < 5) {
          const boom = [
            art(String.raw`
  \|/
 -(*)-
  /|\  `),
            art(String.raw`
 \ | /
-- * --
 / | \ `),
            art(String.raw`
\  '  /
 ' . '
/  ,  \ `),
            art(String.raw`
 .   .
   ·
 '   ' `),
            art(String.raw`

   .
       `),
          ][k];
          stamp(cv, x, y, boom, C.boom[Math.min(3, k)]);
        } else if (t >= REBORN) {
          // Comes back: a flicker of dots, then the alien.
          const g = rng(100 + t);
          const sprite = ALIENS[kind][pose(t)];
          const shown = (t - REBORN) / (N - REBORN);
          stamp(cv, x, y, sprite, (ch) => (g() < shown ? C[kind] : null));
          for (let i = 0; i < 3; i++) cv.set(x + Math.floor(g() * 7), y + Math.floor(g() * 3), g() < 0.5 ? '.' : '+', '#a5b4fc');
        }
        continue;
      }
      stamp(cv, x, y, ALIENS[kind][pose(t)], C[kind]);
    }
  });

  // Bombs: two zigzags falling from the fleet, each on its own period dividing the loop.
  [[1, 0, 16], [5, 8, 16]].forEach(([col, phase, period]) => {
    const k = (t + phase) % period;
    const bx = alienX(t - k, col) + 3;
    const by = alienY(3) + 3 + k * 2;
    if (by < CANNON_Y - 2) cv.set(bx, by, k % 2 ? '/' : '\\', C.bomb);
    if (by - 1 < CANNON_Y - 2 && by - 1 > alienY(3) + 2) cv.set(bx, by - 1, k % 2 ? '\\' : '/', C.bomb);
  });

  // The shot.
  if (t >= SHOT && t < HIT) {
    const sy = shotY(t);
    cv.set(AIM, sy, '|', C.shot);
    cv.set(AIM, sy + 1, "'", '#94a3b8');
  }

  // Bunkers and the cannon.
  [6, 22, 38, 54].forEach((x) => stamp(cv, x - 3, 25, BUNKER, C.bunker));
  const cx = cannonX(t);
  stamp(cv, cx - 3, CANNON_Y - 1, CANNON, (ch) => (ch === 'A' ? '#bbf7d0' : C.cannon));
  if (t === SHOT) cv.set(cx, CANNON_Y - 2, '*', C.shot);

  // Ground, lives.
  for (let x = 0; x < COLS; x++) cv.set(x, 33, '_', C.ground);
  text(cv, 1, 34, '3', C.text);
  stamp(cv, 4, 34, ['/A\\', ''], C.cannon);
  stamp(cv, 9, 34, ['/A\\', ''], C.cannon);
  text(cv, 50, 34, 'CREDIT 00', C.text);
  return { ms: 110, cels: [cv] };
}

export function draw(font) {
  return { cols: COLS, rows: ROWS, font, layers: [{ name: 'invaders' }], frames: loop(N, frame) };
}
