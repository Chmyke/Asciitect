// Girl with a Pearl Earring (Vermeer, about 1665): the face turned to us out of the dark, the
// blue turban and its yellow cloth, the big eyes, the parted lips, the pearl in the shadow of
// the neck. Grounds of color by zone, a glyph in every cell; she blinks, a glint runs over the
// pearl.
import { Canvas } from '../project-text.mjs';
import { clamp, loop, mix } from '../glyph-kit.mjs';

export const meta = {
  title: 'Girl with a Pearl Earring',
  category: 'painting',
  rights: 'free',
  note: 'Elle cligne des yeux, un éclat passe sur la perle.',
};

const COLS = 64;
const ROWS = 36;
const FRAMES = 30;
const SUB = 4;

/**
 * How much of cell (cx, cy) a shape covers, from SUB x SUB samples, and the glyph that draws
 * its edge there: the side the shape lies on gives the stroke.
 */
function cover(inside, cx, cy) {
  let n = 0;
  let sx = 0;
  let sy = 0;
  for (let j = 0; j < SUB; j++) {
    for (let i = 0; i < SUB; i++) {
      const x = (i + 0.5) / SUB;
      const y = (j + 0.5) / SUB;
      if (inside(cx + x, cy + y)) {
        n++;
        sx += x - 0.5;
        sy += y - 0.5;
      }
    }
  }
  const cov = n / (SUB * SUB);
  if (n === 0 || n === SUB * SUB) return { cov, ch: null };
  const a = Math.atan2(sy, sx) / (Math.PI / 4);
  const sector = ((Math.round(a) % 8) + 8) % 8;
  const level = (lo, mid, hi) => (cov < 0.35 ? lo : cov < 0.65 ? mid : hi);
  return { cov, ch: ['(', '/', level('_', '-', '¯'), '\\', ')', '/', level('¯', '-', '_'), '\\'][sector] };
}

const C = {
  dark: '#101210', dark2: '#1b1e19',
  skin: '#e6c39c', skin2: '#c99a72', skin3: '#8a6247', light: '#f7e3c6',
  blue: '#2c4f8f', blue2: '#1c3463', blue3: '#6f8fc4',
  ochre: '#c99a3e', ochre2: '#8a6322', ochre3: '#ecd08a',
  coat: '#7a5a2c', coat2: '#4d3718', collar: '#e9e4d6', collar2: '#a9a397',
  eye: '#2a1a12', lip: '#b8514a', lip2: '#7d2e2a', pearl: '#aab0b5', pearl2: '#eef2f4', white: '#ffffff',
};

// The shapes, in cells.
const face = (x, y) => ((x - 31) / 8.2) ** 2 + ((y - 18.5) / 10) ** 2 < 1 && y > 10.5;
const turban = (x, y) => ((x - 31) / 11) ** 2 + ((y - 10) / 6.5) ** 2 < 1 && y < 12.6 - Math.max(0, x - 33) * 0.08;
const crown = (x, y) => ((x - 37) / 7) ** 2 + ((y - 5.5) / 3.6) ** 2 < 1;
const drape = (x, y) => y > 5 && y < 31 && x > 38 + (y - 5) * 0.12 && x < 43 + (y - 5) * 0.35;
const neck = (x, y) => y > 25 && y < 31 && x > 26 + (y - 25) * 0.4 && x < 37 + (y - 25) * 0.2;
const coat = (x, y) => y > 28 && x > 6 - (y - 28) && x < 50 + (y - 28) * 0.5 && y > 30 - (x - 6) * 0.25 + (x > 38 ? (x - 38) * 0.4 : 0);
const collar = (x, y) => y > 29 && y < 33 && x > 20 + (y - 29) * 1.5 && x < 40 - (y - 29) * 0.5;

/** Paints a shape: flat ground, a glyph per cell from `shade(x, y)` ([glyph, color, ground]). */
function fill(cv, inside, shade, edge) {
  for (let cy = 0; cy < ROWS; cy++) {
    for (let cx = 0; cx < COLS; cx++) {
      const { cov, ch } = cover(inside, cx, cy);
      if (!cov) continue;
      if (ch && edge) cv.set(cx, cy, ch, edge);
      else {
        const [g, fg, bg] = shade(cx + 0.5, cy + 0.5);
        cv.set(cx, cy, g, fg, bg);
      }
    }
  }
}

const RAMP = ' .,:;-~=+*';
const steps = (v, n) => Math.round(clamp(v, 0, 1) * n) / n;

export function draw(font) {
  const frames = loop(FRAMES, (f) => {
    const n = f % FRAMES;
    const cv = new Canvas(COLS, ROWS);
    // The dark ground, a faint warmth behind the head.
    for (let y = 0; y < ROWS; y++) {
      for (let x = 0; x < COLS; x++) {
        const glow = clamp(1 - Math.hypot(x - 28, (y - 16) * 1.3) / 30, 0, 1);
        cv.set(x, y, (x * 7 + y * 13) % 23 === 0 ? '.' : ' ', C.dark2, mix(C.dark, '#1f2219', steps(glow, 3)));
      }
    }
    // The coat and the white collar, the neck in shadow.
    fill(cv, coat, (x, y) => ['/\\|:;'[Math.floor(x + y * 3) % 5], C.coat2, mix(C.coat, C.coat2, steps((x - 10) / 40, 3))], C.coat);
    fill(cv, neck, (x, y) => [RAMP[1 + Math.floor((y * 3 + x) % 3)], C.skin3, mix(C.skin2, C.skin3, steps((x - 26) / 10, 2))], null);
    fill(cv, collar, (x) => [x < 30 ? '=' : '-', C.collar2, C.collar], C.collar);
    // The drape falling behind the head, folds running down.
    fill(cv, drape, (x, y) => [Math.floor(x * 1.7) % 3 ? '|' : '(', C.ochre2, mix(C.ochre, C.ochre2, steps((x - 40) / 10 + (y - 5) / 40, 3))], C.ochre2);
    // The face, a rounded form lit from the upper left: the ground steps through five tones,
    // the glyph carries the light between them.
    fill(cv, face, (x, y) => {
      const nx = (x - 31) / 8.2;
      const ny = (y - 18.5) / 10;
      const nz = Math.sqrt(Math.max(0, 1 - nx * nx - ny * ny));
      const light = clamp(-0.62 * nx - 0.3 * ny + 0.72 * nz, 0, 1);
      const tone = steps(light, 4);
      const bg = mix(C.skin3, C.light, tone * 0.9);
      const rest = (light - tone) * 8;
      const g = rest > 0.3 ? "'" : rest > 0.1 ? '`' : rest < -0.3 ? ':' : rest < -0.1 ? '.' : light > 0.85 ? ' ' : ',';
      return [g, rest > 0 ? C.light : C.skin3, bg];
    }, C.skin3);
    // The turban, folds of blue, its yellow crown on top.
    fill(cv, turban, (x, y) => {
      // Folds wrapping round the head: bands that follow the curve of the turban.
      const band = Math.sin(Math.hypot((x - 31) / 1.6, y - 16) * 1.3);
      const g = band > 0.7 ? '(' : band > 0.2 ? '~' : band > -0.4 ? '-' : band > -0.8 ? '_' : '=';
      return [g, band > 0.2 ? C.blue3 : C.blue2, mix(C.blue, C.blue2, steps((x - 22) / 20 + (y - 6) / 14, 3))];
    }, C.blue2);
    fill(cv, crown, (x, y) => {
      // The knot of yellow cloth: folds twisting round its middle.
      const fold = Math.sin(Math.atan2(y - 5.5, x - 37) * 3 + Math.hypot(x - 37, (y - 5.5) * 2) * 0.8);
      return [fold > 0.5 ? ')' : fold > 0 ? '~' : fold > -0.5 ? 'o' : '%', fold > 0 ? C.ochre3 : C.ochre2, mix(C.ochre, C.ochre2, steps((x - 30) / 16, 2))];
    }, C.ochre2);
    // The face: brows, eyes (a blink near the end of the loop), the nose, the parted lips.
    const blink = n === 22 || n === 23;
    for (const [ex, w] of [[24, 5], [33, 4]]) {
      for (let i = 0; i < w; i++) cv.set(ex + i, 13, i === 0 ? '_' : '~', '#7a5238');
      if (blink) {
        for (let i = 0; i < w; i++) cv.set(ex + i, 15, '_', C.eye);
        for (let i = 0; i < w; i++) cv.set(ex + i, 16, i === 0 || i === w - 1 ? '.' : '-', C.skin3);
        continue;
      }
      // Upper lid, then the white of the eye and the big dark iris looking to us.
      for (let i = 0; i < w; i++) cv.set(ex + i, 15, i === 0 ? '.' : i === w - 1 ? '.' : '_', C.eye);
      for (let i = 0; i < w; i++) {
        const iris = i === w - 3 || i === w - 2;
        const g = i === 0 ? '<' : i === w - 1 ? '>' : iris ? (i === w - 3 ? '@' : '#') : '-';
        cv.set(ex + i, 16, g, iris ? C.eye : '#9b8a7a', iris ? '#5a3a24' : '#efe6da');
      }
      cv.set(ex + w - 3, 16, '°', C.white, '#3a2416');
    }
    cv.set(31, 18, '|', C.skin3);
    cv.set(31, 19, '\\', C.skin3);
    cv.set(30, 20, '(', C.skin3);
    cv.set(31, 20, '_', C.skin3);
    cv.set(32, 20, ')', C.skin3);
    [['.', C.lip2], ['-', C.lip], ['v', C.lip], ['-', C.lip], ['.', C.lip2]].forEach(([g, c], i) => cv.set(28 + i, 22, g, c, i === 0 || i === 4 ? null : '#d77a6e'));
    [['\\', C.lip2], ['o', '#3a1512'], ['_', C.lip2], ['/', C.lip2]].forEach(([g, c], i) => cv.set(29 + i, 23, g, c, i === 1 ? C.lip : '#c86659'));
    // The pearl, in the shadow under the ear: a glint runs over it and is gone.
    const P = { x: 24, y: 24 };
    const glint = n >= 4 && n < 12 ? [1, 0, 2, 3][Math.floor((n - 4) / 2)] : -1;
    [[0, 0, '('], [1, 0, ')'], [0, 1, '('], [1, 1, ')']].forEach(([dx, dy, g], i) => {
      const lit = i === glint;
      cv.set(P.x + dx, P.y + dy, lit ? (i === 1 ? '*' : '+') : g, lit ? C.white : C.pearl2, i === 0 ? '#c3c8cc' : C.pearl);
    });
    cv.set(P.x, P.y - 1, "'", C.pearl2);
    return { ms: 110, cels: [cv] };
  });
  return { cols: COLS, rows: ROWS, font, layers: [{ name: 'Girl' }], frames };
}
