// Proves the claim of the "Live glyphs" pictures: walls-after is walls-before with one glyph
// redrawn, and nothing else.
//
//   node check-walls.mjs <before.asciitect> <after.asciitect> <before.png> <after.png>
//
// 1. The two project files are the same text, except the rows of glyph 35 (`#`), which differ.
// 2. The two renders have the same size, differ somewhere, and differ only inside cells whose
//    visible glyph is `#`.
// Exit code 0 when both hold, 1 otherwise, with the reason.
import fs from 'node:fs';
import zlib from 'node:zlib';
import { readProject } from './project-text.mjs';

const HASH = 35;

/** Decodes an 8-bit RGBA, non-interlaced PNG (what asciitect-cli writes). */
function decodePng(bytes) {
  const signature = '89504e470d0a1a0a';
  if (bytes.subarray(0, 8).toString('hex') !== signature) throw new Error('not a PNG file');
  let width = 0;
  let height = 0;
  const data = [];
  for (let at = 8; at < bytes.length; ) {
    const length = bytes.readUInt32BE(at);
    const type = bytes.toString('latin1', at + 4, at + 8);
    const body = bytes.subarray(at + 8, at + 8 + length);
    if (type === 'IHDR') {
      width = body.readUInt32BE(0);
      height = body.readUInt32BE(4);
      const [depth, color, , , interlace] = body.subarray(8, 13);
      if (depth !== 8 || color !== 6 || interlace !== 0) throw new Error('only 8-bit RGBA non-interlaced PNG is read');
    } else if (type === 'IDAT') data.push(body);
    else if (type === 'IEND') break;
    at += 12 + length;
  }
  const raw = zlib.inflateSync(Buffer.concat(data));
  const stride = width * 4;
  const out = Buffer.alloc(stride * height);
  for (let y = 0; y < height; y++) {
    const filter = raw[y * (stride + 1)];
    const line = raw.subarray(y * (stride + 1) + 1, (y + 1) * (stride + 1));
    for (let i = 0; i < stride; i++) {
      const a = i >= 4 ? out[y * stride + i - 4] : 0;
      const b = y > 0 ? out[(y - 1) * stride + i] : 0;
      const c = i >= 4 && y > 0 ? out[(y - 1) * stride + i - 4] : 0;
      let v = line[i];
      if (filter === 1) v += a;
      else if (filter === 2) v += b;
      else if (filter === 3) v += (a + b) >> 1;
      else if (filter === 4) {
        const p = a + b - c;
        const pa = Math.abs(p - a);
        const pb = Math.abs(p - b);
        const pc = Math.abs(p - c);
        v += pa <= pb && pa <= pc ? a : pb <= pc ? b : c;
      } else if (filter !== 0) throw new Error(`unknown PNG filter ${filter}`);
      out[y * stride + i] = v & 255;
    }
  }
  return { width, height, rgba: out };
}

/** The glyph shown at each cell of frame 0: from the top layer down, the first glyph met,
 * unless a background was met first (the rule of Document::flatten). */
function shownGlyphs(project) {
  const { cols, rows } = project;
  const cels = project.frames[0].cels;
  const shown = new Array(cols * rows).fill(null);
  for (let i = 0; i < cols * rows; i++) {
    for (let l = cels.length - 1; l >= 0; l--) {
      if (!project.layers[l].visible) continue;
      const k = cels[l].cells[i];
      if (k.g !== null) {
        shown[i] = k.g;
        break;
      }
      if (k.bg) break;
    }
  }
  return shown;
}

/** The text of a project without the rows of glyph `id`, and those rows. */
function splitGlyph(text, id) {
  const lines = text.replace(/\r\n/g, '\n').split('\n');
  const font = lines.find((l) => l.startsWith('font '));
  const height = Number(font.split(' ')[2]);
  const at = lines.findIndex((l) => l.startsWith(`glyph ${id} `));
  if (at < 0) throw new Error(`no glyph ${id}`);
  return { rest: [...lines.slice(0, at + 1), ...lines.slice(at + 1 + height)].join('\n'), rows: lines.slice(at + 1, at + 1 + height).join('\n') };
}

function check([beforeProject, afterProject, beforePng, afterPng]) {
  const textBefore = fs.readFileSync(beforeProject, 'utf8');
  const textAfter = fs.readFileSync(afterProject, 'utf8');
  const a = splitGlyph(textBefore, HASH);
  const b = splitGlyph(textAfter, HASH);
  if (a.rest !== b.rest) return 'the two projects differ outside glyph 35 (#)';
  if (a.rows === b.rows) return 'glyph 35 (#) is the same in both projects';

  const project = readProject(textBefore);
  const shown = shownGlyphs(project);
  const one = decodePng(fs.readFileSync(beforePng));
  const two = decodePng(fs.readFileSync(afterPng));
  if (one.width !== two.width || one.height !== two.height) return 'the two images differ in size';
  const cellW = one.width / project.cols;
  const cellH = one.height / project.rows;
  if (!Number.isInteger(cellW) || !Number.isInteger(cellH)) return 'the image size is not a whole number of cells';
  let inside = 0;
  for (let y = 0; y < one.height; y++) {
    for (let x = 0; x < one.width; x++) {
      const i = (y * one.width + x) * 4;
      if (one.rgba.readUInt32BE(i) === two.rgba.readUInt32BE(i)) continue;
      const cx = Math.floor(x / cellW);
      const cy = Math.floor(y / cellH);
      if (shown[cy * project.cols + cx] !== HASH) return `pixel ${x},${y} differs in cell ${cx},${cy}, which does not show #`;
      inside++;
    }
  }
  if (inside === 0) return 'the two images are identical';
  const cells = shown.filter((g) => g === HASH).length;
  console.log(`walls: ${inside} pixels differ, all inside the ${cells} cells that show #; the projects differ only by glyph 35`);
  return null;
}

if (process.argv.length !== 6) {
  console.error('usage: node check-walls.mjs <before.asciitect> <after.asciitect> <before.png> <after.png>');
  process.exit(2);
}
const failure = check(process.argv.slice(2));
if (failure) {
  console.error(`walls check FAILED: ${failure}`);
  process.exit(1);
}
