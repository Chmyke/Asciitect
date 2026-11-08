// Writes the artwork of the showcase page as real Asciitect projects, next to this script.
// Every picture on the page is rendered from these files by asciitect-cli (render-art.ps1).
// The projects are meant to be retouched in the application: an existing project is never
// overwritten, unless --force is given.
//
//   node make-art.mjs [--force] [name ...]     (no name: every project)
//
// The font is the application's own built-in font (crates/asciitect_io/assets), and for the
// campfire the font saved in docs/maquettes/site/campfire.asciitect. The only glyph redrawn
// here is `#` in walls-after: the glyph film opens walls-before, redraws `#` in the glyph
// editor and must end on walls-after (crates/asciitect_app/tests/ui/film/glyph.rs). The gallery
// (gallery-glyphs.mjs) is drawn with characters on one plain background (check-glyph-art.mjs);
// the animation (animations.mjs) has backgrounds that every glyph stands out from
// (check-glyph-art.mjs --backdrop); the campfire the films open keeps the colored cell
// backgrounds of the mockup (campfire.mjs). The famous paintings of the gallery (classics.mjs)
// keep colored grounds, each cell painted with a glyph (classics.test.mjs).
// koi-timelapse is not a picture of the page but the script of the creation timelapse: one frame
// per pass of paint, filmed by crates/asciitect_app/tests/ui/film/timelapse.rs (koi.mjs).
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { slime } from './animations.mjs';
import { campfire } from './campfire.mjs';
import { PIECES as CLASSICS, build } from './classics.mjs';
import { aquarium, lighthouse, planet } from './gallery-glyphs.mjs';
import { clamp } from './glyph-kit.mjs';
import { koiPond } from './koi-pond.mjs';
import { rainyCabin } from './rain.mjs';
import { koiTimelapse } from './koi.mjs';
import { Canvas, glyphBits, readFontFile, withGlyph, writeProject } from './project-text.mjs';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(HERE, '../../..');
const FONT = readFontFile(fs.readFileSync(path.join(ROOT, 'crates/asciitect_io/assets/default.asciifont'), 'utf8'));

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

// --- Main ----------------------------------------------------------------------------------

const PROJECTS = {
  title,
  'walls-before': wallsBefore,
  'walls-after': wallsAfter,
  campfire,
  aquarium: () => aquarium(FONT),
  lighthouse: () => lighthouse(FONT),
  planet: () => planet(FONT),
  layers: () => slime(FONT),
  'koi-timelapse': () => koiTimelapse(FONT),
  'koi-pond': () => koiPond(FONT),
  rain: () => rainyCabin(FONT),
  ...Object.fromEntries(Object.entries(CLASSICS).map(([name, piece]) => [name, () => build(piece(), FONT)])),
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
