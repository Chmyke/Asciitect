// Tests of the famous pictures of the gallery (art/classics.mjs, art/glyph-paint.mjs), run by
// verify.ps1 through `node --test packaging/site/*.test.mjs`.
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';
import { PIECES, frameOf } from './art/classics.mjs';
import { glyphs, lines, paint } from './art/glyph-paint.mjs';
import { glyphBits, readFontFile, readProject } from './art/project-text.mjs';

const ART = path.join(path.dirname(fileURLToPath(import.meta.url)), 'art');
const FONT = readFontFile(fs.readFileSync(path.join(ART, '../../../crates/asciitect_io/assets/default.asciifont'), 'utf8'));
const INK = [32, 64, 160];
const GROUND = [240, 228, 200];
const PALETTE = ['#2040a0', '#f0e4c8'];
const SETS = { main: glyphs(FONT, '/\\|-_()o.') };

/** Paints a one-row canvas of `cols` cells from `picture`, on the test ground. */
const one = (cols, picture, sets = SETS) => paint({ cols, rows: 1, font: FONT, picture, ground: () => GROUND, palette: PALETTE, sets });

test('a cell drawn as the pixels of a glyph becomes that glyph, in the ink, on the ground', () => {
  for (const ch of '/\\|(o') {
    const bits = glyphBits(FONT, ch.codePointAt(0));
    const cell = one(1, (x, y) => (bits[Math.floor(y)][Math.floor(x)] ? INK : GROUND)).cells[0];
    assert.deepEqual([String.fromCodePoint(cell.g), cell.fg, cell.bg], [ch, '#2040a0', '#f0e4c8']);
  }
});

test('a cell that holds only its ground stays blank', () => {
  const cell = one(1, () => GROUND).cells[0];
  assert.deepEqual(cell, { g: null, fg: null, bg: '#f0e4c8' });
});

test('a flat fill becomes a glyph thinned to the cover share, never a blank cell or a block', () => {
  const cell = one(1, () => INK).cells[0];
  assert.notEqual(cell.g, null);
  const on = glyphBits(FONT, cell.g).flat().filter(Boolean).length;
  assert.ok(on > 8 && on < 48, `${String.fromCodePoint(cell.g)} covers ${on} of 64 pixels`);
});

test('lines eight pixels apart fall one per row of cells', () => {
  // Sampled at the middle of each pixel row, as paint does.
  const row = (y) => lines(y + 0.5 + 4, 8, 1.6);
  for (let y = 0; y < 8; y++) assert.equal(row(y) > 0.5, y === 3 || y === 4, `pixel row ${y}`);
  assert.equal(row(11), row(3));
});

test('every famous picture is a project of the gallery drawn in glyphs, not in blocks', () => {
  for (const name of Object.keys(PIECES)) {
    const project = readProject(fs.readFileSync(path.join(ART, `${name}.asciitect`), 'utf8'));
    assert.deepEqual([project.cols, project.rows], [64, 36], name);
    assert.ok(project.palette.length <= 24, `${name}: ${project.palette.length} colors`);
    project.frames.forEach(({ cels }, f) => {
      const cells = cels.flatMap((cel) => cel.cells);
      const blocks = cells.filter((k) => k.g >= 0x2580 && k.g <= 0x259f).length;
      const glyphed = cells.filter((k) => k.g !== null).length;
      assert.equal(blocks, 0, `${name} frame ${f}: ${blocks} block glyphs`);
      assert.ok(glyphed >= cells.length / 2, `${name} frame ${f}: only ${glyphed} of ${cells.length} cells hold a glyph`);
    });
  }
});

test('every famous picture loops without a seam: the frame after the last is the first', () => {
  for (const [name, make] of Object.entries(PIECES)) {
    const piece = make();
    const [first, after] = [0, piece.frames].map((f) => frameOf(piece, FONT, f).cels[0].cells);
    const seam = first.filter((k, i) => JSON.stringify(k) !== JSON.stringify(after[i])).length;
    assert.equal(seam, 0, `${name}: ${seam} cells jump when the loop starts over`);
  }
});
