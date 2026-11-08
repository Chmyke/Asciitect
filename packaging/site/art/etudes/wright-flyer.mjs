// The first flight of the Wright brothers (Kitty Hawk, 17 December 1903), in the sepia of the
// photograph: the Flyer leaves its launching rail on the sand, lifts, flies and comes down again
// while a man runs along beside the wing. The camera follows the plane, the dune slides past.
import { Canvas } from '../project-text.mjs';
import { TAU, clamp, loop, mix } from '../glyph-kit.mjs';

export const meta = {
  title: 'First flight, 1903',
  category: 'place',
  rights: 'free',
  note: 'Le Flyer quitte son rail sur le sable, s\'élève, vole et se repose, un homme court à côté de l\'aile ; hélices qui tournent, sable qui file.',
};

const COLS = 64;
const ROWS = 36;
const FRAMES = 90;
// The story, in frames: the print fades in on the Flyer at rest on its rail, it rolls and lifts
// off, flies, lands on the sand far from the rail and slides to a stop, and the print fades out.
// The loop starts in the air (the first frame is the picture of the study).
const FADE_IN = 6;
const LIFT_OFF = 20;
const TOUCH_DOWN = 68;
const STOP = 80;
const START = 40;
const GROUND = 28; // the sand under the plane
const PLANE_X = 10;

const hash = (x, y, s = 0) => {
  let h = Math.imul(x + 101, 374761393) ^ Math.imul(y + 7, 668265263) ^ Math.imul(s + 3, 1274126177);
  h = Math.imul(h ^ (h >>> 13), 1103515245);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
};
const step = (v, n = 8) => Math.round(clamp(v, 0, 1) * n) / n;
const wrap = (x) => ((x % COLS) + COLS) % COLS;

// Sepia, from the paper to the ink.
const PAPER = '#eadcbc';
const SAND = '#c8b08a';
const INK = '#2e2216';

/** The vignette of an old print: a shade darker on the edges. */
const vignette = (x, y) => (x === 0 || y === 0 || x === COLS - 1 ? 0.25 : 0);

/** Top row of the sand at a column: the flat beach of the launch. */
const sand = () => GROUND;

/** How far the ground has slid by story frame s: speeding up on the rail, one cell a frame in
 * the air, slowing down on the sand. */
function travel(s) {
  const roll = (k) => (k * k) / (2 * (LIFT_OFF - FADE_IN)); // from 0 up to 1 cell a frame
  const rolled = roll(LIFT_OFF - FADE_IN);
  if (s <= FADE_IN) return 0;
  if (s <= LIFT_OFF) return roll(s - FADE_IN);
  if (s <= TOUCH_DOWN) return rolled + (s - LIFT_OFF);
  const k = Math.min(s, STOP) - TOUCH_DOWN;
  const span = STOP - TOUCH_DOWN;
  return rolled + (TOUCH_DOWN - LIFT_OFF) + k - (k * k) / (2 * span);
}

/** How far the print has faded to blank paper at story frame s, in quarters. */
function fade(s) {
  const v = s < FADE_IN ? 1 - s / FADE_IN : s > STOP ? (s - STOP) / (FRAMES - STOP) : 0;
  return Math.round(clamp(v, 0, 1) * 4) / 4;
}

function scene(f) {
  const s = (f + START) % FRAMES;
  const t = f / FRAMES; // only for what turns round the loop: clouds, sand
  const cv = new Canvas(COLS, ROWS);
  const scroll = Math.round(travel(s));
  // Sky, with the far dune of Kill Devil Hills standing still on the left.
  for (let y = 0; y < ROWS; y++) {
    for (let x = 0; x < COLS; x++) {
      const v = vignette(x, y);
      const h = hash(x, y);
      const hill = 18 + ((x - 3) / 6) ** 2;
      if (y < sand(x, scroll)) {
        if (y >= hill) {
          const bg = mix(mix('#b8a07a', SAND, 0.4), INK, v);
          cv.set(x, y, y < hill + 1 ? (x < 3 ? '/' : '\\') : h < 0.5 ? '.' : ':', mix(bg, INK, 0.3), bg);
          continue;
        }
        const bg = mix(mix('#d8c8a6', PAPER, step(y / 20, 5)), INK, v);
        cv.set(x, y, h < 0.15 ? '.' : h < 0.25 ? '`' : h < 0.32 ? "'" : h < 0.36 ? '°' : '·', mix(bg, INK, h < 0.36 ? 0.12 : 0.05), bg);
        continue;
      }
      // The sand under the plane, sliding past, with tufts of grass and footprints.
      const top = y === sand(x, scroll);
      const g = wrap(x + scroll);
      const hs = hash(g, y, 5);
      const bg = mix(mix(SAND, '#a89068', step((y - GROUND) / 8, 4)), INK, v);
      let ch = top ? (hs < 0.4 ? '_' : hs < 0.7 ? '-' : '~') : hs < 0.3 ? '.' : hs < 0.5 ? ',' : hs < 0.6 ? ':' : ' ';
      if (top && hash(g, 0, 6) > 0.86) ch = hash(g, 1, 6) > 0.5 ? 'w' : 'v';
      if (ch !== ' ') cv.set(x, y, ch, mix(bg, INK, top ? 0.6 : 0.3), bg);
      else cv.set(x, y, '.', mix(bg, INK, 0.08), bg);
    }
  }
  // The launching rail: a fixed piece of the ground under the plane at rest; it slides away
  // to the left as the plane rolls and never comes back (the plane lands far from it).
  for (let g = 8; g < 46; g++) {
    const x = g - scroll;
    if (x < 0 || x >= COLS) continue;
    const y = sand(x, scroll) - 1;
    const c = cv.get(x, y);
    cv.set(x, y, g % 4 === 0 ? '#' : '=', INK, c.bg);
  }

  // Altitude: up from the rail after the roll, down on the sand before the slide; a little bob.
  const air = clamp((s - LIFT_OFF) / (TOUCH_DOWN - LIFT_OFF), 0, 1);
  const lift = Math.sin(Math.PI * air) ** 0.7;
  const alt = Math.round(lift * 7 + Math.sin(TAU * air * 3) * 0.5 * lift);
  // On the rail the skids ride a row up; past the touch down they rest on the sand.
  const rest = s >= TOUCH_DOWN ? -1 : 0;
  flyer(cv, PLANE_X, GROUND - 7 - alt - rest, f);

  // The man running in the foreground beside the wing on the roll, falling behind and out of
  // the picture once the plane flies faster than he runs.
  const rx = Math.round(30 - Math.max(0, travel(s) - travel(LIFT_OFF - 6)) * 0.7);
  if (s > FADE_IN - 3) runner(cv, rx, GROUND + 1, f);

  // Sand blown back by the propellers and the wind, while the plane is low.
  for (let k = 0; k < 14; k++) {
    const x = Math.round(wrap(hash(k, 0, 9) * COLS - t * COLS * 3));
    const y = GROUND - 1 - Math.floor(hash(k, 1, 9) * 3);
    const c = cv.get(x, y);
    if (c && lift < 0.6 && travel(s + 1) > travel(s)) cv.set(x, y, k % 3 ? '.' : ',', mix(c.bg, INK, 0.5));
  }

  // Low clouds drifting back, one width per loop.
  for (const [cx, cy, w] of [[6, 4, 12], [30, 2, 8], [46, 7, 10]]) {
    for (let dx = 0; dx < w; dx++) {
      const x = wrap(cx + dx - scroll);
      const c = cv.get(x, cy);
      cv.set(x, cy, dx === 0 ? '(' : dx === w - 1 ? ')' : '~-~=-~'[dx % 6], mix(c.bg, INK, 0.25), mix(c.bg, '#f6eedc', 0.5));
      if (dx > 1 && dx < w - 2) cv.set(x, cy - 1, dx % 3 ? '_' : '.', mix(c.bg, INK, 0.2));
    }
  }
  // The fade of the film: everything but the caption goes to blank paper and comes back.
  const k = fade(s);
  if (k > 0) {
    for (const c of cv.cells) {
      c.bg = mix(c.bg ?? PAPER, PAPER, k);
      if (c.fg) c.fg = mix(c.fg, PAPER, k);
      if (k === 1) c.g = '.'.codePointAt(0);
      if (k === 1) c.fg = mix(PAPER, INK, 0.08);
    }
  }
  // The caption of the print.
  const caption = 'Kitty Hawk, N.C.  Dec. 17, 1903  10:35 am';
  const c0 = Math.floor((COLS - caption.length) / 2);
  for (let x = 0; x < COLS; x++) {
    const ch = caption[x - c0] ?? ' ';
    cv.set(x, 34, ch === ' ' ? '.' : ch, ch === ' ' ? '#d8c8a6' : INK, '#efe4c8');
  }

  // Film grain: a scratch that jumps from place to place.
  const sx = Math.floor(hash(f % FRAMES, 0, 11) * COLS);
  if (f % 3 === 0) for (let y = 0; y < ROWS; y++) if (hash(sx, y, f) > 0.4) cv.set(sx, y, '|', mix(cv.get(sx, y).bg, PAPER, 0.5));
  return cv;
}

/** The Flyer seen from the side, heading right: rudder behind, elevator in front. */
function flyer(cv, x0, y0, f) {
  const put = (x, y, ch, fg = INK) => {
    const c = cv.get(x0 + x, y0 + y);
    if (c) cv.set(x0 + x, y0 + y, ch, fg);
  };
  const wing = '#4a3a26';
  // Wings, edge on, with their struts and crossed wires.
  for (let x = 9; x <= 30; x++) {
    put(x, 1, x === 9 ? '<' : x === 30 ? '>' : '=', wing);
    put(x, 4, x === 9 ? '<' : x === 30 ? '>' : '=', wing);
    if (x % 3 === 0) {
      put(x, 2, '|');
      put(x, 3, '|');
    } else {
      put(x, 2, x % 3 === 1 ? '\\' : '/', '#7a6648');
      put(x, 3, x % 3 === 1 ? '/' : '\\', '#7a6648');
    }
  }
  // The pilot lying on the lower wing, the engine beside him.
  put(17, 3, '=');
  put(18, 3, '=');
  put(19, 3, 'o');
  put(21, 3, '#');
  put(22, 3, '%');
  // Booms to the rudder behind and to the elevator in front.
  for (let x = 3; x <= 8; x++) {
    put(x, 1, '-');
    put(x, 4, '-');
  }
  for (let x = 31; x <= 36; x++) {
    put(x, 1, x < 34 ? '-' : '_');
    put(x, 4, x < 34 ? '-' : '¯');
  }
  // Twin rudder.
  for (let y = 0; y <= 5; y++) put(1, y, y === 0 ? '_' : y === 5 ? '¯' : '|');
  for (let y = 0; y <= 5; y++) put(2, y, y === 0 ? '_' : y === 5 ? '¯' : '|');
  // Biplane elevator.
  for (let x = 37; x <= 41; x++) {
    put(x, 1, x === 41 ? ')' : '=', wing);
    put(x, 3, x === 41 ? ')' : '=', wing);
  }
  put(38, 2, '|');
  put(40, 2, '|');
  // Propellers behind the wings, spinning.
  const blade = ['|', '/', '-', '\\'][f % 4];
  for (const px of [7, 8]) {
    put(px, 2, blade, '#5a4630');
    put(px, 3, blade, '#5a4630');
    if (f % 4 === 0) {
      put(px, 1, '|', '#5a4630');
      put(px, 4, '|', '#5a4630');
    }
  }
  // Skids under it all.
  for (let x = 12; x <= 34; x++) put(x, 5, x === 34 ? '/' : '_');
  put(35, 4, '/');
}

/** A man running to the right, arms and legs in two strides. */
function runner(cv, x, y, f) {
  const a = (f >> 1) % 2 === 0;
  const art = a ? [' o ', '/|\\', '/ \\'] : [' o ', '-|/', ' |\\'];
  art.forEach((line, row) => [...line].forEach((ch, col) => {
    const c = cv.get(x + col, y + row);
    if (ch !== ' ' && c) cv.set(x + col, y + row, ch, INK);
  }));
  const hat = cv.get(x + 1, y - 1);
  if (hat) cv.set(x + 1, y - 1, '_', INK);
}

export function draw(font) {
  const frames = loop(FRAMES, (f) => ({ ms: 100, cels: [scene(f % FRAMES)] }));
  return { cols: COLS, rows: ROWS, font, layers: [{ name: 'Flyer' }], frames };
}
