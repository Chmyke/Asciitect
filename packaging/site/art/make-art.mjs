// Writes the artwork of the showcase page as real Asciitect projects, next to this script.
// Every picture on the page is rendered from these files by asciitect-cli (render-art.ps1).
// The projects are meant to be retouched in the application: an existing project is never
// overwritten, unless --force is given.
//
//   node make-art.mjs [--force] [name ...]     (no name: every project)
//
// Fonts come from the application itself: the built-in font (crates/asciitect_io/assets), and
// for the campfire the font saved in docs/maquettes/site/campfire.asciitect. The only glyph
// redrawn here is `#` in walls-after: that picture is about redrawing one glyph.
// koi-timelapse is not a picture of the page but the script of the creation timelapse: one frame
// per pass of paint, filmed by crates/asciitect_app/tests/ui/film/timelapse.rs (koi.mjs).
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { Canvas, glyphBits, readFontFile, readProject, withGlyph, writeProject } from './project-text.mjs';
import { koiTimelapse } from './koi.mjs';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(HERE, '../../..');
const FONT = readFontFile(fs.readFileSync(path.join(ROOT, 'crates/asciitect_io/assets/default.asciifont'), 'utf8'));

/** Deterministic pseudo-random numbers in [0, 1). */
function rng(seed) {
  let s = seed >>> 0;
  return () => {
    s = (Math.imul(s, 1664525) + 1013904223) >>> 0;
    return s / 4294967296;
  };
}

const TAU = Math.PI * 2;
const clamp = (v, lo, hi) => Math.max(lo, Math.min(hi, v));
/** The color of `ramp` at `t` in [0, 1]. */
const pick = (ramp, t) => ramp[clamp(Math.floor(t * ramp.length), 0, ramp.length - 1)];

/** The quadrant block glyph of the built-in font for each mask: bit 1 top left, 2 top right,
 * 4 bottom left, 8 bottom right. */
const QUADRANT = [null, 0x2598, 0x259d, 0x2580, 0x2596, 0x258c, 0x259e, 0x259b, 0x2597, 0x259a, 0x2590, 0x259c, 0x2584, 0x2599, 0x259f, 0x2588];

/**
 * Draws `color(sx, sy)` at twice the cell resolution with quadrant blocks, the way ANSI art
 * does: each cell keeps its two most frequent colors, one as the background, one as the
 * glyph. Where `color` returns null nothing is drawn, and a partly covered cell keeps the
 * background it had.
 */
function raster(cv, color, x0 = 0, y0 = 0, x1 = cv.cols, y1 = cv.rows) {
  for (let y = y0; y < y1; y++) {
    for (let x = x0; x < x1; x++) {
      const sub = [color(2 * x, 2 * y), color(2 * x + 1, 2 * y), color(2 * x, 2 * y + 1), color(2 * x + 1, 2 * y + 1)];
      const count = new Map();
      for (const c of sub) if (c) count.set(c, (count.get(c) || 0) + 1);
      if (count.size === 0) continue;
      const ranked = [...count.keys()].sort((a, b) => count.get(b) - count.get(a));
      const covered = sub.every((c) => c);
      if (covered && ranked.length === 1) {
        cv.set(x, y, ' ', null, ranked[0]);
        continue;
      }
      // Partly covered: one glyph color over the background already there. Fully covered by
      // two colors or more: the most frequent becomes the background.
      const fg = covered ? ranked[1] : ranked[0];
      const mask = sub.reduce((m, c, i) => (covered ? c === fg : c) ? m | (1 << i) : m, 0);
      cv.set(x, y, QUADRANT[mask], fg, covered ? ranked[0] : null);
    }
  }
}

// --- Title ---------------------------------------------------------------------------------

/** ASCIITECT, each pixel of the built-in letters drawn as one cell, with a drop shadow. */
function title() {
  const text = 'ASCIITECT';
  const bits = [...text].map((c) => glyphBits(FONT, c.codePointAt(0)));
  // Each letter of the 8x8 font leaves its last row and column blank: the shadow goes there.
  const cols = text.length * 8;
  const rows = 8;
  const lit = (x, y) => x >= 0 && y >= 0 && x < cols && y < rows && bits[x >> 3][y][x & 7];
  const shadow = new Canvas(cols, rows);
  const letters = new Canvas(cols, rows);
  const face = ['#cae8ff', '#a5d6ff', '#79c0ff', '#58a6ff', '#58a6ff', '#388bfd', '#1f6feb', '#1f6feb'];
  const ink = ['#a5d6ff', '#79c0ff', '#58a6ff', '#388bfd', '#388bfd', '#1f6feb', '#1158c7', '#1158c7'];
  for (let y = 0; y < rows; y++) {
    for (let x = 0; x < cols; x++) {
      if (lit(x, y)) letters.set(x, y, text[x >> 3], ink[y], face[y]);
      else if (lit(x - 1, y - 1)) shadow.set(x, y, '▒', '#1f3d63', '#0f1d30');
    }
  }
  return {
    cols,
    rows,
    font: FONT,
    layers: [{ name: 'Shadow' }, { name: 'Letters' }],
    frames: [{ ms: 100, cels: [shadow, letters] }],
  };
}

// --- Glyph sheet ---------------------------------------------------------------------------

/** One glyph per feature of the page: Draw, Live glyphs, Frames, Layers, Free color, Your own
 * fonts, Lossless GIF, Readable files. Rendered at scale 8: one 64 px square each. */
function glyphSheet() {
  const glyphs = 'D#FL%TG{';
  const cv = new Canvas(glyphs.length, 1);
  [...glyphs].forEach((ch, x) => cv.set(x, 0, ch, '#58a6ff'));
  return { cols: cv.cols, rows: 1, font: FONT, layers: [{ name: 'Glyphs' }], frames: [{ ms: 100, cels: [cv] }] };
}

// --- Walls: one dungeon, two fonts ---------------------------------------------------------

/** `#` redrawn as bricks: mortar lines in the glyph color, the bricks in the cell background.
 * It tiles: the joints of one row of bricks sit half a brick away from the next. */
const BRICK = ['########', '...#....', '...#....', '...#....', '########', '.......#', '.......#', '.......#'];

/** A dungeon seen from above, its walls drawn with `#`, lit by the torch of the hero. */
function dungeon() {
  const cols = 36;
  const rows = 20;
  const map = Array.from({ length: rows }, () => Array(cols).fill(' '));
  const at = (x, y) => (x >= 0 && y >= 0 && x < cols && y < rows ? map[y][x] : null);
  const put = (x, y, c) => {
    if (at(x, y) !== null) map[y][x] = c;
  };
  const rooms = [
    [1, 1, 12, 8],
    [16, 1, 9, 6],
    [27, 2, 8, 9],
    [1, 12, 10, 7],
    [14, 10, 10, 9],
    [27, 13, 8, 6],
  ];
  for (const [x0, y0, w, h] of rooms) {
    for (let y = y0; y < y0 + h; y++) {
      for (let x = x0; x < x0 + w; x++) {
        put(x, y, x === x0 || y === y0 || x === x0 + w - 1 || y === y0 + h - 1 ? '#' : '.');
      }
    }
  }
  // Corridors: a floor one cell wide; a door where they cross a wall, walls along them.
  const corridors = [
    [[12, 4], [16, 4]],
    [[24, 4], [27, 4]],
    [[5, 8], [5, 12]],
    [[10, 15], [14, 15]],
    [[23, 15], [27, 15]],
    [[30, 10], [30, 13]],
    [[19, 6], [19, 10]],
  ];
  const corridorCells = [];
  for (const [[ax, ay], [bx, by]] of corridors) {
    for (let x = Math.min(ax, bx); x <= Math.max(ax, bx); x++) {
      for (let y = Math.min(ay, by); y <= Math.max(ay, by); y++) {
        if (at(x, y) === '#') put(x, y, '+');
        else if (at(x, y) === ' ') {
          put(x, y, ',');
          corridorCells.push([x, y]);
        }
      }
    }
  }
  for (const [x, y] of corridorCells) {
    for (let dy = -1; dy <= 1; dy++) for (let dx = -1; dx <= 1; dx++) if (at(x + dx, y + dy) === ' ') put(x + dx, y + dy, '#');
  }
  // A pool, and who lives here.
  for (let y = 13; y <= 15; y++) for (let x = 19; x <= 21; x++) if (!(y === 15 && x === 21)) put(x, y, '~');
  const things = [
    [6, 4, '@'], [3, 2, '$'], [10, 6, '!'], [20, 3, 'g'], [22, 2, '$'], [31, 6, 'D'], [29, 4, '$'], [33, 8, '$'],
    [4, 15, 'r'], [8, 16, '%'], [16, 12, 'g'], [17, 16, '$'], [32, 16, '>'], [29, 15, '!'],
  ];
  for (const [x, y, c] of things) put(x, y, c);

  const hero = [6, 4];
  const light = (x, y) => clamp(1.15 - Math.hypot(x - hero[0], (y - hero[1]) * 1.2) / 8, 0, 1);
  const cv = new Canvas(cols, rows, '#120e17');
  const wallBg = ['#3e3546', '#4b3f52', '#694f62', '#8c5f55', '#a8704f'];
  const wallFg = ['#8a7d95', '#9a8ca3', '#b5a0a8', '#dbb99a', '#f5d6a8'];
  const floorBg = ['#211a28', '#2a2131', '#3b2c34', '#55402f', '#73532f'];
  const floorFg = ['#4a4250', '#5a4f60', '#7a6466', '#a9825f', '#e0b070'];
  const colors = {
    '@': '#ffffff', $: '#f9c22b', '!': '#ed8099', g: '#91db69', D: '#e83b3b', r: '#ab947a',
    '%': '#cd683d', '>': '#8fd3ff', '+': '#fbb954',
  };
  for (let y = 0; y < rows; y++) {
    for (let x = 0; x < cols; x++) {
      const c = map[y][x];
      const t = light(x, y);
      const lv = Math.min(4, Math.floor(t * 5));
      if (c === ' ') continue;
      if (c === '#') cv.set(x, y, '#', wallFg[lv], wallBg[lv]);
      else if (c === '~') cv.set(x, y, '~', '#4d9be6', (x + y) % 2 ? '#323353' : '#283048');
      else if (c === '+') cv.set(x, y, '+', '#fbb954', '#4c3e24');
      else if (c === '.' || c === ',') cv.set(x, y, c === ',' ? '.' : '.', floorFg[lv], c === ',' ? '#17121d' : floorBg[lv]);
      else cv.set(x, y, c, colors[c], lv > 0 ? floorBg[lv] : floorBg[0]);
    }
  }
  return { cols, rows, layers: [{ name: 'Dungeon' }], frames: [{ ms: 100, cels: [cv] }] };
}

function wallsBefore() {
  return { ...dungeon(), font: FONT };
}

function wallsAfter() {
  return { ...dungeon(), font: withGlyph(FONT, 35, BRICK) };
}

// --- Campfire: the drawing of the mockup, brought to life ----------------------------------

/** The campfire of docs/maquettes/site (the drawing the film opens), in eight frames: the fire
 * flickers and throws embers, the water ripples, the sun's halo turns, a few stars twinkle. */
function campfire() {
  const base = readProject(fs.readFileSync(path.join(ROOT, 'docs/maquettes/site/campfire.asciitect'), 'utf8'));
  const still = base.frames[0].cels[0];
  const { cols: w, rows: h } = base;
  const FRAMES = 8;
  // Where the generator of the mockup (docs/maquettes/site/kit.js, `camp`) put things.
  const hz = Math.round(h * 0.62);
  const mx = Math.round(w * 0.72);
  const my = Math.round(hz * 0.36);
  const R = Math.max(3.2, h * 0.11);
  const top = (x) => h - 3 + Math.round(1.1 * Math.sin(x * 0.35 + 1)) + (x > w * 0.34 ? Math.round(((x - w * 0.34) / (w * 0.1)) * 3) : 0);
  const fx = Math.round(w * 0.15);
  const fy = top(fx) - 1;
  const water = new Set(['#0b8a8f', '#0b5e65', '#323353']);
  const sea = (y) => {
    const d = (y - hz) / (h - hz);
    return d < 0.34 ? '#0b8a8f' : d < 0.67 ? '#0b5e65' : '#323353';
  };
  const r = rng(7);
  const ripples = [];
  for (let y = hz; y < h; y++) {
    for (let x = 0; x < w; x++) {
      const k = still.get(x, y);
      if (water.has(k.bg) && r() < 0.17) ripples.push({ x, y, p: Math.floor(r() * FRAMES), long: r() < 0.5 });
    }
  }
  const stars = [];
  for (let y = 0; y < hz; y++) {
    for (let x = 0; x < w; x++) {
      const k = still.get(x, y);
      if ('.+*'.includes(String.fromCodePoint(k.g ?? 32)) && Math.hypot(x - mx, y - my) > R + 2 && r() < 0.4) {
        stars.push({ x, y, g: k.g, fg: k.fg, p: Math.floor(r() * FRAMES) });
      }
    }
  }
  const embers = [0, 3, 5].map((p, i) => ({ p, drift: [0, 1, -1][i] }));
  const frames = [];
  for (let f = 0; f < FRAMES; f++) {
    const cv = still.clone();
    // Water: clear the ripples of the still drawing, then draw each ripple at its phase.
    for (let y = hz; y < h; y++) {
      for (let x = 0; x < w; x++) {
        const k = cv.get(x, y);
        if (water.has(k.bg)) Object.assign(k, { g: null, fg: null });
      }
    }
    for (const rp of ripples) {
      const t = (f + rp.p) % FRAMES;
      const fg = sea(rp.y) === '#0b8a8f' ? '#30e1b9' : '#0eaf9b';
      const glyph = [null, '-', '~', '~', '-', null, null, null][t];
      if (!glyph || !water.has(cv.get(rp.x + (t >= 3 ? 1 : 0), rp.y)?.bg)) continue;
      cv.set(rp.x + (t >= 3 ? 1 : 0), rp.y, rp.long || glyph === '-' ? glyph : '-', fg);
    }
    // The sun's path on the water, shimmering.
    for (let y = hz; y < h; y++) {
      const odd = (y - hz + (f >> 1)) & 1;
      const wd = 1 + odd;
      for (let dx = -2; dx <= 2; dx++) {
        const k = cv.get(mx + dx, y);
        const keep = still.get(mx + dx, y);
        if (k.fg === '#fbff86' || keep.bg === '#e6904e') Object.assign(k, { g: null, fg: null });
      }
      for (let dx = -wd; dx <= wd; dx++) cv.set(mx + dx, y, '~', '#fbff86', odd ? sea(y) : '#e6904e');
      for (let dx = -2; dx <= 2; dx++) if (Math.abs(dx) > wd) cv.get(mx + dx, y).bg = sea(y);
    }
    // The halo of the sun turns.
    for (let dy = -6; dy <= 6; dy++) {
      for (let dx = -6; dx <= 6; dx++) {
        const d = Math.hypot(dx, dy);
        if (d <= R || d > R + 1.1) continue;
        const k = Math.floor(((Math.atan2(dy, dx) + Math.PI) / TAU) * 16);
        const c = cv.get(mx + dx, my + dy);
        if ((k + f) % 4 === 0) Object.assign(c, { g: null, fg: null });
        else cv.set(mx + dx, my + dy, '.', '#fbff86');
      }
    }
    // Stars: a short glint each, at their own time.
    for (const s of stars) {
      const t = (f + s.p) % FRAMES;
      if (t === 0) cv.set(s.x, s.y, '*', '#ffffff');
      else if (t === 1) cv.set(s.x, s.y, '+', '#ffffff');
      else cv.set(s.x, s.y, s.g, s.fg);
    }
    // The fire.
    const flame = [
      ['^', '(', ')', '*'],
      ['A', '{', ')', '^'],
      ['^', '(', '}', '*'],
      ['^', '{', '}', "'"],
      ['A', '(', ')', '*'],
      ['^', '(', '}', '^'],
      ['A', '{', ')', '*'],
      ['^', '(', ')', "'"],
    ][f];
    const hot = f % 2 ? '#fbff86' : '#f9c22b';
    cv.set(fx, fy, flame[0], hot, f % 3 ? '#fb6b1d' : '#ea4f36');
    cv.set(fx - 1, fy, flame[1], '#f79617', '#ae2334');
    cv.set(fx + 1, fy, flame[2], '#f79617', '#ae2334');
    const lean = [0, 0, -1, 0, 1, 0, 0, 0][f];
    Object.assign(cv.get(fx, fy - 1), { g: null, fg: null, bg: sea(fy - 1) });
    cv.set(fx + lean, fy - 1, flame[3], '#fbff86', '#f57d4a');
    for (const e of embers) {
      const t = (f + e.p) % FRAMES;
      const ey = fy - 2 - Math.floor(t / 2);
      const ex = fx + (t >= 4 ? e.drift : 0);
      if (t < 6) cv.set(ex, ey, t < 2 ? "'" : '.', ['#fbff86', '#fbb954', '#fbb954', '#f79617', '#cd683d', '#9e4539'][t]);
    }
    frames.push({ ms: 120, cels: [cv] });
  }
  return { cols: w, rows: h, palette: base.palette, font: base.font, layers: base.layers, frames };
}

// --- Crypt ---------------------------------------------------------------------------------

/** A vault seen from the side: stone blocks, three alcoves, a tomb between two torches, a
 * ghost drifting in front of it, a drop falling from the ceiling. Eight frames; the light of
 * the flames flickers. */
function crypt() {
  const W = 64;
  const H = 36;
  const FRAMES = 8;
  const floorY = 29;
  // Light, from dark to warm: walls, floor.
  const wallRamp = ['#130f19', '#1b1522', '#241c2c', '#302438', '#3e2d45', '#52384e', '#6b4655', '#8a5a5a', '#ab725c'];
  const floorRamp = ['#100d15', '#17121d', '#1f1826', '#291f30', '#36283a', '#47313f', '#5e3e45', '#7a5049', '#97634d'];
  const torches = [
    [19.5, 12],
    [44.5, 12],
  ];
  const candles = [
    [25, 20],
    [38, 20],
  ];
  const flicker = [0, 0.6, -0.4, 0.9, 0.2, -0.6, 0.5, -0.2];
  const alcoves = [
    [3, 16, 9],
    [23, 41, 6],
    [48, 61, 9],
  ];
  const inAlcove = (x, y) =>
    alcoves.some(([a, b, top]) => {
      const cx = (a + b) / 2;
      const rx = (b - a) / 2;
      const archY = top + rx * 0.55;
      if (x < a || x > b || y >= floorY) return false;
      if (y >= archY) return true;
      const dy = (archY - y) / (rx * 0.55);
      return ((x - cx) / rx) ** 2 + dy * dy <= 1;
    });
  const frames = [];
  for (let f = 0; f < FRAMES; f++) {
    const glow = (x, y) => {
      let l = 0;
      for (const [tx, ty] of torches) l += clamp(1 - Math.hypot(x - tx, (y - ty) * 1.4) / (17 + flicker[f] * 1.5), 0, 1);
      for (const [cx, cy] of candles) l += 0.6 * clamp(1 - Math.hypot(x - cx, (y - cy) * 1.4) / (9 + flicker[(f + 3) % FRAMES]), 0, 1);
      return clamp(l, 0, 1);
    };
    const level = (x, y) => clamp(Math.floor(1 + glow(x, y) * 9), 0, 8);
    // The back wall: blocks of stone, mortar drawn with thin box lines.
    const wall = new Canvas(W, H);
    for (let y = 0; y < H; y++) {
      for (let x = 0; x < W; x++) {
        const lv = level(x, y);
        if (y >= floorY) {
          // Flagstones in perspective: the seams fan out from the middle.
          const row = y - floorY;
          const bg = floorRamp[Math.min(8, lv + 1)];
          const spread = 1 + row * 0.5;
          const seam = Math.abs(((x - 31.5) / spread) % 4) < 0.5 / spread + 0.25;
          if (row === 0) wall.set(x, y, '▀', wallRamp[Math.max(0, lv - 1)], bg);
          else if (row % 2 === 0) wall.set(x, y, '▔', floorRamp[Math.max(0, lv - 2)], bg);
          else if (seam) wall.set(x, y, '▏', floorRamp[Math.max(0, lv - 2)], bg);
          else wall.set(x, y, ' ', null, bg);
          continue;
        }
        if (inAlcove(x, y)) {
          wall.set(x, y, ' ', null, wallRamp[Math.max(0, lv - 3)]);
          continue;
        }
        const course = Math.floor(y / 3);
        const joint = (x + (course % 2) * 4) % 8 === 0;
        const bg = wallRamp[lv];
        const mortar = wallRamp[Math.max(0, lv - 2)];
        if (y % 3 === 2) wall.set(x, y, '▁', mortar, bg);
        else if (joint) wall.set(x, y, '▏', mortar, bg);
        else wall.set(x, y, ' ', null, bg);
      }
    }
    // Arches over the alcoves.
    for (let y = 0; y < floorY; y++) {
      for (let x = 0; x < W; x++) {
        if (inAlcove(x, y)) continue;
        const near = [
          [0, 1],
          [1, 0],
          [-1, 0],
        ].some(([dx, dy]) => inAlcove(x + dx, y + dy));
        if (near) wall.set(x, y, ' ', null, wallRamp[Math.min(8, level(x, y) + 2)]);
      }
    }
    // Props: bones in the side alcoves, the tomb, torches, candles, cobwebs.
    const props = new Canvas(W, H);
    const bone = '#c7b9a6';
    for (const [a, b] of [alcoves[0], alcoves[2]]) {
      for (const sy of [20, 24]) {
        for (let x = a + 1; x < b; x++) props.set(x, sy + 1, '▀', wallRamp[Math.min(8, level(x, sy) + 2)]);
        for (let x = a + 2; x < b - 1; x += 2) props.set(x, sy, (x + sy) % 3 ? 'Ö' : 'ö', bone);
      }
      for (let x = a + 1; x < b; x++) props.set(x, floorY - 1, (x * 7) % 5 ? '=' : 'x', '#8a7d70');
    }
    const lit = (x, y, d = 0) => floorRamp[clamp(level(x, y) + d, 0, 8)];
    // The tomb.
    for (let x = 24; x <= 39; x++) {
      props.set(x, 21, '▄', '#8b8295');
      props.set(x, 22, x === 24 || x === 39 ? '█' : '═', '#6b6275', '#a59cad');
      for (let y = 23; y < floorY; y++) {
        const edge = x === 24 || x === 39;
        props.set(x, y, edge ? '║' : ' ', '#3e3546', y === floorY - 1 ? '#3e3546' : '#5d5368');
      }
    }
    for (let x = 27; x <= 36; x++) {
      props.set(x, 24, x === 27 ? '╔' : x === 36 ? '╗' : '═', '#7f758c');
      props.set(x, 26, x === 27 ? '╚' : x === 36 ? '╝' : '═', '#7f758c');
    }
    props.set(27, 25, '║', '#7f758c');
    props.set(36, 25, '║', '#7f758c');
    [...'R.I.P'].forEach((ch, i) => props.set(30 + i, 25, ch, '#b8aec4'));
    // Candles on the lid, torches on the walls.
    const flame = ['*', '^', '*', "'", '*', '^', '"', '^'];
    for (const [i, [cx, cy]] of candles.entries()) {
      props.set(cx, cy + 1, '▐', '#e6d5b8');
      const t = (f + i * 3) % FRAMES;
      props.set(cx, cy, flame[t], t % 2 ? '#fbff86' : '#f9c22b');
    }
    for (const [i, [tx, ty]] of torches.entries()) {
      const x = Math.floor(tx);
      props.set(x, ty + 2, '▀', '#5a4636');
      props.set(x, ty + 1, '█', '#4c3e24');
      const t = (f + i * 5) % FRAMES;
      props.set(x, ty, ['A', '^', 'A', '*', 'A', '^', '*', 'A'][t], '#fbff86', t % 3 ? '#f57d4a' : '#fb6b1d');
      props.set(x + [0, 0, -1, 0, 1, 0, 0, 1][t], ty - 1, ["'", '^', '.', "'", '.', '^', "'", '.'][t], t % 2 ? '#f9c22b' : '#fbb954');
    }
    for (const [x0, dir] of [
      [0, 1],
      [W - 1, -1],
    ]) {
      for (let i = 0; i < 5; i++) {
        props.set(x0 + dir * i, i, dir > 0 ? '╲' : '╱', '#5a5266');
        props.set(x0 + dir * i, 0, i < 4 ? '─' : null, '#5a5266');
        if (i > 0 && i < 4) props.set(x0, i, '│', '#5a5266');
      }
      props.set(x0 + dir * 2, 1, '╳', '#6a6276');
    }
    // A drop falls from a crack in the ceiling and splashes on the floor.
    const dropX = 45;
    const dropY = [2, 3, 6, 11, 17, 24, null, null][f];
    props.set(dropX, 1, 'v', '#2c2533');
    if (dropY !== null) props.set(dropX, dropY, f === 0 ? '.' : '│', '#8fd3ff');
    if (f === 6) props.set(dropX, floorY + 1, '¸', '#8fd3ff');
    if (f === 6) props.set(dropX - 1, floorY, '.', '#8fd3ff');
    if (f === 6) props.set(dropX + 1, floorY, '.', '#8fd3ff');
    if (f === 7) props.set(dropX, floorY + 1, '~', '#4d65b4');
    // The ghost drifts on a loop in front of the tomb, the hem of its sheet waving.
    const ghost = new Canvas(W, H);
    const gx = 31.5 + 4 * Math.sin((TAU * f) / FRAMES);
    const gy = 7.5 + 1.2 * Math.sin((2 * TAU * f) / FRAMES);
    raster(ghost, (sx, sy) => {
      const x = (sx + 0.5) / 2;
      const y = (sy + 0.5) / 2;
      const dx = x - gx;
      const dy = y - gy;
      const head = Math.hypot(dx, dy) < 3.4;
      const hem = 8.2 + 0.7 * Math.sin(dx * 1.7 - (TAU * f) / FRAMES * 2);
      const sheet = dy >= 0 && dy < hem && Math.abs(dx) < 3.4 + dy * 0.18;
      if (!head && !sheet) return null;
      if (Math.hypot(dx + 1.3, dy + 0.4) < 0.62 || Math.hypot(dx - 1.3, dy + 0.4) < 0.62) return f === 5 ? '#8fc2bd' : '#1b2430';
      if (Math.hypot(dx, (dy - 1.5) * 0.8) < 0.55) return '#1b2430';
      if (dx > 1.6 + dy * 0.1 || dy > hem - 1.1) return '#9fcfc9';
      if (dx < -2.2 && dy < 2) return '#ffffff';
      return '#dff6f2';
    });
    frames.push({ ms: 120, cels: [wall, props, ghost] });
  }
  return { cols: W, rows: H, font: FONT, layers: [{ name: 'Vault' }, { name: 'Props' }, { name: 'Ghost' }], frames };
}

// --- Rooftops ------------------------------------------------------------------------------

/** Rooftops on a rainy night: lit windows, a neon sign that fails now and then, smoke from a
 * chimney, a beacon on the antenna, rain in two depths. Twelve frames: in one loop the near
 * rain falls the height of the picture twice, the far rain once. */
function rooftops() {
  const W = 64;
  const H = 36;
  const FRAMES = 12;
  const r = rng(23);
  // Sky: a gradient in bands with dithered seams, clouds on top.
  const sky = new Canvas(W, H);
  const skyRamp = ['#100d1f', '#151129', '#1c1534', '#251a40', '#30204b', '#3e2553', '#4f2b5b', '#62305f'];
  for (let y = 0; y < H; y++) {
    const t = (y / 26) * (skyRamp.length - 1);
    const bi = clamp(Math.floor(t), 0, skyRamp.length - 1);
    const fr = t - bi;
    const next = skyRamp[Math.min(bi + 1, skyRamp.length - 1)];
    for (let x = 0; x < W; x++) {
      sky.set(x, y, ' ', null, skyRamp[bi]);
      if (fr > 0.66) sky.set(x, y, '▒', next);
      else if (fr > 0.33) sky.set(x, y, '░', next);
    }
  }
  // The moon, half hidden by the clouds.
  raster(sky, (sx, sy) => {
    const d = Math.hypot((sx + 0.5) / 2 - 50, (sy + 0.5) / 2 - 6);
    if (d < 3.1) return Math.hypot((sx + 0.5) / 2 - 49, (sy + 0.5) / 2 - 7) < 0.9 || Math.hypot((sx + 0.5) / 2 - 51.4, (sy + 0.5) / 2 - 5) < 0.6 ? '#b9b1da' : '#dcd6f2';
    if (d < 4.2) return '#4a4174';
    if (d < 5.4) return '#3a2f5e';
    return null;
  }, 40, 0, 60, 12);
  const cloud = (sx, sy) => {
    const x = sx / 2;
    const y = sy / 2;
    const edge = 3.2 + 1.6 * Math.sin(x * 0.21 + 1.3) + 1.1 * Math.sin(x * 0.53 + 0.4) + 0.6 * Math.sin(x * 1.1);
    if (y > edge) return null;
    return y > edge - 1 ? '#2c2445' : y > edge - 2.5 ? '#231c38' : '#1a152b';
  };
  raster(sky, cloud, 0, 0, W, 8);
  // Far city: silhouettes with small windows.
  const far = new Canvas(W, H);
  const windows = [];
  for (let x = 0; x < W; ) {
    const bw = 3 + Math.floor(r() * 4);
    const top = 13 + Math.floor(r() * 9);
    for (let i = 0; i < bw && x + i < W; i++) {
      for (let y = top; y < H; y++) far.set(x + i, y, ' ', null, '#231a36');
      if (i > 0 && i < bw - 1) {
        for (let y = top + 1; y < H; y += 2) if (r() < 0.32) windows.push({ cv: far, x: x + i, y, g: '·', on: '#c9a14a', off: null, p: r() });
      }
    }
    if (r() < 0.35) far.set(x + Math.floor(bw / 2), top - 1, '╷', '#3d3155');
    x += bw;
  }
  // Near buildings: left a hotel with its sign, right an office with an antenna.
  const city = new Canvas(W, H);
  const shop = (x, y) => x >= 44 && x <= 49 && y >= 24 && y <= 28;
  const block = (x0, x1, top, color) => {
    for (let x = x0; x <= x1; x++) for (let y = top; y < H; y++) city.set(x, y, ' ', null, color);
    for (let x = x0; x <= x1; x++) city.set(x, top, '▀', '#3a2d52', color);
  };
  block(0, 12, 15, '#18122a');
  block(13, 20, 20, '#1d1630');
  block(44, 52, 18, '#1d1630');
  block(53, 63, 12, '#18122a');
  const office = (x0, x1, top) => {
    for (let y = top + 2; y < H; y += 2) {
      for (let x = x0 + 1; x < x1; x += 2) if (!shop(x, y)) windows.push({ cv: city, x, y, g: '▌', on: r() < 0.5 ? '#f9c22b' : '#fbb954', off: '#2a2140', p: r() });
    }
  };
  office(0, 12, 15);
  office(13, 20, 20);
  office(44, 52, 18);
  office(53, 63, 12);
  // A wide lit window on the office floor, behind the cat of the roof.
  for (let x = 44; x <= 49; x++) {
    city.set(x, 24, '▄', '#f9c22b');
    for (let y = 25; y <= 28; y++) city.set(x, y, ' ', null, '#fbb954');
  }
  // Antenna and its beacon.
  for (let y = 4; y < 12; y++) city.set(58, y, '│', '#6b6385');
  city.set(58, 7, '┼', '#6b6385');
  city.set(58, 9, '┼', '#6b6385');
  // Foreground roof: ledge, chimney, water tank.
  const roof = new Canvas(W, H);
  for (let x = 0; x < W; x++) {
    roof.set(x, 29, '▄', '#4b3f5a');
    roof.set(x, 30, '▀', '#5d4f6b', '#2a2238');
    for (let y = 31; y < H; y++) roof.set(x, y, (x * 3 + y) % 11 ? ' ' : '·', '#3a3050', '#211a2d');
  }
  // Water tank on legs.
  for (let x = 24; x <= 32; x++) {
    roof.set(x, 18, '▄', '#4a3027');
    for (let y = 19; y <= 24; y++) roof.set(x, y, (x - 24) % 2 ? '│' : ' ', '#3a2620', '#6b4434');
    roof.set(x, 25, '▀', '#3a2620');
  }
  for (const x of [24, 32]) roof.set(x, 18, x === 24 ? '▗' : '▖', '#4a3027');
  for (let x = 25; x <= 31; x++) roof.set(x, 17, x === 28 ? '^' : x === 25 || x === 31 ? null : '▄', '#4a3027');
  for (let y = 26; y <= 28; y++) {
    roof.set(25, y, '╱', '#4a3a40');
    roof.set(31, y, '╲', '#4a3a40');
    roof.set(28, y, '│', '#4a3a40');
  }
  for (let x = 25; x <= 31; x++) roof.set(x, 27, '─', '#4a3a40');
  roof.set(25, 27, '╳', '#4a3a40');
  roof.set(31, 27, '╳', '#4a3a40');
  // Chimney.
  for (let y = 23; y <= 28; y++) {
    for (let x = 38; x <= 40; x++) roof.set(x, y, y % 2 ? '▁' : '▏', '#4c2a26', '#7a3a2e');
  }
  for (let x = 37; x <= 41; x++) roof.set(x, 22, '▄', '#5a3a34');
  // A cat on the ledge, looking at the city.
  const CAT = ['.#..#....', '.####....', '.####....', '..##.....', '.####....', '######...', '######.#.', '#######..'];
  raster(roof, (sx, sy) => (CAT[sy - 50]?.[sx - 90] === '#' ? '#0b0812' : null), 44, 25, 50, 29);

  const neon = 'HOTEL';
  const frames = [];
  const farDrops = Array.from({ length: 70 }, () => ({ x: Math.floor(r() * W), y: Math.floor(r() * H) }));
  const nearDrops = Array.from({ length: 34 }, () => ({ x: Math.floor(r() * W), y: Math.floor(r() * H) }));
  for (let f = 0; f < FRAMES; f++) {
    const cityF = city.clone();
    const farF = far.clone();
    const roofF = roof.clone();
    // Windows: most stay as they are, a few go on and off.
    for (const w of windows) {
      const cv = w.cv === far ? farF : cityF;
      let on = w.p < 0.55;
      if (w.p > 0.93) on = (f + Math.floor(w.p * 100)) % FRAMES < 6;
      if (on) cv.set(w.x, w.y, w.g, w.on);
      else if (w.off) cv.set(w.x, w.y, w.g, w.off);
    }
    // The sign: H O T E L down the side of the hotel; the T fails twice per loop.
    const broken = f === 4 || f === 5 || f === 9;
    for (let i = 0; i < neon.length; i++) {
      const y = 18 + i * 2;
      const dead = neon[i] === 'T' && broken;
      cityF.set(11, y, neon[i], dead ? '#3e2040' : '#ff6b97', dead ? '#18122a' : '#4a1d3c');
      cityF.set(11, y + 1, ' ', null, dead || i === neon.length - 1 ? '#18122a' : '#2e1630');
    }
    for (let y = 17; y <= 27; y++) {
      cityF.set(10, y, '▐', '#3a2d52');
      cityF.set(12, y, '▌', '#3a2d52');
    }
    // The beacon blinks once per loop.
    const beacon = f < 2;
    cityF.set(58, 3, 'o', beacon ? '#ff5a5a' : '#5a2a34', beacon ? '#4a1a28' : null);
    // Smoke: three puffs rising and leaning with the wind.
    const puffs = [0, 4, 8].map((p) => {
      const t = (f + p) % FRAMES;
      return { x: 39.5 + t * 0.6, y: 21.5 - t * 1.0, r: 0.7 + t * 0.12, c: ['#8a8099', '#7a7090', '#685f83', '#564e74'][Math.floor(t / 3)] };
    });
    raster(roofF, (sx, sy) => {
      const hit = puffs.find((p) => Math.hypot((sx + 0.5) / 2 - p.x, (sy + 0.5) / 2 - p.y) < p.r);
      return hit ? hit.c : null;
    }, 36, 6, 50, 23);
    // Rain.
    const rain = new Canvas(W, H);
    for (const d of farDrops) {
      const y = (d.y + 3 * f) % H;
      rain.set(d.x, y, '╷', '#4a4775');
    }
    for (const d of nearDrops) {
      const y = (d.y + 6 * f) % H;
      rain.set(d.x, y, '│', '#8d92c8');
      rain.set(d.x, (y + H - 1) % H, '╷', '#5d5a8f');
    }
    const splash = rng(100 + f);
    for (let i = 0; i < 6; i++) rain.set(Math.floor(splash() * W), 29, splash() < 0.5 ? '.' : '¸', '#8d92c8');
    frames.push({ ms: 100, cels: [sky, farF, cityF, roofF, rain] });
  }
  return {
    cols: W,
    rows: H,
    font: FONT,
    layers: [{ name: 'Sky' }, { name: 'Far city' }, { name: 'City' }, { name: 'Roof' }, { name: 'Rain' }],
    frames,
  };
}

// --- Layers: a slime that bounces --------------------------------------------------------

/** A slime in four frames (squash, rest, stretch, in the air), on three layers: the floor and
 * its shadow, the body, the face. */
function layers() {
  const W = 24;
  const H = 14;
  const panel = '#161b22';
  const poses = [
    { hw: 7.6, hh: 4.6, lift: 0 },
    { hw: 6.2, hh: 6, lift: 0 },
    { hw: 5, hh: 7.4, lift: 1 },
    { hw: 5.8, hh: 6.4, lift: 3 },
  ];
  const frames = poses.map(({ hw, hh, lift }) => {
    const floor = new Canvas(W, H, panel);
    for (let x = 0; x < W; x++) floor.set(x, 12, '▀', '#30363d', '#0d1117');
    for (let x = 0; x < W; x++) floor.set(x, 13, (x * 5) % 7 ? ' ' : '·', '#30363d', '#0d1117');
    const sw = lift ? hw * (1 - lift * 0.12) : hw * 0.9;
    raster(floor, (sx, sy) => (Math.abs(sx / 2 - 12) < sw && sy === 23 ? '#0d1117' : null), 0, 11, W, 12);
    const body = new Canvas(W, H);
    const cx = 12;
    const base = 11.5 - lift;
    const inside = (x, y) => {
      const dx = (x - cx) / hw;
      const dy = (base - y) / hh;
      return dy >= 0 && dy <= 1 && dx * dx + dy * dy <= 1;
    };
    raster(body, (sx, sy) => {
      const x = (sx + 0.5) / 2;
      const y = (sy + 0.5) / 2;
      if (!inside(x, y)) return null;
      const dx = (x - cx) / hw;
      const dy = (base - y) / hh;
      if (!inside(x, y - 0.6) || !inside(x - 0.6, y) || !inside(x + 0.6, y)) return '#165a4c';
      if (((dx + 0.56) / 0.2) ** 2 + ((dy - 0.7) / 0.15) ** 2 <= 1) return '#cddf6c';
      if (dy < 0.22) return '#239063';
      return '#1ebc73';
    });
    // The face, at twice the cell resolution: two eyes with a glint, a mouth open in the air.
    const face = new Canvas(W, H);
    const ey = base - hh * 0.55;
    const ex = Math.max(1.5, hw * 0.36);
    // Sub-cells, mirrored around the middle of the canvas (sub-cell 23.5).
    const L = Math.round(2 * (cx - ex)) - 1;
    const T = Math.round(2 * ey) - 1;
    raster(face, (sx, sy) => {
      const m = Math.min(sx, 47 - sx);
      if ((m === L || m === L + 1) && sy >= T && sy <= T + 2) return sx === m && m === L && sy === T ? '#ffffff' : sx !== m && m === L + 1 && sy === T ? '#ffffff' : '#0d1117';
      if ((sx === 23 || sx === 24) && (sy === T + 4 || (lift > 0 && sy === T + 5))) return '#0d1117';
      return null;
    });
    return { ms: 120, cels: [floor, body, face] };
  });
  return { cols: W, rows: H, font: FONT, layers: [{ name: 'Floor' }, { name: 'Slime' }, { name: 'Face' }], frames };
}

// --- Main ----------------------------------------------------------------------------------

const PROJECTS = {
  title,
  'glyph-sheet': glyphSheet,
  'walls-before': wallsBefore,
  'walls-after': wallsAfter,
  campfire,
  crypt,
  rooftops,
  layers,
  'koi-timelapse': () => koiTimelapse(FONT),
};

const args = process.argv.slice(2);
const force = args.includes('--force');
const names = args.filter((a) => a !== '--force');
for (const name of names) if (!PROJECTS[name]) throw new Error(`unknown project ${name}; known: ${Object.keys(PROJECTS).join(', ')}`);
for (const name of names.length ? names : Object.keys(PROJECTS)) {
  const file = path.join(HERE, `${name}.asciitect`);
  if (fs.existsSync(file) && !force) {
    console.log(`kept    ${name}.asciitect (exists; --force to regenerate)`);
    continue;
  }
  const text = writeProject(PROJECTS[name]());
  fs.writeFileSync(file, text);
  console.log(`wrote   ${name}.asciitect (${text.length} bytes)`);
}
