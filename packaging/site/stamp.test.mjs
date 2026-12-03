// Tests of stamp.mjs, run by verify.ps1 through `node --test packaging/site/*.test.mjs`.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import crypto from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import test, { after } from 'node:test';
import { fileURLToPath } from 'node:url';

const STAMP = path.join(path.dirname(fileURLToPath(import.meta.url)), 'stamp.mjs');
const NAME = 'Asciitect-Setup-1.2.3.exe';
// 4 784 822 bytes = 4.8 MB (decimal megabytes, as the site checker counts); 4.6 in MiB would tell the unit apart.
const BYTES = Buffer.alloc(4784822, 7);
const PAGE =
  '<!doctype html>\r\n<html><body>\r\n' +
  '<p>Version <b data-release="version">0.0.0</b>, <span class="s" data-release="size">? MB</span></p>\r\n' +
  '<a class="big" href="downloads/old.exe" data-release="installer">Download</a>\r\n' +
  '<code data-release="sha256">pending</code> éè —\r\n' +
  '</body></html>\r\n';

// Every folder made by setup(), removed once the tests are over (each holds a 4.8 MB installer).
const made = [];
after(() => {
  for (const dir of made) fs.rmSync(dir, { recursive: true, force: true });
});

/** A temporary folder with a page, an installer and its SHA256.txt. */
function setup({ line, page = PAGE, bytes = BYTES, name = NAME } = {}) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'asciitect-stamp-'));
  made.push(dir);
  const html = path.join(dir, 'index.html');
  const exe = path.join(dir, name);
  const sums = path.join(dir, 'SHA256.txt');
  const hash = crypto.createHash('sha256').update(bytes).digest('hex');
  fs.writeFileSync(html, page);
  fs.writeFileSync(exe, bytes);
  fs.writeFileSync(sums, line ?? `${hash.toUpperCase()}  ${NAME}\n`);
  return { dir, html, exe, sums, hash };
}

const run = (t) => spawnSync(process.execPath, [STAMP, t.html, t.exe, t.sums], { encoding: 'utf8' });

test('stamping a page fills the four values', () => {
  const t = setup();
  const result = run(t);
  assert.equal(result.status, 0, result.stderr);
  const page = fs.readFileSync(t.html, 'utf8');
  assert.match(page, /<b data-release="version">1\.2\.3<\/b>/);
  assert.match(page, /<span class="s" data-release="size">4\.8 MB<\/span>/);
  assert.match(page, /<a class="big" href="downloads\/Asciitect-Setup-1\.2\.3\.exe" data-release="installer">Download<\/a>/);
  assert.ok(page.includes(`<code data-release="sha256">${t.hash}</code>`));
  // Everything else is untouched, line endings and accents included.
  assert.ok(page.startsWith('<!doctype html>\r\n<html>'));
  assert.ok(page.includes(' éè —\r\n</body>'));
});

test('stamping twice gives the same bytes', () => {
  const t = setup();
  assert.equal(run(t).status, 0);
  const once = fs.readFileSync(t.html);
  assert.equal(run(t).status, 0);
  assert.deepEqual(fs.readFileSync(t.html), once);
});

test('a mismatching hash exits 2 and leaves the page untouched', () => {
  const t = setup({ line: `${'0'.repeat(64)}  ${NAME}\n` });
  const result = run(t);
  assert.equal(result.status, 2);
  assert.match(result.stderr, /sha-?256/i);
  assert.equal(fs.readFileSync(t.html, 'utf8'), PAGE);
});

test('an installer name that SHA256.txt does not list exits 2 and leaves the page untouched', () => {
  const hash = crypto.createHash('sha256').update(BYTES).digest('hex');
  const t = setup({ line: `${hash}  Asciitect-Setup-9.9.9.exe\n` });
  const result = run(t);
  assert.equal(result.status, 2);
  assert.equal(fs.readFileSync(t.html, 'utf8'), PAGE);
});

test('an uppercase SHA256.txt is shown lowercase', () => {
  const t = setup();
  assert.match(fs.readFileSync(t.sums, 'utf8'), /^[0-9A-F]{64} {2}/);
  assert.equal(run(t).status, 0);
  const page = fs.readFileSync(t.html, 'utf8');
  assert.ok(page.includes(`>${t.hash}</code>`));
  assert.doesNotMatch(page, /[A-F]{4}/);
});

test('a page missing a marker exits 3 and is left untouched', () => {
  const page = PAGE.replace(' data-release="sha256"', '');
  const t = setup({ page });
  const result = run(t);
  assert.equal(result.status, 3);
  assert.match(result.stderr, /sha256/);
  assert.equal(fs.readFileSync(t.html, 'utf8'), page);
});

// The Linux archives: x86-64 is 4.41 MB and ARM64 4.22 MB, so the page reads "4.2–4.4 MB".
const LINUX_PAGE = PAGE.replace(
  '</body>',
  '<a href="downloads/old-x86_64.tar.gz" data-release="linux-x86_64">PC</a>' +
    '<a href="downloads/old-arm64.tar.gz" data-release="linux-arm64">Pi</a>' +
    '<span data-release="linux-size">?</span></body>',
);
const ARCHIVES = { x86_64: Buffer.alloc(4410000, 1), arm64: Buffer.alloc(4220000, 2) };

/** setup() plus the two archives of `version`, every file listed in one SHA256.txt. */
function setupLinux({ version = '1.2.3', arches = ['x86_64', 'arm64'], page = LINUX_PAGE } = {}) {
  const t = setup({ page });
  const lines = [`${t.hash}  ${NAME}`];
  t.archives = arches.map((arch) => {
    const name = `asciitect-${version}-linux-${arch}.tar.gz`;
    const file = path.join(t.dir, name);
    fs.writeFileSync(file, ARCHIVES[arch]);
    lines.push(`${crypto.createHash('sha256').update(ARCHIVES[arch]).digest('hex')}  ${name}`);
    return file;
  });
  fs.writeFileSync(t.sums, `${lines.join('\n')}\n`);
  return t;
}

const runLinux = (t) =>
  spawnSync(process.execPath, [STAMP, t.html, t.exe, t.sums, ...t.archives], { encoding: 'utf8' });

test('the Linux archives fill their two links and the size range', () => {
  const t = setupLinux();
  const result = runLinux(t);
  assert.equal(result.status, 0, result.stderr);
  const page = fs.readFileSync(t.html, 'utf8');
  assert.ok(page.includes('href="downloads/asciitect-1.2.3-linux-x86_64.tar.gz" data-release="linux-x86_64"'));
  assert.ok(page.includes('href="downloads/asciitect-1.2.3-linux-arm64.tar.gz" data-release="linux-arm64"'));
  assert.ok(page.includes('<span data-release="linux-size">4.2–4.4 MB</span>'));
  assert.ok(page.includes(`<code data-release="sha256">${t.hash}</code>`));
});

test('a page that offers Linux refuses a run without the archives', () => {
  const t = setupLinux();
  const result = run(t);
  assert.equal(result.status, 3);
  assert.match(result.stderr, /Linux/);
  assert.equal(fs.readFileSync(t.html, 'utf8'), LINUX_PAGE);
});

test('an archive of another version exits 2 and leaves the page untouched', () => {
  const t = setupLinux({ version: '1.2.2' });
  const result = runLinux(t);
  assert.equal(result.status, 2);
  assert.match(result.stderr, /1\.2\.3/);
  assert.equal(fs.readFileSync(t.html, 'utf8'), LINUX_PAGE);
});

test('one archive alone exits 2 and leaves the page untouched', () => {
  const t = setupLinux({ arches: ['x86_64'] });
  const result = runLinux(t);
  assert.equal(result.status, 2);
  assert.match(result.stderr, /arm64/);
  assert.equal(fs.readFileSync(t.html, 'utf8'), LINUX_PAGE);
});

test('an archive that SHA256.txt does not vouch for exits 2', () => {
  const t = setupLinux();
  fs.appendFileSync(t.archives[1], 'tampered');
  const result = runLinux(t);
  assert.equal(result.status, 2);
  assert.equal(fs.readFileSync(t.html, 'utf8'), LINUX_PAGE);
});
