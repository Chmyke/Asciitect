// The animation of the showcase ("Layers and frames"): a loop of 48 x 28 cells (384 x 224
// pixels at scale 1, the place the page gives it), drawn with many different characters on
// several layers. Its backgrounds (a plain backdrop, a ground in shades, the jelly of the
// slime) stay behind the characters: every glyph stands out from the background it is shown on
// (check-glyph-art.mjs --backdrop). The film of the timeline opens it too.
import { Canvas } from './project-text.mjs';
import { art, stamp, trace } from './glyph-kit.mjs';

const W = 48;
const H = 28;
/** The row of the floor line. */
const FLOOR = 24;
/** What lies on the floor, one character per column (repeated). */
const PEBBLES = ".,:' .o,'.: ;--.' ";
/** The lit edge of the ground, one character per column (repeated). */
const SURFACE = "-.'-_,.-~'-.,_'";

/** Behind the slime: one plain color, a dusky violet that sets off its green. */
const BACKDROP = '#221d38';
/** The ground, one band per row from its lit edge down, each in three shades that drift along
 * the row; and the color of the characters of each band. */
const GROUND = [
  { shades: ['#5a4231', '#523c2d', '#4b3729'], ink: '#c4a582' },
  { shades: ['#463326', '#3f2e23', '#392a20'], ink: '#a08468' },
  { shades: ['#34271d', '#2f231b', '#2a2018'], ink: '#8c7259' },
  { shades: ['#261c16', '#221914', '#1e1612'], ink: '#806955' },
];
/** Where the slime shadows the ground: darker, with a green glow through the jelly. */
const SHADOW = { bg: '#2b1f17', ink: '#7d9a68' };

/** Which shade of its band a cell of the ground takes: two slow waves, so that the shades run
 * in soft patches rather than at random. */
function groundShade(x, row) {
  const wave = (Math.sin(x * 0.55 + row * 1.9) + Math.sin(x * 0.23 - row)) / 4;
  return Math.max(0, Math.min(2, Math.floor((wave + 0.5) * 3)));
}

const rgb = (color) => [1, 3, 5].map((i) => parseInt(color.slice(i, i + 2), 16));
const hex = (channels) => `#${channels.map((v) => Math.round(v).toString(16).padStart(2, '0')).join('')}`;

/** `#rrggbb` with each channel multiplied by `k`. */
function shade(color, k) {
  return hex(rgb(color).map((v) => v * k));
}

/** The color `t` of the way from `a` to `b`. */
function mix(a, b, t) {
  const [x, y] = [rgb(a), rgb(b)];
  return hex(x.map((v, i) => v + (y[i] - v) * t));
}

/** The color at `t` (0 to 1) along `colors`, blended between its two nearest entries. */
function along(colors, t) {
  const at = Math.max(0, Math.min(1, t)) * (colors.length - 1);
  const i = Math.min(colors.length - 2, Math.floor(at));
  return mix(colors[i], colors[i + 1], at - i);
}

/** Stamps `lines` at (x, y), each character colored by `palette[ch]` or `palette.other`. */
function paint(cv, x, y, lines, palette) {
  stamp(cv, x, y, lines, (ch) => palette[ch] ?? palette.other);
}

/** The light, from the upper left and in front. */
const LIGHT = (() => {
  const v = [-0.4, -0.75, 0.55];
  const n = Math.hypot(...v);
  return v.map((c) => c / n);
})();

/** How much light falls on a point of a sphere of normal `n`. */
const lighting = (n) => 0.18 + 0.82 * Math.max(0, n[0] * LIGHT[0] + n[1] * LIGHT[1] + n[2] * LIGHT[2]);

/**
 * Draws the rim of a shape: `points` along its outline, close together, each cell drawn with
 * the character of the slope there; ( and ) where it climbs, and one slanted or upright
 * character per row and side (the closest to the curve), so that the line stays thin. The rim
 * takes no background: its characters draw the curve on whatever lies behind.
 */
function rim(cv, points, cx, color) {
  const cells = trace(points);
  const best = new Map();
  for (const c of cells) {
    if (!'/\\|'.includes(c.ch)) continue;
    const key = `${c.y},${c.x + 0.5 < cx}`;
    if (!best.has(key) || c.d < best.get(key).d) best.set(key, c);
  }
  for (const c of cells) {
    const left = c.x + 0.5 < cx;
    if ('/\\|'.includes(c.ch) && best.get(`${c.y},${left}`) !== c) continue;
    cv.set(c.x, c.y, c.ch === '|' ? (left ? '(' : ')') : c.ch, typeof color === 'function' ? color(c) : color);
    cv.get(c.x, c.y).bg = null;
  }
}

/** The floor: the backdrop, the ground in shaded bands with its lit edge and its pebbles, and
 * the shadow of the slime, `half` cells wide on each side. */
function floorWith(half) {
  const floor = new Canvas(W, H, BACKDROP);
  GROUND.forEach((band, i) => {
    const row = FLOOR + i;
    const k = [1, 7, 11, 5][i];
    for (let x = 0; x < W; x++) {
      const ch = i === 0 ? SURFACE[x % SURFACE.length] : PEBBLES[(x * k + row) % PEBBLES.length];
      floor.set(x, row, ch === ' ' ? null : ch, ch === ' ' ? null : band.ink, band.shades[groundShade(x, row)]);
    }
  });
  const from = Math.round(W / 2 - half);
  const to = Math.round(W / 2 + half) - 1;
  for (let x = from; x <= to; x++) floor.set(x, FLOOR, x === from ? '(' : x === to ? ')' : half > 8 ? '=' : '-', SHADOW.ink, SHADOW.bg);
  return floor;
}

// --- Slime ---------------------------------------------------------------------------------

/** The inside of the slime, from dark to light: on a dark background, more ink reads brighter.
 * The densest characters are kept for the glint. */
const SLIME_RAMP = [...".:;-=+"];
/** The characters of the slime, from its shadow to its light, then the glint. */
const GREENS = ['#2f9e4a', '#37ad52', '#3fb950', '#4cc65a', '#56d364', '#6bdd74', '#7ee787', '#a6f0a0', '#d2f7a4', '#ffffff'];
/** The jelly under each character: the green of its light, darker, so that the character stays
 * on top; toward the rim it melts into the backdrop, so that the rim draws the curve. */
const JELLY = 0.33;
const MELT = 0.9;
/** Bubbles caught in the jelly, where (in the slime's own measure: across, up) and which. */
const BUBBLES = [[-0.62, 0.3, 'o'], [-0.3, 0.12, '°'], [0.18, 0.22, 'o'], [0.5, 0.36, '°'], [0.7, 0.14, '.'], [-0.05, 0.3, '.'], [0.38, 0.08, 'o']];

/** Eyes, left and right, three by three. */
const EYES = {
  oo: [art(String.raw`
.-.
(o)
'-'`), art(String.raw`
.-.
(o)
'-'`)],
  OO: [art(String.raw`
.-.
(O)
'-'`), art(String.raw`
.-.
(O)
'-'`)],
  '@@': [art(String.raw`
.-.
(@)
'-'`), art(String.raw`
.-.
(@)
'-'`)],
  '><': [art(String.raw`
\
 >
/`), art(String.raw`
  /
 <
  \ `)],
  '^^': [art(String.raw`

/^\ `), art(String.raw`

/^\ `)],
};
/** Mouths, five wide. */
const MOUTHS = { v: [' \\_/ '], o: ['  O  '], w: ['\\_w_/'], u: [' \\_/ '], D: [' (D) '] };

const SLIME_KEYS = [
  // Up high, falling, squashed on the floor, settling, taking off, rising.
  { a: 12.4, h: 12.8, base: 16.4, under: 2.4, eyes: 'oo', mouth: 'v', shadow: 6, lines: false, dust: false },
  { a: 10, h: 16, base: 21.2, under: 2.8, eyes: 'OO', mouth: 'o', shadow: 8, lines: true, dust: false },
  { a: 19.2, h: 8, base: 24, under: 0, eyes: '><', mouth: 'w', shadow: 21, lines: false, dust: true },
  { a: 14.4, h: 11.2, base: 24, under: 0, eyes: '^^', mouth: 'u', shadow: 16, lines: false, dust: false },
  { a: 9.6, h: 16.8, base: 22.8, under: 2, eyes: 'OO', mouth: 'D', shadow: 10, lines: false, dust: false },
  { a: 11.2, h: 14.4, base: 18.8, under: 2.6, eyes: '@@', mouth: 'v', shadow: 7, lines: false, dust: false },
];

/** A slime that bounces, squashed and stretched, shaded by its characters: six frames on
 * three layers (floor, slime, face). */
export function slime(font) {
  const cx = W / 2;
  const frames = SLIME_KEYS.map((k) => {
    const floor = floorWith(k.shadow);
    if (k.lines) paint(floor, cx - 7, 1, ["'    :    '", ':    |    :', '|    !    |'], { other: '#8a82b8' });
    if (k.dust) paint(floor, 1, 18, ["*,'                                       ',*", " ' .                                   . '", "   ~ °                               ° ~"], { '*': '#ffffff', '~': '#2ea043', '°': '#d2f7a4', other: '#7ee787' });
    // The body: a dome shaded by the density of its characters, a glint where the light hits,
    // on a jelly that follows the same light.
    const body = new Canvas(W, H);
    const shape = (x, y) => {
      const dx = (x - cx) / k.a;
      const up = k.base - y;
      const dy = up >= 0 ? up / k.h : k.under ? up / k.under : -2;
      return dx * dx + dy * dy <= 1 ? [dx, dy] : null;
    };
    for (let y = 0; y < H; y++) {
      for (let x = 0; x < W; x++) {
        const p = shape(x + 0.5, y + 0.5);
        if (!p) continue;
        const r2 = p[0] * p[0] + p[1] * p[1];
        const lit = lighting([p[0], -p[1], Math.sqrt(1 - r2)]);
        const edge = Math.max(0, Math.min(1, (Math.sqrt(r2) - 0.62) / 0.38));
        const jelly = mix(shade(along(GREENS.slice(0, 8), lit), JELLY), BACKDROP, edge * edge * MELT);
        if (lit > 0.985) body.set(x, y, '@', GREENS[9], jelly);
        else if (lit > 0.955) body.set(x, y, '*', GREENS[8], jelly);
        else body.set(x, y, SLIME_RAMP[Math.min(SLIME_RAMP.length - 1, Math.floor(lit * lit * SLIME_RAMP.length))], GREENS[Math.min(7, Math.floor(lit * 8))], jelly);
      }
    }
    for (const [across, up, ch] of BUBBLES) {
      const [x, y] = [Math.floor(cx + across * k.a), Math.floor(k.base - up * k.h)];
      if (shape(x + 0.5, y + 0.5)) body.set(x, y, ch, GREENS[8]);
    }
    const outline = [];
    for (let i = 0; i <= 600; i++) outline.push([cx - k.a * Math.cos((Math.PI * i) / 600), k.base - k.h * Math.sin((Math.PI * i) / 600)]);
    if (k.under) for (let i = 1; i <= 300; i++) outline.push([cx + k.a * Math.cos((Math.PI * i) / 300), k.base + k.under * Math.sin((Math.PI * i) / 300)]);
    else for (let i = 1; i <= 300; i++) outline.push([cx + k.a - (2 * k.a * i) / 300, k.base - 0.01]);
    rim(body, outline, cx, '#56d364');
    // The face: eyes and a mouth three characters wide, blushing cheeks.
    const face = new Canvas(W, H);
    const ey = Math.round(k.base - k.h * 0.55);
    const ex = Math.max(4, Math.round(k.a * 0.36));
    const [left, right] = EYES[k.eyes];
    paint(face, cx - 2 - ex, ey - 1, left, { '@': '#ffffff', O: '#ffffff', o: '#ffffff', other: '#c9d1d9' });
    paint(face, cx - 1 + ex, ey - 1, right, { '@': '#ffffff', O: '#ffffff', o: '#ffffff', other: '#c9d1d9' });
    paint(face, cx - 2, ey + 2, MOUTHS[k.mouth], { other: '#ff7b72' });
    paint(face, cx - 4 - ex, ey + 1, ['~~'], { other: '#f778ba' });
    paint(face, cx + 2 + ex, ey + 1, ['~~'], { other: '#f778ba' });
    // Bare jelly around the features, so that the face reads on the texture of the body.
    for (let y = ey - 2; y <= ey + 3; y++) {
      for (let x = cx - 4 - ex; x <= cx + 3 + ex; x++) {
        const near = [-1, 0, 1].some((d) => face.get(x + d, y)?.g != null || face.get(x, y + d)?.g != null);
        if (near && body.get(x, y)?.g != null && !'()/\\_.\''.includes(String.fromCodePoint(body.get(x, y).g))) body.set(x, y, ' ');
      }
    }
    return { ms: k.dust ? 140 : 100, cels: [floor, body, face] };
  });
  return { cols: W, rows: H, font, layers: [{ name: 'Floor' }, { name: 'Slime' }, { name: 'Face' }], frames };
}
