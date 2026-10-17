// Checks that pieces are drawn with characters, not with colored cells: in every frame, the
// bottom layer fills every cell with the one background BG, no other layer sets a background,
// and no glyph is a block or a shade (U+2580 to U+259F), the characters of pixel art.
// Exit code 1, with the first faults, when a piece breaks the rule.
//
//   node check-glyph-art.mjs <project.asciitect> ...
import fs from 'node:fs';
import { BG } from './glyph-kit.mjs';
import { readProject } from './project-text.mjs';

const BLOCKS = [0x2580, 0x259f];

/** The faults of one project, as sentences; empty when it follows the rule. */
function faults(project) {
  const found = [];
  project.frames.forEach((frame, f) => {
    frame.cels.forEach((cv, l) => {
      cv.cells.forEach((k, i) => {
        const where = `frame ${f + 1}, layer "${project.layers[l].name}", cell ${i % cv.cols},${Math.floor(i / cv.cols)}`;
        if (l === 0 && k.bg !== BG) found.push(`${where}: background ${k.bg ?? 'none'}, not ${BG}`);
        if (l > 0 && k.bg) found.push(`${where}: a background (${k.bg}) above the bottom layer`);
        if (k.g !== null && k.g >= BLOCKS[0] && k.g <= BLOCKS[1]) found.push(`${where}: block glyph U+${k.g.toString(16).toUpperCase()}`);
      });
    });
  });
  return found;
}

const files = process.argv.slice(2);
if (files.length === 0) {
  console.error('usage: node check-glyph-art.mjs <project.asciitect> ...');
  process.exit(1);
}
let failed = false;
for (const file of files) {
  const found = faults(readProject(fs.readFileSync(file, 'utf8')));
  if (found.length) {
    failed = true;
    console.error(`${file}: ${found.length} fault(s), first ones:\n  ${found.slice(0, 5).join('\n  ')}`);
  } else console.log(`glyph art: ${file}`);
}
process.exit(failed ? 1 : 0);
