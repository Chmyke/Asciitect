// Tests of the gallery pieces (art/gallery-glyphs.mjs), run by verify.ps1 through
// `node --test packaging/site/*.test.mjs`.
import assert from 'node:assert/strict';
import test from 'node:test';
import { aquarium, lighthouse, planet } from './art/gallery-glyphs.mjs';

test('one star alone twinkles in the sky of the planet', () => {
  const { cols, frames } = planet(null);
  // The sky is the bottom layer. The frames the shooting star crosses are left out: its tail
  // is drawn with '=', a glyph no star uses.
  const tail = '='.codePointAt(0);
  const skies = frames.map((f) => f.cels[0]).filter((sky) => !sky.cells.some((k) => k.g === tail));
  assert.ok(skies.length > frames.length / 2, 'the shooting star crosses only a few frames');
  const [first] = skies;
  const moving = first.cells.flatMap((k, i) => (skies.some((sky) => sky.cells[i].g !== k.g || sky.cells[i].fg !== k.fg) ? [i] : []));
  assert.ok(moving.length > 0, 'a star twinkles');
  const xs = moving.map((i) => i % cols);
  const ys = moving.map((i) => Math.floor(i / cols));
  const span = (v) => Math.max(...v) - Math.min(...v);
  const where = moving.map((i) => `${i % cols},${Math.floor(i / cols)}`).join(' ');
  assert.ok(span(xs) <= 2 && span(ys) <= 2, `the cells that change are more than one star with its rays: ${where}`);
});

test('the drawings of the gallery loop without a seam', () => {
  // Each one draws the frame after its last and throws unless it is the first again.
  for (const draw of [aquarium, lighthouse, planet]) assert.ok(draw(null).frames.length > 1, draw.name);
});
