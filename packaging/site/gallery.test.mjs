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

// --- The added gallery tiles (art/gallery, art/etudes, gallery-page.mjs) ----------------------------

test('every piece of the gallery page has its drawing, its caption and no block glyph', async () => {
  const { pieces } = await import('./gallery-page.mjs');
  const { CAPTIONS } = await import('./art/etudes/captions.mjs');
  const { readProject } = await import('./art/project-text.mjs');
  const fs = await import('node:fs');
  const list = await pieces();
  assert.ok(list.length >= 10, `${list.length} pieces`);
  assert.deepEqual(Object.keys(CAPTIONS).sort(), list.map((p) => p.slug).sort(), 'captions and pieces differ');
  for (const p of list) {
    assert.ok(['painting', 'place', 'meme', 'character'].includes(p.category), `${p.slug}: family ${p.category}`);
    assert.ok(!/—| – /.test(p.title + p.alt + (p.by ?? '')), `${p.slug}: long dash`);
    assert.ok(p.alt.length > 40, `${p.slug}: alt text too short`);
    const project = readProject(fs.readFileSync(new URL(`./art/gallery/${p.slug}.asciitect`, import.meta.url), 'utf8'));
    assert.deepEqual([project.cols, project.rows], [64, 36], p.slug);
    const blocks = project.frames.flatMap((f) => f.cels.flatMap((c) => c.cells)).filter((k) => k.g >= 0x2580 && k.g <= 0x259f).length;
    assert.equal(blocks, 0, `${p.slug}: ${blocks} block glyphs`);
  }
});

test('the showcase gets one numbered tile per piece, between its markers, by family', async () => {
  const { END, START, fill } = await import('./gallery-page.mjs');
  const page = `<main>${START}\nold tiles\n${END}</main>`;
  const out = fill(page, [
    { slug: 'a', title: 'Rogue', category: 'character', alt: 'The @ & co', frames: 12 },
    { slug: 'b', title: 'The Kiss', category: 'painting', by: 'Klimt', alt: 'Gold', frames: 24 },
  ]);
  assert.ok(!out.includes('old tiles'));
  assert.ok(out.indexOf('08 · The Kiss · Klimt') < out.indexOf('09 · Rogue'), 'paintings come first');
  assert.match(out, /<span>12 frames<\/span>/);
  assert.match(out, /src="assets\/gallery-a\.gif" width="512" height="288"/);
  assert.match(out, /alt="The @ &amp; co"/);
  assert.throws(() => fill('<main></main>', []));
});

test('the frame count of a GIF is its number of images, extensions and color tables skipped', async () => {
  const { gifFrames } = await import('./gallery-page.mjs');
  const image = [0x2c, 0, 0, 0, 0, 1, 0, 1, 0, 0x80, 0, 0, 0, 255, 255, 255, 2, 2, 0x44, 0x01, 0];
  const gif = Uint8Array.from([
    ...[...'GIF89a'].map((c) => c.charCodeAt(0)), 1, 0, 1, 0, 0x80, 0, 0, 0, 0, 0, 255, 255, 255,
    0x21, 0xff, 11, ...[...'NETSCAPE2.0'].map((c) => c.charCodeAt(0)), 3, 1, 0, 0, 0,
    0x21, 0xf9, 4, 0, 10, 0, 0, 0, ...image,
    0x21, 0xf9, 4, 0, 10, 0, 0, 0, ...image,
    0x3b,
  ]);
  assert.equal(gifFrames(gif), 2);
});
