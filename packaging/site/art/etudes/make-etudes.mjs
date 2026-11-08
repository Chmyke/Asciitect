// The pieces of the gallery page of the showcase, one module per picture (first drawn as studies
// for Mickaël to choose from, 2026-11-08; the 47 kept are finished and published).
//
//   node make-etudes.mjs [--gallery] [slug ...]      (no slug: every piece)
//
// With --gallery, each project is also written to ../gallery/<slug>.asciitect, the committed
// project that render-art.ps1 turns into assets/gallery-<slug>.gif and gallery-page.mjs lists
// (with its caption from captions.mjs). Write there after any change to a piece.
//
// Each study is a module of this folder, <slug>.mjs, that exports
//   meta = { title, category, rights, note }   category: painting | place | meme | character
//                                              rights: 'free' | 'protected'
//   draw(font) => project                      { cols, rows, font, palette?, layers, frames }
// For each one this writes, in docs/maquettes/etudes/: <slug>.asciitect, <slug>.gif (scale 1)
// and <slug>.png (first frame, scale 2), then rebuilds index.html, the board of every study.
// asciitect-cli comes from target/release of this checkout, else of the main checkout.
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { readFontFile, writeProject } from '../project-text.mjs';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(HERE, '../../../..');
const OUT = path.join(ROOT, 'docs/maquettes/etudes');
export const FONT = readFontFile(fs.readFileSync(path.join(ROOT, 'crates/asciitect_io/assets/default.asciifont'), 'utf8'));

function cli() {
  const candidates = [path.join(ROOT, 'target/release/asciitect-cli.exe'), path.resolve(ROOT, '../../../target/release/asciitect-cli.exe')];
  const found = candidates.find((c) => fs.existsSync(c));
  if (!found) throw new Error(`no asciitect-cli in ${candidates.join(' or ')}`);
  return found;
}

const studies = fs.readdirSync(HERE).filter((f) => f.endsWith('.mjs') && f !== 'make-etudes.mjs' && f !== 'captions.mjs').map((f) => f.slice(0, -4)).sort();
const publish = process.argv.includes('--gallery');
const wanted = process.argv.slice(2).filter((a) => a !== '--gallery');
const GALLERY = path.join(HERE, '../gallery');
for (const slug of wanted) if (!studies.includes(slug)) throw new Error(`unknown study ${slug}; known: ${studies.join(', ')}`);
fs.mkdirSync(OUT, { recursive: true });
const exe = cli();
const metas = {};
for (const slug of studies) {
  // Studies are drawn side by side: one still being written must not stop the others. It is
  // only an error for a study that was asked for.
  let mod;
  try {
    mod = await import(pathToFileURL(path.join(HERE, `${slug}.mjs`)).href);
  } catch (e) {
    if (wanted.includes(slug)) throw e;
    console.log(`${slug}: skipped, it does not load (${e.message.split('\n')[0]})`);
    continue;
  }
  metas[slug] = mod.meta;
  if (wanted.length && !wanted.includes(slug)) continue;
  const project = mod.draw(FONT);
  const file = path.join(OUT, `${slug}.asciitect`);
  fs.writeFileSync(file, writeProject(project));
  if (publish) fs.mkdirSync(GALLERY, { recursive: true }), fs.copyFileSync(file, path.join(GALLERY, `${slug}.asciitect`));
  execFileSync(exe, ['check', file], { stdio: 'pipe' });
  execFileSync(exe, ['export-gif', file, path.join(OUT, `${slug}.gif`), '--scale', '1'], { stdio: 'pipe' });
  execFileSync(exe, ['render', file, path.join(OUT, `${slug}.png`), '--scale', '2'], { stdio: 'pipe' });
  const glyphs = new Set(project.frames.flatMap((f) => f.cels.flatMap((c) => c.cells.filter((k) => k.g !== null).map((k) => k.g))));
  console.log(`${slug}: ${project.cols}x${project.rows}, ${project.frames.length} frames, ${glyphs.size} distinct glyphs`);
}

// The board: every study that has a GIF, by category.
const CATEGORIES = [['painting', 'Peintures'], ['place', 'Photos, paysages et monuments'], ['meme', 'Mèmes'], ['character', 'Acteurs, héros et personnages']];
const esc = (s) => String(s ?? '').replace(/&/g, '&amp;').replace(/</g, '&lt;');
let body = '';
for (const [cat, label] of CATEGORIES) {
  const list = studies.filter((s) => metas[s]?.category === cat && fs.existsSync(path.join(OUT, `${s}.gif`)));
  if (!list.length) continue;
  body += `<h2>${label} (${list.length})</h2>\n<div class="grid">\n`;
  for (const s of list) {
    const m = metas[s];
    body += `<figure><img src="${s}.gif" alt="${esc(m.title)}"><figcaption><b>${esc(m.title)}</b> <span class="${m.rights}">${m.rights === 'free' ? 'libre' : 'protégé'}</span><br>${esc(m.note)}<br><code>${s}</code></figcaption></figure>\n`;
  }
  body += '</div>\n';
}
fs.writeFileSync(path.join(OUT, 'index.html'), `<!doctype html><meta charset="utf-8"><title>Études de galerie</title>
<style>body{background:#0d1117;color:#e6edf3;font:14px system-ui;margin:24px}h2{margin-top:32px}
.grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(512px,1fr));gap:20px}
figure{margin:0}img{width:512px;max-width:100%;image-rendering:pixelated;display:block}
.free{color:#3fb950}.protected{color:#f0883e}code{color:#8b949e}</style>
<h1>Études de galerie</h1>\n${body}`);
console.log(`board: ${path.join(OUT, 'index.html')}`);
