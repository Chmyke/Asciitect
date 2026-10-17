// Reads and writes the text formats of Asciitect (`.asciifont`, `.asciitect` version 1) for the
// showcase artwork. The grammar is the one of crates/asciitect_io (project.rs, fontblock.rs);
// asciitect-cli `check` stays the judge of what is valid.

/** A grid of cells. A cell is `{ g, fg, bg }`: glyph id or null, colors as `#rrggbb` or null. */
export class Canvas {
  constructor(cols, rows, bg = null) {
    this.cols = cols;
    this.rows = rows;
    this.cells = Array.from({ length: cols * rows }, () => ({ g: null, fg: null, bg }));
  }

  inside(x, y) {
    return x >= 0 && y >= 0 && x < this.cols && y < this.rows;
  }

  get(x, y) {
    x = Math.round(x);
    y = Math.round(y);
    return this.inside(x, y) ? this.cells[y * this.cols + x] : null;
  }

  /**
   * Sets a cell. `ch` is a character, a glyph id, ' ' to clear the glyph, or null to keep it;
   * `fg` and `bg` are kept when null or undefined.
   */
  set(x, y, ch, fg, bg) {
    const k = this.get(x, y);
    if (!k) return;
    if (ch != null) {
      const g = typeof ch === 'number' ? ch : ch.codePointAt(0);
      k.g = g === 32 ? null : g;
      if (k.g === null) k.fg = null;
    }
    if (fg) k.fg = fg;
    if (k.g !== null && !k.fg) throw new Error(`glyph without a color at ${x},${y}`);
    if (bg) k.bg = bg;
  }

  /** Clears a cell entirely: no glyph, no background. */
  clear(x, y) {
    const k = this.get(x, y);
    if (k) Object.assign(k, { g: null, fg: null, bg: null });
  }

  clone() {
    const copy = new Canvas(this.cols, this.rows);
    copy.cells = this.cells.map((k) => ({ ...k }));
    return copy;
  }
}

/** Parses a font block (`font W H N` then the glyphs) starting at `lines[at]`. */
function readFont(lines, at) {
  const head = lines[at].trim().split(/\s+/);
  if (head[0] !== 'font') throw new Error(`expected a font block at line ${at + 1}`);
  const [w, h, n] = head.slice(1).map(Number);
  const glyphs = [];
  let i = at + 1;
  for (let k = 0; k < n; k++) {
    const [word, id, ch] = lines[i].trim().split(/\s+/);
    if (word !== 'glyph') throw new Error(`expected a glyph at line ${i + 1}`);
    glyphs.push({ id: Number(id), ch, rows: lines.slice(i + 1, i + 1 + h).map((r) => r.trim()) });
    i += 1 + h;
  }
  return { font: { w, h, glyphs }, next: i };
}

function splitLines(text) {
  return text.replace(/\r\n/g, '\n').split('\n');
}

/** Parses an `.asciifont` file. */
export function readFontFile(text) {
  const lines = splitLines(text);
  if (lines[0].trim() !== 'asciifont 1') throw new Error('not an asciifont 1 file');
  return readFont(lines, 1).font;
}

/** A copy of `font` with glyph `id` redrawn: `rows` are strings of `#` and `.`. */
export function withGlyph(font, id, rows) {
  if (rows.length !== font.h || rows.some((r) => r.length !== font.w || /[^#.]/.test(r))) {
    throw new Error(`glyph ${id} must be ${font.h} rows of ${font.w} characters of # or .`);
  }
  if (!font.glyphs.some((g) => g.id === id)) throw new Error(`no glyph ${id} in the font`);
  return { ...font, glyphs: font.glyphs.map((g) => (g.id === id ? { ...g, rows: [...rows] } : g)) };
}

/** The pixels of glyph `id` as rows of booleans, or null when the font lacks it. */
export function glyphBits(font, id) {
  const glyph = font.glyphs.find((g) => g.id === id);
  return glyph ? glyph.rows.map((r) => [...r].map((c) => c === '#')) : null;
}

/**
 * Parses a `.asciitect` file into `{ cols, rows, palette, font, layers, frames }`, where each
 * frame is `{ ms, cels }` with one Canvas per layer, colors as `#rrggbb`.
 */
export function readProject(text) {
  const lines = splitLines(text);
  if (lines[0].trim() !== 'asciitect 1') throw new Error('not an asciitect 1 project');
  const [cols, rows] = lines[1].trim().split(/\s+/).slice(1).map(Number);
  const paletteCount = Number(lines[2].trim().split(/\s+/)[1]);
  const palette = lines.slice(3, 3 + paletteCount).map((l) => '#' + l.trim().toLowerCase());
  let { font, next: i } = readFont(lines, 3 + paletteCount);
  const layers = [];
  const layerCount = Number(lines[i++].trim().split(/\s+/)[1]);
  for (let k = 0; k < layerCount; k++) {
    const [, visible, locked, ...name] = lines[i++].split(' ');
    layers.push({ name: name.join(' '), visible: visible === 'visible', locked: locked === 'locked' });
  }
  const frames = [];
  const frameCount = Number(lines[i++].trim().split(/\s+/)[1]);
  for (let k = 0; k < frameCount; k++) frames.push({ ms: Number(lines[i++].trim().split(/\s+/)[1]), cels: [] });
  const tagCount = Number(lines[i++].trim().split(/\s+/)[1]);
  i += tagCount;
  const color = (t) => (t === '-' ? null : palette[Number(t)]);
  for (let f = 0; f < frameCount; f++) {
    for (let l = 0; l < layerCount; l++) {
      if (lines[i++].trim() !== `cel ${l} ${f}`) throw new Error(`expected cel ${l} ${f} at line ${i}`);
      const cv = new Canvas(cols, rows);
      for (let y = 0; y < rows; y++) {
        lines[i++].trim().split(/\s+/).forEach((token, x) => {
          if (token === '.') return;
          const [g, fg, bg] = token.split(':');
          Object.assign(cv.cells[y * cols + x], { g: g === '-' ? null : Number(g), fg: color(fg), bg: color(bg) });
        });
      }
      frames[f].cels.push(cv);
    }
  }
  return { cols, rows, palette, font, layers, frames };
}

/**
 * Writes a project as `asciitect 1` text. `project`: `{ cols, rows, font, layers, frames }`,
 * layers `{ name, visible?, locked? }` from the bottom up, frames `{ ms, cels }`. The palette
 * starts with `project.palette` (if any), then every other color in order of first use.
 */
export function writeProject(project) {
  const palette = [];
  const index = new Map();
  const color = (hex) => {
    const key = hex.toLowerCase().replace('#', '');
    if (!/^[0-9a-f]{6}$/.test(key)) throw new Error(`bad color ${hex}`);
    if (!index.has(key)) {
      index.set(key, palette.length);
      palette.push(key);
    }
    return index.get(key);
  };
  (project.palette || []).forEach(color);
  const ids = new Set(project.font.glyphs.map((g) => g.id));
  let cels = '';
  project.frames.forEach((frame, f) => {
    if (frame.cels.length !== project.layers.length) throw new Error(`frame ${f}: one cel per layer`);
    frame.cels.forEach((cv, l) => {
      if (cv.cols !== project.cols || cv.rows !== project.rows) throw new Error(`cel ${l} ${f}: wrong size`);
      cels += `cel ${l} ${f}\n`;
      for (let y = 0; y < cv.rows; y++) {
        let line = ' ';
        for (let x = 0; x < cv.cols; x++) {
          const k = cv.cells[y * cv.cols + x];
          if (k.g !== null && !ids.has(k.g)) throw new Error(`glyph ${k.g} is not in the font`);
          if (k.g === null && !k.bg) {
            line += ' .';
            continue;
          }
          line += ' ' + (k.g !== null ? `${k.g}:${color(k.fg)}:` : '-:-:') + (k.bg ? color(k.bg) : '-');
        }
        cels += line + '\n';
      }
    });
  });
  const { font } = project;
  let out = `asciitect 1\ncanvas ${project.cols} ${project.rows}\npalette ${palette.length}\n`;
  out += palette.map((c) => `  ${c}\n`).join('');
  out += `font ${font.w} ${font.h} ${font.glyphs.length}\n`;
  for (const g of font.glyphs) out += `glyph ${g.id} ${g.ch}\n` + g.rows.map((r) => `  ${r}\n`).join('');
  out += `layers ${project.layers.length}\n`;
  for (const l of project.layers) {
    out += `layer ${l.visible === false ? 'hidden' : 'visible'} ${l.locked ? 'locked' : 'unlocked'} ${l.name}\n`;
  }
  out += `frames ${project.frames.length}\n` + project.frames.map((f) => `frame ${f.ms}\n`).join('');
  return out + 'tags 0\n' + cels;
}
