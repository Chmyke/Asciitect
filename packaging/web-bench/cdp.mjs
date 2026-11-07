// A dependency-free Chrome DevTools Protocol client for Node 22 or later (built-in WebSocket).
// Launches a headless Edge with a throwaway profile, attaches to one page, and records what the
// page writes to the console and which addresses it asks for.
import { spawn, spawnSync } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

export const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

const EDGE_CANDIDATES = [
  'C:\\Program Files (x86)\\Microsoft\\Edge\\Application\\msedge.exe',
  'C:\\Program Files\\Microsoft\\Edge\\Application\\msedge.exe',
];

/** Browsers launched and not yet closed: the bench kills them all if it must stop in a hurry. */
const alive = new Set();
export const abortAll = () => [...alive].forEach((b) => b.abort());

export class Browser {
  static async launch({ flags = [] } = {}) {
    const exe = EDGE_CANDIDATES.find(existsSync);
    if (!exe) throw new Error('Microsoft Edge is required for the browser bench.');
    const profile = mkdtempSync(join(tmpdir(), 'asciitect-bench-'));
    const args = [
      '--headless=new', '--remote-debugging-port=0', `--user-data-dir=${profile}`,
      // English whatever the language of the machine: the page chooses its texts from navigator.language.
      '--no-first-run', '--no-default-browser-check', '--window-size=1280,800', '--lang=en-US', ...flags, 'about:blank',
    ];
    const browser = new Browser(spawn(exe, args, { stdio: 'ignore' }), profile);
    try {
      const portFile = join(profile, 'DevToolsActivePort');
      // The file can show before Edge has finished writing it, still locked (EBUSY) or with its
      // first line only: it is read again until it holds the port and the path.
      let port, path, lastError;
      for (let i = 0; i < 100 && !(port && path); i++) {
        if (existsSync(portFile)) {
          try {
            [port, path] = readFileSync(portFile, 'utf8').trim().split(/\r?\n/);
          } catch (error) {
            lastError = error;
          }
        }
        if (!(port && path)) await sleep(100);
      }
      if (!(port && path)) throw new Error(`Edge did not open a debugging port${lastError ? `: ${lastError.message}` : ''}`);
      await browser.connect(`ws://127.0.0.1:${port}${path}`);
    } catch (error) {
      browser.abort(); // no Edge process and no profile folder may outlive a failed launch
      throw error;
    }
    return browser;
  }

  constructor(child, profile) {
    this.child = child; this.profile = profile; alive.add(this);
    this.nextId = 1; this.pending = new Map(); this.handlers = [];
    /** Console entries of the page: { level, text }. Graphics errors come as warnings. */
    this.console = [];
    /** Every address the page asked for. */
    this.requests = [];
  }

  connect(url) {
    return new Promise((resolve, reject) => {
      this.ws = new WebSocket(url);
      this.ws.onopen = resolve;
      this.ws.onerror = () => reject(new Error('websocket error'));
      this.ws.onmessage = (event) => {
        const msg = JSON.parse(event.data);
        if (msg.id) {
          const p = this.pending.get(msg.id); this.pending.delete(msg.id);
          if (msg.error) p.reject(new Error(`${p.method}: ${msg.error.message}`)); else p.resolve(msg.result);
        } else {
          this.record(msg);
          for (const h of this.handlers) h(msg);
        }
      };
    });
  }

  record(msg) {
    const p = msg.params;
    if (msg.method === 'Runtime.consoleAPICalled') {
      this.console.push({ level: p.type, text: p.args.map((a) => a.value ?? a.description ?? '').join(' ') });
    } else if (msg.method === 'Runtime.exceptionThrown') {
      const d = p.exceptionDetails;
      this.console.push({ level: 'exception', text: d.exception?.description ?? d.text });
    } else if (msg.method === 'Log.entryAdded') {
      this.console.push({ level: 'log:' + p.entry.level, text: p.entry.text + (p.entry.url ? ` (${p.entry.url})` : '') });
    } else if (msg.method === 'Network.requestWillBeSent') {
      this.requests.push(p.request.url);
    }
  }

  send(method, params = {}, sessionId = this.sessionId) {
    const id = this.nextId++;
    return new Promise((resolve, reject) => {
      this.pending.set(id, { resolve, reject, method });
      this.ws.send(JSON.stringify({ id, method, params, ...(sessionId ? { sessionId } : {}) }));
    });
  }

  /** Waits for the first event named `method` after this call. */
  waitFor(method, timeout = 10000) {
    return new Promise((resolve, reject) => {
      const t = setTimeout(() => reject(new Error(`timeout waiting for ${method}`)), timeout);
      const h = (msg) => {
        if (msg.method !== method) return;
        clearTimeout(t); this.handlers = this.handlers.filter((x) => x !== h); resolve(msg.params);
      };
      this.handlers.push(h);
    });
  }

  async openPage() {
    const { targetId } = await this.send('Target.createTarget', { url: 'about:blank' }, undefined);
    const { sessionId } = await this.send('Target.attachToTarget', { targetId, flatten: true }, undefined);
    this.sessionId = sessionId; this.targetId = targetId;
    await Promise.all([this.send('Runtime.enable'), this.send('Log.enable'), this.send('Page.enable'), this.send('Network.enable')]);
    // A background target reports a hidden, unfocused document: eframe then skips its frames and ignores keys.
    await this.send('Emulation.setFocusEmulationEnabled', { enabled: true });
    await this.send('Page.bringToFront');
  }

  async goto(url) {
    const loaded = this.waitFor('Page.loadEventFired', 30000).catch(() => {});
    const nav = await this.send('Page.navigate', { url });
    if (nav.errorText) throw new Error(`cannot open ${url}: ${nav.errorText}`);
    await loaded;
  }

  /** Evaluates an expression in the page, awaits a promise, returns the value. */
  async eval(expression) {
    const r = await this.send('Runtime.evaluate', { expression, returnByValue: true, awaitPromise: true });
    if (r.exceptionDetails) throw new Error('eval: ' + (r.exceptionDetails.exception?.description ?? r.exceptionDetails.text));
    return r.result.value;
  }

  /** A PNG of the page (or of `clip`), written to `path` when one is given. */
  async screenshot(path, { clip } = {}) {
    const { data } = await this.send('Page.captureScreenshot', { format: 'png', ...(clip ? { clip: { scale: 1, ...clip } } : {}) });
    const png = Buffer.from(data, 'base64');
    if (path) writeFileSync(path, png);
    return png;
  }

  async close() {
    try { await this.send('Browser.close', {}, undefined); } catch { /* already gone */ }
    try { this.ws.close(); } catch { /* ignore */ }
    await sleep(500);
    try { this.child.kill(); } catch { /* ignore */ }
    await sleep(500);
    try { rmSync(this.profile, { recursive: true, force: true }); } catch { /* a locked profile is harmless */ }
    alive.delete(this);
  }

  /** Stops at once, without waiting for the browser to answer: kills Edge with its helper processes and removes the profile. */
  abort() {
    alive.delete(this);
    try { this.ws?.close(); } catch { /* ignore */ }
    // On Windows, killing the launcher does not kill the processes it started: kill the whole tree.
    // Only while the launcher is still running: once it is gone its process id may belong to another program.
    if (this.child.pid && this.child.exitCode === null && this.child.signalCode === null) spawnSync('taskkill', ['/PID', String(this.child.pid), '/T', '/F'], { stdio: 'ignore' });
    // The killed processes need a moment to let go of the folder: try again for a few seconds.
    for (let i = 0; i < 25; i++) {
      try { rmSync(this.profile, { recursive: true, force: true }); break; } catch { Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 200); }
    }
  }
}
