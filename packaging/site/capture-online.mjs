// Captures the online application for the showcase page: the page built by packaging/build-web.ps1,
// served locally in a sub-folder as a site would hold it, in a headless Edge at 1280x800 (English),
// with a project opened through the page's own file chooser (Ctrl+O), then one screenshot.
//   node capture-online.mjs <folder built by build-web.ps1> <project.asciitect> <out.png>
// The picture shows the real page: the banner above the editor included. Node 22 or later, no
// dependency; the browser driver is the one of the browser bench (packaging/web-bench/cdp.mjs).
// Only Ctrl+O is sent: Ctrl+C, Ctrl+X and Ctrl+V would write the real clipboard of the machine.
import { createHash } from 'node:crypto';
import { existsSync, readFileSync, statSync } from 'node:fs';
import { createServer } from 'node:http';
import { basename, extname, join, resolve } from 'node:path';
import { Browser, abortAll, sleep } from '../web-bench/cdp.mjs';
import { webProgram } from '../web-bench/web-folder.mjs';

const [webArg, projectArg, outArg] = process.argv.slice(2);
if (!webArg || !projectArg || !outArg) {
  console.error('usage: node capture-online.mjs <web folder> <project.asciitect> <out.png>');
  process.exit(2);
}
const web = resolve(webArg);
const project = resolve(projectArg);
const out = resolve(outArg);
// The program has a fingerprinted name: webProgram() finds it, and refuses a folder that holds none or several.
try { webProgram(web); } catch (error) { console.error(`capture-online: ${error.message}`); process.exit(2); }
if (!existsSync(project)) { console.error(`capture-online: the project is missing: ${project}`); process.exit(2); }
const WIDTH = 1280;
const HEIGHT = 800;
const CTRL = 2;
const TYPES = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.wasm': 'application/wasm', '.txt': 'text/plain' };

// A hung browser must not hang the build: its Edge is killed first (ending node does not end it).
setTimeout(() => { console.error('capture-online: no picture after 2 minutes'); abortAll(); process.exit(1); }, 120000).unref();
process.on('exit', abortAll);
process.on('SIGINT', () => { abortAll(); process.exit(1); });

/** Serves `web` on 127.0.0.1 under /some/sub-folder only. */
function serve(prefix) {
  const server = createServer((req, res) => {
    const path = decodeURIComponent(new URL(req.url, 'http://x').pathname);
    const inside = path.startsWith(prefix + '/') ? path.slice(prefix.length + 1) : null;
    const file = inside === null ? null : join(web, inside === '' ? 'index.html' : inside);
    if (!file || !file.startsWith(web) || !existsSync(file) || !statSync(file).isFile()) {
      res.writeHead(404); res.end('not found'); return;
    }
    res.writeHead(200, { 'content-type': TYPES[extname(file)] ?? 'application/octet-stream', 'cache-control': 'no-store' });
    res.end(readFileSync(file));
  });
  return new Promise((ok) => server.listen(0, '127.0.0.1', () => ok({ url: `http://127.0.0.1:${server.address().port}${prefix}`, close: () => server.close() })));
}

/** Waits until `predicate` (evaluated in the page) is true; the error says what the page was instead. */
async function until(b, predicate, what, ms = 20000) {
  let seen;
  for (const t0 = Date.now(); Date.now() - t0 < ms; await sleep(100)) {
    try { seen = await b.eval(predicate); } catch { /* page not ready */ }
    if (seen === true) return;
  }
  throw new Error(`${what}: not reached after ${ms} ms (last value ${JSON.stringify(seen)})`);
}

const server = await serve('/some/sub-folder');
let browser;
try {
  browser = await Browser.launch();
  await browser.openPage();
  await browser.send('Emulation.setDeviceMetricsOverride', { width: WIDTH, height: HEIGHT, deviceScaleFactor: 1, mobile: false });
  // The file chooser the page opens (Ctrl+O) is answered with the project, as a person would pick it.
  let chosen = false;
  browser.handlers.push((m) => {
    if (m.method !== 'Page.fileChooserOpened') return;
    browser.send('DOM.setFileInputFiles', { files: [project], backendNodeId: m.params.backendNodeId }).then(() => { chosen = true; });
  });
  await browser.send('Page.setInterceptFileChooserDialog', { enabled: true });
  await browser.goto(`${server.url}/index.html`);
  await until(browser, `document.body.dataset.state === 'running'`, 'the editor running');
  await sleep(500);

  const key = { key: 'o', code: 'KeyO', windowsVirtualKeyCode: 79, nativeVirtualKeyCode: 79, modifiers: CTRL };
  await browser.send('Input.dispatchKeyEvent', { type: 'rawKeyDown', ...key });
  await browser.send('Input.dispatchKeyEvent', { type: 'keyUp', ...key });
  const name = basename(project, extname(project));
  await until(browser, `document.title === ${JSON.stringify(`${name} — Asciitect`)}`, `the title "${name} — Asciitect"`);
  if (!chosen) throw new Error('the title changed but the file chooser was never answered');

  // egui repaints on demand and animates: take the picture once it stopped changing.
  const view = { x: 0, y: 0, width: WIDTH, height: HEIGHT };
  const hash = async () => createHash('sha1').update(await browser.screenshot(null, { clip: view })).digest('hex');
  let last = await hash();
  for (let i = 0; i < 25; i++) {
    await sleep(150);
    const now = await hash();
    if (now === last) break;
    last = now;
  }
  const png = await browser.screenshot(out, { clip: view });
  const [w, h] = [png.readUInt32BE(16), png.readUInt32BE(20)];
  if (w !== WIDTH || h !== HEIGHT) throw new Error(`the picture is ${w}x${h}, expected ${WIDTH}x${HEIGHT}`);
  const noisy = browser.console.filter((m) => /warn|error|exception/.test(m.level));
  if (noisy.length) console.error(`capture-online: the page wrote to the console: ${JSON.stringify(noisy)}`);
  console.log(`capture-online: ${out} (${w}x${h}, ${png.length} bytes)`);
} catch (error) {
  console.error(`capture-online: ${error.message}`);
  process.exitCode = 1;
} finally {
  if (browser) await browser.close();
  server.close();
}
