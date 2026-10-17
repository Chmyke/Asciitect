// Writes the facts of a release into the showcase page, from the installer itself.
//
//   node stamp.mjs <index.html> <Asciitect-Setup-<version>.exe> <SHA256.txt>
//
// The page marks what changes with data-release:
//   version  text: the version number          size  text: the installer size, "4.8 MB"
//   sha256   text: the hash, lowercase         installer  on an <a>: href of the download
// Only those texts and that href are rewritten, byte for byte elsewhere (line endings, BOM).
// Running it twice gives the same file.
// Exit code 0 done; 2 the installer, its name and SHA256.txt disagree (the page is not touched);
// 3 the page lacks a marker (not touched either); 1 any other failure.
import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

class Refusal extends Error {
  constructor(message, code) {
    super(message);
    this.code = code;
  }
}

/** The 64-hex hash that SHA256.txt gives for `name`; refuses any other file name. */
function listedHash(sumsText, name) {
  const lines = sumsText.split(/\r?\n/).filter((line) => line.trim() !== '');
  for (const line of lines) {
    const match = /^([0-9a-fA-F]{64}) [ *](.+)$/.exec(line);
    if (match && match[2] === name) return match[1].toLowerCase();
  }
  throw new Refusal(`SHA256.txt does not list ${name} (${lines.length} line(s) read).`, 2);
}

/** Facts from the installer: version, size shown, hash (lowercase), download path. */
export function readRelease(exePath, sumsPath) {
  const name = path.basename(exePath);
  const version = /^Asciitect-Setup-(\d+\.\d+\.\d+[0-9A-Za-z.+-]*)\.exe$/.exec(name)?.[1];
  if (!version) throw new Refusal(`${name} is not named Asciitect-Setup-<version>.exe.`, 2);
  const bytes = fs.readFileSync(exePath);
  const hash = listedHash(fs.readFileSync(sumsPath, 'utf8'), name);
  const actual = crypto.createHash('sha256').update(bytes).digest('hex');
  if (actual !== hash) throw new Refusal(`SHA256 of ${name} is ${actual}, SHA256.txt says ${hash}.`, 2);
  // Binary megabytes, the unit Windows shows for a file.
  const size = `${(bytes.length / (1024 * 1024)).toFixed(1)} MB`;
  return { version, size, sha256: hash, href: `downloads/${name}` };
}

/** Rewrites the text of every element marked data-release="<kind>". */
function setText(html, kind, value) {
  let found = 0;
  const pattern = new RegExp(
    String.raw`(<([A-Za-z][\w-]*)\b[^>]*\sdata-release="${kind}"[^>]*>)([\s\S]*?)(</\2\s*>)`,
    'g',
  );
  const out = html.replace(pattern, (_all, open, _tag, _old, close) => {
    found += 1;
    return open + value + close;
  });
  if (found === 0) throw new Refusal(`The page has no element with data-release="${kind}".`, 3);
  return out;
}

/** Rewrites the href of every <a data-release="installer">. */
function setHref(html, value) {
  let found = 0;
  const out = html.replace(/<a\b[^>]*\sdata-release="installer"[^>]*>/g, (tag) => {
    found += 1;
    if (!/\shref="[^"]*"/.test(tag)) throw new Refusal('The data-release="installer" link has no href="".', 3);
    return tag.replace(/(\shref=")[^"]*(")/, (_m, a, b) => a + value + b);
  });
  if (found === 0) throw new Refusal('The page has no <a data-release="installer">.', 3);
  return out;
}

export function stamp(html, release) {
  let page = setText(html, 'version', release.version);
  page = setText(page, 'size', release.size);
  page = setText(page, 'sha256', release.sha256);
  return setHref(page, release.href);
}

function main(argv) {
  const [pagePath, exePath, sumsPath] = argv;
  if (!pagePath || !exePath || !sumsPath) {
    throw new Refusal('Usage: node stamp.mjs <index.html> <Asciitect-Setup-<version>.exe> <SHA256.txt>', 1);
  }
  const release = readRelease(exePath, sumsPath);
  const before = fs.readFileSync(pagePath, 'utf8');
  const after = stamp(before, release);
  if (after !== before) fs.writeFileSync(pagePath, after, 'utf8');
  console.log(`Stamped ${pagePath}: ${release.version}, ${release.size}, ${release.sha256.slice(0, 12)}...`);
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  try {
    main(process.argv.slice(2));
  } catch (error) {
    console.error(`stamp: ${error.message}`);
    process.exit(error instanceof Refusal ? error.code : 1);
  }
}
