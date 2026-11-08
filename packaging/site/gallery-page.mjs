// Writes the added tiles of the gallery of the showcase page (<Site>/asciitect/index.html)
// between its two markers, after its hand-written tiles 01 to 07, from the pieces of art/gallery:
// one heading, then one numbered tile per piece, family by family, its GIF (rendered by render-art.ps1 as
// assets/gallery-<slug>.gif), title, credit, frame count and alt text. The count is the GIF's
// own: the export merges a frame into the one before when nothing changes, so a GIF may have
// fewer frames than its project. Run by build-site.ps1 once the GIFs are in the page's assets.
//
//   node gallery-page.mjs <page.html>
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const HERE = path.dirname(fileURLToPath(import.meta.url));
export const START = '<!-- gallery:start (written by Asciitect packaging/site/gallery-page.mjs, do not edit by hand) -->';
export const END = '<!-- gallery:end -->';
/** The number of the first added tile: the page's own tiles are 01 to 07. */
export const FIRST = 8;
/** The order of the families. The tiles go under one heading: a family alone is too small. */
export const FAMILIES = ['painting', 'place', 'meme', 'character'];
export const HEADING = '<h3 class="gallery-sub">And more, <span class="muted">from paintings to arcade games.</span></h3>';

const esc = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');

/** The tiles, from the pieces: [{ slug, title, category, by?, alt, frames }]. */
export function tiles(pieces, first = FIRST) {
  let html = pieces.length ? `${HEADING}\n` : '';
  let n = first;
  for (const family of FAMILIES) {
    const list = pieces.filter((p) => p.category === family);
    for (const p of list) {
      const name = `${String(n++).padStart(2, '0')} · ${p.by ? `${p.title} · ${p.by}` : p.title}`;
      html += `<figure class="tile"><figcaption><span>${esc(name)}</span><span>${p.frames} frames</span></figcaption>`
        + `<div class="art"><img class="px" src="assets/gallery-${p.slug}.gif" width="512" height="288" loading="lazy" alt="${esc(p.alt)}"></div></figure>\n`;
    }
  }
  return html;
}

/** `page` with the tiles put between its markers. */
export function fill(page, pieces) {
  const a = page.indexOf(START);
  const b = page.indexOf(END);
  if (a < 0 || b < a) throw new Error('the gallery page has no gallery:start / gallery:end markers');
  return page.slice(0, a + START.length) + '\n' + tiles(pieces) + page.slice(b);
}

/** The number of frames (image descriptors) of a GIF file. */
export function gifFrames(bytes) {
  let i = 13;
  if (bytes[10] & 0x80) i += 3 << ((bytes[10] & 7) + 1);
  const blocks = () => {
    while (bytes[i]) i += bytes[i] + 1;
    i += 1;
  };
  let frames = 0;
  while (i < bytes.length) {
    const tag = bytes[i];
    if (tag === 0x3b) break;
    if (tag === 0x21) {
      i += 2;
      blocks();
    } else if (tag === 0x2c) {
      frames += 1;
      const packed = bytes[i + 9];
      i += 10;
      if (packed & 0x80) i += 3 << ((packed & 7) + 1);
      i += 1;
      blocks();
    } else throw new Error(`not a GIF block at byte ${i}`);
  }
  return frames;
}

/** Every piece of art/gallery, with its meta (art/etudes/<slug>.mjs), caption and frame count
 * read from its GIF in `assets` (null without `assets`). */
export async function pieces(assets) {
  const { CAPTIONS } = await import(pathToFileURL(path.join(HERE, 'art/etudes/captions.mjs')).href);
  const dir = path.join(HERE, 'art/gallery');
  const out = [];
  for (const file of fs.readdirSync(dir).filter((f) => f.endsWith('.asciitect')).sort()) {
    const slug = file.slice(0, -'.asciitect'.length);
    const { meta } = await import(pathToFileURL(path.join(HERE, `art/etudes/${slug}.mjs`)).href);
    const caption = CAPTIONS[slug];
    if (!caption) throw new Error(`${slug} has no caption in art/etudes/captions.mjs`);
    const frames = assets ? gifFrames(fs.readFileSync(path.join(assets, `gallery-${slug}.gif`))) : null;
    out.push({ slug, title: meta.title, category: meta.category, by: caption.by, alt: caption.alt, frames });
  }
  return out;
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const page = process.argv[2];
  if (!page) throw new Error('usage: node gallery-page.mjs <page.html>');
  fs.writeFileSync(page, fill(fs.readFileSync(page, 'utf8'), await pieces(path.join(path.dirname(page), 'assets'))));
}
