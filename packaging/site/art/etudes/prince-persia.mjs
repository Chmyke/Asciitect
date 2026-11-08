// Prince of Persia, from memory: a small runner in white crosses a corridor of the palace, his
// limbs swung by a smooth cycle and drawn as strokes; the torches on the wall flicker. He runs
// a whole number of strides across a whole number of widths, so the loop has no seam.
import { Canvas } from '../project-text.mjs';
import { BG, TAU, loop, mix, rng } from '../glyph-kit.mjs';

export const meta = {
  title: 'Prince of Persia',
  category: 'character',
  rights: 'protected',
  note: 'Le petit coureur traverse le couloir du palais sur un cycle de course souple (bras et jambes en traits), les torches vacillent.',
};

const COLS = 64;
const ROWS = 36;
const N = 48;
const STRIDE = 8; // frames per running cycle
const SPAN = 72; // the runner wraps over this width (the picture and a margin)
const SPEED = SPAN / N;
const FLOOR = 27;
const P = {
  stone: '#a8906a', stoneDim: '#6b5a42', mortar: '#2c241a', pillar: '#d6c4a1', pillarDim: '#8c7a5c',
  shirt: '#f1f5f9', pants: '#e2e8f0', skin: '#e7b98f', hair: '#3b2a1a', sash: '#3b82f6',
  flame: ['#fef3c7', '#fde047', '#f59e0b', '#ea580c', '#9a3412'], iron: '#57534e',
};

function text(cv, x, y, s, fg) {
  [...s].forEach((ch, i) => { if (ch !== ' ') cv.set(x + i, y, ch, fg); });
}

const polar = (o, len, ang) => [o[0] + Math.sin(ang) * len, o[1] + Math.cos(ang) * len];
const DEG = Math.PI / 180;

/** A straight stroke from a to b, one cell per row where it climbs, one per column where it runs. */
function line(cv, a, b, color) {
  const [dx, dy] = [b[0] - a[0], b[1] - a[1]];
  if (Math.abs(dy) >= Math.abs(dx)) {
    const n = Math.max(1, Math.round(Math.abs(dy)));
    const s = dx / (dy || 1e-9);
    const ch = Math.abs(s) < 0.3 ? '|' : s > 0 ? '\\' : '/';
    for (let i = 0; i <= n; i++) {
      const y = a[1] + (dy * i) / n;
      cv.set(Math.round(a[0] + (dx * i) / n), Math.round(y), ch, color);
    }
  } else {
    const n = Math.max(1, Math.round(Math.abs(dx)));
    const s = dy / dx;
    for (let i = 0; i <= n; i++) {
      const y = a[1] + (dy * i) / n;
      const ch = Math.abs(s) > 0.45 ? (s > 0 ? '\\' : '/') : y - Math.floor(y) < 0.5 ? '-' : '_';
      cv.set(Math.round(a[0] + (dx * i) / n), Math.round(y), ch, color);
    }
  }
}

/** The runner at phase phi (one stride per turn), hip at (hx, hy). */
function runner(cv, hx, hy, phi) {
  const lean = 12 * DEG;
  const neck = polar([hx, hy], -4.6, -lean); // up and a little forward
  const shoulder = [neck[0] - 0.1, neck[1] + 0.8];
  const leg = (p, color) => {
    const thigh = 40 * DEG * Math.sin(p);
    const flex = (10 + 80 * Math.max(0, Math.cos(p))) * DEG;
    const knee = polar([hx, hy], 3.6, thigh);
    const ankle = polar(knee, 3.6, thigh - flex);
    line(cv, [hx, hy], knee, color);
    line(cv, knee, ankle, color);
    cv.set(Math.round(ankle[0]) + 1, Math.round(ankle[1]), '_', color);
  };
  const arm = (p, color) => {
    const upper = -42 * DEG * Math.sin(p);
    const elbow = polar(shoulder, 2.2, upper);
    const hand = polar(elbow, 2, upper + 95 * DEG);
    line(cv, shoulder, elbow, color);
    line(cv, elbow, hand, color);
  };
  // Far limbs first, in a dimmer white, then the body, then the near limbs.
  leg(phi + Math.PI, mix(P.pants, BG, 0.45));
  arm(phi, mix(P.shirt, BG, 0.45));
  line(cv, [hx, hy - 0.5], neck, P.shirt);
  line(cv, [hx + 1, hy - 0.5], [neck[0] + 1, neck[1] + 1], mix(P.shirt, BG, 0.2));
  leg(phi, P.pants);
  arm(phi + Math.PI, P.shirt);
  // Sash at the waist, head and hair.
  cv.set(Math.round(hx), Math.round(hy) - 1, '=', P.sash);
  cv.set(Math.round(hx) + 1, Math.round(hy) - 1, '=', P.sash);
  const hxh = Math.round(neck[0] + 0.5);
  const hyh = Math.round(neck[1]) - 1;
  cv.set(hxh, hyh, 'o', P.skin);
  cv.set(hxh + 1, hyh, ')', P.skin);
  cv.set(hxh - 1, hyh, '(', P.hair);
  cv.set(hxh, hyh - 1, '_', P.hair);
  cv.set(hxh - 1, hyh - 1, ',', P.hair);
}

function torch(cv, x, y, t, seed) {
  const r = rng(seed * 1000 + t);
  text(cv, x - 1, y + 1, '\\_/', P.iron);
  cv.set(x, y + 2, '|', P.iron);
  cv.set(x, y + 3, '|', P.iron);
  const h = 2 + Math.floor(r() * 2);
  for (let k = 0; k < h; k++) {
    const dx = k === 0 ? 0 : Math.floor(r() * 3) - 1;
    const ch = k === 0 ? '(' + ')' : k === h - 1 ? (r() < 0.5 ? "'" : '^') : r() < 0.5 ? ')' : '(';
    if (k === 0) text(cv, x - 1, y, '(*)', P.flame[1 + Math.floor(r() * 2)]);
    else cv.set(x + dx, y - k, ch, P.flame[Math.min(4, k + Math.floor(r() * 2))]);
  }
  if (r() < 0.5) cv.set(x + (r() < 0.5 ? -2 : 2), y - 1 - Math.floor(r() * 3), '.', P.flame[2]);
}

function frame(f) {
  const t = f % N;
  const cv = new Canvas(COLS, ROWS, BG);
  // The back wall: courses of stone, faint, with a warm glow round each torch.
  const torches = [[22, 13], [44, 13]];
  for (let y = 4; y < FLOOR; y++) {
    for (let x = 0; x < COLS; x++) {
      const course = Math.floor((y - 4) / 3);
      const joint = (y - 4) % 3 === 2;
      const off = course % 2 ? 4 : 0;
      const glow = Math.max(...torches.map(([tx, ty]) => Math.max(0, 1 - Math.hypot(x - tx, (y - ty) * 1.6) / 11)));
      const flick = glow * (0.85 + 0.15 * Math.sin(TAU * (t / N) * 6 + x));
      const base = mix(P.mortar, P.stoneDim, flick);
      if (joint) cv.set(x, y, (x + off) % 8 === 0 ? '|' : '_', base);
      else if ((x + off) % 8 === 0) cv.set(x, y, '|', base);
      else if ((x * 7 + y * 13) % 17 === 0) cv.set(x, y, '.', base);
    }
  }
  // Ceiling and the ledge of the floor.
  for (let x = 0; x < COLS; x++) {
    cv.set(x, 0, x % 4 === 0 ? '|' : '_', P.stoneDim);
    cv.set(x, 1, x % 4 === 2 ? '|' : '_', P.stoneDim);
    cv.set(x, 2, '=', P.stone);
    cv.set(x, 3, x % 2 ? 'v' : '¯', P.stoneDim);
    cv.set(x, FLOOR, '_', P.pillar);
    cv.set(x, FLOOR + 1, '=', P.stone);
    for (let y = FLOOR + 2; y < ROWS; y++) {
      const off = (y - FLOOR) % 2 ? 0 : 3;
      cv.set(x, y, (x + off) % 6 === 0 ? '|' : y % 2 ? '_' : ' ', P.stoneDim);
    }
  }
  // Pillars with their capitals and bases.
  for (const px of [8, 33, 56]) {
    text(cv, px - 2, 4, '[===]', P.pillar);
    text(cv, px - 1, 5, '\\_/', P.pillarDim);
    for (let y = 6; y < FLOOR - 1; y++) {
      cv.set(px - 1, y, '|', P.pillar);
      cv.set(px, y, (y % 3) ? ':' : '.', P.pillarDim);
      cv.set(px + 1, y, '|', P.pillar);
    }
    text(cv, px - 1, FLOOR - 1, '/_\\', P.pillarDim);
    text(cv, px - 2, FLOOR, '[___]', P.pillar);
  }
  torches.forEach(([x, y], i) => torch(cv, x, y, t, i + 1));
  // A hanging banner.
  for (let y = 4; y < 10; y++) text(cv, 44 - 1, y, y === 9 ? '\\/' : '||', y === 9 ? '#b91c1c' : '#7f1d1d');
  text(cv, 44 - 1, 6, '<>', '#fbbf24');

  // The runner.
  const x = ((31 + SPEED * t) % SPAN + SPAN) % SPAN - 4;
  const phi = TAU * (t / STRIDE + 0.25); // the poster frame shows a full stride
  const bob = 0.5 * Math.abs(Math.cos(phi));
  runner(cv, x, FLOOR - 8 - bob, phi);
  return { ms: 70, cels: [cv] };
}

export function draw(font) {
  return { cols: COLS, rows: ROWS, font, layers: [{ name: 'corridor' }], frames: loop(N, frame) };
}
