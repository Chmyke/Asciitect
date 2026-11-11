// Tries the folder built by packaging/build-web.ps1 in a headless Edge.
// Usage: node bench.mjs <site-dir> <asciitect-cli.exe> [--only <part of a scenario name>].
// Exit code 0 when every check passes. The program the bench compares the page's files with is the
// asciitect-cli.exe that cargo built for the tests (target/debug), which test-web.ps1 hands over.
//
// The page is read only through what a person could see: its state, the tab title, the console,
// the picture; and what the browser itself reports (files downloaded, file chooser, confirmation
// before leaving). Nothing in the program exists for this bench.
// Never send Ctrl+C, Ctrl+X or Ctrl+V here: a headless Edge writes to the real clipboard.
// The scenarios about files, and how they name the buttons they press, are in files.mjs; those about the
// browser's backup copy of the drawing are in backup.mjs.
import { createHash } from 'node:crypto';
import { existsSync, readFileSync, statSync } from 'node:fs';
import { createServer } from 'node:http';
import { extname, join, resolve } from 'node:path';
import { backupScenarios } from './backup.mjs';
import { Browser, abortAll, sleep } from './cdp.mjs';
import { fileScenarios } from './files.mjs';
import { webProgram } from './web-folder.mjs';

const site = resolve(process.argv[2] ?? '.');
const cli = process.argv[3] ? resolve(process.argv[3]) : '';
const only = process.argv.includes('--only') ? process.argv[process.argv.indexOf('--only') + 1] : '';
// The glue and the program of the folder, by their fingerprinted names (asciitect-<fp>.js, asciitect_bg-<fp>.wasm).
let program;
try { program = webProgram(site); } catch (error) { console.error(`FAIL ${error.message}`); }
if (!program || !existsSync(cli)) {
  console.error('usage: node bench.mjs <folder built by packaging/build-web.ps1> <asciitect-cli.exe built by cargo>');
  process.exit(2);
}
// The export that allocates, as the shipped glue names it: the release program is stripped, and then
// wasm-bindgen gives its internal exports numbered names (__wbindgen_export) instead of the
// descriptive ones (__wbindgen_malloc). The glue always hands the allocator to passStringToWasm0.
const allocator = /passStringToWasm0\(\w+, wasm\.(\w+), wasm\.\w+\)/.exec(readFileSync(join(site, program.glue), 'utf8'))?.[1];
if (!allocator) { console.error('FAIL the glue of the program does not name its allocator'); process.exit(2); }
// A hung browser must not hang verify.ps1. Its Edge is killed first: on Windows, ending node does
// not end the browser it started. The bound only catches a hang: a full pass already takes about
// 8 minutes (2026-10-30), so it sits well above that rather than tracking it.
setTimeout(() => { console.error('FAIL the bench did not finish in 20 minutes'); abortAll(); process.exit(1); }, 1200000).unref();
// The same when the bench is interrupted (Ctrl+C on verify.ps1) or ends for any other reason.
// abort() is synchronous, so it can run inside an exit handler.
process.on('exit', abortAll);
process.on('SIGINT', () => { abortAll(); process.exit(1); });

export const MESSAGE = 'This browser cannot run Asciitect. The desktop app can. Download the desktop app →';
export const STOPPED = 'Asciitect stopped. Unsaved changes are lost. Reload Download the desktop app →';
export const MEMORY = 'Asciitect ran out of memory: this drawing is too big for the browser. Unsaved changes are lost. Reload Download the desktop app →';
export const MEMORY_KEPT = 'Asciitect ran out of memory: this drawing is too big for the browser. Reload: your drawing will be offered from its last backup. Reload Download the desktop app →';
export const FAILED = 'Asciitect could not be loaded. Check your connection, then reload. Reload Download the desktop app →';
export const CTRL = 2;
const VIEW = { x: 0, y: 0, width: 1280, height: 800 };
const TYPES = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.wasm': 'application/wasm', '.txt': 'text/plain' };

/**
 * Serves `dir` on 127.0.0.1 under `prefix` only: a page that asks for an absolute path gets a 404,
 * as it would in a sub-folder of a real site. `hidden` is a Set of the names of the files that answer
 * 404; it is returned with the server, so that a scenario can empty it (the network comes back).
 * `replaced` maps the name of a file to the bytes the server answers instead of its content, with the
 * content type of its extension (a program file that is not WebAssembly, for instance).
 */
function serve(dir, { prefix = '', hidden = new Set(), replaced = new Map() } = {}) {
  const server = createServer((req, res) => {
    const path = decodeURIComponent(new URL(req.url, 'http://x').pathname);
    const inside = path.startsWith(prefix + '/') ? path.slice(prefix.length + 1) : null;
    const file = inside === null ? null : join(dir, inside === '' ? 'index.html' : inside);
    if (!file || !file.startsWith(dir) || hidden.has(inside) || !existsSync(file) || !statSync(file).isFile()) {
      res.writeHead(404); res.end('not found'); return;
    }
    res.writeHead(200, { 'content-type': TYPES[extname(file)] ?? 'application/octet-stream', 'cache-control': 'no-store' });
    res.end(replaced.has(inside) ? replaced.get(inside) : readFileSync(file));
  });
  return new Promise((ok) => server.listen(0, '127.0.0.1', () => {
    const origin = `http://127.0.0.1:${server.address().port}`;
    ok({ origin, url: origin + prefix, hidden, close: () => server.close() });
  }));
}

let failures = 0;
let scenariosRun = 0;
export function check(name, ok, detail = '') {
  if (!ok) failures++;
  console.log(`${ok ? 'PASS' : 'FAIL'} ${name}${detail ? '  ' + detail : ''}`);
}

/** Console entries that are not silence: warnings, errors, exceptions (graphics errors come as warnings). */
export const noisy = (b) => b.console.filter((m) => /warn|error|exception/.test(m.level)).map((m) => `${m.level}: ${m.text.slice(0, 160)}`);

/** Waits for body[data-state] to be one of `wanted`; the error tells what the page was instead. */
export async function waitState(b, wanted, timeout = 15000) {
  const list = [].concat(wanted);
  const t0 = Date.now();
  let seen;
  while (Date.now() - t0 < timeout) {
    try { seen = await b.eval('document.body.dataset.state'); } catch { /* page not ready */ }
    if (list.includes(seen)) return seen;
    await sleep(100);
  }
  throw new Error(`the page is "${seen}" after ${timeout} ms, expected ${list.join(' or ')}`);
}

/** The text of every message panel the page shows. */
export const panels = (b) => b.eval(`[...document.querySelectorAll('.panel')].filter((p) => getComputedStyle(p).display !== 'none').map((p) => p.innerText.replace(/\\s+/g, ' ').trim())`);
const canvasDisplay = (b) => b.eval(`getComputedStyle(document.getElementById('asciitect_canvas')).display`);

/** Tabs other than the bench's own: a browser shortcut that was not taken back opens one. */
export async function strays(b) {
  const { targetInfos } = await b.send('Target.getTargets', {}, undefined);
  return targetInfos.filter((t) => t.type === 'page' && t.targetId !== b.targetId && t.url !== 'about:blank').map((t) => t.url.slice(0, 60));
}

const picture = async (b) => createHash('sha1').update(await b.screenshot(null, { clip: { ...VIEW, scale: 0.5 } })).digest('hex');
/** The tab title once it is `wanted`, polled for about 3 seconds; the last title read otherwise. */
export async function titleBecomes(b, wanted) {
  let title;
  for (let i = 0; i < 30; i++) {
    title = await b.eval('document.title');
    if (title === wanted) break;
    await sleep(100);
  }
  return title;
}

/** The picture once it stopped changing (egui repaints on demand and animates). */
export async function settled(b) {
  let last = await picture(b);
  for (let i = 0; i < 25; i++) {
    await sleep(120);
    const now = await picture(b);
    if (now === last) return now;
    last = now;
  }
  return last;
}

export async function press(b, key, code, vk, modifiers = 0, text) {
  // A headless Edge writes to the real clipboard of the machine (a probe once overwrote the user's).
  if ((modifiers & CTRL) && ['KeyC', 'KeyX', 'KeyV'].includes(code)) throw new Error('the bench never sends Ctrl+C, Ctrl+X or Ctrl+V');
  const base = { key, code, windowsVirtualKeyCode: vk, nativeVirtualKeyCode: vk, modifiers };
  await b.send('Input.dispatchKeyEvent', { type: text ? 'keyDown' : 'rawKeyDown', ...(text ? { text } : {}), ...base });
  await b.send('Input.dispatchKeyEvent', { type: 'keyUp', ...base });
}
/** A letter key; with a modifier it carries no text, as on a real keyboard. */
export const letter = (b, ch, modifiers = 0) => press(b, ch, 'Key' + ch.toUpperCase(), ch.toUpperCase().charCodeAt(0), modifiers, modifiers ? undefined : ch);

/**
 * A pencil stroke across the canvas, inside the default drawing whatever the window: from the bench's own
 * window to 1280 x 800 and at 150 % (the drawing then spans x 383 to 810, y 301 to 436). It stays left of
 * x 600, where a scenario selects empty cells.
 */
export async function stroke(b) {
  await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 400, y: 330, button: 'none' });
  await sleep(300);
  await b.send('Input.dispatchMouseEvent', { type: 'mousePressed', x: 400, y: 330, button: 'left', buttons: 1, clickCount: 1 });
  for (let i = 1; i <= 12; i++) await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 400 + i * 15, y: 330 + i * 4, button: 'left', buttons: 1 });
  await b.send('Input.dispatchMouseEvent', { type: 'mouseReleased', x: 580, y: 378, button: 'left', clickCount: 1 });
  await sleep(500);
}

/** The folder as a site would hold it: in a sub-folder, never at the root. */
export const main = await serve(site, { prefix: '/some/sub-folder' });
/** These two answer 404 for the program, and for the glue script, until a scenario empties their `hidden`. */
const withoutProgram = await serve(site, { prefix: '/some/sub-folder', hidden: new Set([program.wasm]) });
const withoutGlue = await serve(site, { prefix: '/some/sub-folder', hidden: new Set([program.glue]) });
/** This one answers the program file with a few bytes that are not WebAssembly (the right content type, a broken file). */
const withBrokenProgram = await serve(site, { prefix: '/some/sub-folder', replaced: new Map([[program.wasm, Buffer.from('this is not WebAssembly')]]) });

// The names of the two files are the fingerprint of their bytes (the glue first, then the program),
// and the page names both of them, once each: a page that names another file loads another build.
{
  console.log('\n## the program files carry their fingerprint, and the page names them');
  const bytes = Buffer.concat([readFileSync(join(site, program.glue)), readFileSync(join(site, program.wasm))]);
  const expected = createHash('sha256').update(bytes).digest('hex').slice(0, 16);
  check('the fingerprint of the file names is the SHA-256 of the glue and the program', program.fingerprint === expected, `${program.fingerprint}, expected ${expected}`);
  const page = readFileSync(join(site, 'index.html'), 'utf8');
  const cited = [program.glue, program.wasm].map((name) => page.split(name).length - 1);
  check('index.html names the glue and the program, once each', cited.join() === '1,1', `${program.glue}: ${cited[0]}, ${program.wasm}: ${cited[1]}`);
}

/** Records every change of body[data-state] with what is displayed then, from before the page runs. */
const RECORDER = `(() => {
  window.__states = [];
  const snap = () => {
    const d = (id) => { const e = document.getElementById(id); return e ? getComputedStyle(e).display : 'absent'; };
    window.__states.push({ state: document.body && document.body.dataset.state, loading: d('loading'), canvas: d('asciitect_canvas') });
  };
  new MutationObserver(snap).observe(document, { attributes: true, subtree: true, attributeFilter: ['data-state'] });
  document.addEventListener('DOMContentLoaded', snap);
})()`;

/** Records every key press at the window, first in line, and whether its default action ended up prevented. */
const KEY_RECORDER = `(() => {
  window.__keys = [];
  addEventListener('keydown', (e) => {
    const rec = { key: e.key, ctrl: e.ctrlKey };
    window.__keys.push(rec);
    setTimeout(() => { rec.prevented = e.defaultPrevented; }, 0);
  }, true);
})()`;

/** The last key press the recorder saw, once its verdict on the default action is in. */
async function lastKey(b) {
  await sleep(100);
  return b.eval('window.__keys.at(-1) ?? null');
}

/**
 * One Edge process per scenario: a stray tab or a dead page cannot spoil the next one.
 * `run` receives the browser once the page is loaded; an exception fails the scenario.
 */
export async function scenario(name, { flags = [], inject = [], scriptsOff = false, server = main } = {}, run) {
  if (only && !name.includes(only)) return;
  scenariosRun++;
  console.log(`\n## ${name}`);
  const began = Date.now();
  let b;
  try {
    b = await Browser.launch({ flags });
    await b.openPage();
    for (const source of inject) await b.send('Page.addScriptToEvaluateOnNewDocument', { source });
    if (scriptsOff) await b.send('Emulation.setScriptExecutionDisabled', { value: true });
    await b.goto(`${server.url}/index.html`);
    await run(b);
  } catch (error) {
    check(`${name}: ran to the end`, false, String(error));
    if (b) console.log('   console:', JSON.stringify(noisy(b)));
  } finally {
    if (b) await b.close();
    console.log(`   (${((Date.now() - began) / 1000).toFixed(1)} s)`);
  }
}

await scenario('starts, draws, survives a reload and a resize', { inject: [RECORDER] }, async (b) => {
  await waitState(b, 'running');
  const states = await b.eval('window.__states');
  const first = states[0], last = states.at(-1);
  check('the loading text shows before the first frame', first.state === 'loading' && first.loading === 'flex', JSON.stringify(first));
  check('the loading text is gone once running', last.state === 'running' && last.loading === 'none', JSON.stringify(last));
  check('no message panel shows', (await panels(b)).length === 0, JSON.stringify(await panels(b)));
  check('the tab title is the window title', (await b.eval('document.title')) === 'Untitled - Asciitect', await b.eval('document.title'));
  check('the canvas shows and holds a WebGL 2 context', (await canvasDisplay(b)) === 'block' && (await b.eval(`document.getElementById('asciitect_canvas').getContext('webgl2') instanceof WebGL2RenderingContext`)));
  check('the console is silent: no error, no warning', noisy(b).length === 0, JSON.stringify(noisy(b)));
  const foreign = b.requests.filter((url) => !url.startsWith(main.url + '/') && !url.startsWith('data:'));
  check('the page asked only for its own files', foreign.length === 0 && b.requests.some((url) => url.endsWith('/' + program.wasm)), JSON.stringify(foreign));
  await stroke(b);
  check('a stroke puts the star in the tab title', (await b.eval('document.title')) === 'Untitled * - Asciitect', await b.eval('document.title'));
  // A smaller window: the software goes on.
  await b.send('Emulation.setDeviceMetricsOverride', { width: 900, height: 600, deviceScaleFactor: 1, mobile: false });
  await sleep(800);
  check('still running after a resize, console still silent', (await b.eval('document.body.dataset.state')) === 'running' && noisy(b).length === 0, JSON.stringify(noisy(b)));
  await b.send('Emulation.clearDeviceMetricsOverride');
  // F5: a clean new start, the drawing is gone. The drawing has a star, so the browser asks its own
  // confirmation first; `Page.reload` does not answer before that dialog is handled.
  // Every promise gets its handler at once: one that fails while the bench is looking elsewhere
  // must not end the bench as an unhandled rejection.
  const asked = b.waitFor('Page.javascriptDialogOpening', 15000).then((dialog) => dialog.type, () => 'none');
  const loaded = b.waitFor('Page.loadEventFired', 15000).then(() => 'loaded', () => 'no load');
  const reloading = b.send('Page.reload').then(() => 'sent', (error) => `failed: ${error.message}`);
  const kind = await asked;
  check('reloading a drawing with a star shows the confirmation of the browser', kind === 'beforeunload', kind);
  if (kind !== 'none') await b.send('Page.handleJavaScriptDialog', { accept: true });
  const reload = [await reloading, await loaded];
  check('the reload then goes through', reload[0] === 'sent' && reload[1] === 'loaded', reload.join(', '));
  await waitState(b, 'running');
  check('a reload starts again', (await b.eval('document.title')) === 'Untitled - Asciitect', await b.eval('document.title'));
  check('the console is still silent after the reload', noisy(b).length === 0, JSON.stringify(noisy(b)));
});

await scenario('a 150 % screen', { flags: ['--force-device-scale-factor=1.5'] }, async (b) => {
  await waitState(b, 'running');
  check('the screen really is at 150 %', (await b.eval('devicePixelRatio')) === 1.5, String(await b.eval('devicePixelRatio')));
  await stroke(b);
  check('a stroke lands on the canvas', (await b.eval('document.title')) === 'Untitled * - Asciitect', await b.eval('document.title'));
  check('the console is silent', noisy(b).length === 0, JSON.stringify(noisy(b)));
});

/** The page says it cannot run, instead of the software. */
async function unsupported(b) {
  check('the message replaces the software', JSON.stringify(await panels(b)) === JSON.stringify([MESSAGE]), JSON.stringify(await panels(b)));
  check('the canvas is hidden', (await canvasDisplay(b)) === 'none');
  check('nothing was thrown', !b.console.some((m) => m.level === 'exception'), JSON.stringify(noisy(b)));
}

// --disable-webgl2 removes WebGL 2 and leaves the older WebGL: this proves there is no fallback.
await scenario('a browser without WebGL 2', { flags: ['--disable-webgl2'], inject: [KEY_RECORDER] }, async (b) => {
  check('the older WebGL is there', await b.eval(`!!document.createElement('canvas').getContext('webgl')`));
  await waitState(b, 'unsupported');
  await unsupported(b);
  await letter(b, 'e', CTRL);
  const ctrlE = await lastKey(b);
  check('a page that cannot run gives Ctrl+E back to the browser', ctrlE?.key === 'e' && ctrlE.ctrl === true && ctrlE.prevented === false, JSON.stringify(ctrlE));
});

await scenario('JavaScript switched off', { scriptsOff: true }, async (b) => {
  await sleep(800);
  await unsupported(b);
});

// A browser that has no WebAssembly at all cannot run Asciitect, whatever its network does.
await scenario('a browser without WebAssembly', { inject: ['delete globalThis.WebAssembly;'] }, async (b) => {
  check('WebAssembly is really gone', (await b.eval('typeof WebAssembly')) === 'undefined');
  await waitState(b, 'unsupported');
  await unsupported(b);
});

/** The Reload button of the panel that shows (a panel carries its own), pressed as a person would. */
async function pressReload(b) {
  const loaded = b.waitFor('Page.loadEventFired', 15000);
  await b.eval(`[...document.querySelectorAll('.panel')].find((p) => getComputedStyle(p).display !== 'none').querySelector('.reload').click()`).catch(() => { /* the page went away under the call */ });
  await loaded;
}

/**
 * A file of the program that cannot be fetched is a failure of the network, not a browser that cannot
 * run Asciitect: the page says so, offers Reload, and the program starts once the file is back.
 */
async function failedThenReloaded(b, server) {
  await waitState(b, 'failed');
  const shown = await panels(b);
  check('the failure panel replaces the software', JSON.stringify(shown) === JSON.stringify([FAILED]), JSON.stringify(shown));
  check('the canvas is hidden', (await canvasDisplay(b)) === 'none');
  check('nothing was thrown', !b.console.some((m) => m.level === 'exception'), JSON.stringify(noisy(b)));
  server.hidden.clear();
  await pressReload(b);
  await waitState(b, 'running');
  check('Reload starts the software once the file is back', (await panels(b)).length === 0, JSON.stringify(await panels(b)));
}

await scenario('the program file is missing: the panel shows, Reload starts once it is back', { server: withoutProgram }, (b) => failedThenReloaded(b, withoutProgram));

await scenario('the glue script is missing: the panel shows, Reload starts once it is back', { server: withoutGlue }, (b) => failedThenReloaded(b, withoutGlue));

// The file arrives, but the browser cannot compile it: that is not the network (Reload would give the
// same file again), the browser cannot run Asciitect, and the page says so.
await scenario('a program the browser cannot compile', { server: withBrokenProgram }, async (b) => {
  await waitState(b, 'unsupported');
  await unsupported(b);
  check('the broken program file was fetched: the failure is the compiling, not the network', b.requests.some((url) => url.endsWith('/' + program.wasm)));
});

/**
 * Presses the Reload button that shows and tells which dialog the browser opened meanwhile: the
 * type of the first one, or 'none' when it opened none within 3 s. A dialog is accepted, so that the
 * page goes on. `reload` says whether the page then loaded again.
 */
async function reloadWatchingDialogs(b) {
  // Every promise gets its handler at once: one that fails while the bench is looking elsewhere
  // must not end the bench as an unhandled rejection.
  const asked = b.waitFor('Page.javascriptDialogOpening', 3000).then((dialog) => dialog.type, () => 'none');
  const loaded = pressReload(b).then(() => 'loaded', (error) => `not loaded: ${error.message}`);
  const dialog = await asked;
  if (dialog !== 'none') await b.send('Page.handleJavaScriptDialog', { accept: true });
  return { dialog, reload: await loaded };
}

// No input makes the shipped program fail. Its glue does hand over the module's exports when
// init() is called again: an allocation the browser cannot give then ends the program. Two requests
// of just under 2 GiB (the biggest a Rust layout can hold): a WebAssembly memory is 4 GiB at most, so
// the second one is refused whatever the machine, and the first is refused too where the machine
// cannot give 2 GiB. A request over isize::MAX (0xffffff00 is one) never reaches the allocator:
// wasm-bindgen refuses it before asking, and the page would not be told that memory ran short.
// A refused allocation ends in a trap, not a panic; the panic hook itself is proved once, by hand
// (plan, task 6).
await scenario('the program stops: the panel says it ran out of memory, Reload asks nothing and starts again', { inject: [KEY_RECORDER] }, async (b) => {
  await waitState(b, 'running');
  // An unsaved drawing: a page that was still running would ask before it is left.
  await stroke(b);
  check('a stroke puts the star in the tab title', (await b.eval('document.title')) === 'Untitled * - Asciitect', await b.eval('document.title'));
  await b.eval(`import('./${program.glue}').then(async (m) => { const wasm = await m.default(); setTimeout(() => { wasm.${allocator}(0x7fffffff, 1); wasm.${allocator}(0x7fffffff, 1); }, 0); return true; })`);
  await waitState(b, 'out-of-memory');
  check('the memory panel replaces the software', JSON.stringify(await panels(b)) === JSON.stringify([MEMORY]), JSON.stringify(await panels(b)));
  check('the canvas is hidden', (await canvasDisplay(b)) === 'none');
  await letter(b, 'e', CTRL);
  const ctrlE = await lastKey(b);
  check('a stopped page gives Ctrl+E back to the browser', ctrlE?.key === 'e' && ctrlE.ctrl === true && ctrlE.prevented === false, JSON.stringify(ctrlE));
  const { dialog, reload } = await reloadWatchingDialogs(b);
  check('Reload of a stopped page opens no confirmation of the browser', dialog === 'none', dialog);
  check('the page loads again', reload === 'loaded', reload);
  await waitState(b, 'running');
  check('Reload starts the software again', (await panels(b)).length === 0);
});

// A trap that is not about memory: the browser reports it as an uncaught WebAssembly.RuntimeError,
// and the page says only that Asciitect stopped.
await scenario('a trap that is not about memory shows the stop panel', {}, async (b) => {
  await waitState(b, 'running');
  await stroke(b);
  check('a stroke puts the star in the tab title', (await b.eval('document.title')) === 'Untitled * - Asciitect', await b.eval('document.title'));
  await b.eval(`setTimeout(() => { throw new WebAssembly.RuntimeError('unreachable'); })`);
  await waitState(b, 'stopped');
  check('the stop panel says that Asciitect stopped, not that it ran out of memory', JSON.stringify(await panels(b)) === JSON.stringify([STOPPED]), JSON.stringify(await panels(b)));
  check('the canvas is hidden', (await canvasDisplay(b)) === 'none');
  const { dialog, reload } = await reloadWatchingDialogs(b);
  check('Reload of a stopped page opens no confirmation of the browser', dialog === 'none', dialog);
  check('the page loads again', reload === 'loaded', reload);
  await waitState(b, 'running');
  check('Reload starts the software again', (await panels(b)).length === 0);
});

// The panic hook of the program shows the stop panel first, and the abort that follows reaches the page as a
// WebAssembly.RuntimeError. Even if the browser refused memory before, the panel the program chose stays.
await scenario('a stop the program announced is left as it is when its trap reaches the page', {}, async (b) => {
  await waitState(b, 'running');
  await b.eval(`setTimeout(() => { document.body.dataset.state = 'stopped'; window.asciitectOutOfMemory(); throw new WebAssembly.RuntimeError('unreachable'); })`);
  await sleep(500);
  check('the page is still stopped, not out of memory', (await b.eval('document.body.dataset.state')) === 'stopped', await b.eval('document.body.dataset.state'));
  check('the stop panel says that Asciitect stopped', JSON.stringify(await panels(b)) === JSON.stringify([STOPPED]), JSON.stringify(await panels(b)));
});

/**
 * Records every contextmenu event at the window, first in line (eframe stops its propagation at the
 * canvas, so only a capture listener on the window sees it), and whether its default action ended
 * up prevented.
 */
const MENU_RECORDER = `(() => {
  window.__menus = [];
  addEventListener('contextmenu', (e) => {
    const rec = {};
    window.__menus.push(rec);
    setTimeout(() => { rec.prevented = e.defaultPrevented; }, 0);
  }, true);
})()`;

// The right button draws with the right-click tool (the eraser unless chosen otherwise), and the
// browser's own menu never opens over the canvas. The mouse stays at one point from start to end,
// so the same cell is blank, then drawn by the left button, then erased by the right one.
await scenario('a right click erases and opens no menu', { inject: [MENU_RECORDER] }, async (b) => {
  await waitState(b, 'running');
  await sleep(500);
  // The Rectangle tool shows no preview under the pointer: the capture of the cell is the drawing
  // alone, and a click draws the one cell.
  await letter(b, 'u');
  const at = { x: 330, y: 299 };
  const cell = async () => createHash('sha1').update(await b.screenshot(null, { clip: { x: 318, y: 287, width: 24, height: 24, scale: 1 } })).digest('hex');
  const click = async (button, buttons) => {
    await b.send('Input.dispatchMouseEvent', { type: 'mousePressed', ...at, button, buttons, clickCount: 1 });
    await b.send('Input.dispatchMouseEvent', { type: 'mouseReleased', ...at, button, buttons: 0, clickCount: 1 });
  };
  await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', ...at, button: 'none' });
  await settled(b);
  const cellBlank = await cell();
  await click('left', 1);
  await settled(b);
  const cellDrawn = await cell();
  check('the left click draws a cell (the capture of the cell changes)', cellDrawn !== cellBlank);
  await click('right', 2);
  await settled(b);
  const cellErased = await cell();
  check('the right click erases it (the capture of the cell is the blank one again)', cellErased === cellBlank);
  await sleep(100);
  const menus = await b.eval('window.__menus');
  check('the right click reached the page as a contextmenu event', menus.length >= 1, JSON.stringify(menus));
  check('every contextmenu event had its default action prevented (no browser menu)', menus.length >= 1 && menus.every((m) => m.prevented === true), JSON.stringify(menus));
  const tabs = await strays(b);
  check('the right click opened no browser tab', tabs.length === 0, JSON.stringify(tabs));
  check('the console is silent', noisy(b).length === 0, JSON.stringify(noisy(b)));
});

/** The texts of the page: the key table it carries as data, and what each marked element shows. */
const TEXTS = `(() => {
  const table = JSON.parse(document.getElementById('texts').textContent);
  const shown = [...document.querySelectorAll('[data-i18n]')].map((e) => ({ key: e.dataset.i18n, text: e.textContent }));
  return { table, shown, lang: document.documentElement.lang };
})()`;
const placeholders = (text) => (text.match(/\{\w+\}/g) ?? []).sort().join(',');

/** The texts shown are the table's, in the language `lang` (or in English for any other browser language). */
async function textsAre(b, lang) {
  const { table, shown, lang: htmlLang } = await b.eval(TEXTS);
  const wrong = shown.filter((s) => s.text !== table[lang][s.key]).map((s) => `${s.key}: "${s.text}"`);
  check(`every marked text of the page reads in ${lang}`, shown.length > 0 && wrong.length === 0, JSON.stringify(wrong));
  check(`the page declares its language as ${lang}`, htmlLang === lang, htmlLang);
  return table;
}

await scenario('the banner sits above the canvas and opens the showcase in a new tab', {}, async (b) => {
  await waitState(b, 'running');
  const box = await b.eval(`(() => {
    const r = (e) => { const x = e.getBoundingClientRect(); return { top: x.top, height: x.height }; };
    const banner = document.getElementById('banner');
    const style = banner ? getComputedStyle(banner) : null;
    return { banner: banner ? r(banner) : null, canvas: r(document.getElementById('asciitect_canvas')), view: innerHeight,
             background: style?.backgroundColor, line: style ? style.borderBottomColor + ' ' + style.borderBottomWidth : null };
  })()`);
  check('the banner is 30 px high at the top', box.banner?.height === 30 && box.banner.top === 0, JSON.stringify(box.banner));
  check('the banner has the panels background and a bottom line', box.background === 'rgb(22, 27, 34)' && box.line === 'rgb(40, 48, 57) 1px', `${box.background} / ${box.line}`);
  check('the canvas starts under the banner and fills the rest', box.canvas.top >= 30 && box.canvas.height === box.view - 30, JSON.stringify(box.canvas));

  const links = await b.eval(`(() => {
    const info = (a) => ({ attr: a.getAttribute('href'), href: a.href, target: a.target, rel: a.rel, text: a.innerText.replace(/\\s+/g, ' ').trim() });
    const inBanner = [...document.querySelectorAll('#banner a')].map(info);
    const accent = getComputedStyle(document.querySelector('#banner a.download')).color;
    return { inBanner, accent, all: [...document.querySelectorAll('a')].map(info), base: location.href,
             screens: ['unsupported', 'stopped', 'failed'].map((id) => document.querySelectorAll('#' + id + ' a').length) };
  })()`);
  const showcase = new URL('../', links.base).href;
  check('the banner has a link to the showcase and a link to the download', links.inBanner.length === 2 && links.inBanner[0].attr === '../' && links.inBanner[1].attr === '../#download', JSON.stringify(links.inBanner));
  check('the links resolve to the showcase and its download section', links.inBanner[0]?.href === showcase && links.inBanner[1]?.href === showcase + '#download', JSON.stringify(links.inBanner.map((l) => l.href)));
  check('the showcase link carries the brand: the name and ONLINE', /^Asciitect\s*ONLINE$/.test(links.inBanner[0]?.text ?? ''), links.inBanner[0]?.text);
  check('the download link of the banner is in the accent colour', links.accent === 'rgb(88, 166, 255)', links.accent);
  check('the unsupported, the stopped and the failed screens each link to the download', links.screens.join() === '1,1,1', links.screens.join());
  const unsafe = links.all.filter((l) => l.target !== '_blank' || !/\bnoopener\b/.test(l.rel));
  check('every link opens in a new tab with noopener (a drawing is never lost)', links.all.length === 5 && unsafe.length === 0, JSON.stringify(unsafe));
  const tabs = await strays(b);
  check('no link was followed', tabs.length === 0, JSON.stringify(tabs));

  // The key table: both languages, the same keys, the same placeholders, and the page shows English here.
  const table = await textsAre(b, 'en');
  const keys = Object.keys(table.en).sort();
  check('the table has English and French with the same keys', JSON.stringify(Object.keys(table).sort()) === '["en","fr"]' && JSON.stringify(Object.keys(table.fr).sort()) === JSON.stringify(keys), JSON.stringify(Object.keys(table.fr)));
  const unmatched = keys.filter((k) => placeholders(table.en[k]) !== placeholders(table.fr[k]) || !table.en[k] || !table.fr[k]);
  check('no text is empty and both languages carry the same placeholders', unmatched.length === 0, JSON.stringify(unmatched));
  const wanted = ['banner.get', 'screen.loading', 'screen.unsupported', 'screen.stopped', 'screen.memory', 'screen.lost', 'screen.kept', 'screen.failed', 'screen.reload', 'screen.download'];
  check('the table holds the keys of the banner and of the screens', wanted.every((k) => keys.includes(k)), JSON.stringify(keys));

  // The banner stays on every screen, and the screens that stop the software carry their own link.
  const screens = {};
  for (const state of ['loading', 'unsupported', 'stopped', 'out-of-memory', 'failed']) {
    await b.eval(`document.body.dataset.state = '${state}'`);
    screens[state] = await b.eval(`(() => {
      const banner = document.getElementById('banner').getBoundingClientRect();
      const panel = [...document.querySelectorAll('.panel')].find((p) => getComputedStyle(p).display !== 'none').getBoundingClientRect();
      const link = [...document.querySelectorAll('.panel a')].find((a) => a.offsetParent !== null);
      return { banner: banner.height, panelTop: panel.top, link: link ? link.getAttribute('href') : null };
    })()`);
  }
  check('the banner shows on the loading, unsupported, stopped, out-of-memory and failed screens, above them', Object.values(screens).every((s) => s.banner === 30 && s.panelTop >= 30), JSON.stringify(screens));
  check('the unsupported, stopped, out-of-memory and failed screens show the download link, the loading one does not', screens.loading.link === null && ['unsupported', 'stopped', 'out-of-memory', 'failed'].every((state) => screens[state].link === '../#download'), JSON.stringify(screens));
  check('the console is silent', noisy(b).length === 0, JSON.stringify(noisy(b)));
});

// The browser language chooses the language: French starts with "fr", anything else is English.
await scenario('the banner speaks French when the browser does', { inject: [`Object.defineProperty(navigator, 'language', { get: () => 'fr-FR' })`] }, async (b) => {
  await waitState(b, 'running');
  await textsAre(b, 'fr');
  const banner = await b.eval(`[...document.querySelectorAll('#banner a')].map((a) => a.innerText.replace(/\\s+/g, ' ').trim())`);
  check('the banner reads in French', banner[1] === "Télécharger l'application →", JSON.stringify(banner));
  // The failure panel, shown as the page itself would show it, reads in French too.
  await b.eval(`document.body.dataset.state = 'failed'`);
  const failed = await panels(b);
  const wanted = "Asciitect n'a pas pu se charger. Vérifiez votre connexion, puis rechargez. Recharger Télécharger l'application de bureau →";
  check('the failure panel reads in French', JSON.stringify(failed) === JSON.stringify([wanted]), JSON.stringify(failed));
  // So do the two stop panels: the cause (stopped, or out of memory) and what it costs.
  await b.eval(`document.body.dataset.state = 'stopped'`);
  const stopped = await panels(b);
  const wantedStopped = "Asciitect s'est arrêté. Les modifications non enregistrées sont perdues. Recharger Télécharger l'application de bureau →";
  check('the stop panel reads in French', JSON.stringify(stopped) === JSON.stringify([wantedStopped]), JSON.stringify(stopped));
  await b.eval(`document.body.dataset.state = 'out-of-memory'`);
  const memory = await panels(b);
  const wantedMemory = "Asciitect a manqué de mémoire : ce dessin est trop grand pour le navigateur. Les modifications non enregistrées sont perdues. Recharger Télécharger l'application de bureau →";
  check('the memory panel reads in French', JSON.stringify(memory) === JSON.stringify([wantedMemory]), JSON.stringify(memory));
  // With a backup copy kept, the cost is not a loss: the drawing will be offered again.
  await b.eval(`document.body.dataset.backup = 'kept'`);
  const kept = await panels(b);
  const wantedKept = "Asciitect a manqué de mémoire : ce dessin est trop grand pour le navigateur. Rechargez : votre dessin vous sera proposé depuis sa dernière copie de secours. Recharger Télécharger l'application de bureau →";
  check('the memory panel with a backup reads in French', JSON.stringify(kept) === JSON.stringify([wantedKept]), JSON.stringify(kept));
  check('the console is silent', noisy(b).length === 0, JSON.stringify(noisy(b)));
});

// The language picked in the program's Settings wins over the browser's, and a change of it reaches the page.
await scenario('the page speaks the language stored in the settings, and follows a change', {
  inject: [`try { localStorage.setItem('asciitect-preferences', 'asciitect-preferences 1\\nlanguage fr\\n'); } catch {}`],
}, async (b) => {
  await waitState(b, 'running');
  await textsAre(b, 'fr');
  await b.eval(`window.asciitectSpeak('en')`);
  await textsAre(b, 'en');
  await b.eval(`window.asciitectSpeak('de')`);
  await textsAre(b, 'en');
  check('the console is silent', noisy(b).length === 0, JSON.stringify(noisy(b)));
});

/**
 * Where the timeline is in the window of the bench once it is open (A), read on a capture of it: the
 * number of frame 1, and the entry "Duplicate frame" of the menu a right click on it opens.
 */
const TIMELINE = { frame: { x: 342, y: 532 }, duplicate: { x: 399, y: 575 } };

await scenario("a right click on the timeline opens its menu, not the browser's", { inject: [MENU_RECORDER] }, async (b) => {
  await waitState(b, 'running');
  await sleep(500);
  const where = `at ${JSON.stringify(TIMELINE)}: has the layout moved? read TIMELINE again`;
  // A drawing of one frame shows the band folded to its layers: A opens the timeline.
  await letter(b, 'a');
  await sleep(300);
  const mouse = (type, at, button, buttons) => b.send('Input.dispatchMouseEvent', { type, ...at, button, ...(buttons === undefined ? {} : { buttons }), clickCount: type === 'mouseMoved' ? 0 : 1 });
  await mouse('mouseMoved', TIMELINE.frame, 'none');
  const hovered = await settled(b);
  await mouse('mousePressed', TIMELINE.frame, 'right', 2);
  await mouse('mouseReleased', TIMELINE.frame, 'right');
  const open = await settled(b);
  const menus = await b.eval('window.__menus');
  check("the browser's own menu is held back", menus.length === 1 && menus[0].prevented === true, JSON.stringify(menus));
  check('the menu of the frame shows (the picture changes)', open !== hovered, open !== hovered ? '' : where);
  await mouse('mouseMoved', TIMELINE.duplicate, 'none');
  await sleep(200);
  await mouse('mousePressed', TIMELINE.duplicate, 'left', 1);
  await mouse('mouseReleased', TIMELINE.duplicate, 'left');
  const starred = 'Untitled * - Asciitect';
  const title = await titleBecomes(b, starred);
  check('its entry Duplicate frame changes the drawing (star in the title)', title === starred, title === starred ? title : `${title} ${where}`);
  const tabs = await strays(b);
  check('no browser tab opened', tabs.length === 0, JSON.stringify(tabs));
  check('the console is silent', noisy(b).length === 0, JSON.stringify(noisy(b)));
});

const files = await fileScenarios({ scenario, check, noisy, press, letter, stroke, titleBecomes, waitState, main, CTRL, cli });

// The shortcuts of the table reach Asciitect and nothing else: without the page's key listener,
// F1 opens the browser's help site in a new tab and Ctrl+E goes to the address bar. F1 opens the
// help menu, whose first entry, chosen with Enter, is the list of shortcuts.
await scenario('the shortcuts stay in the page', { inject: [KEY_RECORDER] }, async (b) => {
  await waitState(b, 'running');
  await sleep(500);
  const initial = await settled(b);
  const plain = await files.still(b);
  await press(b, 'F1', 'F1', 112);
  check('F1 opens the help menu of Asciitect (the picture changes)', (await settled(b)) !== initial);
  const f1 = await lastKey(b);
  check('the page took F1 back from the browser (default action prevented)', f1?.key === 'F1' && f1.prevented === true, JSON.stringify(f1));
  const f1Tabs = await strays(b);
  check('F1 opened no browser tab', f1Tabs.length === 0, JSON.stringify(f1Tabs));
  // The search field of the help takes the focus on its first frame: eframe moves the DOM focus from the
  // canvas to its hidden input, and gives it back when the window closes. A key sent while the focus is
  // between the two can be lost, so the bench waits for each side of the hand-over before it goes on.
  const focusOn = async (wanted) => {
    let now;
    for (let i = 0; i < 50; i++) {
      now = await b.eval(`(() => { const a = document.activeElement; return a ? (a.id || a.tagName) : ''; })()`);
      if (now === wanted) break;
      await sleep(100);
    }
    return now;
  };
  // Enter chooses the first entry of the menu: the list of shortcuts, with its search field.
  await press(b, 'Enter', 'Enter', 13);
  const field = await focusOn('INPUT');
  check('the search field of the help has the focus (the hidden input of eframe)', field === 'INPUT', field);
  await press(b, 'Escape', 'Escape', 27);
  const canvasFocus = await focusOn('asciitect_canvas');
  check('Escape gives the focus back to the canvas', canvasFocus === 'asciitect_canvas', canvasFocus);
  const closed = await files.still(b);
  check('Escape closes it (the first picture is back)', files.within(closed, plain),
    `focus ${canvasFocus}, state ${await b.eval('document.body.dataset.state')}, ${closed.length} pictures`);
  await letter(b, 'e', CTRL);
  check('Ctrl+E opens the export dialog (the picture changes)', (await settled(b)) !== initial);
  const ctrlE = await lastKey(b);
  check('the page took Ctrl+E back from the browser (default action prevented)', ctrlE?.key === 'e' && ctrlE.ctrl === true && ctrlE.prevented === true, JSON.stringify(ctrlE));
  await press(b, 'Escape', 'Escape', 27);
  await settled(b);
  await stroke(b);
  check('a stroke puts the star in the tab title', (await b.eval('document.title')) === 'Untitled * - Asciitect', await b.eval('document.title'));
  await letter(b, 'z', CTRL);
  const undone = await titleBecomes(b, 'Untitled - Asciitect');
  check('Ctrl+Z undoes it (no star)', undone === 'Untitled - Asciitect', undone);
  await letter(b, 'y', CTRL);
  const redone = await titleBecomes(b, 'Untitled * - Asciitect');
  check('Ctrl+Y redoes it (star)', redone === 'Untitled * - Asciitect', redone);
  // Plain letters still choose a tool: each of the eight gives its own picture.
  const seen = new Set();
  for (const ch of ['b', 'e', 'o', 'u', 'g', 'i', 'm', 't']) { await letter(b, ch); await sleep(300); seen.add(await settled(b)); }
  check('the eight tool letters give eight pictures', seen.size === 8, String(seen.size));
  check('the console is silent', noisy(b).length === 0, JSON.stringify(noisy(b)));
});
// The bench cannot read the selection itself (nothing in the program exists for it): it reads the blue
// of its outline, drawn along the cell edges in the theme's blue with light ants walking on it, from
// the pixels of a capture.
const BLUE_PIXELS = (data) => `(async () => {
  const bitmap = await createImageBitmap(await (await fetch('data:image/png;base64,${data}')).blob());
  const canvas = new OffscreenCanvas(bitmap.width, bitmap.height);
  const context = canvas.getContext('2d');
  context.drawImage(bitmap, 0, 0);
  const { data: px } = context.getImageData(0, 0, bitmap.width, bitmap.height);
  let n = 0;
  // The blue of the outline, and the light ants that walk on it (the theme's text colour).
  const blue = (i) => Math.abs(px[i] - 88) < 30 && Math.abs(px[i + 1] - 166) < 30 && px[i + 2] > 225;
  const ant = (i) => Math.abs(px[i] - 230) < 12 && Math.abs(px[i + 1] - 237) < 12 && Math.abs(px[i + 2] - 243) < 12;
  for (let i = 0; i < px.length; i += 4) if (blue(i) || ant(i)) n++;
  return n;
})()`;
/** How many pixels of the capture of `clip` are the blue of the selection outline. */
async function bluePixels(b, clip) {
  const png = await b.screenshot(null, { clip: { ...clip, scale: 1 } });
  return b.eval(BLUE_PIXELS(png.toString('base64')));
}

// A lasso, then a second loop with Alt held takes a part off the selection; Edge must not take the
// focus for its menu bar on Alt, so the key that follows still reaches the page.
await scenario('a lasso with Alt removes a part, and the keys still reach the page', { inject: [KEY_RECORDER] }, async (b) => {
  await waitState(b, 'running');
  await sleep(500);
  const ALT = 1;
  const loop = async (cx, cy, r, modifiers) => {
    const at = (i) => ({ x: Math.round(cx + r * Math.cos((i / 16) * 2 * Math.PI)), y: Math.round(cy + r * Math.sin((i / 16) * 2 * Math.PI)) });
    await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', ...at(0), button: 'none', modifiers });
    await sleep(200);
    await b.send('Input.dispatchMouseEvent', { type: 'mousePressed', ...at(0), button: 'left', buttons: 1, clickCount: 1, modifiers });
    for (let i = 1; i <= 16; i++) await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', ...at(i), button: 'left', buttons: 1, modifiers });
    await b.send('Input.dispatchMouseEvent', { type: 'mouseReleased', ...at(16), button: 'left', buttons: 0, clickCount: 1, modifiers });
    await sleep(300);
  };
  // The box that holds the right part of the first loop, which the second loop will bite into.
  const bite = { x: 450, y: 278, width: 90, height: 100 };
  await letter(b, 'q');
  await sleep(300);
  await settled(b);
  const none = await bluePixels(b, bite);
  await loop(420, 328, 80, 0);
  await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 900, y: 700, button: 'none' });
  const first = await settled(b);
  const outlined = await bluePixels(b, bite);
  check('a lasso loop puts a blue outline on the drawing', outlined > none + 20, `${none} blue pixels before, ${outlined} after`);
  // Two probes tell Alt from a plain loop. The left arc of the first loop (its edge is near x 340 to
  // 350 there) keeps its blue unless the second loop replaces the selection. The part of the second
  // loop outside the first (its right edge is near x 537 to 545 there) gets an outline if the loop
  // adds or replaces, none if it takes a part off.
  const leftArc = { x: 325, y: 288, width: 55, height: 80 };
  const outside = { x: 505, y: 303, width: 50, height: 50 };
  const arcBefore = await bluePixels(b, leftArc);
  const outsideBefore = await bluePixels(b, outside);
  // Alt goes down as a real key, then the mouse carries it, then it goes up.
  const alt = { key: 'Alt', code: 'AltLeft', windowsVirtualKeyCode: 18, nativeVirtualKeyCode: 18 };
  await b.send('Input.dispatchKeyEvent', { type: 'rawKeyDown', ...alt, modifiers: ALT });
  await loop(500, 328, 45, ALT);
  await b.send('Input.dispatchKeyEvent', { type: 'keyUp', ...alt, modifiers: 0 });
  await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 900, y: 700, button: 'none' });
  const second = await settled(b);
  const bitten = await bluePixels(b, bite);
  check('the loop with Alt changes the selection (the picture changes)', second !== first);
  check('the loop with Alt cuts into the outline (more blue edge where the part was taken off)', bitten > outlined + 20, `${outlined} blue pixels before, ${bitten} after`);
  const arcAfter = await bluePixels(b, leftArc);
  const outsideAfter = await bluePixels(b, outside);
  check('the loop with Alt keeps the left arc of the first loop (a plain loop would replace it)', arcBefore > 20 && arcAfter > 20,
    `${arcBefore} blue pixels before, ${arcAfter} after`);
  check('the loop with Alt outlines nothing outside the first loop (a plain loop would)', outsideAfter <= outsideBefore + 4,
    `${outsideBefore} blue pixels before, ${outsideAfter} after`);
  await letter(b, 'b');
  const tool = await settled(b);
  const key = await lastKey(b);
  check('the key B after Alt reached the page', key?.key === 'b', JSON.stringify(key));
  check('the key B chose the pencil (the picture changes)', tool !== second);
  const focus = await b.eval(`(() => { const a = document.activeElement; return a ? (a.id || a.tagName) : ''; })()`);
  check('the canvas still has the focus after Alt', focus === 'asciitect_canvas', focus);
  const tabs = await strays(b);
  check('Alt opened no browser tab', tabs.length === 0, JSON.stringify(tabs));
  check('the console is silent', noisy(b).length === 0, JSON.stringify(noisy(b)));
});
// A key changed in the shortcut editor, reached with the keyboard alone, is the one the page knows
// after a reload: the preferences are kept by the browser. The bench cannot read the tool, so it reads
// the picture: the pencil is the tool at the start, U chooses another one (the picture changes), and
// the new key brings the pencil back (the first picture again).
await scenario('a changed shortcut survives a reload', {}, async (b) => {
  await waitState(b, 'running');
  await sleep(500);
  const focusOn = async (wanted) => {
    let now;
    for (let i = 0; i < 50; i++) {
      now = await b.eval(`(() => { const a = document.activeElement; return a ? (a.id || a.tagName) : ''; })()`);
      if (now === wanted) break;
      await sleep(100);
    }
    return now;
  };
  // F1 opens the help menu, Enter chooses the list of shortcuts, three Tabs (Close, Mouse, Customize...) and Enter open the editor.
  await press(b, 'F1', 'F1', 112);
  await settled(b);
  await press(b, 'Enter', 'Enter', 13);
  check('the sheet has the focus in its search field', (await focusOn('INPUT')) === 'INPUT');
  for (let i = 0; i < 3; i++) { await press(b, 'Tab', 'Tab', 9); await sleep(150); }
  await press(b, 'Enter', 'Enter', 13);
  await settled(b);
  // The editor opens on its search field: Pencil alone is listed, then the search, three filters and the slot are four Tabs.
  for (const ch of 'pencil') { await letter(b, ch); await sleep(60); }
  await settled(b);
  for (let i = 0; i < 4; i++) { await press(b, 'Tab', 'Tab', 9); await sleep(150); }
  await press(b, 'Enter', 'Enter', 13);
  await sleep(200);
  await letter(b, 'y');
  await settled(b);
  await press(b, 'Escape', 'Escape', 27);
  // The program keeps its settings a second after the last change: the reload waits until the browser holds the new key.
  let kept = '';
  for (let i = 0; i < 50 && !kept.includes('shortcut pencil'); i++) { await sleep(100); kept = (await b.eval(`localStorage.getItem('asciitect-preferences') ?? ''`)) ?? ''; }
  check('the browser keeps the new key of the pencil', kept.includes('shortcut pencil'), kept.slice(-120));
  const canvasFocus = await focusOn('asciitect_canvas');
  check('closing the editor gives the focus back to the canvas', canvasFocus === 'asciitect_canvas', canvasFocus);
  const tabs = await strays(b);
  check('no Tab key left the page', tabs.length === 0, JSON.stringify(tabs));
  const loaded = b.waitFor('Page.loadEventFired', 15000).then(() => 'loaded', () => 'no load');
  await b.send('Page.reload');
  check('the page loads again with no confirmation (nothing was drawn)', (await loaded) === 'loaded');
  await waitState(b, 'running');
  await sleep(500);
  const pencil = await settled(b);
  await letter(b, 'u');
  const other = await settled(b);
  check('U chooses another tool (the picture changes)', other !== pencil);
  await letter(b, 'y');
  const again = await settled(b);
  check('Y, set before the reload, chooses the pencil again (the first picture is back)', again === pencil);
  await letter(b, 'u');
  await settled(b);
  await letter(b, 'b');
  const old = await settled(b);
  check('B, the key it replaced, no longer does', old === other);
  check('the console is silent', noisy(b).length === 0, JSON.stringify(noisy(b)));
});
await backupScenarios({ scenario, check, stroke, titleBecomes, waitState, main, panels, MEMORY_KEPT, program, allocator, ...files });

main.close(); withoutProgram.close(); withoutGlue.close(); withBrokenProgram.close();
if (scenariosRun === 0) check(`some scenario matches --only "${only}"`, false, 'none ran');
console.log(`\n${failures === 0 ? 'ALL CHECKS PASSED' : failures + ' CHECK(S) FAILED'}`);
process.exit(failures === 0 ? 0 : 1);
