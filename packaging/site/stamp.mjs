// Writes the facts of a release into the showcase page, from the installer itself.
//
//   node stamp.mjs <index.html> <Asciitect-Setup-<version>.exe> <SHA256.txt> [<linux archive>...]
//
// The page marks what changes with data-release:
//   version  text: the version number          size  text: the installer size, "4.8 MB"
//   sha256   text: the hash, lowercase         installer  on an <a>: href of the download
//   linux-x86_64, linux-arm64  on an <a>: href of asciitect-<version>-linux-<arch>.tar.gz
//   linux-size  text: the archive sizes, "4.2–4.4 MB" (one figure when both round alike)
// The Linux archives come both or not at all, of the installer's version and listed in the same
// SHA256.txt; a page that offers them refuses a run without them, so no link goes stale.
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
  // Decimal megabytes, as the site checker counts them.
  const size = `${(bytes.length / 1e6).toFixed(1)} MB`;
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

const LINUX_ARCHES = ['x86_64', 'arm64'];

/** Facts from the two Linux archives: the href of each architecture and the sizes shown. */
export function readLinux(archivePaths, sumsPath, version) {
  const sums = fs.readFileSync(sumsPath, 'utf8');
  const hrefs = {};
  const megabytes = [];
  for (const archivePath of archivePaths) {
    const name = path.basename(archivePath);
    const match = /^asciitect-(.+)-linux-(x86_64|arm64)\.tar\.gz$/.exec(name);
    if (!match) throw new Refusal(`${name} is not named asciitect-<version>-linux-<x86_64|arm64>.tar.gz.`, 2);
    if (match[1] !== version) throw new Refusal(`${name} is not version ${version}, the installer's.`, 2);
    if (hrefs[match[2]]) throw new Refusal(`Two archives for ${match[2]}.`, 2);
    const bytes = fs.readFileSync(archivePath);
    const hash = listedHash(sums, name);
    const actual = crypto.createHash('sha256').update(bytes).digest('hex');
    if (actual !== hash) throw new Refusal(`SHA256 of ${name} is ${actual}, SHA256.txt says ${hash}.`, 2);
    hrefs[match[2]] = `downloads/${name}`;
    megabytes.push(bytes.length / 1e6);
  }
  for (const arch of LINUX_ARCHES) {
    if (!hrefs[arch]) throw new Refusal(`No Linux archive for ${arch}: pass both or none.`, 2);
  }
  const [low, high] = [Math.min(...megabytes), Math.max(...megabytes)].map((n) => n.toFixed(1));
  return { hrefs, size: low === high ? `${low} MB` : `${low}–${high} MB` };
}

/** Rewrites the href of every <a data-release="<kind>">. */
function setHref(html, kind, value) {
  let found = 0;
  const pattern = new RegExp(String.raw`<a\b[^>]*\sdata-release="${kind}"[^>]*>`, 'g');
  const out = html.replace(pattern, (tag) => {
    found += 1;
    if (!/\shref="[^"]*"/.test(tag)) throw new Refusal(`The data-release="${kind}" link has no href="".`, 3);
    return tag.replace(/(\shref=")[^"]*(")/, (_m, a, b) => a + value + b);
  });
  if (found === 0) throw new Refusal(`The page has no <a data-release="${kind}">.`, 3);
  return out;
}

export function stamp(html, release, linux = null) {
  let page = setText(html, 'version', release.version);
  page = setText(page, 'size', release.size);
  page = setText(page, 'sha256', release.sha256);
  page = setHref(page, 'installer', release.href);
  if (!linux) {
    if (/\sdata-release="linux-/.test(page)) {
      throw new Refusal('The page offers the Linux archives: pass them too, or its links would go stale.', 3);
    }
    return page;
  }
  for (const arch of LINUX_ARCHES) page = setHref(page, `linux-${arch}`, linux.hrefs[arch]);
  return setText(page, 'linux-size', linux.size);
}

function main(argv) {
  const [pagePath, exePath, sumsPath, ...archives] = argv;
  if (!pagePath || !exePath || !sumsPath) {
    throw new Refusal(
      'Usage: node stamp.mjs <index.html> <Asciitect-Setup-<version>.exe> <SHA256.txt> [<linux archive>...]',
      1,
    );
  }
  const release = readRelease(exePath, sumsPath);
  const linux = archives.length > 0 ? readLinux(archives, sumsPath, release.version) : null;
  const before = fs.readFileSync(pagePath, 'utf8');
  const after = stamp(before, release, linux);
  if (after !== before) fs.writeFileSync(pagePath, after, 'utf8');
  const linuxNote = linux ? `, Linux ${linux.size}` : '';
  console.log(`Stamped ${pagePath}: ${release.version}, ${release.size}, ${release.sha256.slice(0, 12)}...${linuxNote}`);
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  try {
    main(process.argv.slice(2));
  } catch (error) {
    console.error(`stamp: ${error.message}`);
    process.exit(error instanceof Refusal ? error.code : 1);
  }
}
