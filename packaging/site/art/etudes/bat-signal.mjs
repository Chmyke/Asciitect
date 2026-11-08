// The Bat-Signal, from memory: a searchlight on a roof throws its beam up onto the night clouds,
// the oval of light with the bat cut out of it hangs there while the clouds drift through it.
// The clouds are a sum of waves whose period is the width of the picture; they move by a whole
// period per loop, so the loop has no seam.
import { Canvas } from '../project-text.mjs';
import { BG, TAU, loop, mix, rng, trace } from '../glyph-kit.mjs';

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
const LAMP = [51, 25];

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
  cloud: '#334155', cloudHi: '#64748b', lit: '#fef3c7', litLo: '#d4a017', beam: '#d6b85a', beamEdge: '#e8d27a',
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

const CLOUD_RAMP = ['.', ',', '-', '~', '='];
const LIT_RAMP = ['-', '=', '+', '=', '*', '#'];

function text(cv, x, y, s, fg) {
  [...s].forEach((ch, i) => { if (ch !== ' ') cv.set(x + i, y, ch, fg); });
}

// The skyline: [x, width, top row, roof kind].
const TOWERS = [
  [0, 7, 24, 'flat'], [7, 6, 22, 'spire'], [13, 9, 25, 'tank'], [22, 5, 23, 'flat'], [27, 8, 21, 'gothic'],
  [35, 9, 24, 'flat'], [44, 13, 26, 'lamp'], [57, 4, 22, 'spire'], [61, 3, 23, 'flat'],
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

  // The beam: dust inside the cone, edges traced.
  const [lx, ly] = LAMP;
  const left = [CX - 6, CY + RY - 0.5];
  const right = [CX + RX - 2, CY - 5];
  const inBeam = (x, y) => {
    const cross = (a, b) => (b[0] - lx) * (y - ly) - (b[1] - ly) * (x - lx);
    return cross(0, left) < 0 && cross(0, right) > 0 && y < ly;
  };
  const dust = rng(300 + t);
  for (let y = 0; y < ly; y++) {
    for (let x = 0; x < COLS; x++) {
      if (!inBeam(x, y)) continue;
      const d = dust();
      const k = Math.hypot(x - lx, y - ly) / 40;
      if (d < 0.3) cv.set(x, y, d < 0.06 ? "'" : d < 0.1 ? '.' : '`', mix(P.beam, BG, 0.25 + k * 0.5));
    }
  }
  for (const end of [left, right]) {
    const pts = Array.from({ length: 200 }, (_, i) => [lx + (end[0] - lx) * (i / 199), ly + (end[1] - ly) * (i / 199)]);
    for (const c of trace(pts)) cv.set(c.x, c.y, c.ch, mix(P.beamEdge, BG, 0.55 * (1 - c.i / 199)));
  }

  // Clouds over the sky, lit inside the oval.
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
        cv.set(x, y, LIT_RAMP[k], mix(P.lit, P.litLo, 0.15 + 0.5 * e + (k % 2) * 0.1));
        continue;
      }
      if (d < 0.15) continue;
      const k = Math.min(CLOUD_RAMP.length - 1, Math.floor((d - 0.15) * 5));
      const glow = Math.max(0, 1 - (e - 1) * 1.6);
      cv.set(x, y, CLOUD_RAMP[k], mix(k > 2 ? P.cloudHi : P.cloud, P.litLo, glow * 0.6));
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

  // The roofs.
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
          if (!win) cv.set(x, y, ' ');
          else if (on < 0.3) cv.set(x, y, "'", P.windowDim);
          else if (on < 0.4) cv.set(x, y, (t + phase) % N < N / 2 ? '"' : "'", (t + phase) % N < N / 2 ? P.window : P.windowDim);
          else if (on < 0.48) cv.set(x, y, ':', P.window);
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
    if (kind === 'tank') {
      text(cv, x0 + 2, top - 3, '.---.', P.roof);
      text(cv, x0 + 2, top - 2, '|___|', P.roof);
      text(cv, x0 + 2, top - 1, '/   \\', P.wall);
    }
  }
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
