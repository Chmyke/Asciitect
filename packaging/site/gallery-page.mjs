// Writes the tiles of the gallery page of the showcase (<Site>/asciitect/gallery/index.html)
// between its two markers, from the pieces of art/gallery: one section per family, one tile per
// piece, its GIF (rendered by render-art.ps1 as assets/gallery-<slug>.gif), title, credit, real
// frame count and alt text. Run by build-site.ps1; the rest of the page is the site's own.
//
//   node gallery-page.mjs <page.html>
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const HERE = path.dirname(fileURLToPath(import.meta.url));
export const START = '<!-- gallery:start (written by Asciitect packaging/site/gallery-page.mjs, do not edit by hand) -->';
export const END = '<!-- gallery:end -->';
export const FAMILIES = [
  ['painting', 'Paintings,', 'redrawn in glyphs.'],
  ['place', 'Places and photographs,', 'set in motion.'],
  ['meme', 'Memes,', 'with real text.'],
  ['character', 'Heroes, games and films,', 'frame by frame.'],
];

const esc = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');

/** The tiles, from the pieces: [{ slug, title, category, by?, alt, frames }]. */
export function tiles(pieces) {
  let html = '';
  for (const [family, head, tail] of FAMILIES) {
    const list = pieces.filter((p) => p.category === family);
    if (!list.length) continue;
    html += `<section class="gallery-family" id="${family}s"><h2 class="gallery-sub">${esc(head)} <span class="muted">${esc(tail)}</span></h2><div class="gallery-grid">\n`;
    for (const p of list) {
      const name = p.by ? `${p.title} · ${p.by}` : p.title;
      html += `<figure class="tile"><figcaption><span>${esc(name)}</span><span>${p.frames} frames</span></figcaption>`
        + `<div class="art"><img class="px" src="../assets/gallery-${p.slug}.gif" width="512" height="288" loading="lazy" alt="${esc(p.alt)}"></div></figure>\n`;
    }
    html += '</div></section>\n';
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

/** Every piece of art/gallery, with its meta (art/etudes/<slug>.mjs) and caption. */
export async function pieces() {
  const { CAPTIONS } = await import(pathToFileURL(path.join(HERE, 'art/etudes/captions.mjs')).href);
  const dir = path.join(HERE, 'art/gallery');
  const out = [];
  for (const file of fs.readdirSync(dir).filter((f) => f.endsWith('.asciitect')).sort()) {
    const slug = file.slice(0, -'.asciitect'.length);
    const { meta } = await import(pathToFileURL(path.join(HERE, `art/etudes/${slug}.mjs`)).href);
    const caption = CAPTIONS[slug];
    if (!caption) throw new Error(`${slug} has no caption in art/etudes/captions.mjs`);
    const frames = Number(fs.readFileSync(path.join(dir, file), 'utf8').match(/^frames (\d+)$/m)[1]);
    out.push({ slug, title: meta.title, category: meta.category, by: caption.by, alt: caption.alt, frames });
  }
  return out;
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const page = process.argv[2];
  if (!page) throw new Error('usage: node gallery-page.mjs <page.html>');
  fs.writeFileSync(page, fill(fs.readFileSync(page, 'utf8'), await pieces()));
}
