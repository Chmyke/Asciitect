// Draft study: the meme "How it started / How it's going". On the left, a shy :) alone in its
// frame; on the right, a ringed gas giant that turns, a moon on its orbit, a shooting star.
import { BG, TAU, clamp, loop, mix, rng } from '../glyph-kit.mjs';
import { Canvas } from '../project-text.mjs';

export const meta = {
  title: 'How it started',
  category: 'meme',
  rights: 'free',
  note: 'À gauche, un :) timide qui cligne ; à droite, une planète à anneaux tourne, sa lune passe derrière elle et une étoile filante traverse.',
};

const W = 64;
const H = 36;
const F = 32;
const MS = 110;

const FRAME_INK = '#5b6b80';
const TITLE_INK = '#e6edf3';

function text(cv, x, y, s, ink) {
  [...s].forEach((ch, i) => ch !== ' ' && cv.set(x + i, y, ch, ink));
}

function box(cv, x0, y0, x1, y1, ink) {
  for (let x = x0 + 1; x < x1; x++) {
    cv.set(x, y0, '─', ink);
    cv.set(x, y1, '─', ink);
  }
  for (let y = y0 + 1; y < y1; y++) {
    cv.set(x0, y, '│', ink);
    cv.set(x1, y, '│', ink);
  }
  cv.set(x0, y0, '╭', ink);
  cv.set(x1, y0, '╮', ink);
  cv.set(x0, y1, '╰', ink);
  cv.set(x1, y1, '╯', ink);
}

// The planet: center, radius, the tilt of its ring, the light.
const CX = 48;
const CY = 19;
const R = 9.6;
const TILT = -0.22;
const SQUASH = 0.24;
const LIGHT = (() => {
  const v = [-0.55, -0.5, 0.67];
  const n = Math.hypot(...v);
  return v.map((c) => c / n);
})();
// Bands of the gas giant from north to south: glyph and color.
const BANDS = [
  ['-', '#e8d2a6'],
  ['~', '#c98a4b'],
  ['=', '#f2e2c0'],
  ['~', '#b5653a'],
  ['-', '#e9c98f'],
  ['=', '#d9a066'],
  ['~', '#a8552f'],
  ['-', '#f0dcb0'],
];
const SHADES = 6;
// Dark to light: the sphere is modeled by how much ink each glyph carries.
const RAMP = [...'.,:;-~=+*oO%@'];
const shade = (ink, lit) => mix('#0d1117', ink, Math.round(clamp(lit, 0, 1) * SHADES) / SHADES);

/** Where a cell falls in the plane of the ring: its radius (in planet radii) and angle, and
 * whether it is on the near side. */
function ringAt(x, y) {
  const dx = (x + 0.5 - CX) / R;
  const dy = (y + 0.5 - CY) / R;
  const c = Math.cos(-TILT);
  const s = Math.sin(-TILT);
  const u = dx * c - dy * s;
  const v = (dx * s + dy * c) / SQUASH;
  return { rho: Math.hypot(u, v), angle: Math.atan2(v, u), near: v > 0 };
}

export function draw(font) {
  const r = rng(42);
  const stars = [];
  for (let i = 0; i < 46; i++) {
    const x = 34 + Math.floor(r() * 29);
    const y = 4 + Math.floor(r() * 31);
    stars.push({ x, y, p: Math.floor(r() * F), k: Math.floor(r() * 3) });
  }
  const frames = loop(F, (f) => {
    const t = f % F;
    const cv = new Canvas(W, H, BG);
    // Frames and captions.
    box(cv, 0, 2, 30, 35, FRAME_INK);
    box(cv, 33, 2, 63, 35, FRAME_INK);
    text(cv, 8, 1, 'How it started', TITLE_INK);
    text(cv, 41, 1, "How it's going", TITLE_INK);

    // The left panel: one shy face, blinking twice.
    const blink = t === 9 || t === 23 || t === 25;
    cv.set(14, 19, blink ? '.' : ':', '#c9d1d9');
    cv.set(15, 19, ')', '#c9d1d9');

    // The right panel: stars first, twinkling twice per loop.
    for (const s of stars) {
      const ph = (t * 2 + s.p) % F;
      const ch = ph < 3 ? ['+', '*', '+'][ph] : ['.', '·', "'"][s.k];
      const ink = ph < 3 ? '#ffffff' : ['#6e7681', '#8b949e', '#58657a'][s.k];
      cv.set(s.x, s.y, ch, ink);
    }
    // A shooting star across the top, once per loop.
    if (t >= 4 && t < 13) {
      const hx = 60 - (t - 4) * 3;
      const hy = 4 + (t - 4);
      for (let k = 0; k < 6; k++) {
        const x = hx + k * 3;
        const y = hy - k;
        if (x > 33 && x < 63 && y > 2) cv.set(x, y, k === 0 ? '*' : k < 3 ? '\\' : '`', k === 0 ? '#ffffff' : k < 3 ? '#a5d6ff' : '#4b6584');
      }
    }
    // The moon, once around per loop; hidden when it passes behind the planet.
    const a = (TAU * t) / F;
    const mx = CX + Math.cos(a) * 13.5;
    const my = CY + Math.sin(a) * 4.2 - Math.cos(a) * 2.6;
    const behind = Math.sin(a) < 0;
    const rot = (TAU * t) / F;
    for (let y = 3; y < 35; y++) {
      for (let x = 34; x < 63; x++) {
        const dx = (x + 0.5 - CX) / R;
        const dy = (y + 0.5 - CY) / R;
        const r2 = dx * dx + dy * dy;
        const ring = ringAt(x, y);
        const inRing = ring.rho > 1.32 && ring.rho < 2.2 && Math.abs(ring.rho - 1.78) > 0.06;
        const ringCell = (lit) => {
          // Particles of the ring travel along it: the glyph pattern turns with the planet.
          const outer = ring.rho > 1.78;
          const spin = (((Math.floor((ring.angle / TAU) * 32) + t * (outer ? 1 : 2)) % 4) + 4) % 4;
          const ch = outer ? ['-', '-', '=', '-'][spin] : ['=', '=', '~', '='][spin];
          return [ch, shade(outer ? '#9fb3c8' : '#dbe7f3', lit)];
        };
        if (r2 <= 1 && !(inRing && ring.near)) {
          const z = Math.sqrt(1 - r2);
          const lit = Math.max(0, dx * LIGHT[0] + dy * LIGHT[1] + z * LIGHT[2]);
          // Latitude and longitude in the frame of the ring, so the bands follow its tilt.
          const c = Math.cos(-TILT);
          const sn = Math.sin(-TILT);
          const ty = dx * sn + dy * c;
          const tx = dx * c - dy * sn;
          const lat = Math.asin(clamp(-ty, -1, 1));
          const lon = Math.atan2(tx, z) + rot;
          const wave = 0.1 * Math.sin(lon * 3);
          const band = clamp(Math.floor(((lat + wave) / Math.PI + 0.5) * BANDS.length), 0, BANDS.length - 1);
          // The storm: an oval in the southern bands that comes round once per loop.
          const sl = Math.atan2(Math.sin(lon - 1), Math.cos(lon - 1));
          const storm = Math.hypot(sl / 0.34, (lat + 0.4) / 0.13) < 1 && z > 0.2;
          // The sphere is shaded by the density of its glyphs, the bands by their color.
          const level = Math.floor(clamp(lit ** 1.7, 0, 0.999) * RAMP.length);
          const ink = storm ? '#ff6a4d' : BANDS[band][1];
          cv.set(x, y, RAMP[level], shade(ink, 0.3 + 0.7 * lit));
        } else if (inRing) {
          // The far side of the ring passes behind the planet, and lies in its shadow there.
          const shadowed = !ring.near && Math.abs(ring.angle + Math.PI / 2) < 0.5;
          const [ch, ink] = ringCell(shadowed ? 0.3 : ring.near ? 1 : 0.75);
          cv.set(x, y, ch, ink);
        }
      }
    }
    const moonHidden = behind && Math.hypot((mx - CX) / R, (my - CY) / R) < 1.05;
    if (!moonHidden) {
      cv.set(Math.floor(mx), Math.floor(my), 'O', behind ? '#8b949e' : '#d8dee9');
      cv.set(Math.floor(mx) + 1, Math.floor(my), ')', behind ? '#57606a' : '#8b949e');
    }
    return { ms: MS, cels: [cv] };
  });
  return { cols: W, rows: H, font, layers: [{ name: 'Panels' }], frames };
}
