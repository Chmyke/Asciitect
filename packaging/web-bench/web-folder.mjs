// Finds the program in a folder built by packaging/build-web.ps1. The glue script and the program
// carry a fingerprint in their names, asciitect-<fp>.js and asciitect_bg-<fp>.wasm, where <fp> is 16
// lowercase hexadecimal digits. The names of an old build (asciitect.js, asciitect_bg.wasm) are not
// a program: a folder that holds only those is not a build of this version.
import { readdirSync } from 'node:fs';

const GLUE = /^asciitect-([0-9a-f]{16})\.js$/;
const WASM = /^asciitect_bg-([0-9a-f]{16})\.wasm$/;

/**
 * The names of the glue and of the program in `dir`, and their fingerprint.
 * @param {string} dir
 * @returns {{ glue: string, wasm: string, fingerprint: string }}
 */
export function webProgram(dir) {
  const names = readdirSync(dir);
  const glues = names.filter((name) => GLUE.test(name));
  const wasms = names.filter((name) => WASM.test(name));
  if (glues.length === 0 || wasms.length === 0) throw new Error(`no program in ${dir}`);
  if (glues.length > 1 || wasms.length > 1) throw new Error(`more than one program in ${dir}`);
  const [glue] = glues;
  const [wasm] = wasms;
  const fingerprint = GLUE.exec(glue)[1];
  if (WASM.exec(wasm)[1] !== fingerprint) {
    throw new Error(`the glue and the program of ${dir} do not carry the same fingerprint`);
  }
  return { glue, wasm, fingerprint };
}
