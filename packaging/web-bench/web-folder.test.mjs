// Tests of web-folder.mjs, run by verify.ps1 through `node --test packaging/web-bench/*.test.mjs`.
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import test, { after } from 'node:test';
import { webProgram } from './web-folder.mjs';

const FP = '0123456789abcdef';
const OTHER = 'fedcba9876543210';

// Every folder made by folder(), removed once the tests are over.
const made = [];
after(() => {
  for (const dir of made) fs.rmSync(dir, { recursive: true, force: true });
});

/** A temporary folder holding empty files of the given names. */
function folder(...names) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'asciitect-web-folder-'));
  made.push(dir);
  for (const name of names) fs.writeFileSync(path.join(dir, name), '');
  return dir;
}

test('finds the glue and the program by their fingerprint', () => {
  const dir = folder('index.html', 'LICENSE', `asciitect-${FP}.js`, `asciitect_bg-${FP}.wasm`);
  assert.deepEqual(webProgram(dir), { glue: `asciitect-${FP}.js`, wasm: `asciitect_bg-${FP}.wasm`, fingerprint: FP });
});

test('refuses a folder without program', () => {
  const dir = folder('index.html', 'LICENSE');
  assert.throws(() => webProgram(dir), { message: `no program in ${dir}` });
});

test('refuses a glue without its program, and a program without its glue', () => {
  const glueOnly = folder(`asciitect-${FP}.js`);
  assert.throws(() => webProgram(glueOnly), { message: `no program in ${glueOnly}` });
  const wasmOnly = folder(`asciitect_bg-${FP}.wasm`);
  assert.throws(() => webProgram(wasmOnly), { message: `no program in ${wasmOnly}` });
});

test('refuses two programs', () => {
  const dir = folder(`asciitect-${FP}.js`, `asciitect_bg-${FP}.wasm`, `asciitect-${OTHER}.js`, `asciitect_bg-${OTHER}.wasm`);
  assert.throws(() => webProgram(dir), { message: `more than one program in ${dir}` });
});

test('refuses a glue and a program of different fingerprints', () => {
  const dir = folder(`asciitect-${FP}.js`, `asciitect_bg-${OTHER}.wasm`);
  assert.throws(() => webProgram(dir), { message: `the glue and the program of ${dir} do not carry the same fingerprint` });
});

test('ignores the unfingerprinted names of an old build', () => {
  const dir = folder('index.html', 'asciitect.js', 'asciitect_bg.wasm');
  assert.throws(() => webProgram(dir), { message: `no program in ${dir}` });
});

test('ignores a name whose fingerprint is not 16 lowercase hexadecimal digits', () => {
  const dir = folder(
    'asciitect-0123456789abcde.js', 'asciitect_bg-0123456789abcde.wasm', // 15 digits
    'asciitect-0123456789abcdef0.js', 'asciitect_bg-0123456789abcdef0.wasm', // 17 digits
    'asciitect-0123456789ABCDEF.js', 'asciitect_bg-0123456789ABCDEF.wasm', // capitals
    'asciitect-0123456789abcdeg.js', 'asciitect_bg-0123456789abcdeg.wasm', // not hexadecimal
    `asciitect-${FP}.js.map`, `asciitect_bg-${FP}.wasm.old`, // something after the extension
  );
  assert.throws(() => webProgram(dir), { message: `no program in ${dir}` });
});

test('keeps the good pair when the folder holds other files too', () => {
  const dir = folder('index.html', 'asciitect.js', 'asciitect_bg.wasm', `asciitect-${FP}.js`, `asciitect_bg-${FP}.wasm`, 'THIRD-PARTY-NOTICES.txt');
  assert.deepEqual(webProgram(dir), { glue: `asciitect-${FP}.js`, wasm: `asciitect_bg-${FP}.wasm`, fingerprint: FP });
});
