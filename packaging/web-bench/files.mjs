// The scenarios of the bench that open, save and export files in the page.
// bench.mjs calls fileScenarios() with its own helpers; nothing here runs on import.
//
// What is read, and how: the same rules as bench.mjs (the tab title, the picture, the console, the
// page's own state) plus what the browser itself reports: the files it downloaded (Browser.download*
// events), the file chooser it was asked to open (Page.fileChooserOpened) and its confirmation before
// a page is left (Page.javascriptDialogOpening). Nothing in the program exists for this bench.
// A downloaded file goes to a folder of its own, removed when the scenario ends. Never Ctrl+C, Ctrl+X
// or Ctrl+V here: press() refuses them.
//
// HOW THE BENCH NAMES WHAT IT PRESSES
// A key shortcut is always preferred (Ctrl+S, Ctrl+O, Ctrl+E, Enter, Escape, typing). The buttons
// that have none are reached by the keyboard focus of egui, which works in a page (the page has no
// accessibility tree to ask: eframe does not give one to the web): Tab and Shift+Tab move the focus
// between the widgets of the window that is open (a modal window keeps the focus inside itself and
// the focus wraps around; a greyed button is skipped), Space presses the focused button. A window
// that sits in the middle of the screen moves with the height of its content (the Export button of
// the GIF window moves by 47 points when its preview appears), so the bench never aims at a pixel
// there.
// A button is named by its place among the stops of its window, counted from the first stop
// (`start`) or from the last (`end`, 0 = the last), whichever does not move when the options between
// them change: the Export and Cancel buttons are always the last two, the format tabs always the
// first three. These places are the tables WINDOWS below: the one place to edit when a window gains
// or loses a button. Every press is followed by a check of its effect that names the button, so a
// table that is out of date fails with "<button>: <what did not happen>", never by passing quietly.
// Opening the file chooser of the browser takes the focus away from the page: the page forgets where
// it was (see `focusLost`).
// The one place the focus cannot reach is the Fonts button of the side panel: it is the 109th stop of
// the page, behind the whole palette, and moves with every swatch. It is clicked at a position
// (CLICKS below), in a window of a size fixed by the bench, and its effect is checked right away.
//
// HOW PICTURES ARE COMPARED
// The page is never drawn twice to the exact pixel (a few pixels of the colour picker change from one
// load to the next, or once a window has come and gone), so two pictures are the same when at most
// SAME_PIXELS pixels differ. A spinner, a progress text or a focus ring change far more than that.
// Pictures of two different loads of the page are never compared.

import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { inflateSync } from 'node:zlib';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { sleep } from './cdp.mjs';

const REPO = resolve(dirname(fileURLToPath(import.meta.url)), '..', '..');
/** The test projects (tracked by git) and the outline font the exports are compared on. */
export const SAMPLE = join(REPO, 'packaging', 'sample.asciitect');
export const ANIMATION = join(REPO, 'packaging', 'web-bench', 'animation.asciitect');
export const OUTLINE_FONT = join(REPO, 'crates', 'asciitect_io', 'assets', 'Abel-Regular.ttf');

const start = (n) => ({ start: n });
const end = (n) => ({ end: n });
/** Fonts of the built-in library: the Import button comes after them and the Open button. */
const BUILT_IN_FONTS = 2;

/**
 * The buttons of each window that has no key shortcut, by their place in the focus order.
 * Place `start(n)`: n stops after the first one; `end(n)`: n stops before the last one.
 */
const WINDOWS = {
  // Stops: PNG, GIF, TXT, (the options of the chosen format), Export, Cancel. Export is greyed (and
  // skipped by Tab) while a GIF is being prepared: the bench waits for the picture to be still.
  export: { 'PNG tab': start(0), 'GIF tab': start(1), 'TXT tab': start(2), Export: end(1), Cancel: end(0) },
  // Stops: Name, Download (greyed, hence skipped, while the name is refused), Cancel.
  save: { Download: start(1), Cancel: end(0) },
  // Stops: the built-in fonts, Open, Import, Export, (the settings of an import), Apply font, Cancel.
  fonts: {
    'Import TTF / OTF': start(BUILT_IN_FONTS + 1),
    'Export .asciifont': start(BUILT_IN_FONTS + 2),
    'Apply font': end(1),
    Cancel: end(0),
  },
};

/**
 * The buttons that can only be clicked, by position, in the window of VIEWPORT. Read on a capture of
 * the page at that size. What makes them move: the size of the window (the side panel is as wide as
 * GLYPHS_WIDTH in layout.rs, at the right edge), the height of the top bar and of the tab row above
 * the button, the spacing and font of the theme.
 */
const VIEWPORT = { width: 1280, height: 800 };
const FONTS_BUTTON = 'Fonts button of the side panel';
const CLICKS = {
  [FONTS_BUTTON]: { x: 1045, y: 99 },
};

export async function fileScenarios(kit) {
  const { scenario, check, noisy, press, letter, titleBecomes, waitState, stroke, main, CTRL, cli } = kit;
  const folders = [];
  process.on('exit', () => folders.forEach((f) => { try { rmSync(f, { recursive: true, force: true }); } catch { /* best effort */ } }));

  const same = (a, b) => readFileSync(a).equals(readFileSync(b));
  const run = (...args) => spawnSync(cli, args, { encoding: 'utf8' });
  const key = (b, name, code, vk) => press(b, name, code, vk).then(() => sleep(200));
  const enter = (b) => key(b, 'Enter', 'Enter', 13);
  const escape = (b) => key(b, 'Escape', 'Escape', 27);
  const backspace = (b) => key(b, 'Backspace', 'Backspace', 8);
  const ctrl = async (b, ch) => { await letter(b, ch, CTRL); await sleep(300); };
  const TYPED = { '/': ['Slash', 191], '-': ['Minus', 189], '.': ['Period', 190] };
  async function typeText(b, text) {
    for (const ch of text) {
      const [code, vk] = TYPED[ch] ?? [/\d/.test(ch) ? 'Digit' + ch : 'Key' + ch.toUpperCase(), ch.toUpperCase().charCodeAt(0)];
      await press(b, ch, code, vk, 0, ch);
      await sleep(120);
    }
    await sleep(200);
  }

  // PICTURES. A picture is the page at half size, decoded. Two pictures are the same when at most
  // SAME_PIXELS of their pixels differ by more than SAME_LEVEL: the page is not drawn twice to the
  // exact pixel (a few pixels of the colour picker change from one load to the next, or when a window
  // has come and gone). A spinner, a progress text or a focus ring change far more pixels than that.
  const SAME_PIXELS = 6;
  const SAME_LEVEL = 16;
  const decode = (png) => {
    const w = png.readUInt32BE(16), h = png.readUInt32BE(20), bytes = png[25] === 6 ? 4 : 3; // 8-bit RGB (or RGBA), as Edge writes it
    if (png[24] !== 8 || (png[25] !== 6 && png[25] !== 2) || png[28] !== 0) throw new Error('the screenshot is not an 8-bit RGB PNG without interlacing');
    const parts = [];
    for (let at = 8; at < png.length; at += 12 + png.readUInt32BE(at)) {
      if (png.toString('latin1', at + 4, at + 8) === 'IDAT') parts.push(png.subarray(at + 8, at + 8 + png.readUInt32BE(at)));
    }
    const raw = inflateSync(Buffer.concat(parts)), stride = w * bytes, px = Buffer.alloc(h * stride);
    for (let y = 0; y < h; y++) {
      const filter = raw[y * (stride + 1)];
      for (let x = 0; x < stride; x++) {
        const v = raw[y * (stride + 1) + 1 + x];
        const left = x >= bytes ? px[y * stride + x - bytes] : 0, up = y ? px[(y - 1) * stride + x] : 0, corner = x >= bytes && y ? px[(y - 1) * stride + x - bytes] : 0;
        let r = v;
        if (filter === 1) r = v + left; else if (filter === 2) r = v + up; else if (filter === 3) r = v + ((left + up) >> 1);
        else if (filter === 4) { const pa = Math.abs(up - corner), pb = Math.abs(left - corner), pc = Math.abs(left + up - 2 * corner); r = v + (pa <= pb && pa <= pc ? left : pb <= pc ? up : corner); }
        px[y * stride + x] = r & 255;
      }
    }
    if (bytes === 3) return px;
    const rgb = Buffer.alloc(w * h * 3);
    for (let i = 0; i < w * h; i++) { rgb[3 * i] = px[4 * i]; rgb[3 * i + 1] = px[4 * i + 1]; rgb[3 * i + 2] = px[4 * i + 2]; }
    return rgb;
  };
  const shotOf = async (b) => decode(await b.screenshot(null, { clip: { x: 0, y: 0, width: 1280, height: 800, scale: 0.5 } }));
  const near = (a, b) => {
    let different = 0;
    for (let i = 0; i < a.length; i += 3) {
      if (Math.abs(a[i] - b[i]) > SAME_LEVEL || Math.abs(a[i + 1] - b[i + 1]) > SAME_LEVEL || Math.abs(a[i + 2] - b[i + 2]) > SAME_LEVEL) {
        if (++different > SAME_PIXELS) return false;
      }
    }
    return true;
  };
  /** Adds `pic` to `list` unless a picture of it is there already; says whether it was new. */
  const remember = (list, pic) => {
    for (let i = list.length - 1; i >= 0; i--) if (near(list[i], pic)) return false;
    list.push(pic);
    return true;
  };
  /** The pictures seen during `ms`: a caret that blinks or a preview that loops gives a few. */
  async function seen(b, ms = 300) {
    const list = [];
    for (const t0 = Date.now(); Date.now() - t0 < ms;) { remember(list, await shotOf(b)); await sleep(40); }
    return list;
  }
  /**
   * Waits until no picture never seen before shows up for `quiet` ms (a spinner or a progress text
   * keeps making new ones; a preview that loops repeats itself), then returns the few pictures of that
   * resting state. Here a picture is new when it is not identical to one seen: a spinner turns so
   * slowly that each of its pictures is within the tolerance of an earlier one.
   */
  async function still(b, quiet = 600, limit = 40000) {
    const keys = new Set();
    let lastNew = Date.now();
    for (const t0 = Date.now(); Date.now() - t0 < limit;) {
      const key = createHash('sha1').update(await shotOf(b)).digest('hex');
      if (!keys.has(key)) { keys.add(key); lastNew = Date.now(); } else if (Date.now() - lastNew >= quiet) return seen(b, 300);
      await sleep(40);
    }
    throw new Error(`the picture was still changing after ${limit} ms`);
  }
  /** Every picture of `some` is one of `all`. */
  const within = (some, all) => some.every((p) => all.some((q) => near(p, q)));
  /** No picture of `a` is one of `b`. */
  const apart = (a, b) => a.every((p) => b.every((q) => !near(p, q)));

  /** An Edge on the page, with its downloads, file chooser and leave confirmation observed. */
  async function prepare(b) {
    const folder = mkdtempSync(join(tmpdir(), 'asciitect-bench-files-'));
    folders.push(folder);
    await b.send('Browser.setDownloadBehavior', { behavior: 'allow', downloadPath: folder, eventsEnabled: true }, undefined);
    const page = { b, folder, started: [], downloads: [], chooser: [], dialogs: [], fileToChoose: null };
    const names = new Map();
    b.handlers.push((m) => {
      const p = m.params;
      if (m.method === 'Browser.downloadWillBegin') { names.set(p.guid, p.suggestedFilename); page.started.push(p.suggestedFilename); }
      if (m.method === 'Browser.downloadProgress' && p.state === 'completed') page.downloads.push(names.get(p.guid));
      if (m.method === 'Page.javascriptDialogOpening') page.dialogs.push(p.type);
      if (m.method === 'Page.fileChooserOpened') {
        const entry = { accept: null };
        page.chooser.push(entry);
        b.send('DOM.describeNode', { backendNodeId: p.backendNodeId }).then((r) => {
          const attrs = r.node.attributes ?? [];
          entry.accept = attrs[attrs.indexOf('accept') + 1] ?? '';
        }).catch(() => { entry.accept = '?'; });
        if (page.fileToChoose) b.send('DOM.setFileInputFiles', { files: [page.fileToChoose], backendNodeId: p.backendNodeId }).catch(() => {});
      }
    });
    await b.send('Page.setInterceptFileChooserDialog', { enabled: true });
    await waitState(b, 'running');
    await sleep(500);
    page.path = (name) => join(folder, name);
    /** The path of the file the browser finished downloading under `name`, or null after `ms`. */
    page.download = async (name, ms = 8000) => {
      for (const t0 = Date.now(); Date.now() - t0 < ms;) { if (page.downloads.includes(name)) return page.path(name); await sleep(100); }
      return null;
    };
    /** Nothing was downloaded, nor started, over the next `ms`. */
    page.nothingDownloaded = async (ms = 1500) => { await sleep(ms); return page.started.length === 0 && page.downloads.length === 0; };
    /** Chooses `file` in the chooser the next gesture opens; waits for it to open. */
    page.choose = async (file, gesture) => {
      const before = page.chooser.length;
      page.fileToChoose = file;
      await gesture();
      for (let i = 0; i < 40 && page.chooser.length === before; i++) await sleep(100);
      return page.chooser.length > before;
    };
    /**
     * Leaves the page (for a blank one) and answers "leave" to the confirmation, if the browser asks
     * one. A page that is left without a question has finished navigating when the command returns;
     * one that asks keeps the command waiting until the question is answered.
     */
    page.leave = async () => {
      page.dialogs.length = 0;
      const gone = b.send('Page.navigate', { url: 'about:blank' }).then(() => 'left', () => 'left');
      const question = (async () => { for (let i = 0; i < 100 && !page.dialogs.length; i++) await sleep(50); return page.dialogs.length ? 'asked' : 'silence'; })();
      const first = await Promise.race([gone, question]);
      const asked = [...page.dialogs];
      if (first !== 'left') {
        if (asked.length) await b.send('Page.handleJavaScriptDialog', { accept: true }).catch(() => {});
        await Promise.race([gone, sleep(3000)]);
      }
      return { asked, left: (await b.eval('location.href')) === 'about:blank' };
    };
    page.cleanup = () => { rmSync(folder, { recursive: true, force: true }); };
    return page;
  }
  const fileScenario = (name, options, body) => scenario(name, options, async (b) => {
    const page = await prepare(b);
    try { await body(page); } finally { page.cleanup(); }
  });

  /** The keyboard focus inside the window that is open: Tab, Shift+Tab, Space. */
  function focusIn(page, table) {
    let where = null; // where the focus is, in the window's own terms; null: nowhere yet
    const { b } = page;
    // Tab moves forward (positive), Shift+Tab backward; from the first stop backward, or from the
    // last forward, the focus wraps around to the other end.
    const moves = (to) => {
      if (where === null) return to.start !== undefined ? to.start + 1 : -(to.end + 1);
      if (where.start !== undefined) return to.start !== undefined ? to.start - where.start : -(where.start + 1 + to.end);
      return to.end !== undefined ? where.end - to.end : where.end + 1 + to.start;
    };
    async function step(forward, animated) {
      const before = animated ? null : await shotOf(b);
      await press(b, 'Tab', 'Tab', 9, forward ? 0 : 8);
      if (!before) { await sleep(300); return; }
      for (let i = 0; i < 40; i++) { await sleep(50); if (!near(await shotOf(b), before)) return; }
      throw new Error('Tab did not move the focus (the picture did not change)');
    }
    const space = async () => { await press(b, ' ', 'Space', 32, 0, ' '); await sleep(300); };
    return {
      /** Puts the focus on `name`. `animated`: the window shows a moving preview, so a changed picture proves nothing. */
      async to(name, { animated = false } = {}) {
        const target = table[name];
        if (!target) throw new Error(`no button called ${name} in the table of its window`);
        const n = moves(target);
        for (let i = 0; i < Math.abs(n); i++) await step(n > 0, animated);
        where = target;
      },
      space,
      /**
       * Puts the focus on `name` and presses it. `focusLost`: the button opens the file chooser of the
       * browser, which takes the focus away from the page: the page forgets where it was.
       */
      async press(name, { animated = false, focusLost = false } = {}) {
        await this.to(name, { animated });
        await space();
        if (focusLost) where = null;
      },
      /** The focus is on a stop the program put it on (the name field of the save window). */
      startsOn(place) { where = place; },
    };
  }

  /** Clicks a named position; returns the pictures seen while the pointer rested on it, before the click. */
  async function click(b, name) {
    const { x, y } = CLICKS[name];
    await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x, y, button: 'none' });
    await sleep(300);
    const hovered = await seen(b);
    await b.send('Input.dispatchMouseEvent', { type: 'mousePressed', x, y, button: 'left', buttons: 1, clickCount: 1 });
    await b.send('Input.dispatchMouseEvent', { type: 'mouseReleased', x, y, button: 'left', clickCount: 1 });
    await sleep(600);
    return hovered;
  }
  /** The pointer rests on an empty spot: no hovered cell in the status line, before or after a window. */
  const park = async (b) => {
    await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 640, y: 650, button: 'none' });
    await sleep(400);
  };
  const fixedWindow = async (b) => {
    await b.send('Emulation.setDeviceMetricsOverride', { ...VIEWPORT, deviceScaleFactor: 1, mobile: false });
    await sleep(800);
  };

  const ran = (what, result) => check(what, result.status === 0, result.status === 0 ? '' : (result.stdout + result.stderr).trim());
  const identical = (what, got, reference) => {
    const ok = !!got && same(got, reference);
    check(what, ok, ok ? `${readFileSync(got).length} bytes` : got ? `${readFileSync(got).length} bytes against ${readFileSync(reference).length}` : 'not downloaded');
  };
  /**
   * Two fonts with the same characters and the same pixels. Applying a font to a drawing numbers its
   * glyphs again (the ids of the Latin-1 letters follow those of the drawing's own glyphs), so the
   * ids are left out of the comparison.
   */
  const sameGlyphs = (what, got, reference) => {
    const text = (path) => readFileSync(path, 'utf8').replace(/^glyph \d+ (U\+[0-9A-F]+)$/gm, 'glyph $1').split('\n');
    const [a, b] = [text(got), text(reference)];
    const line = a.findIndex((l, i) => l !== b[i]);
    const detail = line === -1 && a.length === b.length ? `${a.length} lines` : line === -1 ? `${a.length} lines against ${b.length}` : `line ${line + 1}: "${a[line]}" against "${b[line]}"`;
    check(what, line === -1 && a.length === b.length, detail);
  };
  const silent = (b) => check('the console is silent: no error, no warning', noisy(b).length === 0, JSON.stringify(noisy(b)));
  const opened = async (page, file, name) => {
    const chose = await page.choose(file, () => ctrl(page.b, 'o'));
    const title = await titleBecomes(page.b, `${name} \u2014 Asciitect`);
    return { chose, title };
  };

  // -------------------------------------------------------------------------------------------
  await scenario('a stroke stars the title, the browser asks before the page is left, Ctrl+S saves', {}, async (b) => {
    const page = await prepare(b);
    try {
      const untouched = await page.leave();
      check('a page nobody drew on is left without a question', untouched.asked.length === 0 && untouched.left, JSON.stringify(untouched));
      await b.goto(`${main.url}/index.html`);
      await waitState(b, 'running');
      await sleep(500);
      await stroke(b);
      check('a stroke puts the star in the tab title', (await titleBecomes(b, 'Untitled * \u2014 Asciitect')) === 'Untitled * \u2014 Asciitect', await b.eval('document.title'));
      page.dialogs.length = 0;
      const refused = b.send('Page.navigate', { url: 'about:blank' }).catch(() => {});
      for (let i = 0; i < 30 && !page.dialogs.length; i++) await sleep(100);
      check('leaving a page with a star shows the confirmation of the browser', page.dialogs[0] === 'beforeunload', JSON.stringify(page.dialogs));
      await b.send('Page.handleJavaScriptDialog', { accept: false }).catch(() => {});
      await Promise.race([refused, sleep(1500)]);
      check('answering "stay" keeps the page and its star', (await b.eval('location.href')).startsWith(main.url) && (await b.eval('document.title')) === 'Untitled * \u2014 Asciitect', await b.eval('location.href + " " + document.title'));
      await park(b);
      const closed = await still(b);
      await ctrl(b, 's');
      check('Ctrl+S opens the name window (the picture changes)', apart(await seen(b), closed));
      await typeText(b, 'castle');
      await enter(b);
      const file = await page.download('castle.asciitect');
      check('Enter downloads castle.asciitect, typed over the selected name', !!file && page.downloads.length === 1, JSON.stringify(page.downloads));
      if (file) {
        const r = run('check', file);
        check('asciitect-cli check accepts the downloaded file', r.status === 0, (r.stdout + r.stderr).trim());
      }
      check('the title is the new name without a star', (await titleBecomes(b, 'castle \u2014 Asciitect')) === 'castle \u2014 Asciitect', await b.eval('document.title'));
      const left = await page.leave();
      check('leaving the saved drawing asks nothing', left.asked.length === 0 && left.left, JSON.stringify(left));
      silent(b);
    } finally { page.cleanup(); }
  });

  await fileScenario('the name window refuses an empty name and a forbidden one, Escape saves nothing', {}, async (page) => {
    const { b } = page;
    await stroke(b);
    await titleBecomes(b, 'Untitled * \u2014 Asciitect');
    await park(b);
    const closed = await still(b);
    const unsaved = async () => (await page.nothingDownloaded(300)) && (await b.eval('document.title')) === 'Untitled * \u2014 Asciitect';
    await ctrl(b, 's');
    const named = await seen(b);
    check('Ctrl+S opens the name window', apart(named, closed));
    await backspace(b); // the name is selected: this empties the field
    const empty = await seen(b);
    check('an empty name is explained in the window (the picture changes)', apart(empty, named));
    await enter(b);
    check('Enter on an empty name keeps the window open and downloads nothing', apart(await seen(b), closed) && page.started.length === 0, JSON.stringify(page.started));
    await typeText(b, 'a/b');
    const forbidden = await seen(b);
    check('a name with a "/" gets its own explanation', apart(forbidden, empty));
    await enter(b);
    check('Enter on a forbidden name keeps the window open and downloads nothing', apart(await seen(b), closed) && page.started.length === 0, JSON.stringify(page.started));
    const focus = focusIn(page, WINDOWS.save);
    focus.startsOn(start(0)); // the program puts the focus on the name field
    await focus.press('Cancel');
    check('Cancel (reached by Tab: the greyed Download button is skipped) closes the window', within(await still(b), closed));
    check('nothing was downloaded, the drawing is still modified', await unsaved(), JSON.stringify(page.started));
    await ctrl(b, 's');
    check('Ctrl+S opens the window again', apart(await seen(b), closed));
    await escape(b);
    check('Escape closes it', within(await still(b), closed));
    check('Escape saved nothing, the drawing is still modified', await unsaved(), JSON.stringify(page.started));
    // A valid name, by the Download button instead of Enter.
    await ctrl(b, 's');
    await typeText(b, 'by-button');
    const press2 = focusIn(page, WINDOWS.save);
    press2.startsOn(start(0));
    await press2.press('Download');
    const file = await page.download('by-button.asciitect');
    check('Download (reached by Tab, pressed with Space) downloads by-button.asciitect', !!file, JSON.stringify(page.downloads));
    check('the title follows', (await titleBecomes(b, 'by-button \u2014 Asciitect')) === 'by-button \u2014 Asciitect', await b.eval('document.title'));
    silent(b);
  });

  await fileScenario('a project is opened and saved again byte for byte, its PNG and text exports are those of asciitect-cli', {}, async (page) => {
    const { b } = page;
    const { chose, title } = await opened(page, SAMPLE, 'sample');
    check('Ctrl+O opens the file chooser of the browser, for projects', chose && /asciitect/.test(page.chooser.at(-1).accept ?? ''), JSON.stringify(page.chooser.at(-1)));
    check('sample is shown under its name, without a star', title === 'sample \u2014 Asciitect', title);
    await ctrl(b, 's');
    await enter(b);
    identical('sample saved again is the same file, byte for byte', await page.download('sample.asciitect'), SAMPLE);
    await park(b);
    const plain = await still(b);
    await ctrl(b, 'e');
    const dialog = await still(b);
    check('Ctrl+E opens the export window (the picture changes)', apart(dialog, plain));
    const focus = focusIn(page, WINDOWS.export);
    // The window opens on PNG at scale 4, the defaults of asciitect-cli render.
    await focus.press('Export');
    const png = await page.download('sample.png');
    check('Export downloads sample.png', !!png, JSON.stringify(page.downloads));
    if (png) {
      const ref = page.path('reference.png');
      ran('asciitect-cli render ran', run('render', SAMPLE, ref, '--frame', '0', '--scale', '4'));
      identical('the PNG is identical to asciitect-cli render --frame 0 --scale 4', png, ref);
    }
    check('Export closed the window (the page is as before)', within(await still(b), plain));
    await ctrl(b, 'e');
    const reopened = await still(b);
    const tabs = focusIn(page, WINDOWS.export);
    await tabs.press('TXT tab');
    check('the TXT tab shows the text export (the picture changes)', apart(await still(b), reopened));
    await tabs.press('Export');
    const text = await page.download('sample.txt');
    check('Export downloads sample.txt', !!text, JSON.stringify(page.downloads));
    if (text) {
      const ref = page.path('reference.txt');
      ran('asciitect-cli export-text ran', run('export-text', SAMPLE, ref, '--frame', '0'));
      identical('the text is identical to asciitect-cli export-text --frame 0', text, ref);
    }
    check('Export closed the window (the page is as before)', within(await still(b), plain));
    check('neither the save nor the exports left the drawing modified (leaving asks nothing)', (await page.leave()).asked.length === 0);
    silent(b);
  });

  await fileScenario('a drawing of three frames is saved again byte for byte, its GIF export is that of asciitect-cli', {}, async (page) => {
    const { b } = page;
    const { title } = await opened(page, ANIMATION, 'animation');
    check('animation is shown under its name, without a star', title === 'animation \u2014 Asciitect', title);
    await ctrl(b, 's');
    await enter(b);
    identical('animation saved again is the same file, byte for byte', await page.download('animation.asciitect'), ANIMATION);
    await park(b);
    const plain = await still(b);
    await ctrl(b, 'e');
    const png = await still(b);
    const focus = focusIn(page, WINDOWS.export);
    await focus.press('GIF tab');
    // The GIF is prepared in steps while the page keeps drawing; its preview then loops.
    const prepared = await still(b, 1000, 60000);
    check('the GIF tab shows its own window (the picture changes)', apart(prepared, png));
    await focus.press('Export', { animated: true });
    const gif = await page.download('animation.gif');
    check('Export downloads animation.gif', !!gif, JSON.stringify(page.downloads));
    if (gif) {
      const ref = page.path('reference.gif');
      ran('asciitect-cli export-gif ran', run('export-gif', ANIMATION, ref, '--scale', '4', '--loop', 'on'));
      identical('the GIF is identical to asciitect-cli export-gif --scale 4 --loop on', gif, ref);
    }
    check('Export closed the window (the page is as before)', within(await still(b), plain));
    silent(b);
  });

  await fileScenario('a font is imported from a TTF, applied and exported as the CLI converts it', {}, async (page) => {
    const { b } = page;
    await fixedWindow(b);
    // The drawing's font has the 95 printable ASCII glyphs, all of them in the TTF: applying the converted
    // font keeps nothing of the old one, so the document's font is the converted font and nothing else.
    // (On a new drawing, whose font has 351 glyphs, the 161 that the TTF lacks are kept: 409 glyphs.)
    await opened(page, ANIMATION, 'animation');
    await park(b);
    const plain = await still(b);
    const where = `clicked at ${JSON.stringify(CLICKS[FONTS_BUTTON])} in a ${VIEWPORT.width} x ${VIEWPORT.height} window: has the layout moved? read CLICKS again`;
    const hovered = await click(b, FONTS_BUTTON);
    const panel = await still(b);
    check('the Fonts button of the side panel opens the font window (the picture changes)', apart(panel, plain) && apart(panel, hovered), where);
    await escape(b);
    check('Escape closes it, and the pointer is still on the button (the hovered picture is back)', within(await still(b), hovered), where);
    await click(b, FONTS_BUTTON);
    await sleep(500);
    const focus = focusIn(page, WINDOWS.fonts);
    const chose = await page.choose(OUTLINE_FONT, () => focus.press('Import TTF / OTF', { focusLost: true }));
    check('Import TTF / OTF opens the file chooser, for outline fonts', chose && /ttf/i.test(page.chooser.at(-1).accept ?? ''), JSON.stringify(page.chooser.at(-1)));
    const converted = await still(b, 1000, 60000);
    check('the font is converted (the picture comes to rest on a new window)', apart(converted, panel));
    await focus.press('Apply font');
    const applied = await still(b);
    await escape(b); // closes a window that is still open; changes nothing otherwise
    check('Apply font closed the font window (Escape has nothing left to close)', within(await still(b), applied) && apart(applied, converted));
    await click(b, FONTS_BUTTON);
    await sleep(500);
    const again = focusIn(page, WINDOWS.fonts);
    await again.press('Export .asciifont');
    const file = await page.download('animation.asciifont');
    check('Export .asciifont downloads animation.asciifont', !!file, JSON.stringify(page.downloads));
    if (file) {
      const ref = page.path('reference.asciifont');
      ran('asciitect-cli import-font ran', run('import-font', OUTLINE_FONT, ref));
      sameGlyphs('the font has the characters and pixels of asciitect-cli import-font at the same settings (so Apply font applied it)', file, ref);
    }
    silent(b);
  });

  await fileScenario('a file above 64 MiB is refused, nothing is opened', {}, async (page) => {
    const { b } = page;
    // A valid project, followed by one blank line of 65 MiB: the reader of the program accepts it, so the
    // only thing that can keep it from opening is the size limit. (A single line: a file of 65 million
    // line breaks would be a different problem.)
    const big = page.path('big.asciitect');
    writeFileSync(big, Buffer.concat([readFileSync(ANIMATION), Buffer.alloc(65 * 1024 * 1024, 0x20)]));
    const before = await still(b);
    const chose = await page.choose(big, () => ctrl(b, 'o'));
    check('Ctrl+O opens the file chooser', chose, String(page.chooser.length));
    const refused = await still(b);
    rmSync(big, { force: true });
    check('a window appears with the refusal (the picture changes)', apart(refused, before));
    check('the title is unchanged', (await b.eval('document.title')) === 'Untitled \u2014 Asciitect', await b.eval('document.title'));
    await escape(b);
    check('Escape closes it and the drawing is as before', within(await still(b), before));
    check('nothing was downloaded, the console is silent', (await page.nothingDownloaded(300)) && noisy(b).length === 0, JSON.stringify(noisy(b)));
  });

  await fileScenario('a preference changed in the page is found again after a reload', {}, async (page) => {
    const { b } = page;
    await ctrl(b, 'e');
    const png = await still(b);
    const focus = focusIn(page, WINDOWS.export);
    await focus.press('TXT tab');
    const text = await still(b);
    check('the TXT tab shows its own window (the picture changes)', apart(text, png));
    await escape(b);
    await sleep(1800); // the page writes its settings a second after they change
    const stored = await b.eval(`localStorage.getItem('asciitect-preferences')`);
    check('the setting is kept by the browser, under one key', typeof stored === 'string' && /\nexport-format txt\n/.test(stored), JSON.stringify(stored));
    const loaded = b.waitFor('Page.loadEventFired', 20000);
    await b.send('Page.reload');
    await loaded;
    await waitState(b, 'running');
    await sleep(800);
    // Two loads of the page never give the same picture (a few pixels of the colour picker differ):
    // the answer is read inside this load. Pressing the TXT tab of a window that opened on TXT changes
    // nothing; on PNG it would change the window.
    await ctrl(b, 'e');
    await sleep(500);
    const again = focusIn(page, WINDOWS.export);
    await again.to('TXT tab');
    const focused = await still(b);
    await again.space();
    check('the export window opens on the TXT tab again, not on PNG (pressing TXT changes nothing)', within(await still(b), focused));
    silent(b);
  });
}
