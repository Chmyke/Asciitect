// Checks that pieces are drawn with characters, not with colored cells. No glyph may be a block
// or a shade (U+2580 to U+259F), the characters of pixel art. Then, by default, in every frame
// the bottom layer fills every cell with the one background BG and no other layer sets a
// background. With --on-color (the koi pond, by Mickaël's choice), cells keep their colors but
// every colored cell carries a glyph, of a color at least MIN_GAP away from its background in
// one channel, so that the texture is in the characters.
// Exit code 1, with the first faults, when a piece breaks the rule.
//
//   node check-glyph-art.mjs [--on-color] <project.asciitect> ...
import fs from 'node:fs';
import { BG } from './glyph-kit.mjs';
import { readProject } from './project-text.mjs';

const BLOCKS = [0x2580, 0x259f];
const MIN_GAP = 16;

/** The largest difference between two `#rrggbb` colors in one channel. */
function gap(a, b) {
  const p = (c) => [1, 3, 5].map((i) => parseInt(c.slice(i, i + 2), 16));
  const [x, y] = [p(a), p(b)];
  return Math.max(...x.map((v, i) => Math.abs(v - y[i])));
}

/** The faults of one project, as sentences; empty when it follows the rule. */
function faults(project, onColor) {
  const found = [];
  project.frames.forEach((frame, f) => {
    frame.cels.forEach((cv, l) => {
      cv.cells.forEach((k, i) => {
        const where = `frame ${f + 1}, layer "${project.layers[l].name}", cell ${i % cv.cols},${Math.floor(i / cv.cols)}`;
        if (k.g !== null && k.g >= BLOCKS[0] && k.g <= BLOCKS[1]) found.push(`${where}: block glyph U+${k.g.toString(16).toUpperCase()}`);
        if (onColor) {
          if (k.bg && k.g === null) found.push(`${where}: a colored cell (${k.bg}) without a glyph`);
          else if (k.bg && gap(k.fg, k.bg) < MIN_GAP) found.push(`${where}: glyph ${k.fg} too close to its background ${k.bg}`);
        } else {
          if (l === 0 && k.bg !== BG) found.push(`${where}: background ${k.bg ?? 'none'}, not ${BG}`);
          if (l > 0 && k.bg) found.push(`${where}: a background (${k.bg}) above the bottom layer`);
        }
      });
    });
  });
  return found;
}

const onColor = process.argv[2] === '--on-color';
const files = process.argv.slice(onColor ? 3 : 2);
if (files.length === 0) {
  console.error('usage: node check-glyph-art.mjs [--on-color] <project.asciitect> ...');
  process.exit(1);
}
let failed = false;
for (const file of files) {
  const found = faults(readProject(fs.readFileSync(file, 'utf8')), onColor);
  if (found.length) {
    failed = true;
    console.error(`${file}: ${found.length} fault(s), first ones:\n  ${found.slice(0, 5).join('\n  ')}`);
  } else console.log(`glyph art${onColor ? ' on color' : ''}: ${file}`);
}
process.exit(failed ? 1 : 0);
