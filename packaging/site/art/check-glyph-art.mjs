// Checks that pieces are drawn with characters, not with colored cells. No glyph may be a block
// or a shade (U+2580 to U+259F), the characters of pixel art. Then, by default, in every frame
// the bottom layer fills every cell with the one background BG and no other layer sets a
// background. With --on-color (the koi pond, by Mickaël's choice), cells keep their colors but
// every colored cell carries a glyph, of a color at least MIN_GAP away from its background in
// one channel, so that the texture is in the characters. With --backdrop (made for the
// slime, retired in 2026-11), the backgrounds are free (a plain backdrop, a ground, a jelly) but, in the
// picture as shown, every cell has one and every glyph stands out from it by a contrast ratio
// of at least MIN_CONTRAST: the backgrounds never take over from the characters.
// Exit code 1, with the first faults, when a piece breaks the rule.
//
//   node check-glyph-art.mjs [--on-color | --backdrop] <project.asciitect> ...
import fs from 'node:fs';
import { BG } from './glyph-kit.mjs';
import { readProject } from './project-text.mjs';

const BLOCKS = [0x2580, 0x259f];
const MIN_GAP = 16;
/** WCAG's contrast for graphical objects. */
const MIN_CONTRAST = 3;

const channels = (c) => [1, 3, 5].map((i) => parseInt(c.slice(i, i + 2), 16));

/** The largest difference between two `#rrggbb` colors in one channel. */
function gap(a, b) {
  const [x, y] = [channels(a), channels(b)];
  return Math.max(...x.map((v, i) => Math.abs(v - y[i])));
}

/** The WCAG contrast ratio of two `#rrggbb` colors, from 1 to 21. */
function contrast(a, b) {
  const luminance = (c) => {
    const [r, g, b] = channels(c).map((v) => (v / 255 <= 0.04045 ? v / 255 / 12.92 : ((v / 255 + 0.055) / 1.055) ** 2.4));
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
  };
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return (hi + 0.05) / (lo + 0.05);
}

/** Cell `i` of a frame as Asciitect shows it (document.rs, `stack`): from the top visible
 * layer down, the first glyph is kept and the first background hides what is below. */
function shown(project, frame, i) {
  const cell = { g: null, fg: null, bg: null };
  for (let l = frame.cels.length - 1; l >= 0; l--) {
    if (project.layers[l].visible === false) continue;
    const k = frame.cels[l].cells[i];
    if (cell.g === null && k.g !== null) Object.assign(cell, { g: k.g, fg: k.fg });
    if (k.bg) {
      cell.bg = k.bg;
      break;
    }
  }
  return cell;
}

/** The faults of one project, as sentences; empty when it follows the rule. */
function faults(project, mode) {
  const onColor = mode === '--on-color';
  const found = [];
  if (mode === '--backdrop') {
    project.frames.forEach((frame, f) => {
      frame.cels[0].cells.forEach((_, i) => {
        const where = `frame ${f + 1}, cell ${i % project.cols},${Math.floor(i / project.cols)}`;
        const k = shown(project, frame, i);
        if (!k.bg) found.push(`${where}: no background`);
        else if (k.g !== null && contrast(k.fg, k.bg) < MIN_CONTRAST) {
          found.push(`${where}: glyph ${k.fg} on ${k.bg}, contrast ${contrast(k.fg, k.bg).toFixed(2)} < ${MIN_CONTRAST}`);
        }
      });
    });
  }
  project.frames.forEach((frame, f) => {
    frame.cels.forEach((cv, l) => {
      cv.cells.forEach((k, i) => {
        const where = `frame ${f + 1}, layer "${project.layers[l].name}", cell ${i % cv.cols},${Math.floor(i / cv.cols)}`;
        if (k.g !== null && k.g >= BLOCKS[0] && k.g <= BLOCKS[1]) found.push(`${where}: block glyph U+${k.g.toString(16).toUpperCase()}`);
        if (onColor) {
          if (k.bg && k.g === null) found.push(`${where}: a colored cell (${k.bg}) without a glyph`);
          else if (k.bg && gap(k.fg, k.bg) < MIN_GAP) found.push(`${where}: glyph ${k.fg} too close to its background ${k.bg}`);
        } else if (mode !== '--backdrop') {
          if (l === 0 && k.bg !== BG) found.push(`${where}: background ${k.bg ?? 'none'}, not ${BG}`);
          if (l > 0 && k.bg) found.push(`${where}: a background (${k.bg}) above the bottom layer`);
        }
      });
    });
  });
  return found;
}

const mode = ['--on-color', '--backdrop'].includes(process.argv[2]) ? process.argv[2] : null;
const files = process.argv.slice(mode ? 3 : 2);
if (files.length === 0) {
  console.error('usage: node check-glyph-art.mjs [--on-color | --backdrop] <project.asciitect> ...');
  process.exit(1);
}
let failed = false;
for (const file of files) {
  const found = faults(readProject(fs.readFileSync(file, 'utf8')), mode);
  if (found.length) {
    failed = true;
    console.error(`${file}: ${found.length} fault(s), first ones:\n  ${found.slice(0, 5).join('\n  ')}`);
  } else console.log(`glyph art${mode ? ` ${mode.slice(2).replace('-', ' ')}` : ''}: ${file}`);
}
process.exit(failed ? 1 : 0);
