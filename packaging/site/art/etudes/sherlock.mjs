// Sherlock Holmes: his profile, deerstalker and pipe, a black cut-out in a disk of gaslit fog;
// the smoke of the pipe curls up, and a magnifying glass sweeps along a trail of footprints,
// which show bright and sharp under the lens.
import { Canvas } from '../project-text.mjs';
import { BG, TAU, clamp, loop, mix, rng } from '../glyph-kit.mjs';
import { inside } from '../glyph-paint.mjs';

export const meta = {
  title: 'Sherlock Holmes',
  category: 'character',
  rights: 'free',
  note: 'Le profil au deerstalker, découpé en noir dans un disque de brouillard éclairé ; la fumée de la pipe monte en volutes et la loupe balaie la piste des empreintes.',
};

const COLS = 64;
const ROWS = 36;
const FRAMES = 32;
const DISK = { x: 18, y: 15.5, r: 14.5 };
const C = {
  fog: '#5a5040', fog2: '#9a8a64', fog3: '#d8c48c', hot: '#fff0c0', rim: '#c8b080',
  pipe: '#a86a34', pipeHi: '#e0a060', smoke: '#c8ccd4', floor: '#3a3a40', floor2: '#55555c',
  print: '#6a6a74', printHi: '#f0f0ff', lens: '#d0b060', handle: '#7a4a24', glass: '#8ab0d0', text: '#d8c48c',
};

// The silhouette, facing right: cape, nape, the deerstalker with its two brims, the face.
const PROFILE = [
  [3, 31], [5, 24], [9, 21], [12, 19.5], [11.5, 16.5], [9, 15], [5.5, 15.4], [8, 12.8], [9.6, 9], [12.5, 6.2], [15.5, 5.2],
  [16.4, 4], [17.4, 5], [20, 5.4], [22.8, 7.6], [24, 10.2], [29.5, 11.6], [25.2, 12.4], [24.6, 13.2], [25.1, 14.6],
  [25.5, 15.2], [27.8, 17.8], [25.6, 18.2], [26, 19.1], [25.2, 19.8], [25.8, 20.5], [25.2, 22.2], [23, 23], [21.2, 23.2],
  [22.4, 25.2], [26.5, 27.2], [28, 32],
].map(([x, y]) => [3 + (x - 4) * 0.8, 31 - (31 - y) * 0.8]); // smaller, to leave fog before the face

// The pipe, a curved calabash hanging from the lips.
const PIPE = [
  [26, 20, '-'], [27, 20, '.'], [28, 21, '\\'], [29, 21, '_'], [30, 21, '_'], [31, 22, '\\'], [32, 22, '_'],
  [33, 22, '_'], [34, 22, '/'], [32, 21, '('], [35, 21, ')'], [33, 20, '_'], [34, 20, '_'], [32, 20, '|'], [35, 20, '|'],
].map(([x, y, ch]) => [x - 5, y + 2, ch]); // moved with the smaller profile
const BOWL = [28.5, 21];

// The trail of footprints across the floor, left and right shoe in turn.
const TRAIL = Array.from({ length: 9 }, (_, i) => {
  const u = i / 8;
  return { x: Math.round(39 + u * 22), y: Math.round(33 - u * 6 + (i % 2 ? 0 : 1.6)) };
});

function write(cv, x, y, text, color) {
  [...text].forEach((ch, i) => ch !== ' ' && cv.set(x + i, y, ch, color));
}

export function draw(font) {
  const r = rng(5);
  const grain = Array.from({ length: ROWS * COLS }, () => r());
  const frames = loop(FRAMES, (f) => {
    const t = f / FRAMES;
    const cv = new Canvas(COLS, ROWS, BG);
    // The disk of fog, its light flickering a little, twice per loop.
    const flick = 0.95 + 0.05 * Math.sin(t * TAU * 2);
    for (let y = 0; y < ROWS; y++) {
      for (let x = 0; x < 34; x++) {
        const d = Math.hypot(x + 0.5 - DISK.x, y + 0.5 - DISK.y) / DISK.r;
        if (d > 1) continue;
        if (d > 1 - 0.5 / DISK.r) {
          const a = Math.atan2(y + 0.5 - DISK.y, x + 0.5 - DISK.x);
          const ch = Math.abs(Math.sin(a)) < 0.38 ? (Math.cos(a) < 0 ? '(' : ')') : Math.abs(Math.cos(a)) < 0.38 ? (Math.sin(a) < 0 ? '_' : '¯') : Math.sin(a) * Math.cos(a) > 0 ? '\\' : '/';
          cv.set(x, y, ch, C.rim);
          continue;
        }
        // How much of the cell the profile covers, and on which side its light lies.
        let n = 0;
        let lx = 0;
        let ly = 0;
        for (let sy = 0; sy < 4; sy++) {
          for (let sx = 0; sx < 4; sx++) {
            if (inside(PROFILE, x + (sx + 0.5) / 4, y + (sy + 0.5) / 4)) n++;
            else {
              lx += sx - 1.5;
              ly += sy - 1.5;
            }
          }
        }
        const light = Math.round(clamp((0.98 - 0.55 * d * d) * flick, 0, 1) * 8) / 8;
        const color = light > 0.66 ? mix(C.fog3, C.hot, (light - 0.66) * 3) : light > 0.33 ? mix(C.fog2, C.fog3, (light - 0.33) * 3) : mix(C.fog, C.fog2, light * 3);
        if (n > 9) continue;
        if (n > 2) {
          const ax = Math.abs(lx);
          const ay = Math.abs(ly);
          const ch = ay > 2 * ax ? (ly < 0 ? '¯' : '_') : ax > 2 * ay ? (lx < 0 ? '(' : ')') : lx * ly > 0 ? '\\' : '/';
          cv.set(x, y, ch, color);
          continue;
        }
        const g = grain[y * COLS + x];
        const set = light > 0.75 ? ['~', '-', '=', '~', '÷'] : light > 0.55 ? ['-', '~', ':', '-', '~'] : [':', '-', '.', '~', ','];
        cv.set(x, y, set[Math.floor(g * set.length)], color);
      }
    }
    for (const [x, y, ch] of PIPE) cv.set(x, y, ch, ch === '(' || ch === ')' || ch === '|' ? C.pipeHi : C.pipe);
    // The smoke: puffs leave the bowl and curl up, each wisp coming back as the next.
    for (let i = 0; i < 7; i++) {
      const p = (t + i / 7) % 1;
      for (let k = 0; k < 3; k++) {
        const q = p - k * 0.025;
        if (q < 0) continue;
        const x = Math.round(BOWL[0] + q * 9 + 2.2 * Math.sin(q * TAU * 1.5 + i));
        const y = Math.round(BOWL[1] - 1 - q * 17);
        const ch = q < 0.15 ? 'o' : q < 0.35 ? (k ? '~' : '(') : q < 0.6 ? (k ? 's' : ')') : q < 0.8 ? '~' : '.';
        cv.set(x, y, ch, mix(C.smoke, BG, q * 0.85));
      }
    }
    // The floor and the trail of prints.
    for (let y = 25; y < ROWS; y++) {
      for (let x = 36; x < COLS; x++) {
        const g = grain[y * COLS + x];
        if (g < 0.12) cv.set(x, y, '.', C.floor);
        else if (g > 0.95) cv.set(x, y, '_', C.floor2);
      }
    }
    // The lens follows the trail back and forth, once per loop.
    const u = 0.5 - 0.5 * Math.cos(t * TAU);
    const lx0 = 40 + u * 20;
    const ly0 = 32.2 - u * 6;
    const LR = 3.6;
    for (const { x, y } of TRAIL) {
      const under = Math.hypot(x + 0.5 - lx0, y - ly0) < LR - 0.4;
      cv.set(x, y, under ? '@' : '0', under ? C.printHi : C.print);
      cv.set(x, y + 1, under ? 'O' : 'o', under ? C.printHi : C.print);
      if (under) {
        cv.set(x - 1, y, '(', C.printHi);
        cv.set(x + 1, y, ')', C.printHi);
      }
    }
    // The lens: its rim, a glint on the glass, the handle down to the right.
    for (let y = Math.floor(ly0 - LR - 1); y <= Math.ceil(ly0 + LR + 1); y++) {
      for (let x = Math.floor(lx0 - LR - 1); x <= Math.ceil(lx0 + LR + 1); x++) {
        const d = Math.hypot(x + 0.5 - lx0, y + 0.5 - ly0);
        if (Math.abs(d - LR) > 0.5) continue;
        const a = Math.atan2(y + 0.5 - ly0, x + 0.5 - lx0);
        const ch = Math.abs(Math.sin(a)) < 0.4 ? (Math.cos(a) < 0 ? '(' : ')') : Math.abs(Math.cos(a)) < 0.4 ? (Math.sin(a) < 0 ? '_' : '¯') : Math.sin(a) * Math.cos(a) > 0 ? '\\' : '/';
        cv.set(x, y, ch, C.lens);
      }
    }
    cv.set(Math.round(lx0 - 1.6), Math.round(ly0 - 1.6), '`', C.glass);
    for (let k = 0; k < 4; k++) cv.set(Math.round(lx0 + LR * 0.75 + k), Math.round(ly0 + LR * 0.75 + k), '\\', k ? C.handle : C.lens);
    write(cv, 40, 3, 'THE GAME', C.text);
    write(cv, 42, 5, 'IS AFOOT.', C.text);
    return { ms: 110, cels: [cv] };
  });
  return { cols: COLS, rows: ROWS, font, layers: [{ name: 'baker street' }], frames };
}
