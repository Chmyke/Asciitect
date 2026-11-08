// Prince of Persia, from memory: the prince in turban, ample shirt and baggy trousers crosses a
// corridor of the palace, his limbs swung by a smooth cycle; the torches on the wall flicker. He runs
// a whole number of strides across a whole number of widths, so the loop has no seam.
import { Canvas } from '../project-text.mjs';
import { BG, TAU, loop, mix, rng } from '../glyph-kit.mjs';

export const meta = {
  title: 'Prince of Persia',
  category: 'character',
  rights: 'protected',
  note: 'Le prince en turban, chemise ample et pantalon bouffant traverse le couloir du palais sur un cycle de course souple, sa ceinture flotte, les torches vacillent.',
};

const COLS = 64;
const ROWS = 36;
const N = 48;
const STRIDE = 8; // frames per running cycle
const SPAN = 72; // the runner wraps over this width (the picture and a margin)
const SPEED = SPAN / N;
const FLOOR = 27;
const P = {
  stone: '#a8906a', stoneDim: '#6b5a42', mortar: '#1c1711', pillar: '#9c8a68', pillarDim: '#5e5040',
  shirt: '#f1f5f9', shirtFold: '#b8c2d0', pants: '#e2e8f0', pantsFold: '#9aa6b8', skin: '#e7b98f', hair: '#3b2a1a',
  sash: '#3b82f6', turban: '#fff7e6', turbanDim: '#c9bfa8', jewel: '#ef4444', slipper: '#d97706',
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

/**
 * The runner at phase phi (one stride per turn), hip at (hx, hy): a white turban, an ample
 * shirt that billows at the back, a blue sash whose end flies behind, puffed trousers gathered
 * at the ankle, pointed slippers. The limbs keep the smooth cycle of strokes; the cloth is
 * built round them.
 */
function runner(cv, hx, hy, phi) {
  const lean = 12 * DEG;
  const neck = polar([hx, hy], -6.2, -lean); // up and a little forward
  const shoulder = [neck[0] - 0.1, neck[1] + 0.8];
  const leg = (p, near) => {
    const color = near ? P.pants : mix(P.pants, BG, 0.5);
    const fold = near ? P.pantsFold : mix(P.pantsFold, BG, 0.5);
    const thigh = 40 * DEG * Math.sin(p);
    const flex = (10 + 80 * Math.max(0, Math.cos(p))) * DEG;
    const knee = polar([hx, hy], 4.8, thigh);
    const ankle = polar(knee, 4.8, thigh - flex);
    // The trouser leg: a full stroke with a fold beside it down to below the knee, where it
    // balloons, then gathers at the ankle.
    line(cv, [hx + 1, hy], [knee[0] + 1, knee[1]], fold);
    line(cv, [hx, hy], knee, color);
    line(cv, knee, ankle, color);
    const puff = [knee[0] + (ankle[0] - knee[0]) * 0.6, knee[1] + (ankle[1] - knee[1]) * 0.6];
    line(cv, [knee[0] - 1, knee[1]], [puff[0] - 1, puff[1]], fold);
    const [ax, ay] = [Math.round(ankle[0]), Math.round(ankle[1])];
    cv.set(ax, ay, 'v', fold);
    cv.set(ax + 1, ay, '>', near ? P.slipper : mix(P.slipper, BG, 0.5));
  };
  const arm = (p, near) => {
    const color = near ? P.shirt : mix(P.shirt, BG, 0.5);
    const upper = -42 * DEG * Math.sin(p);
    const elbow = polar(shoulder, 3, upper);
    const hand = polar(elbow, 2.7, upper + 95 * DEG);
    // A wide sleeve to the elbow, then the forearm and the hand.
    line(cv, shoulder, elbow, color);
    line(cv, [shoulder[0] - 0.8, shoulder[1] + 0.4], [elbow[0] - 0.8, elbow[1]], mix(color, BG, 0.3));
    line(cv, elbow, hand, near ? P.skin : mix(P.skin, BG, 0.5));
  };
  // Far limbs first, dimmer, then the body, then the near limbs.
  leg(phi + Math.PI, false);
  arm(phi, false);
  // The shirt: from the shoulders to the sash, fuller in the middle, its back fluttering.
  const top = Math.round(neck[1]) + 1;
  const waist = Math.round(hy) - 1;
  for (let y = top; y < waist; y++) {
    const k = (y - neck[1]) / (hy - neck[1]);
    const cx = Math.round(neck[0] + (hx - neck[0]) * k);
    const full = k > 0.25 && k < 0.85 ? 1 : 0;
    const flap = Math.sin(phi * 2 + y) > 0.3 ? 1 : 0;
    for (let x = cx - 1 - full - flap; x <= cx + 1; x++) cv.set(x, y, ' ');
    cv.set(cx - 1 - full - flap, y, flap ? '{' : '(', P.shirtFold);
    if (full) cv.set(cx - 1 - flap, y, (y + Math.round(phi)) % 2 ? ':' : '.', P.shirtFold);
    cv.set(cx, y, y === top ? 'v' : ':', P.shirtFold);
    cv.set(cx + 1, y, ')', P.shirt);
  }
  // The sash, its end streaming back in two waves per stride.
  const sx = Math.round(hx);
  text(cv, sx - 1, waist, '===', P.sash);
  for (let i = 1; i <= 3; i++) cv.set(sx - 1 - i, waist + (Math.sin(phi * 2 - i) > 0.4 ? 1 : 0), i === 3 ? '`' : '~', P.sash);
  leg(phi, true);
  arm(phi + Math.PI, true);
  // The head in profile under its turban.
  const hxh = Math.round(neck[0] + 0.5);
  const hyh = Math.round(neck[1]);
  text(cv, hxh - 1, hyh - 2, '.--.', P.turban);
  text(cv, hxh - 1, hyh - 1, '(~~@', P.turban);
  cv.set(hxh + 2, hyh - 1, '@', P.jewel);
  cv.set(hxh - 1, hyh, '(', P.hair);
  cv.set(hxh, hyh, "'", P.skin);
  cv.set(hxh + 1, hyh, '>', P.skin);
  cv.set(hxh - 2, hyh - 1, Math.sin(phi * 2) > 0 ? '~' : '-', P.turbanDim);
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
      const base = mix(P.mortar, P.stoneDim, flick * 0.55);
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
  runner(cv, x, FLOOR - 10 - bob, phi);
  return { ms: 70, cels: [cv] };
}

export function draw(font) {
  return { cols: COLS, rows: ROWS, font, layers: [{ name: 'corridor' }], frames: loop(N, frame) };
}
