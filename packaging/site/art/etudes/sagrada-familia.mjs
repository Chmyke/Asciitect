// The Sagrada Família, a building site for a hundred and forty years: spires like stone combs
// with colored pinnacles, a carved façade, and two tower cranes turning above it all. One crane
// turns a full circle per loop, the other swings back and forth with a load on its hook.
import { Canvas } from '../project-text.mjs';
import { TAU, clamp, loop, mix } from '../glyph-kit.mjs';

export const meta = {
  title: 'Sagrada Família',
  category: 'place',
  rights: 'free',
  note: 'Le chantier sans fin : une grue fait le tour complet, l\'autre balance une charge au bout de son câble entre les flèches.',
};

const COLS = 64;
const ROWS = 36;
const FRAMES = 48;
const GROUND = 33;

const hash = (x, y, s = 0) => {
  let h = Math.imul(x + 101, 374761393) ^ Math.imul(y + 7, 668265263) ^ Math.imul(s + 3, 1274126177);
  h = Math.imul(h ^ (h >>> 13), 1103515245);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
};

const STONE = '#c9a97a';
const STONE_DARK = '#6e5638';
const STONE_SHADE = '#8f7350';

// Spires: axis x, top row, base row, half width at the base, pinnacle colors.
const SPIRES = [
  { x: 12.5, top: 7, base: 24, w: 2, tip: ['#e8443a', '#f2c14a'] },
  { x: 18.5, top: 4, base: 24, w: 2, tip: ['#f2c14a', '#ffffff'] },
  { x: 44.5, top: 4, base: 24, w: 2, tip: ['#f2c14a', '#ffffff'] },
  { x: 50.5, top: 7, base: 24, w: 2, tip: ['#e8443a', '#f2c14a'] },
  { x: 25.5, top: 8, base: 22, w: 2, tip: ['#ffffff', '#7fb0d8'] },
  { x: 38.5, top: 8, base: 22, w: 2, tip: ['#ffffff', '#7fb0d8'] },
  { x: 31.5, top: 3, base: 22, w: 3, tip: ['#ffffff', '#f2c14a'], cross: true },
];

function sky(cv) {
  for (let y = 0; y < ROWS; y++) {
    for (let x = 0; x < COLS; x++) {
      const bg = mix('#5b8fc6', '#f0d9b0', (y / GROUND) ** 1.2);
      const h = hash(x, y);
      const ch = h < 0.2 ? '.' : h < 0.35 ? '`' : h < 0.5 ? "'" : h < 0.6 ? '-' : ',';
      cv.set(x, y, ch, mix(bg, '#ffffff', 0.12), bg);
    }
  }
}

/** One spire: a tall comb of stone, pointed at the top, louvers in a spiral, a colored pinnacle. */
function spire(cv, s, t) {
  for (let y = s.top + 2; y <= s.base; y++) {
    const u = (y - s.top - 2) / (s.base - s.top - 2);
    const taper = u < 0.5;
    const hw = taper ? 0.5 + (s.w - 0.5) * Math.sin((u / 0.5) * Math.PI / 2) : s.w;
    for (let x = Math.floor(s.x - hw - 0.5); x <= Math.ceil(s.x + hw + 0.5); x++) {
      const d = x + 0.5 - s.x;
      const ad = Math.abs(d);
      if (ad > hw + 0.5) continue;
      const c = cv.get(x, y);
      const lit = d < 0;
      if (ad > hw - 0.5) {
        // The outline stays on the sky: / \ where it narrows, ( ) where it runs straight.
        const ch = taper ? (lit ? '/' : '\\') : lit ? '(' : ')';
        cv.set(x, y, ch, lit ? '#f4e2bc' : STONE_DARK, mix(c.bg, STONE, 0.35));
        continue;
      }
      const k = (y * 2 + x + Math.round(d)) % 4;
      const ch = ad < 0.6 && !taper ? '|' : ['o', '=', ':', '-'][k];
      cv.set(x, y, ch, '#4a3a26', mix(c.bg, lit ? STONE : STONE_SHADE, 0.9));
    }
  }
  // Pinnacle: a ball of colored tiles that glints, or the cross on the highest tower.
  const px = Math.floor(s.x);
  const glint = Math.floor(t * 4 + s.x) % 4;
  if (s.cross) {
    cv.set(px, s.top - 2, '|', '#ffffff');
    cv.set(px - 1, s.top - 1, '-', '#ffffff');
    cv.set(px, s.top - 1, '+', '#ffffff');
    cv.set(px + 1, s.top - 1, '-', '#ffffff');
    cv.set(px, s.top, '*', glint === 0 ? '#ffffff' : '#f2c14a');
  } else {
    cv.set(px, s.top, glint === 0 ? '*' : '+', s.tip[1]);
  }
  cv.set(px - 1, s.top + 1, '(', s.tip[0]);
  cv.set(px, s.top + 1, glint === 1 ? '@' : 'O', s.tip[1]);
  cv.set(px + 1, s.top + 1, ')', s.tip[0]);
}

const PORTALS = [[22, 4], [31.5, 5], [41, 4]];

/** The façade: a carved wall with three portals, its stone crowded with figures. */
function facade(cv) {
  const carve = ['@', '&', '%', '*', '§', '8', '#', ';', '{', '}'];
  for (let y = 20; y < GROUND; y++) {
    for (let x = 8; x < 56; x++) {
      const c = cv.get(x, y);
      const from = Math.abs(x + 0.5 - 31.5);
      if (y < 24 && from > 22 - (24 - y) * 2) continue;
      const inPortal = (yy) => PORTALS.find(([px, pw]) => {
        const dx = Math.abs(x + 0.5 - px);
        return dx < pw - 1 && yy > GROUND - 1 - pw * 1.6 + (dx * dx) / pw;
      });
      if (inPortal(y)) {
        cv.set(x, y, y === GROUND - 1 ? '_' : y % 2 ? ':' : '.', '#5a4428', '#20160c');
        continue;
      }
      const below = inPortal(y + 1);
      if (below) {
        // The pointed arch of the portal, drawn on the stone.
        const dx = x + 0.5 - below[0];
        cv.set(x, y, Math.abs(dx) < 0.6 ? '^' : dx < 0 ? '/' : '\\', '#2a1c0e', STONE_SHADE);
        continue;
      }
      const h = Math.floor(hash(x, y, 3) * 4) / 4;
      const ch = y === 20 || y === 24 ? (x % 2 ? '^' : 'A') : carve[Math.floor(hash(x, y, 11) * carve.length)];
      cv.set(x, y, ch, mix('#4a3a26', '#f4e2bc', h * 0.4), mix(STONE, STONE_SHADE, Math.floor((y - 20) / 4) * 0.15 + h * 0.15));
    }
  }
  // Ground and the street.
  for (let y = GROUND; y < ROWS; y++) {
    for (let x = 0; x < COLS; x++) {
      const h = hash(x, y, 8);
      cv.set(x, y, y === GROUND ? '_' : ['.', ',', '-', '.'][Math.floor(h * 4)], '#6a6058', mix('#a89a88', '#7c7064', (y - GROUND) / 3));
    }
  }
}

/** A tower crane: a lattice mast, a jib turning about it (`angle`), a hook and its load. */
function crane(cv, mx, top, angle, len, back, hookDrop, front) {
  const yellow = '#f0b428';
  const jib = Math.cos(angle) * len;
  const counter = -Math.cos(angle) * back;
  const draw = (layer) => {
    // Behind the spires when the jib points away from us, in front when it comes toward us.
    if (layer !== (Math.sin(angle) > 0)) return;
    const step = Math.sign(jib) || 1;
    for (let k = 1; k <= Math.abs(jib); k++) cv.set(mx + step * k, top, k % 2 ? '=' : (step > 0 ? '>' : '<'), yellow);
    for (let k = 1; k <= Math.abs(jib) - 1; k++) cv.set(mx + step * k, top + 1, k % 2 ? '\\' : '/', mix(yellow, '#000000', 0.25));
    for (let k = 1; k <= Math.abs(counter); k++) cv.set(mx - step * k, top, '=', yellow);
    if (Math.abs(counter) >= 1) cv.set(mx - step * Math.round(Math.abs(counter)), top + 1, '#', '#7a7a80');
    // Cable, hook and a load of stone.
    const hx = mx + Math.round(jib * 0.85);
    if (Math.abs(jib) > 1.5) {
      for (let k = 1; k < hookDrop; k++) cv.set(hx, top + 1 + k, '|', '#2a2a2a');
      cv.set(hx, top + 1 + hookDrop, 'J', '#2a2a2a');
      [...'[##]'].forEach((ch, i) => cv.set(hx - 1 + i, top + 2 + hookDrop, ch, '#f4e2bc', STONE_SHADE));
    }
  };
  // Mast.
  const mast = () => {
    for (let y = top - 2; y < GROUND; y++) {
      cv.set(mx, y, y < top ? '^' : y % 2 ? 'X' : '#', yellow);
    }
    cv.set(mx, top, '+', '#ffffff');
  };
  return { back: () => draw(false), mast, front: () => draw(true) };
}

function scene(t) {
  const cv = new Canvas(COLS, ROWS);
  sky(cv);
  const a = crane(cv, 6, 6, TAU * t + 0.6, 14, 4, 3 + Math.round(2 * (1 - Math.cos(TAU * t * 2)) / 2));
  const b = crane(cv, 58, 3, Math.PI + 0.9 * Math.sin(TAU * t) - 0.2, 15, 4, 6 + Math.round(4 * (1 - Math.cos(TAU * t)) / 2));
  a.back();
  b.back();
  a.mast();
  b.mast();
  for (const s of SPIRES) spire(cv, s, t);
  facade(cv);
  a.front();
  b.front();
  return cv;
}

export function draw(font) {
  const frames = loop(FRAMES, (f) => ({ ms: 120, cels: [scene(f / FRAMES)] }));
  return { cols: COLS, rows: ROWS, font, layers: [{ name: 'Sagrada' }], frames };
}
