// The Tower of Babel (Bruegel the Elder, 1563): the huge tower of arcades rising in tiers over
// the town and the harbor, its top unfinished in red brick. Tiny workers and carts climb the
// ramp round it without end, a crane turns at the top.
import { Canvas } from '../project-text.mjs';
import { TAU, clamp, loop, mix, rng, trace } from '../glyph-kit.mjs';

export const meta = {
  title: 'The Tower of Babel',
  category: 'painting',
  rights: 'free',
  note: 'Ouvriers et charrettes montent la rampe étage après étage en boucle, la grue tourne au sommet, les bateaux dansent au port.',
};

const COLS = 64;
const ROWS = 36;
const FRAMES = 32;
const BASE = 31;
const TIERS = 6;
const TIER_H = 4;
const MID = 30;

const C = {
  sky: '#86a3bb', sky2: '#cdd6d4', cloud: '#e8ecea', cloud2: '#a9bccb',
  lit: '#d2b483', mid: '#a88a5e', shade: '#6e5839', deep: '#3b2e1e', ledge: '#e6d3a8',
  brick: '#a2533a', brick2: '#6f3424', sea: '#47708a', sea2: '#8fb0c2', land: '#5d6b3c', land2: '#3e4a28',
  roof: '#9b4b33', wall: '#d8c9a8', worker: '#2a1f15', cart: '#4a2e1a', wood: '#6b4a2a', rope: '#3a2a1a',
};

/** The half width of tier k (0 at the bottom), and its top and bottom rows. */
const half = (k) => 23 - k * 2.6;
const tierTop = (k) => BASE - (k + 1) * TIER_H;
/** Where on the ramp a walker is: tier k runs from its left end to its right end on its ledge. */
function onRamp(s) {
  let rest = s;
  for (let k = 0; k < TIERS; k++) {
    const w = Math.floor(half(k) * 2) - 2;
    if (rest < w) return { x: Math.round(MID - half(k) + 1 + rest), y: tierTop(k), k };
    rest -= w;
  }
  return null;
}
const RAMP_LENGTH = Array.from({ length: TIERS }, (_, k) => Math.floor(half(k) * 2) - 2).reduce((a, b) => a + b, 0);

export function draw(font) {
  const r = rng(1563);
  const clouds = Array.from({ length: 14 }, () => ({ x: Math.floor(r() * COLS), y: 1 + Math.floor(r() * 7), w: 4 + Math.floor(r() * 9) }));
  const frames = loop(FRAMES, (f) => {
    const t = (f % FRAMES) / FRAMES;
    const cv = new Canvas(COLS, ROWS);
    // Sky, bands of cloud; the land and the sea at the foot of the tower.
    for (let y = 0; y < ROWS; y++) {
      for (let x = 0; x < COLS; x++) {
        let bg = mix(C.sky, C.sky2, Math.round(clamp(y / 24, 0, 1) * 4) / 4);
        if (y >= 25) bg = x > 50 ? C.sea : y > 31 ? C.land2 : C.land;
        cv.set(x, y, ' ', null, bg);
      }
    }
    for (const c of clouds) for (let i = 0; i < c.w; i++) cv.set(c.x + i, c.y, i === 0 ? '(' : i === c.w - 1 ? ')' : i % 3 ? '~' : '-', i % 2 ? C.cloud : C.cloud2);
    // Birds crossing the sky, once across per loop, flapping.
    for (const [bx, by] of [[5, 9], [9, 8], [38, 3], [50, 11]]) {
      const x = (bx + Math.round(t * COLS)) % COLS;
      cv.set(x, by, (f + bx) % 4 < 2 ? 'v' : 'w', '#3d4a58');
    }
    for (let x = 51; x < COLS; x++) {
      for (let y = 25; y < ROWS; y++) {
        const v = Math.sin(x * 0.9 + y * 2.1 + t * TAU);
        if (v > 0.5) cv.set(x, y, v > 0.85 ? '~' : v > 0.7 ? '-' : '.', C.sea2);
      }
    }
    // Ships at anchor in the harbor, rocking.
    for (const [sx, sy, p] of [[54, 27, 0], [59, 30, 2], [56, 33, 4]]) {
      const tilt = Math.sin(t * TAU + p) > 0;
      cv.set(sx + 1, sy - 2, tilt ? '/' : '|', C.deep);
      cv.set(sx + 1, sy - 1, '|', C.deep);
      cv.set(sx + 2, sy - 1, tilt ? '\\' : ')', C.cloud);
      cv.set(sx, sy, '\\', C.deep);
      cv.set(sx + 1, sy, '_', C.deep);
      cv.set(sx + 2, sy, '_', C.deep);
      cv.set(sx + 3, sy, '/', C.deep);
    }
    // The town on the left: roofs and walls.
    for (let x = 0; x < 9; x += 3) {
      for (const y of [27, 30, 33]) {
        cv.set(x + (y % 2), y, '/', C.roof);
        cv.set(x + 1 + (y % 2), y, '\\', C.roof);
        cv.set(x + (y % 2), y + 1, '|', C.wall);
        cv.set(x + 1 + (y % 2), y + 1, x % 2 ? 'n' : '#', C.wall);
      }
    }
    // The tower, tier on tier: a pale ledge (the ramp), then a row of arches over a row of dark
    // openings; lit on the left, in shade on the right.
    for (let k = 0; k < TIERS; k++) {
      const hw = half(k);
      const top = tierTop(k);
      for (let y = top; y < top + TIER_H; y++) {
        for (let x = Math.ceil(MID - hw); x <= Math.floor(MID + hw); x++) {
          // The tier is a drum: arches crowd together toward its edges, the light falls off
          // round it from the left.
          const u = clamp((x + 0.5 - MID) / hw, -1, 1);
          const phi = Math.asin(u);
          const arch = ((phi * hw) / 3 + k * 0.5) % 1;
          const p = arch < 0 ? arch + 1 : arch;
          const light = 0.5 - 0.55 * u + 0.25 * Math.cos(phi);
          const tone = light > 0.75 ? C.lit : light > 0.45 ? C.mid : light > 0.2 ? C.shade : '#56442c';
          const row = y - top;
          let g;
          let fg = C.deep;
          let bg = tone;
          const edgeL = x === Math.ceil(MID - hw);
          const edgeR = x === Math.floor(MID + hw);
          if (row === 0) [g, fg] = [edgeL ? '/' : edgeR ? '\\' : light > 0.5 ? '=' : '-', C.ledge];
          else if (edgeL || edgeR) g = edgeL ? '(' : ')';
          else if (row === 1) g = p < 0.3 ? '/' : p < 0.7 ? '¯' : '\\';
          else if (row === 2) [g, fg, bg] = p >= 0.3 && p < 0.7 ? [light > 0.5 ? ':' : '.', C.mid, C.deep] : ['|', C.deep, tone];
          else g = p >= 0.3 && p < 0.7 ? '_' : '|';
          cv.set(x, y, g, fg, bg);
        }
      }
    }
    // The unfinished top: red brick, scaffolding.
    const peak = tierTop(TIERS - 1) - 1;
    for (let x = MID - 7; x <= MID + 7; x++) {
      const h = 1 + ((x * 5) % 3);
      for (let y = peak - h + 1; y <= peak; y++) cv.set(x, y, (x + y) % 2 ? '#' : '=', C.brick, C.brick2);
    }
    for (const sx of [MID - 8, MID + 8]) for (let y = peak - 3; y <= peak + 1; y++) cv.set(sx, y, y === peak - 3 ? '+' : '|', C.wood);
    // The rock the tower is built on, breaking through at the bottom left.
    for (let x = MID - 23; x < MID - 13; x++) cv.set(x, BASE - 1 - Math.max(0, 3 - Math.abs(x - (MID - 18))), '^', C.land2);
    // The crane on the top: a mast and a jib turning round once a loop, foreshortened.
    const pivot = [MID + 3, peak - 5];
    for (let y = pivot[1]; y <= peak - 1; y++) cv.set(pivot[0], y, '|', C.wood);
    cv.set(pivot[0] - 1, peak - 1, 'O', C.wood);
    const a = t * TAU;
    const tip = [pivot[0] + 7 * Math.cos(a), pivot[1] - 0.5 - 1.5 * Math.sin(a)];
    const pts = Array.from({ length: 40 }, (_, i) => [pivot[0] + 0.5 + ((tip[0] - pivot[0]) * i) / 39, pivot[1] + 0.5 + ((tip[1] - pivot[1]) * i) / 39]);
    for (const p of trace(pts)) if (!(p.x === pivot[0] && p.y === pivot[1])) cv.set(p.x, p.y, p.ch, C.wood);
    const tx = Math.round(tip[0]);
    const ty = Math.round(tip[1]);
    cv.set(tx, ty + 1, '|', C.rope);
    cv.set(tx, ty + 2, '#', C.brick);
    // The workers and the carts on the ramp: evenly spaced in a pattern of KINDS, the whole
    // file moving on by one pattern per loop, so that the loop has no seam; the ones at the top
    // go round behind and are gone.
    const SPACE = 5;
    const KINDS = 5;
    for (let i = -KINDS; i * SPACE < RAMP_LENGTH; i++) {
      const s = (i + t * KINDS) * SPACE;
      if (s < 0) continue;
      const at = onRamp(s);
      if (!at) continue;
      const kind = ((i % KINDS) + KINDS) % KINDS;
      if (kind === 0) {
        cv.set(at.x, at.y, 'o', C.cart);
        cv.set(at.x + 1, at.y, '=', C.cart);
        cv.set(at.x + 2, at.y, 'o', C.cart);
      } else cv.set(at.x, at.y, kind === 1 ? 'i' : kind === 2 ? 'l' : kind === 3 ? 'j' : '!', C.worker);
    }
    return { ms: 120, cels: [cv] };
  });
  return { cols: COLS, rows: ROWS, font, layers: [{ name: 'Tower' }], frames };
}
