// The Bat-Signal, from memory: a searchlight on a roof throws its beam up onto the night clouds,
// the oval of light with the bat cut out of it hangs there while the clouds drift through it.
// The clouds are a sum of waves whose period is the width of the picture; they move by a whole
// period per loop, so the loop has no seam.
import { Canvas } from '../project-text.mjs';
import { BG, TAU, clamp, loop, mix, pick, rng, trace } from '../glyph-kit.mjs';

export const meta = {
  title: 'Bat-Signal',
  category: 'character',
  rights: 'protected',
  note: 'Le faisceau du projecteur monte des toits, l\'ovale lumineux et la chauve-souris restent dans les nuages qui défilent, des fenêtres s\'allument.',
};

const COLS = 64;
const ROWS = 36;
const N = 32;
const SPEED = 2; // cells per frame; N * SPEED = 64, one period of the clouds

const CX = 22;
const CY = 9;
const RX = 18;
const RY = 8;
const LAMP = [51, 28];

// Half of the bat, the last column is the middle; mirrored into the other half.
const HALF = [
  '               ',
  '  #         #  ',
  ' ##         ## ',
  ' ###       ####',
  '#####     #####',
  '###############',
  '###############',
  '###############',
  ' ###  ###  ####',
  '  #    #    ###',
  '            ###',
  '             ##',
  '              #',
];
const BAT = HALF.map((h) => h + [...h.slice(0, 14)].reverse().join(''));
const BAT_X = CX - 14;
const BAT_Y = CY - 6;
// The roofs sit low enough to leave the oval in the open sky.
const isBat = (x, y) => BAT[y - BAT_Y]?.[x - BAT_X] === '#';

const P = {
  cloud: '#334155', cloudHi: '#64748b', cloudTop: '#8b9bb4', far: '#2a3445', farLit: '#5b6b85', beamHi: '#fff1b0', lit: '#fef3c7', litLo: '#d4a017', beam: '#d6b85a', beamEdge: '#e8d27a',
  star: '#475569', wall: '#4b5563', roof: '#6b7280', window: '#fbbf24', windowDim: '#78590f', lamp: '#e5e7eb',
};

function cloud(x, y, s) {
  const u = ((x + s) / COLS) * TAU;
  const v = y / ROWS;
  const a = Math.sin(u * 2 + v * 5) * 0.5 + Math.sin(u * 3 - v * 9 + 1.3) * 0.35 + Math.sin(u * 5 + v * 13 + 2.1) * 0.2 + Math.sin(u + 0.7) * 0.4;
  // Thickest in a band across the top of the sky, thinning toward the roofs.
  const band = Math.exp(-(((y - 8) / 7) ** 2));
  return a * 0.55 + band * 0.75 - 0.25;
}

// Each density of cloud has a few characters, chosen by place so that the texture drifts with
// the cloud instead of forming rows.
const CLOUD_RAMP = [['.', '·', '`'], [':', '·', '.'], ['~', ':', '-'], ['~', '=', '-']];
const BEAM_RAMP = ['.', '·', '`', ':', "'", '-', '~', '=', '+'];
// How wide the beam has grown when it reaches the oval, on each side of its axis.
const BEAM_REACH = 11;

// Few shades, so that a frame keeps within the 256 colors of a GIF.
const steps = (v) => Math.round(v * 8) / 8;

const hash = (x, y, f) => {
  let h = Math.imul(x * 374761393 + y * 668265263 + f * 2147483647, 1274126177) >>> 0;
  h ^= h >>> 13;
  return (Math.imul(h, 1103515245) >>> 0) / 4294967296;
};
const LIT_RAMP = ['-', '=', '+', '=', '*', '#'];

function text(cv, x, y, s, fg) {
  [...s].forEach((ch, i) => { if (ch !== ' ') cv.set(x + i, y, ch, fg); });
}

// The skyline: [x, width, top row, roof kind].
const TOWERS = [
  [0, 7, 24, 'flat'], [7, 6, 22, 'spire'], [13, 9, 25, 'tank'], [22, 5, 23, 'flat'], [27, 8, 21, 'gothic'],
  [35, 9, 24, 'flat'], [44, 13, 29, 'lamp'], [57, 4, 22, 'spire'], [61, 3, 23, 'flat'],
];

function frame(f) {
  const t = f % N;
  const s = t * SPEED;
  const cv = new Canvas(COLS, ROWS, BG);
  const r = rng(11);
  for (let i = 0; i < 40; i++) {
    const x = Math.floor(r() * COLS);
    const y = Math.floor(r() * 20);
    const tw = (i + t) % 8 === 0;
    cv.set(x, y, tw ? '+' : '.', tw ? '#94a3b8' : P.star);
  }

  // A farther skyline behind, darker, its windows few and dim.
  const far = rng(23);
  for (let x = 0; x < COLS; ) {
    const w = 3 + Math.floor(far() * 5);
    const top = 18 + Math.floor(far() * 4);
    const mast = far() < 0.3;
    for (let i = 0; i < w && x + i < COLS; i++) {
      const xx = x + i;
      cv.set(xx, top, i === 0 ? '.' : i === w - 1 ? '.' : '_', P.far);
      for (let y = top + 1; y < 27; y++) {
        const k = far();
        if (i === 0 || i === w - 1) cv.set(xx, y, '¦', P.far);
        else if (k < 0.12) cv.set(xx, y, '·', P.farLit);
      }
    }
    if (mast) cv.set(x + Math.floor(w / 2), top - 1, '¡', P.far);
    x += w;
  }

  // The roofs, under the beam: the light hangs in the air in front of them.
  const lights = rng(5);
  for (const [x0, w, top, kind] of TOWERS) {
    for (let y = top; y < ROWS; y++) {
      for (let x = x0; x < x0 + w; x++) {
        if (x === x0 || x === x0 + w - 1) cv.set(x, y, '|', P.wall);
        else if (y === top) cv.set(x, y, '_', P.roof);
        else {
          // Windows on every other row and column, some lit, a few switching through the loop.
          const win = (y - top) % 2 === 0 && (x - x0) % 2 === 0;
          const on = lights();
          const phase = Math.floor(lights() * N);
          if (!win) cv.set(x, y, (y - top) % 2 === 1 && on < 0.08 ? '-' : ' ', '#1e293b');
          else if (on < 0.22) cv.set(x, y, "'", P.windowDim);
          else if (on < 0.32) cv.set(x, y, (t + phase) % N < N / 2 ? '"' : "'", (t + phase) % N < N / 2 ? P.window : P.windowDim);
          else if (on < 0.4) cv.set(x, y, ':', P.window);
          else if (on < 0.45) cv.set(x, y, '=', '#fcd9a0');
          else if (on < 0.5) cv.set(x, y, '¤', '#93c5fd');
          else cv.set(x, y, '.', '#334155');
        }
      }
    }
    const mid = x0 + Math.floor(w / 2);
    if (kind === 'spire') {
      text(cv, mid - 1, top - 1, '/^\\', P.roof);
      cv.set(mid, top - 2, '|', P.roof);
      cv.set(mid, top - 3, (t % 8) < 4 ? '*' : '+', '#ef4444');
    }
    if (kind === 'gothic') {
      text(cv, x0, top - 1, '/\\    /\\'.slice(0, w), P.roof);
      text(cv, x0 + 2, top - 3, ' /\\ ', P.roof);
      text(cv, x0 + 2, top - 2, '/  \\', P.roof);
      text(cv, mid - 1, top + 2, '(o)', '#fde68a');
    }
    if (kind === 'flat' && w >= 7) {
      // A fire escape zigzags down the front.
      for (let y = top + 2; y < ROWS - 1; y++) {
        const k = (y - top) % 4;
        text(cv, x0 + 1, y, k === 0 ? '=====' : k === 1 ? '  / ' : k === 2 ? ' /  ' : '/   ', P.wall);
      }
    }
    if (kind === 'tank') {
      text(cv, x0 + 2, top - 3, '.---.', P.roof);
      text(cv, x0 + 2, top - 2, '|___|', P.roof);
      text(cv, x0 + 2, top - 1, '/   \\', P.wall);
    }
  }
  // The beam: a cone of dusty light from the lamp to the oval, brightest along its axis and near
  // the lamp; the dust drifts up it, two whole waves per loop.
  const [lx, ly] = LAMP;
  const ax = CX - lx;
  const ay = CY - ly;
  const len = Math.hypot(ax, ay);
  const [ux, uy] = [ax / len, ay / len];
  const [nx, ny] = [-uy, ux];
  const reach = (s) => 0.8 + s * BEAM_REACH;
  const glow = new Float32Array(COLS * ROWS);
  for (let y = 0; y < ly; y++) {
    for (let x = 0; x < COLS; x++) {
      const px = x - lx;
      const py = y - ly;
      const s = (px * ux + py * uy) / len;
      if (s <= 0.02 || s > 1.2) continue;
      const across = px * nx + py * ny;
      const d = Math.abs(across) / reach(s);
      if (d > 1) continue;
      const along = s * len;
      const drift = Math.sin(along * 0.8 - TAU * 2 * (t / N) + across * 1.3) * 0.5 + Math.sin(along * 0.31 + across * 0.7 - TAU * (t / N)) * 0.5;
      let v = (1 - d * d) * (0.85 - 0.35 * s) + 0.22 * drift;
      if (s > 1) v *= (1.2 - s) / 0.2;
      glow[y * COLS + x] = clamp(v, 0, 1);
      // Dust, not a wall of light: fewer specks toward the edges and in the dim waves.
      const speck = hash(x, y, t);
      if (speck > 0.35 + 0.7 * v && speck < 0.96) continue;
      const ch = speck > 0.985 ? '°' : speck > 0.96 ? '*' : pick(BEAM_RAMP, clamp(v * 0.95, 0, 0.999));
      cv.set(x, y, ch, mix(BG, P.beamHi, steps(0.3 + 0.7 * clamp(v + (speck > 0.96 ? 0.35 : 0), 0, 1))));
    }
  }
  // Its two edges, faint, from the lamp to either side of the oval.
  for (const side of [-1, 1]) {
    const w = reach(1);
    const end = [CX + nx * w * side, CY + ny * w * side];
    const pts = Array.from({ length: 240 }, (_, i) => [lx + (end[0] - lx) * (i / 239), ly + (end[1] - ly) * (i / 239)]);
    for (const c of trace(pts)) {
      if (((c.x - CX) / RX) ** 2 + ((c.y - CY) / RY) ** 2 < 1.1) continue;
      cv.set(c.x, c.y, c.ch, mix(P.beamEdge, BG, steps(0.2 + 0.55 * (c.i / 239))));
    }
  }

  // Clouds over the sky: outlined billows, moonlit on top, lit gold where the beam crosses them
  // and inside the oval.
  const thick = (x, y) => cloud(x, y, s) >= 0.15;
  for (let y = 0; y < 22; y++) {
    for (let x = 0; x < COLS; x++) {
      const d = cloud(x, y, s);
      const e = ((x - CX) / RX) ** 2 + ((y - CY) / RY) ** 2;
      if (e <= 1) {
        if (isBat(x, y)) {
          // The bat is the shadow: only the darkest cloud shows there.
          if (d > 0.45) cv.set(x, y, '.', '#1f2937');
          else cv.set(x, y, ' ');
          continue;
        }
        const k = Math.max(0, Math.min(LIT_RAMP.length - 1, Math.floor((d + 0.4) * 3)));
        cv.set(x, y, LIT_RAMP[k], mix(P.lit, P.litLo, steps(0.15 + 0.5 * e + (k % 2) * 0.1)));
        continue;
      }
      if (d < 0.15) continue;
      const top = !thick(x, y - 1);
      const bottom = !thick(x, y + 1);
      const left = !thick(x - 1, y);
      const right = !thick(x + 1, y);
      let ch;
      let fg;
      if (top) [ch, fg] = [left ? '.' : right ? '.' : d > 0.35 ? '~' : '-', P.cloudTop];
      else if (bottom) [ch, fg] = [left ? "'" : right ? '`' : '_', P.cloud];
      else if (left && d > 0.4) [ch, fg] = ['(', P.cloudHi];
      else {
        const set = pick(CLOUD_RAMP, clamp((d - 0.15) * 1.6, 0, 0.999));
        [ch, fg] = [set[Math.floor(hash((x + s) % COLS, y, 0) * set.length)], d > 0.5 ? P.cloudHi : P.cloud];
      }
      const lit = Math.max(glow[y * COLS + x] * 0.9, Math.max(0, 1 - (e - 1) * 1.6) * 0.6);
      cv.set(x, y, ch, mix(fg, P.litLo, steps(lit)));
    }
  }
  // The rim of the oval: the inside cells that touch the outside.
  const out = (x, y) => ((x - CX) / RX) ** 2 + ((y - CY) / RY) ** 2 > 1;
  for (let y = 0; y < 22; y++) {
    for (let x = 0; x < COLS; x++) {
      if (out(x, y) || isBat(x, y)) continue;
      const side = out(x - 1, y) || out(x + 1, y);
      const cap = out(x, y - 1) || out(x, y + 1);
      if (!side && !cap) continue;
      const ch = cap && !side ? (y < CY ? '_' : '¯') : x < CX ? (cap ? (y < CY ? '.' : "'") : '(') : cap ? (y < CY ? '.' : "'") : ')';
      cv.set(x, y, ch, P.litLo);
    }
  }

  // The street at their feet, a car's lights running along it, one length of the picture per loop.
  for (let x = 0; x < COLS; x++) cv.set(x, ROWS - 1, x % 6 === 0 ? '.' : '_', '#374151');
  const car = (t * 2) % COLS;
  cv.set(car, ROWS - 1, '¬', '#f8fafc');
  cv.set((car + COLS - 3) % COLS, ROWS - 1, '=', '#ef4444');

  // The searchlight on its roof, aimed up the beam.
  text(cv, lx - 3, ly - 1, '\\\\', P.lamp);
  text(cv, lx - 2, ly, '(@)', '#fffbeb');
  text(cv, lx - 3, ly + 1, '_/_\\_', P.lamp);
  cv.set(lx - 4, ly - 2, '*', (t % 4) < 2 ? '#fffbeb' : P.beamEdge);
  return { ms: 110, cels: [cv] };
}

export function draw(font) {
  return { cols: COLS, rows: ROWS, font, layers: [{ name: 'gotham' }], frames: loop(N, frame) };
}
