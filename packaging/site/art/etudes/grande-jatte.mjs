// A Sunday Afternoon on the Island of La Grande Jatte (Seurat, 1884-86), drawn from memory.
// Pointillism in glyphs: every cell is a dab, a small character of one color over a ground of
// another, the way Seurat set dots of pure color side by side. The river on the left, trees,
// the sunlit lawn, the shade in front, and the strollers as masses of darker dabs.
import { Canvas } from '../project-text.mjs';
import { TAU, loop } from '../glyph-kit.mjs';
import { looped, noise } from '../glyph-paint.mjs';

export const meta = {
  title: 'A Sunday on La Grande Jatte',
  category: 'painting',
  rights: 'free',
  note: 'Chaque case est un point de couleur ; les points frémissent, les ombrelles se balancent et les reflets courent sur l’eau.',
};

const COLS = 64;
const ROWS = 36;
const FRAMES = 16;

// Each region: a ground, the inks of its dabs, and how dense the dabs are (0 sparse, 1 thick).
const R = {
  sky: { bg: '#d9dcc8', inks: ['#f4efd2', '#b9c9d6', '#efe0a8'], dense: 0.1 },
  bank: { bg: '#5d7a3e', inks: ['#a6b860', '#3e5a6e', '#c9b86a'], dense: 0.4 },
  river: { bg: '#4f7fae', inks: ['#cfe0ea', '#7fa6c8', '#2f5684', '#e8e6c8'], dense: 0.3 },
  canopy: { bg: '#2f4a2a', inks: ['#6f8f3a', '#1f3348', '#a6b452', '#4f6f9a'], dense: 0.6 },
  trunk: { bg: '#3b2f28', inks: ['#7a5a3e', '#2a3348', '#a07a4a'], dense: 0.6 },
  lawn: { bg: '#8fa846', inks: ['#e8d870', '#c9d65a', '#e09a48', '#5f8a3a'], dense: 0.3 },
  shade: { bg: '#3f5f34', inks: ['#6f9a48', '#3e5a9a', '#8a5aa0', '#a8b858'], dense: 0.5 },
  // People and things.
  K: { bg: '#20222e', inks: ['#43486a', '#6a4a7a', '#2f3a5a'], dense: 0.7 },
  N: { bg: '#2c2f52', inks: ['#5a5f9a', '#8a5a8a', '#3f6aa0'], dense: 0.6 },
  P: { bg: '#b84a2a', inks: ['#f0a050', '#e86a3a', '#8a2a3a'], dense: 0.6 },
  Q: { bg: '#c8783a', inks: ['#f4c070', '#e05a3a', '#8a4a2a'], dense: 0.6 },
  S: { bg: '#c89a72', inks: ['#f0c89a', '#a0705a'], dense: 0.3 },
  W: { bg: '#e6e2d2', inks: ['#ffffff', '#b8c4d8', '#f4e2b0'], dense: 0.3 },
  Y: { bg: '#c8a848', inks: ['#f4d878', '#8a6a3a'], dense: 0.4 },
  M: { bg: '#5a3a28', inks: ['#9a6a3a', '#3a2a3a'], dense: 0.5 },
  R: { bg: '#a83a3a', inks: ['#f07a5a', '#5a2a4a'], dense: 0.5 },
  sail: { bg: '#e8e6d8', inks: ['#ffffff', '#c8d4e0'], dense: 0.2 },
};
// Dabs from the lightest to the thickest.
const DABS = ['.', ',', "'", '`', '·', '¸', '¨', ':', ';', '°', '"', 'º', 'o', '*', '+', 'x', '¤', '%'];
/** A uniform pseudo-random number in [0, 1) for a cell and a key. */
function hash(x, y, k) {
  let h = Math.imul(x + 1, 374761393) ^ Math.imul(y + 7, 668265263) ^ Math.imul(k + 3, 1274126177);
  h = Math.imul(h ^ (h >>> 13), 1103515245);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
}

// The strollers, facing left, as masks of regions (one letter a cell). '|' is a handle or a
// cane, drawn as a stroke.
const LADY = String.raw`
    PPPPPPP
  PPPPPPPPPPP
 PPPPPPPPPPPPP
       |
       |  YY
       | YYYY
       | SSN
       |  SN
       | NNN
       NNNNNN
        NNNNNN
        NNNNN
        NNNNNNN
       NNNNNNNNN
       NNNNNNNNN
       NNNNNNNN
      NNNNNNNN
      NNNNNNNN
     NNNNNNNNN
     NNNNNNNNN
    NNNNNNNNNN
    NNNNNNNNNN
   NNNNNNNNNNN
   NNNNNNNNNNN
  NNNNNNNNNNNN
  NNNNNNNNNNNN`.split('\n').slice(1);
const GENT = String.raw`
   KKK
   KKK
   KKK
 KKKKKKK
  SSSS
  SSSK
   WK
  KKKKK
 KKKKKKK
 KKKKKKK
KSKKKKKK
| KKKKKK
| KKKKKK
 |KKKKKK
 |KKKKKK
 |KKKKKK
 |KKKKKK
  |KKKKK
  |KK KK
  |KK KK
  |KK KK
   KK KK
   KK KK
   KK KK
   KK KK
  KKK KKK`.split('\n').slice(1);
const MIDLADY = String.raw`
 QQQQQ
QQQQQQQ
   |
   |Y
   |S
   NNN
  NNNN
  NNNNN
 NNNNNN
 NNNNNN`.split('\n').slice(1);
const GIRL = String.raw`
 S
 W
WWW
WWW
 W
 S`.split('\n').slice(1);
const RECLINER = String.raw`
       KKK
  SS KKKKKKKKKKK
 KKKKKKKKKKKKKKKKK`.split('\n').slice(1);
const SITTER = String.raw`
  Y
  S
 RRR
RRRRR
RRRRRR`.split('\n').slice(1);
const MONKEY = String.raw`
 M
MMM
M M`.split('\n').slice(1);
const SAIL = String.raw`
 |\
 |s\
 |ss\
~~~~~~`.split('\n').slice(1);

/** Where the river runs: a wedge on the left, from the far bank down to the middle. */
const riverEdge = (y) => (y < 2 || y > 17 ? -1 : 6 + y * 0.95);
const TRUNKS = [[24, 18], [25, 18], [37, 16], [49, 19], [63, 26]];
const canopyBottom = (x) => 4 + 3 * noise(x / 4, 0, 3) ;

function sceneRegion(x, y) {
  if (TRUNKS.some(([tx, by]) => tx === x && y <= by)) return 'trunk';
  if (x >= 20 && y < canopyBottom(x)) return 'canopy';
  if (y >= 26 + 1.5 * Math.sin(x / 7) || (x < 12 && y > 18 + x * 0.4)) return 'shade';
  if (x <= riverEdge(y)) return 'river';
  if (y < 1 && x < 20) return 'sky';
  if (y < 3 && x < 20) return 'bank';
  // Shadows of the trees on the lawn.
  if (((x - 46) / 9) ** 2 + ((y - 20) / 2) ** 2 < 1 || ((x - 30) / 7) ** 2 + ((y - 18) / 1.5) ** 2 < 1) return 'shade';
  return 'lawn';
}

export function draw(font) {
  const frames = loop(FRAMES, (f) => {
    const t = f / FRAMES;
    const regions = Array.from({ length: ROWS }, (_, y) => Array.from({ length: COLS }, (_, x) => sceneRegion(x, y)));
    const strokes = new Map();
    const place = (mask, ox, oy) => {
      mask.forEach((line, r) => [...line].forEach((ch, c) => {
        const x = ox + c;
        const y = oy + r;
        if (x < 0 || y < 0 || x >= COLS || y >= ROWS || ch === ' ') return;
        if (ch === '|' || ch === '\\' || ch === '~') strokes.set(`${x},${y}`, ch);
        else if (ch === 's') regions[y][x] = 'sail';
        else regions[y][x] = ch;
      }));
    };
    // The parasols sway one cell up and down, each in its own time; one whole turn per loop.
    const sway = (phase) => Math.round(0.7 * Math.sin(TAU * t + phase));
    const lady = LADY.map((l) => l);
    const ladyTop = 8;
    place(SAIL, 2, 5 + (Math.sin(TAU * t) > 0.5 ? -0 : 0));
    place(SAIL, 9, 9);
    place(SITTER, 14, 21);
    place(RECLINER, 2, 27);
    place(GIRL, 33, 16);
    place(MIDLADY.slice(2), 27, 14);
    place(MIDLADY.slice(0, 2), 27, 12 + sway(2));
    place(MONKEY, 36, 32);
    place(GENT, 53, 9);
    place(lady.slice(3), 41, ladyTop + 3);
    place(lady.slice(0, 3), 41, ladyTop + sway(0));

    const cv = new Canvas(COLS, ROWS);
    for (let y = 0; y < ROWS; y++) {
      for (let x = 0; x < COLS; x++) {
        const key = regions[y][x];
        const reg = R[key];
        const stroke = strokes.get(`${x},${y}`);
        if (stroke) {
          cv.set(x, y, stroke, stroke === '~' ? '#e8e6c8' : '#2a2018', reg.bg);
          continue;
        }
        if (key === 'river') {
          // Ripples: rows of little waves sliding right, a whole number of periods per loop.
          const w = Math.sin((TAU * (x - 2 * y)) / 8 - TAU * t * 2 + y);
          const glint = Math.min(0.999, Math.max(0, looped(t, (u) => noise(x / 3 - u * 4, y, 41))));
          const ch = w > 0.6 ? '~' : w > 0.1 ? '-' : w > -0.4 ? (glint > 0.6 ? '°' : '.') : '_';
          cv.set(x, y, ch, w > 0.6 && glint > 0.5 ? reg.inks[0] : reg.inks[Math.floor(glint * 3.99) % reg.inks.length], reg.bg);
          continue;
        }
        // A dab: its glyph and ink drift slowly, so the whole canvas seems to breathe.
        const a = Math.min(0.999, Math.max(0, looped(t, (u) => noise(x * 0.9 + u * 1.5, y * 0.9, 7))));
        const b = hash(x, y, Math.floor(a * 3));
        const weight = Math.min(DABS.length - 1, Math.floor(reg.dense * 9 + b * 9));
        const ink = reg.inks[Math.floor(hash(x, y, 50 + Math.floor(a * 2)) * reg.inks.length)];
        cv.set(x, y, DABS[weight], ink, reg.bg);
      }
    }
    return { ms: 150, cels: [cv] };
  });
  return { cols: COLS, rows: ROWS, font, layers: [{ name: 'Grande Jatte' }], frames };
}
