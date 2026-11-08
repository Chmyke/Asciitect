// Nosferatu (Murnau, 1922): the shadow of Count Orlok climbs the stairs on the lit wall, its
// long fingers reaching ahead. The wall is the light, drawn in a grain of characters that
// thickens near the lamp; the shadow is the hole in it, its edge drawn by the glyphs that
// follow it. The shadow comes in at the foot of the stairs and leaves at the top, so the loop
// starts again; the first frame is the middle of the climb.
import { Canvas } from '../project-text.mjs';
import { BG, clamp, loop, mix, rule } from '../glyph-kit.mjs';
import { fbm, inside, nearest, spline } from '../glyph-paint.mjs';

export const meta = {
  title: 'Nosferatu',
  category: 'character',
  rights: 'free',
  note: "L'ombre d'Orlok, crâne chauve, oreille pointue, nez crochu et doigts griffus tendus, monte l'escalier sur le mur éclairé et sort par le haut.",
};

const COLS = 64;
const ROWS = 36;
const FRAMES = 64;
const C = { dark: '#3a2c1c', wall: '#80623c', lit: '#c8a066', hot: '#f4dca4', rail: '#c08848', rail2: '#7a5030', step: '#a8804c', side: '#4a3420' };

// The stairs rise to the right, a row every three columns: the row of each tread.
const stair = (x) => 33 - Math.floor(x / 3);
const RAIL = 7;

// The silhouette in cells, feet at (0, 0), facing right; y grows downward.
const BODY = [[-2, 0], [-3, -6], [-4, -11], [-5, -14.5], [-4.6, -17], [-2.5, -18], [1, -17.8], [2, -16], [2.6, -10], [2.2, -4], [1.6, 0]];
const HEAD = { x: 0, y: -20.6, rx: 2.5, ry: 3 };
const EAR = [[-1.6, -20.4], [-4.8, -25.2], [-0.6, -22.4]];
const NOSE = [[1.8, -21.6], [5, -19.4], [2.2, -19.6]];
const ARM = spline([[0.5, -16.5], [4.5, -15.2], [8.2, -19.2]], 6);
const FINGERS = [
  [[8.6, -19.8], [10.6, -22.8], [12.6, -25], [13.8, -24.6]],
  [[8.8, -19.8], [11.8, -22], [14.6, -23], [15.8, -22]],
  [[9, -19.6], [12, -20.2], [14.8, -20], [16, -18.8]],
  [[8.8, -19.2], [11.4, -18.2], [13.6, -17.2], [14.2, -16]],
  [[8.2, -19.8], [8.4, -22.4], [7.8, -23.6]],
].map((f) => spline(f, 8));

export function shadowAt(x, y, fx, fy) {
  const lx = x - fx;
  const ly = y - fy;
  if (lx < -6 || lx > 17 || ly < -26 || ly > 1) return false;
  if (inside(BODY, lx, ly) || inside(EAR, lx, ly) || inside(NOSE, lx, ly)) return true;
  if (((lx - HEAD.x) / HEAD.rx) ** 2 + ((ly - HEAD.y) / HEAD.ry) ** 2 < 1) return true;
  if (nearest(ARM, lx, ly).d < 0.75) return true;
  return FINGERS.some((f) => nearest(f, lx, ly).d < 0.42);
}

// The grain of the wall: sparse marks in the dark, then strokes of one weight.
const TEXTURE = ['.', ',', "'", '`', ':', ';', '-', '~', '-', '~', '=', '¬', '-', '÷', '~'];

export function draw(font) {
  const grain = Array.from({ length: ROWS }, (_, y) => Array.from({ length: COLS }, (_, x) => fbm(x / 3, y / 2.2, 9)));
  const frames = loop(FRAMES, (f) => {
    const t = f / FRAMES;
    const cv = new Canvas(COLS, ROWS, BG);
    // The feet go from below the left edge to above the right one along the stairs, with a
    // little bob at each step.
    const fx = -18 + 100 * ((t + 0.3) % 1);
    const fy = 33 - fx / 3 + 0.5 * Math.abs(Math.sin(t * Math.PI * 16));
    for (let y = 0; y < ROWS; y++) {
      for (let x = 0; x < COLS; x++) {
        if (y >= stair(x)) continue;
        // The lamp throws a broad band of light along the climb, at the height of the head and
        // the hands; the wall darkens toward the steps and the top corner.
        const band = Math.abs(y - (33 - x / 3 - 18)) / 15;
        const raw = clamp(1.1 - band * band - Math.abs(x - 30) / 140, 0, 1);
        const light = Math.round(raw * (0.9 + 0.2 * grain[y][x]) * 8) / 8;
        let n = 0;
        let lx = 0;
        let ly = 0;
        for (let sy = 0; sy < 4; sy++) {
          for (let sx = 0; sx < 4; sx++) {
            if (shadowAt(x + (sx + 0.5) / 4, y + (sy + 0.5) / 4, fx, fy)) n++;
            else {
              lx += sx - 1.5;
              ly += sy - 1.5;
            }
          }
        }
        const cover = n / 16;
        if (cover > 0.6 || light < 0.1) continue;
        const color = light > 0.7 ? mix(C.lit, C.hot, (light - 0.7) / 0.3) : light > 0.35 ? mix(C.wall, C.lit, (light - 0.35) / 0.35) : mix(C.dark, C.wall, light / 0.35);
        if (cover > 0.15) {
          // On the edge of the shadow: a stroke on the lit side of the cell.
          const ax = Math.abs(lx);
          const ay = Math.abs(ly);
          const ch = ay > 2 * ax ? (ly < 0 ? '¯' : '_') : ax > 2 * ay ? (lx < 0 ? '(' : ')') : lx * ly > 0 ? '\\' : '/';
          cv.set(x, y, ch, color);
          continue;
        }
        // The texture keeps one weight across the lit wall, so the hole of the shadow reads; the
        // light is in its color, and the grain thins out in the dark.
        const jitter = (grain[y][x] * 7.3 + x * 0.37 + y * 0.61) % 1;
        const k = light < 0.35 ? Math.floor(grain[y][x] * 4) : light < 0.6 ? 4 + Math.floor(jitter * 4) : 8 + Math.floor(jitter * 7);
        cv.set(x, y, TEXTURE[clamp(k, 0, TEXTURE.length - 1)], color);
      }
    }
    // The steps, the handrail above them and its balusters.
    for (let x = 0; x < COLS; x++) {
      const top = stair(x);
      cv.set(x, top, x % 3 === 2 ? '|' : '_', C.step);
      for (let y = top + 1; y < Math.min(ROWS, top + 3); y++) cv.set(x, y, y === top + 2 ? '=' : '.', C.side);
      const r = rule(33.6 - (x + 0.5) / 3 - RAIL);
      cv.set(x, r.row, r.ch, C.rail);
      if (x % 6 === 2) for (let y = r.row + 1; y < top; y++) cv.set(x, y, '|', C.rail2);
    }
    return { ms: 100, cels: [cv] };
  });
  return { cols: COLS, rows: ROWS, font, layers: [{ name: 'wall' }], frames };
}
