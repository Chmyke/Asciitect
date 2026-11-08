// Draft study: the "expanding brain" meme. Four panels light up one after the other, each
// line a step further in drawing with characters, each head with a brighter brain, the last
// one radiating.
import { BG, TAU, art, loop } from '../glyph-kit.mjs';
import { Canvas } from '../project-text.mjs';

export const meta = {
  title: 'Expanding brain',
  category: 'meme',
  rights: 'free',
  note: "Les quatre cases s'allument une à une, le texte s'écrit, le cerveau grandit et brille de plus en plus jusqu'à rayonner dans la dernière.",
};

const W = 64;
const H = 36;
const F = 64;
const MS = 100;
const DIV = 38;
const TOPS = [0, 9, 18, 27];
const ON = [4, 16, 28, 40];
const OFF = 58;
// The loop starts with all four panels lit, so that its first image shows the meme.
const START = 52;

const LINES = ['Drawing with pixels', 'Drawing with blocks', 'Drawing with glyphs', 'Redrawing the glyphs themselves'];

// A head in profile, looking right; the brain is drawn inside its skull.
const HEAD = art(String.raw`
    _.--~~~--._
  .'           ${'`'}.
 /               \
|                 |
|  (          o    \
 \               __>
  ${'`'}.         .--'
    ${'`'}-.   .-'       `);
const HX = 43;
/** Whether a cell of the head is inside its skull. */
const inside = (x, y) => {
  const line = HEAD[y];
  const first = line.search(/\S/);
  const last = line.length - 1 - [...line].reverse().join('').search(/\S/);
  return y > 0 && x > first && x < last && line[x] === ' ';
};
// Center and size of the brain in each panel, in cells relative to the head.
const BRAIN = [
  { cx: 8, cy: 2.5, rx: 2.4, ry: 0.8 },
  { cx: 8, cy: 2.6, rx: 4.6, ry: 1.4 },
  { cx: 8.5, cy: 2.8, rx: 6.4, ry: 2.0 },
  { cx: 9, cy: 3, rx: 8, ry: 2.6 },
];
const WRINKLES = [...'~S§~°3s~&~@~'];
const HEAD_INK = ['#6e7c91', '#8fa3c7', '#bcd0f0', '#f2f8ff'];
const BRAIN_INK = [
  ['#9c5a78', '#7a4560'],
  ['#ff8fc0', '#d0679a'],
  ['#ffc4e2', '#ff8fc0', '#ffffff'],
  ['#ffffff', '#fff3a8', '#a8f0ff'],
];
const RAY_INK = ['#fff3a8', '#ffd84d', '#ffffff', '#a8f0ff'];

const hash = (a, b, c) => {
  let h = Math.imul(a + 3, 73856093) ^ Math.imul(b + 5, 19349663) ^ Math.imul(c + 7, 83492791);
  h = Math.imul(h ^ (h >>> 13), 1274126177);
  return (h ^ (h >>> 16)) >>> 0;
};

function text(cv, x, y, s, ink) {
  [...s].forEach((ch, i) => ch !== ' ' && cv.set(x + i, y, ch, ink));
}

/** The glyph of a ray going in direction `a` (radians, y down). */
function rayGlyph(a) {
  const d = (((a % Math.PI) + Math.PI) % Math.PI) / Math.PI;
  return d < 0.125 || d >= 0.875 ? '-' : d < 0.375 ? '\\' : d < 0.625 ? '|' : '/';
}

export function draw(font) {
  const frames = loop(F, (f) => {
    const t = (f + START) % F;
    const cv = new Canvas(W, H, BG);
    // The grid of the meme.
    for (let y = 0; y < H; y++) cv.set(DIV, y, '│', '#3d4654');
    for (const top of TOPS.slice(1)) {
      for (let x = 0; x < W; x++) cv.set(x, top - 1, x === DIV ? '┼' : '─', '#3d4654');
    }
    TOPS.forEach((top, i) => {
      const lit = t >= ON[i] && t < OFF;
      const since = t - ON[i];
      const bottom = i === 3 ? H : TOPS[i + 1] - 1;
      const mid = Math.floor((top + bottom) / 2);
      // The head: a dim outline while the panel is off.
      const hy = top + (i === 3 ? 1 : 0);
      HEAD.forEach((line, row) => {
        [...line].forEach((ch, col) => {
          if (ch === ' ') return;
          cv.set(HX + col, hy + row, ch, lit ? HEAD_INK[i] : '#262d38');
        });
      });
      if (!lit) return;
      // The line of the panel, typed two letters a frame.
      const s = LINES[i].slice(0, Math.max(0, since * 3));
      text(cv, 2, mid - (i === 3 ? 0 : 1), s, i === 3 ? '#fff3a8' : '#e6edf3');
      // The brain, which swells for three frames when the panel lights up.
      const b = BRAIN[i];
      const grow = Math.min(1, (since + 1) / 3);
      const pulse = 0.5 + 0.5 * Math.sin((TAU * t) / 8);
      for (let y = 0; y < HEAD.length; y++) {
        for (let x = 0; x < HEAD[0].length; x++) {
          const u = (x + 0.5 - b.cx) / (b.rx * grow);
          const v = (y + 0.5 - b.cy) / (b.ry * grow + 0.01);
          if (u * u + v * v > 1 || !inside(x, y)) continue;
          const inks = BRAIN_INK[i];
          const k = hash(x, y, i) % WRINKLES.length;
          const glow = i >= 2 ? (hash(x, y, Math.floor(t / 2)) % 3) : hash(x, y, 0) % 2;
          cv.set(HX + x, hy + y, WRINKLES[k], inks[glow % inks.length]);
        }
      }
      // The third head shines: sparks around it.
      if (i === 2) {
        for (let k = 0; k < 14; k++) {
          const a = (TAU * k) / 14 + (TAU * t) / F;
          const rr = 11 + (k % 3);
          const x = Math.round(HX + 9 + Math.cos(a) * rr);
          const y = Math.round(hy + 3.5 + Math.sin(a) * rr * 0.45);
          if (x > DIV && y >= top && y < bottom && (k + Math.floor(t / 2)) % 3 !== 0) {
            cv.set(x, y, ['.', '*', "'", '+'][(k + t) % 4], k % 2 ? '#ffc4e2' : '#ffffff');
          }
        }
      }
      // The last one radiates: rays all around, beating with the brain.
      if (i === 3) {
        const cx = HX + 9;
        const cy = hy + 3;
        for (let k = 0; k < 16; k++) {
          const a = (TAU * k) / 16 + ((TAU / 16) * t) / F;
          const len = 3 + Math.round(2 * pulse) + (k % 2 ? 0 : 2);
          for (let d = 0; d < len; d++) {
            const rr = 10.5 + d;
            const x = Math.round(cx + Math.cos(a) * rr);
            const y = Math.round(cy + Math.sin(a) * rr * 0.55);
            if (x <= DIV || x >= W || y < top || y >= H) continue;
            if (cv.get(x, y).g !== null) continue;
            cv.set(x, y, d === len - 1 && k % 2 === 0 ? '*' : rayGlyph(a), RAY_INK[(k + d + Math.floor(t / 2)) % RAY_INK.length]);
          }
        }
      }
    });
    return { ms: MS, cels: [cv] };
  });
  return { cols: W, rows: H, font, layers: [{ name: 'Meme' }], frames };
}
