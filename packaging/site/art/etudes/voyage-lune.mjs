// A Trip to the Moon (Méliès, 1902): the shell flies across the stars and lands in the eye of
// the Moon, who winces, the shell stuck in his eye, then calms down again and the next shell
// is on its way. The Moon is a disk of grain lit from the left, its face drawn over a clearing
// of black so that the features read.
import { Canvas } from '../project-text.mjs';
import { BG, TAU, clamp, loop, mix, rng, stamp } from '../glyph-kit.mjs';

export const meta = {
  title: 'A Trip to the Moon',
  category: 'character',
  rights: 'free',
  note: "L'obus traverse les étoiles et se plante dans l'œil de la Lune, qui grimace, puis l'obus retombe en s'effaçant et la grimace se détend avant l'obus suivant.",
};

const COLS = 64;
const ROWS = 36;
const FRAMES = 40;
const CX = 42;
const CY = 18;
const R = 14.5;
const C = {
  hi: '#fff6d8', moon: '#e2d8b0', mid: '#a89e7e', low: '#6a6450', crater: '#8c8268',
  face: '#fffbe8', line: '#d8c890', cheek: '#e8a08a', shell: '#d8dce6', shellHi: '#ffffff', shellDark: '#7a8090',
  fire: '#ffb040', splash: '#fff0a0', star: '#cfd8ff', star2: '#ffe9a0', tear: '#9ad0ff',
};
const RAMP = ['.', ',', '`', ':', '-', '~', '=', '+'];

// Where the shell lands: the eye on the left of the face.
const EYE_L = [36, 14];
const EYE_R = [47, 14];

const FACE = {
  calm: {
    eyeL: [' .-. ', '( @ )', " '-' "],
    eyeR: [' .-. ', '( @ )', " '-' "],
    browL: '_.-~',
    browR: '~-._',
    mouth: ['\\         /', " '-.___.-' "],
  },
  wince: {
    eyeL: ['     ', '     ', '     '],
    eyeR: ['     ', '>=<  ', '     '],
    browL: '\\\\-/',
    browR: '\\~~/',
    mouth: [' .-~^~^~-. ', "(  vvvvv  )", " '-.___.-' "],
  },
  // On the way back to calm: the hit eye still screwed shut, the grimace letting go.
  sore: {
    eyeL: ['     ', ' >_< ', '     '],
    eyeR: [' ___ ', '( @ )', " '-' "],
    browL: '\\.-~',
    browR: '~-./',
    mouth: [' .-~~~-. ', "(  ~~~  )", " '-._.-' "].map((l) => ` ${l} `),
  },
  easing: {
    eyeL: [' ___ ', '( - )', " '-' "],
    eyeR: [' .-. ', '( @ )', " '-' "],
    browL: '_.-~',
    browR: '~-._',
    mouth: ['\\  ~~~~~  /', " '-.___.-' "],
  },
};

/** The shell, its nose at (x + 7, y); `fade` from 0 (solid) to 1 (gone into the dark). */
function shell(cv, x, y, fade = 0) {
  write(cv, x, y - 1, ' .----.', mix(C.shellDark, BG, fade));
  write(cv, x, y, '[|####=>', mix(C.shell, BG, fade));
  write(cv, x, y + 1, " '----'", mix(C.shellDark, BG, fade));
  cv.set(x + 7, y, '>', mix(C.shellHi, BG, fade));
}

// The story of a loop, by frame: the shell flies in, hits, stays stuck while the Moon winces,
// then drops out and fades while the face eases back to calm.
const FLY = [6, 20];
const HIT = [20, 30];
const DROP = [30, 36];

function write(cv, x, y, text, color) {
  [...text].forEach((ch, i) => ch !== ' ' && cv.set(x + i, y, ch, color));
}

export function draw(font) {
  const r = rng(11);
  const stars = Array.from({ length: 70 }, () => ({ x: Math.floor(r() * COLS), y: Math.floor(r() * ROWS), phase: r(), turns: 1 + Math.floor(r() * 3), kind: r() }))
    .filter((s) => Math.hypot(s.x - CX, s.y - CY) > R + 1.5);
  const craters = [[50, 8, 1.6], [53, 20, 2.2], [31, 25, 1.8], [46, 28, 1.4], [30, 9, 1.2], [55, 13, 1.1], [38, 30, 1.2]];
  const frames = loop(FRAMES, (f) => {
    const cv = new Canvas(COLS, ROWS, BG);
    // The stars twinkle, each a whole number of times per loop.
    for (const s of stars) {
      const b = 0.5 + 0.5 * Math.sin((f / FRAMES) * s.turns * TAU + s.phase * TAU);
      const ch = s.kind < 0.55 ? (b > 0.5 ? '.' : '·') : s.kind < 0.85 ? (b > 0.6 ? '+' : b > 0.3 ? '·' : '.') : b > 0.7 ? '*' : b > 0.35 ? '+' : '·';
      cv.set(s.x, s.y, ch, mix('#2c3448', s.kind > 0.85 ? C.star2 : C.star, 0.3 + 0.7 * b));
    }
    // The disk: lit from the upper left, darker to the lower right, a clearing around the face.
    const hit = f >= HIT[0] && f < HIT[1];
    const drop = f >= DROP[0] && f < DROP[1];
    for (let y = 0; y < ROWS; y++) {
      for (let x = 0; x < COLS; x++) {
        const dx = (x - CX) / R;
        const dy = (y - CY) / R;
        const d = Math.hypot(dx, dy);
        if (d > 1) continue;
        const z = Math.sqrt(1 - d * d);
        const light = clamp(0.25 + 0.75 * (-0.55 * dx - 0.45 * dy + 0.7 * z), 0, 1);
        const color = light > 0.75 ? mix(C.moon, C.hi, (light - 0.75) * 4) : light > 0.4 ? mix(C.mid, C.moon, (light - 0.4) / 0.35) : mix(C.low, C.mid, light / 0.4);
        if (d > 1 - 0.7 / R) {
          // The rim, as a line round the disk.
          const a = Math.atan2(y - CY, x - CX);
          const ch = Math.abs(Math.sin(a)) < 0.38 ? (dx < 0 ? '(' : ')') : Math.abs(Math.cos(a)) < 0.38 ? (dy < 0 ? '_' : '-') : dx * dy > 0 ? '\\' : '/';
          cv.set(x, y, ch, color);
          continue;
        }
        const face = ((x - CX + 0.5) / 10.5) ** 2 + ((y - CY - 1) / 9) ** 2 < 1;
        if (face) continue;
        const grain = ((x * 7 + y * 13) % 5) / 5;
        if ((x + y * 3) % 4 === 0 && light < 0.8) continue;
        const k = clamp(Math.floor(light * 5 + grain * 2.5), 0, RAMP.length - 1);
        cv.set(x, y, RAMP[k], color);
      }
    }
    for (const [x, y, s] of craters) {
      stamp(cv, x - 1, y, s > 1.5 ? ['(_)'] : ['o'], C.crater);
      if (s > 1.5) cv.set(x, y - 1, '_', C.crater);
    }
    // The face.
    const look = hit ? FACE.wince : drop ? (f < DROP[0] + 3 ? FACE.sore : FACE.easing) : FACE.calm;
    stamp(cv, EYE_L[0] - 2, EYE_L[1] - 1, look.eyeL, C.face);
    stamp(cv, EYE_R[0] - 2, EYE_R[1] - 1, look.eyeR, C.face);
    write(cv, EYE_L[0] - 2, EYE_L[1] - 3, look.browL, C.line);
    write(cv, EYE_R[0] - 1, EYE_R[1] - 3, look.browR, C.line);
    // The nose and the cheeks.
    stamp(cv, CX - 1, CY - 1, ['  )', ' /', '(_,'], C.line);
    const flushed = hit || (drop && f < DROP[0] + 3);
    write(cv, CX - 8, CY + 2, flushed ? '@' : '*', C.cheek);
    write(cv, CX + 7, CY + 2, flushed ? '@' : '*', C.cheek);
    stamp(cv, CX - 5, CY + 4, look.mouth, C.face);
    // The shell: in flight from the left, then stuck in the eye; flames at its tail.
    if (f >= FLY[0] && f < FLY[1]) {
      const u = (f - FLY[0]) / (FLY[1] - FLY[0]);
      const x = Math.round(-10 + (EYE_L[0] - 7 + 10) * u);
      const y = Math.round(4 + (EYE_L[1] - 4) * u * (2 - u));
      shell(cv, x, y);
      write(cv, x - 4, y, f % 2 ? '~-=' : '-~=', C.fire);
      write(cv, x - 3, y - 1, f % 2 ? '*' : '', C.fire);
      write(cv, x - 3, y + 1, f % 2 ? '' : '*', C.fire);
      for (let k = 1; k < 4; k++) cv.set(x - 4 - k * 3, y + (k % 2), '-', mix(C.fire, BG, k / 4));
    }
    if (hit) {
      const [ex, ey] = EYE_L;
      shell(cv, ex - 7, ey);
      cv.set(ex, ey, '@', C.shellHi);
      // The splash of the impact, then tears running down.
      if (f < 24) {
        const s = f - 20;
        for (const [ax, ay] of [[-1, -1], [1, -1], [1, 1], [-1, 1], [0, -1], [2, 0]]) cv.set(ex + ax * (1 + s), ey + ay * (1 + s * 0.6), s < 2 ? '*' : '+', C.splash);
      } else {
        for (let k = 0; k < 3; k++) {
          const yy = ey + 1 + ((f - 24 + k * 3) % 6);
          cv.set(ex - 1 + k, yy, k === 1 ? "'" : ',', C.tear);
        }
      }
    }
    if (drop) {
      // The shell works loose, tips down out of the eye and fades; a last tear follows it.
      const s = f - DROP[0];
      const [ex, ey] = EYE_L;
      shell(cv, ex - 7 - s, ey + Math.round(s * s * 0.45), (s + 1) / (DROP[1] - DROP[0] + 1));
      if (s < 3) cv.set(ex, ey + 1 + s * 2, ',', mix(C.tear, BG, s / 3));
    }
    return { ms: hit || drop ? 120 : 100, cels: [cv] };
  });
  return { cols: COLS, rows: ROWS, font, layers: [{ name: 'moon' }], frames };
}
