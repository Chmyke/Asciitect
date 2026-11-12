// The scenarios of the bench that open, save and export files in the page.
// bench.mjs calls fileScenarios() with its own helpers; nothing here runs on import. It hands back the
// observed page, the focus tracker and the pictures to backup.mjs, which presses the same buttons.
//
// What is read, and how: the same rules as bench.mjs (the tab title, the picture, the console, the
// page's own state) plus what the browser itself reports: the files it downloaded (Browser.download*
// events), the file chooser it was asked to open (Page.fileChooserOpened) and its confirmation before
// a page is left (Page.javascriptDialogOpening). Nothing in the program exists for this bench.
// A downloaded file goes to a folder of its own, removed once the scenario's Edge is closed (which
// holds the files open until then). Never Ctrl+C, Ctrl+X or Ctrl+V here: press() refuses them.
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
// (CLICKS below), in a window of a size fixed by the bench, and its effect is checked right away. The
// Reference image button of the top bar and the Import image button of the panel it opens are clicked
// the same way: the panel is a popup that hangs under its button, at the left edge of the page.
//
// HOW PICTURES ARE COMPARED
// The page is never drawn twice to the exact pixel (a few pixels of the colour picker change from one
// load to the next, or once a window has come and gone), so two pictures are the same when at most
// SAME_PIXELS pixels differ. A spinner, a progress text or a focus ring change far more than that.
// Pictures of two different loads of the page are never compared.

import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { closeSync, copyFileSync, mkdtempSync, openSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { inflateSync } from 'node:zlib';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { sleep } from './cdp.mjs';

/** Whether the file at `path` opens for reading and writing: no other program holds it. */
function readable(path) {
  try {
    closeSync(openSync(path, 'r+'));
    return true;
  } catch {
    return false;
  }
}

const REPO = resolve(dirname(fileURLToPath(import.meta.url)), '..', '..');
/** The test projects (tracked by git) and the outline font the exports are compared on. */
export const SAMPLE = join(REPO, 'packaging', 'sample.asciitect');
export const ANIMATION = join(REPO, 'packaging', 'web-bench', 'animation.asciitect');
// A drawing with square cells (format 2) and an 8 x 16 font. The test bench_fixtures.rs in
// asciitect_io checks that it is exactly what the program writes.
export const SQUARE = join(REPO, 'packaging', 'web-bench', 'square.asciitect');
// A block that slides and turns between keys (format 5), a copy of crates/asciitect_io/tests/golden/motion.asciitect.
// The test bench_fixtures.rs in asciitect_io checks that it is exactly what the program writes.
export const GOLDEN_MOTION_GIF = join(REPO, 'crates', 'asciitect_io', 'tests', 'golden', 'motion.gif');
export const MOTION = join(REPO, 'packaging', 'web-bench', 'motion.asciitect');
// Hue keyed from -180 to 180 on a layer and Replace glyph on a group, over four frames (format 7).
// The test bench_fixtures.rs in asciitect_io checks that it is exactly what the program writes.
export const EFFECTS = join(REPO, 'packaging', 'web-bench', 'effects.asciitect');
// Scatter keyed then Trails thinned out on a layer, Jitter over each cell then Wave on another, over
// six frames (format 8): its GIF depends on the draws of `noise`, the sine table and the trail.
// The test bench_fixtures.rs in asciitect_io checks that it is exactly what the program writes.
export const MOTION_EFFECTS = join(REPO, 'packaging', 'web-bench', 'motion-effects.asciitect');
// A picture of 64 x 32 pixels in two colours (an 8 x 8 checker): small enough to be imported without
// being reduced, and as plain as a picture gets, so that what it does to the page can only be it.
export const REFERENCE = join(REPO, 'packaging', 'web-bench', 'reference.png');
export const OUTLINE_FONT = join(REPO, 'crates', 'asciitect_io', 'assets', 'Abel-Regular.ttf');

const start = (n) => ({ start: n });
const end = (n) => ({ end: n });
/** Whether a chooser's `accept` list offers every font the one Import button takes. */
const allFonts = (accept = '') => ['.asciifont', '.ttf', '.otf'].every((ext) => accept.split(',').includes(ext));
/** Whether a chooser's `accept` list offers PNG, JPEG and GIF files, the three kinds of image the program reads. */
const allImages = (accept = '') => ['.png', '.jpg', '.jpeg', '.gif'].every((ext) => accept.split(',').includes(ext));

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
  // The question asked before a modified drawing is replaced. Stops: Save changes, Discard changes, Cancel.
  unsaved: { 'Save changes': start(0), 'Discard changes': start(1), Cancel: end(0) },
  // The offer of the backup copies the browser kept. Stops: Recover, Discard backups, Later.
  recover: { Recover: start(0), 'Discard backups': start(1), Later: end(0) },
  // Its second step, which asks before the copies are deleted. Stops: Discard backups, Back.
  confirm: { 'Discard backups': start(0), Back: end(0) },
  // Stops: the rows of the list (the drawing's own font, the built-in fonts, those of Yours), (the
  // settings of an import), the checkbox of the lacking characters (when some are lacking), Import
  // (greyed, hence skipped, while a font is read or converted), Apply (greyed while the settings
  // convert), Cancel. All counted from the end: what comes before Import changes with the font.
  // Apply is enabled whenever Import is pressed here (the panel opens with the drawing's font as
  // its preview). Export is not a button any more: it is an entry of the menu of a row (see
  // FONT_ROW and FONT_EXPORT).
  fonts: {
    Import: end(2),
    Apply: end(1),
    Cancel: end(0),
  },
};

/**
 * The buttons that can only be clicked, by position, in the window of VIEWPORT. Read on a capture of
 * the page at that size. What makes them move: the size of the window (the side panel is as wide as
 * GLYPHS_WIDTH in layout.rs, at the right edge), the height of the page's banner (30 px) and of the top
 * bar and the tab row above the button, the spacing and font of the theme. The Mirror toggle also
 * moves with the layout of the tool options row (its groups, their widths and where the row breaks; the
 * Brush button, first of the row, pushed every other group to the right), and the slash with the glyph
 * list of the side panel (the glyphs before it, how many fit a row, and the zoom of the sheet, which
 * opens at its smallest: 12-point buttons for the 8-pixel font).
 */
const VIEWPORT = { width: 1280, height: 800 };
const FONTS_BUTTON = 'Fonts button of the side panel';
// The font panel takes the right column: the row "Document font" of its list (first row, under the
// part title "This drawing"), and the entry Export .asciifont… of the menu a right click on it opens
// (the first entry in a page: Keep in my fonts is only offered on the desktop).
const FONT_ROW = 'Document font row of the font panel';
const FONT_EXPORT = 'Export .asciifont entry of the menu of that row';
// The second row of "Yours" (after two imports of font.ttf: "font 2") and its menu's first entry in a
// page (Export .asciifont…; Rename and Delete are desktop entries).
const YOURS_ROW = 'second row of Yours in the font panel';
const YOURS_EXPORT = 'Export .asciifont entry of the menu of that row of Yours';
const MIRROR_TOGGLE = 'Mirror left-right toggle of the tool options';
const SLASH_GLYPH = 'the slash in the glyph list of the side panel';
// The Reference image button of the top bar, and the Import image button of the panel it opens. The
// panel hangs under its button, at the left, and only shows the frame after the click: a click on
// Import image comes after a look at the picture (see the scenario).
const REFERENCE_BUTTON = 'Reference image button of the top bar';
const IMPORT_IMAGE = 'Import image button of the reference panel';
// The conversion workshop: Convert reference… in the reference panel (once an image is there), then
// in the workshop, whose two columns are docked to the left and right edges of the page, the
// Contrast slider of the left column (at 85 % of its width) and Apply at the bottom of the right one.
const CONVERT_REFERENCE = 'Convert reference… button of the reference panel';
const CONTRAST = 'Contrast slider of the workshop, at 85 %';
const APPLY = 'Apply button of the workshop';
// The Filters button at the end of the tab row of the right column, the entry Replace glyph of its
// list, and in the panel of that filter (over the right column) its From and To buttons, the `#` of
// the glyphs that open under From and the `@` of those under To (the default font, from the space
// on), and Apply at the bottom.
const FILTERS_BUTTON = 'Filters button of the tab row';
const REPLACE_GLYPH = 'Replace glyph entry of the list of the filters';
const FILTER_FROM = 'From button of the panel of Replace glyph';
const FROM_HASH = 'the # among the glyphs under From';
const FILTER_TO = 'To button of the panel of Replace glyph';
const TO_AT = 'the @ among the glyphs under To';
const FILTER_APPLY = 'Apply button of the panel of a filter';
// The Animate button of the folded band, which opens the timeline; in its transport, Duplicate frame, First
// frame and Last frame; at the foot of the column, the Effects tab of the section, its Add effect
// button and the entries Hue / Saturation and Wave of the list it opens (since 0.1.23 the list has
// two groups and opens upwards, over the column); on the row of that effect, the triangle
// that shows or hides its settings and its menu, with the entry Apply of that menu; and, settings
// shown, the diamond of Hue and the middle of its slider. The ends of the slider are not clicked: its
// width is what the row leaves (it narrows when the stack's scroll bar takes its lane), so a click on
// an end misses it at the first change. The slider is pressed in its middle and dragged far past an
// end instead, which gives that end's value however wide the slider is.
const COLOR_12 = 'swatch Color 12 of the palette of a new drawing (ea4f36, a red the hue turns)';
const ANIMATE_BUTTON = 'Animate button at the end of the corner of the folded band of the layers';
const DUPLICATE_FRAME = 'Duplicate frame button of the timeline';
const FIRST_FRAME = 'First frame button of the timeline';
const LAST_FRAME = 'Last frame button of the timeline';
const EFFECTS_TAB = 'Effects tab of the section at the foot of the column';
const ADD_EFFECT = 'Add effect button of the Effects tab';
const HUE_ENTRY = 'Hue / Saturation entry of the list of Add effect';
const WAVE_ENTRY = 'Wave entry of the list of Add effect';
const HUE_SETTINGS = 'triangle of the row of Hue / Saturation that shows its settings';
const HUE_MENU = 'menu button of the row of Hue / Saturation';
const HUE_MENU_APPLY = 'Apply entry of the menu of the row of Hue / Saturation';
// The first row of the stack is where Wave's row is too: the same menu button and Apply entry.
const WAVE_MENU = 'menu button of the row of Wave';
const WAVE_MENU_APPLY = 'Apply entry of the menu of the row of Wave';
const HUE_DIAMOND = 'diamond of the setting Hue';
const HUE_SLIDER = 'middle of the slider of Hue (dragged past an end for -180 or 180)';
const CLICKS = {
  [FONTS_BUTTON]: { x: 1045, y: 85 },
  [FONT_ROW]: { x: 1100, y: 136 },
  [FONT_EXPORT]: { x: 1150, y: 153 },
  [YOURS_ROW]: { x: 1100, y: 524 },
  [YOURS_EXPORT]: { x: 1150, y: 541 },
  [MIRROR_TOGGLE]: { x: 889, y: 89 },
  // The tabs of the glyph sheet take one row since 0.1.20: the sheet starts 16 points higher.
  [SLASH_GLYPH]: { x: 1209, y: 152 },
  [REFERENCE_BUTTON]: { x: 276, y: 47 },
  [IMPORT_IMAGE]: { x: 291, y: 87 },
  [CONVERT_REFERENCE]: { x: 340, y: 301 },
  [CONTRAST]: { x: 360, y: 505 },
  [APPLY]: { x: 871, y: 774 },
  [FILTERS_BUTTON]: { x: 1254, y: 649 },
  [REPLACE_GLYPH]: { x: 1188, y: 615 },
  [FILTER_FROM]: { x: 1030, y: 149 },
  [FROM_HASH]: { x: 1105, y: 181 },
  [FILTER_TO]: { x: 1030, y: 216 },
  [TO_AT]: { x: 1027, y: 351 },
  [FILTER_APPLY]: { x: 1211, y: 729 },
  [COLOR_12]: { x: 145, y: 118 },
  [ANIMATE_BUTTON]: { x: 282, y: 686 },
  // One unit of duration since 0.1.20: no frame rate beside the field, the frame buttons 62 points left.
  [DUPLICATE_FRAME]: { x: 581, y: 584 },
  [FIRST_FRAME]: { x: 70, y: 584 },
  [LAST_FRAME]: { x: 225, y: 584 },
  [EFFECTS_TAB]: { x: 1124, y: 551 },
  [ADD_EFFECT]: { x: 1050, y: 451 },
  [HUE_ENTRY]: { x: 1085, y: 97 },
  [WAVE_ENTRY]: { x: 1053, y: 289 },
  [HUE_SETTINGS]: { x: 1052, y: 471 },
  [HUE_MENU]: { x: 1246, y: 471 },
  [HUE_MENU_APPLY]: { x: 1213, y: 581 },
  [WAVE_MENU]: { x: 1246, y: 471 },
  [WAVE_MENU_APPLY]: { x: 1213, y: 581 },
  [HUE_DIAMOND]: { x: 1104, y: 491 },
  // The slider ran from 1125 to 1176 when measured: its middle stays inside it through a change of
  // some twenty points of its width.
  [HUE_SLIDER]: { x: 1150, y: 491 },
};

/**
 * Counts every way a page can read the content of a file or Blob: Blob.prototype.arrayBuffer, text,
 * bytes and stream (the web layer calls arrayBuffer; the others are there so that a change of its way of
 * reading is still seen) and the FileReader methods. Each read is noted with the name and size of what it
 * read. It watches the browser's own entry points; nothing in the program exists for it.
 */
/**
 * Whether the PAGE cancels a leave: a synthetic, cancelable `beforeunload` is dispatched on `window` and
 * the page's own listener either calls `preventDefault()` on it or not. The browser's real confirmation
 * (which the scenarios also check) can come from the listener's `returnValue` alone; this one is only
 * the page's doing. Reads `defaultPrevented` until it is `want` or a few seconds have passed (the page
 * learns that the drawing changed on its next frame).
 */
async function pageCancelsLeave(b, want) {
  let seen;
  for (let i = 0; i < 30; i++) {
    seen = await b.eval(`(() => { const e = new Event('beforeunload', { cancelable: true }); window.dispatchEvent(e); return e.defaultPrevented; })()`);
    if (seen === want) break;
    await sleep(100);
  }
  return seen;
}

const READS = `(() => {
  window.__reads = [];
  const note = (kind, blob) => window.__reads.push({ kind, name: blob && blob.name ? blob.name : '', size: blob && typeof blob.size === 'number' ? blob.size : -1 });
  for (const n of ['arrayBuffer', 'text', 'bytes', 'stream']) {
    const original = Blob.prototype[n];
    if (original) Blob.prototype[n] = function (...args) { note(n, this); return original.apply(this, args); };
  }
  for (const n of ['readAsArrayBuffer', 'readAsText', 'readAsDataURL', 'readAsBinaryString']) {
    const original = FileReader.prototype[n];
    if (original) FileReader.prototype[n] = function (...args) { note(n, args[0]); return original.apply(this, args); };
  }
})()`;

/**
 * Times each frame of the page: the time spent in each requestAnimationFrame callback, where egui runs
 * a frame (the canvas brought up to date and uploaded, the window drawn), into `window.__frames`.
 * It wraps the browser's own entry point; nothing in the program exists for it.
 */
const FRAME_TIMER = `(() => {
  window.__frames = [];
  const request = window.requestAnimationFrame.bind(window);
  window.requestAnimationFrame = (callback) => request((time) => {
    const start = performance.now();
    try { callback(time); } finally { window.__frames.push(performance.now() - start); }
  });
})()`;

/**
 * Writes the motion reference of R5c as the program reads it: 200 x 100 cells, 100 frames of 40 ms,
 * two full layers (one cell in three empty) each carrying Wave, Scatter with Amount keyed from 0 to 100
 * and Trails of Length 8, and an empty layer on top without effects; the palette and the font of
 * animation.asciitect. The cells are those of crates/asciitect_app/tests/canvas_timing.rs.
 */
function writeMotionReference(path) {
  const animation = readFileSync(ANIMATION, 'utf8').split('\n');
  const head = animation.slice(animation.findIndex((l) => l.startsWith('palette')), animation.findIndex((l) => l.startsWith('layers')));
  const lines = ['asciitect 8', 'canvas 200 100', 'cells native', 'mirror - -', ...head, 'layers 3'];
  for (const name of ['bottom', 'top']) {
    lines.push(`layer visible unlocked ${name}`, 'effect wave on', 'effect scatter on', 'param 0 key 0 0 linear', 'param 0 key 99 100 linear', 'effect trails on', 'param 0 value 8');
  }
  lines.push('layer visible unlocked still', 'frames 100');
  for (let f = 0; f < 100; f++) lines.push('frame 40');
  lines.push('tags 0');
  const empty = '  ' + Array(200).fill('.').join(' ');
  for (let f = 0; f < 100; f++) {
    for (let layer = 0; layer < 3; layer++) {
      lines.push(`cel ${layer} ${f}`);
      for (let y = 0; y < 100; y++) {
        if (layer === 2) { lines.push(empty); continue; }
        const row = [];
        for (let x = 0; x < 200; x++) {
          const n = x + y + f + layer;
          if (n % 3 === 0) { row.push('.'); continue; }
          const bg = layer === 0 || x % 2 === 0 ? String(Math.floor(n / 3) % 16) : '-';
          row.push(`${33 + (n % 60)}:${n % 16}:${bg}`);
        }
        lines.push('  ' + row.join(' '));
      }
    }
  }
  writeFileSync(path, lines.join('\n') + '\n');
}

export async function fileScenarios(kit) {
  const { scenario, check, noisy, press, letter, titleBecomes, waitState, stroke, main, CTRL, cli } = kit;
  const folders = [];
  process.on('exit', () => folders.forEach((f) => { try { rmSync(f, { recursive: true, force: true }); } catch { /* best effort */ } }));

  const same = (a, b) => readFileSync(a).equals(readFileSync(b));
  /** asciitect-cli with a time limit: its status (null when it did not end) and everything it wrote. */
  const run = (...args) => {
    const r = spawnSync(cli, args, { encoding: 'utf8', timeout: 60000 });
    return { status: r.status, output: `${r.stdout ?? ''}${r.stderr ?? ''}${r.error ? ` (${r.error.message})` : ''}`.trim() };
  };
  const key = (b, name, code, vk) => press(b, name, code, vk).then(() => sleep(200));
  const enter = (b) => key(b, 'Enter', 'Enter', 13);
  const escape = (b) => key(b, 'Escape', 'Escape', 27);
  const backspace = (b) => key(b, 'Backspace', 'Backspace', 8);
  const ctrl = async (b, ch) => { await letter(b, ch, CTRL); await sleep(300); };
  const TYPED = { ' ': ['Space', 32], '/': ['Slash', 191], '-': ['Minus', 189], '.': ['Period', 190] };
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
  /**
   * The canvas alone, cut out of a picture (the page at half size, 640 pixels wide): between the tool
   * bar and the side panel, above the timeline. The rest of the page changes with the title bar's
   * buttons (Undo) and the panels, whatever the drawing is.
   */
  const CANVAS = { x0: 107, y0: 56, x1: 499, y1: 281 };
  /**
   * Fixed regions of the font panel, read on a capture of the page at the bench's 1280 x 800 window
   * (halved: the pictures are 640 pixels wide), after one import of Abel-Regular on the animation
   * drawing. The panel is the right column; layout changes in the panel move them (read them again).
   * SETTINGS: the file, the cell, the size and the ink of an import, under the list (blank before one).
   * YOURS_ROW_2 and YOURS_ROW_3: the second and third rows' places under the title "Yours", seven rows
   * of pixels each, one row (15 pixels) apart, inside the list (the first row, at full y 480 to 507,
   * holds the first import; the bottom edge of the list, at full y 558, is just under the third place).
   */
  const SETTINGS = { x0: 500, x1: 640, y0: 284, y1: 316 };
  const YOURS_ROW_2 = { x0: 505, x1: 630, y0: 256, y1: 263 };
  const YOURS_ROW_3 = { x0: 505, x1: 630, y0: 271, y1: 278 };
  const regionOf = (r) => (pic) => Buffer.concat(Array.from({ length: r.y1 - r.y0 }, (_, row) => pic.subarray(((r.y0 + row) * 640 + r.x0) * 3, ((r.y0 + row) * 640 + r.x1) * 3)));
  const settingsOf = regionOf(SETTINGS);
  const canvasOf = (pic) => Buffer.concat(Array.from({ length: CANVAS.y1 - CANVAS.y0 }, (_, row) => pic.subarray(((CANVAS.y0 + row) * 640 + CANVAS.x0) * 3, ((CANVAS.y0 + row) * 640 + CANVAS.x1) * 3)));
  /** How many pixels of `a` differ from those of `b` by more than SAME_LEVEL: `near` only says whether they are few. */
  const differing = (a, b) => {
    let different = 0;
    for (let i = 0; i < a.length; i += 3) {
      if (Math.abs(a[i] - b[i]) > SAME_LEVEL || Math.abs(a[i + 1] - b[i + 1]) > SAME_LEVEL || Math.abs(a[i + 2] - b[i + 2]) > SAME_LEVEL) different++;
    }
    return different;
  };
  /** Every picture of `some` is one of `all`. */
  const within = (some, all) => some.every((p) => all.some((q) => near(p, q)));
  /** No picture of `a` is one of `b`. */
  const apart = (a, b) => a.every((p) => b.every((q) => !near(p, q)));

  /** Removes `folder`, trying again for a few seconds: a browser that just closed lets go of it late. */
  async function removeFolder(folder) {
    for (let i = 0; i < 20; i++) {
      try { rmSync(folder, { recursive: true, force: true }); return; } catch { await sleep(250); }
    }
  }

  /** An Edge on the page, with its downloads, file chooser and leave confirmation observed. */
  async function prepare(b) {
    const folder = mkdtempSync(join(tmpdir(), 'asciitect-bench-files-'));
    folders.push(folder);
    // The folder goes when the Edge that downloaded into it is closed, not before.
    const closeEdge = b.close.bind(b);
    b.close = async () => { await closeEdge(); await removeFolder(folder); };
    await b.send('Browser.setDownloadBehavior', { behavior: 'allow', downloadPath: folder, eventsEnabled: true }, undefined);
    const page = { b, folder, started: [], downloads: [], chooser: [], dialogs: [], fileToChoose: null };
    const names = new Map();
    b.handlers.push((m) => {
      const p = m.params;
      if (m.method === 'Browser.downloadWillBegin') { names.set(p.guid, p.suggestedFilename); page.started.push(p.suggestedFilename); }
      if (m.method === 'Browser.downloadProgress' && p.state === 'completed') page.downloads.push(names.get(p.guid));
      if (m.method === 'Page.javascriptDialogOpening') page.dialogs.push(p.type);
      if (m.method === 'Page.fileChooserOpened') {
        const entry = { accept: null, node: p.backendNodeId };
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
    // The browser reports a download complete a moment before the file can be opened (it was refused
    // with EPERM at times, 2026-11-12): the file is only handed over once it opens.
    page.download = async (name, ms = 8000) => {
      for (const t0 = Date.now(); Date.now() - t0 < ms;) {
        // Edge says "completed" a moment before it (or the virus scanner) lets go of the file:
        // the path is handed over once the file opens.
        if (page.downloads.includes(name) && readable(page.path(name))) return page.path(name);
        await sleep(100);
      }
      return null;
    };
    /** Nothing was downloaded, nor started, over the next `ms`. */
    page.nothingDownloaded = async (ms = 1500) => { await sleep(ms); return page.started.length === 0 && page.downloads.length === 0; };
    /** Chooses `file` in the chooser the next gesture opens; waits for it to open. */
    page.choose = async (file, gesture) => {
      const before = page.chooser.length;
      page.fileToChoose = file;
      try {
        await gesture();
        for (let i = 0; i < 40 && page.chooser.length === before; i++) await sleep(100);
      } finally { page.fileToChoose = null; }
      return page.chooser.length > before;
    };
    /** Waits for `count` choosers to have been opened in all. */
    page.choosersOpened = async (count) => {
      for (let i = 0; i < 40 && page.chooser.length < count; i++) await sleep(100);
      return page.chooser.length >= count;
    };
    /**
     * Leaves the page (for a blank one) and answers the confirmation, if the browser asks one: "leave"
     * by default, "stay" with `leaves = false`. A page that is left without a question has finished
     * navigating when the command returns; one that asks keeps the command waiting until the question
     * is answered.
     */
    page.leave = async (leaves = true) => {
      page.dialogs.length = 0;
      const gone = b.send('Page.navigate', { url: 'about:blank' }).then(() => 'left', () => 'left');
      const question = (async () => { for (let i = 0; i < 100 && !page.dialogs.length; i++) await sleep(50); return page.dialogs.length ? 'asked' : 'silence'; })();
      const first = await Promise.race([gone, question]);
      const asked = [...page.dialogs];
      if (first !== 'left') {
        if (asked.length) await b.send('Page.handleJavaScriptDialog', { accept: leaves }).catch(() => {});
        await Promise.race([gone, sleep(3000)]);
      }
      return { asked, left: (await b.eval('location.href')) === 'about:blank' };
    };
    return page;
  }
  const fileScenario = (name, options, body) => scenario(name, options, async (b) => body(await prepare(b)));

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

  /** Right-clicks a named position (the page holds back the browser's menu); returns once the picture rests. */
  async function rightClick(b, name) {
    const { x, y } = CLICKS[name];
    await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x, y, button: 'none' });
    await sleep(300);
    await b.send('Input.dispatchMouseEvent', { type: 'mousePressed', x, y, button: 'right', buttons: 2, clickCount: 1 });
    await b.send('Input.dispatchMouseEvent', { type: 'mouseReleased', x, y, button: 'right', clickCount: 1 });
    await sleep(600);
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
  /**
   * Clicks a named position after the pointer has rested on it; returns the time of the release, from
   * which `restAfter` counts.
   */
  async function timedClick(b, name) {
    const { x, y } = CLICKS[name];
    await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x, y, button: 'none' });
    await sleep(300);
    await b.send('Input.dispatchMouseEvent', { type: 'mousePressed', x, y, button: 'left', buttons: 1, clickCount: 1 });
    await b.send('Input.dispatchMouseEvent', { type: 'mouseReleased', x, y, button: 'left', clickCount: 1 });
    return Date.now();
  }
  /**
   * Waits, as `still` does, for the picture to rest after something that began at `t0`, and says when
   * the resting picture first showed: `ms` after `t0`, give or take the time between two pictures
   * (`step`, the mean of that wait). Returns the pictures of the resting state too.
   */
  async function restAfter(b, t0, quiet = 1000, limit = 60000) {
    const keys = new Set();
    let lastNew = Date.now(), shots = 0;
    for (; Date.now() - t0 < limit; shots++) {
      const key = createHash('sha1').update(await shotOf(b)).digest('hex');
      if (!keys.has(key)) { keys.add(key); lastNew = Date.now(); } else if (Date.now() - lastNew >= quiet) {
        return { ms: lastNew - t0, step: Math.round((Date.now() - t0) / (shots + 1)), pictures: await seen(b, 300) };
      }
    }
    throw new Error(`the picture was still changing after ${limit} ms`);
  }
  /**
   * Clicks the Fonts button of the side panel and checks that the font window came up: the picture
   * differs from `before` (the page as it was) and from the pictures seen while the pointer rested on
   * the button. Returns the pictures of the window and those of the pointer on the button.
   */
  async function openFonts(b, before, what) {
    const hovered = await click(b, FONTS_BUTTON);
    const panel = await still(b);
    const where = `clicked at ${JSON.stringify(CLICKS[FONTS_BUTTON])} in a ${VIEWPORT.width} x ${VIEWPORT.height} window: has the layout moved? read CLICKS again`;
    check(`${what}: the Fonts button of the side panel opens the font window (the picture changes)`, apart(panel, before) && apart(panel, hovered), where);
    return { panel, hovered };
  }
  /**
   * The pointer rests on an empty spot of the top bar, away from the canvas whatever the band below it
   * shows: no hovered cell in the status line, before or after a window.
   */
  const park = async (b) => {
    await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 850, y: 48, button: 'none' });
    await sleep(400);
  };
  const fixedWindow = async (b) => {
    await b.send('Emulation.setDeviceMetricsOverride', { ...VIEWPORT, deviceScaleFactor: 1, mobile: false });
    await sleep(800);
  };
  /** A click at `{ x, y }` of the window of VIEWPORT, the pointer brought there first. */
  const clickAt = async (b, { x, y }) => {
    await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x, y, button: 'none' });
    await sleep(200);
    await b.send('Input.dispatchMouseEvent', { type: 'mousePressed', x, y, button: 'left', buttons: 1, clickCount: 1 });
    await b.send('Input.dispatchMouseEvent', { type: 'mouseReleased', x, y, button: 'left', clickCount: 1 });
    await sleep(400);
  };
  /** Why a check after clicks at `names` (see CLICKS) failed, if it did. */
  const clickedAt = (...names) => `clicked at ${names.map((n) => JSON.stringify(CLICKS[n])).join(' then ')}: has the layout moved? read CLICKS again`;

  const ran = (what, result) => check(what, result.status === 0, result.status === 0 ? '' : `status ${result.status}: ${result.output}`);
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
    const title = await titleBecomes(page.b, `${name} - Asciitect`);
    return { chose, title };
  };

  // -------------------------------------------------------------------------------------------
  await fileScenario('a stroke stars the title, the browser asks before the page is left, Ctrl+S saves', {}, async (page) => {
    const { b } = page;
    await fixedWindow(b); // the status bar is where the click below is aimed
    // The browser only asks a page that has been used (a user activation): a click that changes nothing
    // in the drawing (a click on the status bar) gives it one, so that "no question" below is the page's
    // doing, not the browser's.
    await b.send('Input.dispatchMouseEvent', { type: 'mousePressed', x: 800, y: 790, button: 'left', buttons: 1, clickCount: 1 });
    await b.send('Input.dispatchMouseEvent', { type: 'mouseReleased', x: 800, y: 790, button: 'left', clickCount: 1 });
    await sleep(300);
    check('the page has been used and the drawing is as it was (the title is unchanged)', (await b.eval('navigator.userActivation.hasBeenActive')) === true && (await b.eval('document.title')) === 'Untitled - Asciitect', await b.eval('document.title'));
    const untouched = await page.leave();
    check('a page nobody drew on is left without a question', untouched.asked.length === 0 && untouched.left, JSON.stringify(untouched));
    await b.goto(`${main.url}/index.html`);
    await waitState(b, 'running');
    await sleep(500);
    await stroke(b);
    check('a stroke puts the star in the tab title', (await titleBecomes(b, 'Untitled * - Asciitect')) === 'Untitled * - Asciitect', await b.eval('document.title'));
    const cancels = await pageCancelsLeave(b, true);
    check('the page itself cancels a leave when the drawing is unsaved (a synthetic beforeunload is defaultPrevented)', cancels === true, String(cancels));
    page.dialogs.length = 0;
    const refused = b.send('Page.navigate', { url: 'about:blank' }).catch(() => {});
    for (let i = 0; i < 30 && !page.dialogs.length; i++) await sleep(100);
    check('leaving a page with a star shows the confirmation of the browser', page.dialogs[0] === 'beforeunload', JSON.stringify(page.dialogs));
    await b.send('Page.handleJavaScriptDialog', { accept: false }).catch(() => {});
    await Promise.race([refused, sleep(1500)]);
    check('answering "stay" keeps the page and its star', (await b.eval('location.href')).startsWith(main.url) && (await b.eval('document.title')) === 'Untitled * - Asciitect', await b.eval('location.href + " " + document.title'));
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
      check('asciitect-cli check accepts the downloaded file', r.status === 0, `status ${r.status}: ${r.output}`);
    }
    check('the title is the new name without a star', (await titleBecomes(b, 'castle - Asciitect')) === 'castle - Asciitect', await b.eval('document.title'));
    const lets = await pageCancelsLeave(b, false);
    check('the page itself lets a leave go once the drawing is saved (a synthetic beforeunload is not defaultPrevented)', lets === false, String(lets));
    const left = await page.leave();
    check('leaving the saved drawing asks nothing', left.asked.length === 0 && left.left, JSON.stringify(left));
    silent(b);
  });

  await fileScenario('the name window refuses an empty name and a forbidden one, Escape saves nothing', {}, async (page) => {
    const { b } = page;
    await stroke(b);
    await titleBecomes(b, 'Untitled * - Asciitect');
    await park(b);
    const closed = await still(b);
    const unsaved = async () => (await page.nothingDownloaded(300)) && (await b.eval('document.title')) === 'Untitled * - Asciitect';
    await ctrl(b, 's');
    const named = await seen(b);
    check('Ctrl+S opens the name window', apart(named, closed));
    await backspace(b); // the name is selected: this empties the field
    const empty = await seen(b);
    check('emptying the name field changes the window (the picture changes)', apart(empty, named));
    await enter(b);
    check('Enter on an empty name keeps the window open and downloads nothing', apart(await seen(b), closed) && page.started.length === 0, JSON.stringify(page.started));
    await typeText(b, 'a/b');
    const forbidden = await seen(b);
    check('typing "a/b" changes the window again (the picture changes)', apart(forbidden, empty));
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
    check('the title follows', (await titleBecomes(b, 'by-button - Asciitect')) === 'by-button - Asciitect', await b.eval('document.title'));
    silent(b);
  });

  await fileScenario('a project is opened and saved again byte for byte, its PNG and text exports are those of asciitect-cli', {}, async (page) => {
    const { b } = page;
    const { chose, title } = await opened(page, SAMPLE, 'sample');
    check('Ctrl+O opens the file chooser of the browser, for projects', chose && /asciitect/.test(page.chooser.at(-1).accept ?? ''), JSON.stringify(page.chooser.at(-1)));
    check('sample is shown under its name, without a star', title === 'sample - Asciitect', title);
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

  await fileScenario('a drawing with square cells is saved again byte for byte, its PNG export is that of asciitect-cli', {}, async (page) => {
    const { b } = page;
    const { title } = await opened(page, SQUARE, 'square');
    check('square is shown under its name, without a star', title === 'square - Asciitect', title);
    await ctrl(b, 's');
    await enter(b);
    identical('square saved again is the same file, byte for byte', await page.download('square.asciitect'), SQUARE);
    await park(b);
    const plain = await still(b);
    await ctrl(b, 'e');
    const dialog = await still(b);
    check('Ctrl+E opens the export window (the picture changes)', apart(dialog, plain));
    const focus = focusIn(page, WINDOWS.export);
    // The window opens on PNG at scale 4, the defaults of asciitect-cli render.
    await focus.press('Export');
    const png = await page.download('square.png');
    check('Export downloads square.png', !!png, JSON.stringify(page.downloads));
    if (png) {
      const ref = page.path('reference.png');
      ran('asciitect-cli render ran', run('render', SQUARE, ref, '--frame', '0', '--scale', '4'));
      identical('the PNG is identical to asciitect-cli render --frame 0 --scale 4', png, ref);
    }
    check('Export closed the window (the page is as before)', within(await still(b), plain));
    check('neither the save nor the export left the drawing modified (leaving asks nothing)', (await page.leave()).asked.length === 0);
    silent(b);
  });

  await fileScenario('a reference image is imported under the drawing, saved in format 4 and never exported', {}, async (page) => {
    const { b } = page;
    await fixedWindow(b);
    // A drawing with empty cells, which the image shows through: the cells of sample, animation and square all
    // have an opaque background, under which an image would be hidden and could not be seen at all.
    await stroke(b);
    await titleBecomes(b, 'Untitled * - Asciitect');
    await ctrl(b, 's');
    await typeText(b, 'plain');
    await enter(b);
    const plainFile = await page.download('plain.asciitect');
    check('the drawing is saved as plain.asciitect, before any image', !!plainFile && (await titleBecomes(b, 'plain - Asciitect')) === 'plain - Asciitect', JSON.stringify(page.downloads));
    await park(b);
    const plain = await still(b);
    const hovered = await click(b, REFERENCE_BUTTON);
    const panel = await still(b);
    const where = (name) => `clicked at ${JSON.stringify(CLICKS[name])} in a ${VIEWPORT.width} x ${VIEWPORT.height} window: has the layout moved? read CLICKS again`;
    check('the Reference image button of the top bar opens its panel (the picture changes)', apart(panel, plain) && apart(panel, hovered), where(REFERENCE_BUTTON));
    // The panel is open: the click on Import image asks the browser for a file, and the file chosen is read.
    const chose = await page.choose(REFERENCE, () => click(b, IMPORT_IMAGE));
    check('Import image opens the file chooser of the browser, for PNG, JPEG and GIF images', chose && allImages(page.chooser.at(-1).accept), `${JSON.stringify(page.chooser.at(-1))}: ${where(IMPORT_IMAGE)}`);
    await park(b);
    const laid = await still(b, 1000, 60000);
    check('the title has a star: importing an image is a change of the drawing', (await titleBecomes(b, 'plain * - Asciitect')) === 'plain * - Asciitect', await b.eval('document.title'));
    // Under the cells: the canvas alone is compared (the Undo button and the star change the rest of the page).
    const under = differing(canvasOf(laid[0]), canvasOf(plain[0]));
    check('the canvas changes: the image shows through the empty cells', apart(laid.map(canvasOf), plain.map(canvasOf)) && under > 5000, `${under} pixels of the half-size canvas differ`);
    await ctrl(b, 's');
    await typeText(b, 'traced');
    await enter(b);
    const traced = await page.download('traced.asciitect');
    check('Ctrl+S then a new name downloads traced.asciitect', !!traced, JSON.stringify(page.downloads));
    check('the title is traced, without a star', (await titleBecomes(b, 'traced - Asciitect')) === 'traced - Asciitect', await b.eval('document.title'));
    const linesOf = (file) => readFileSync(file, 'latin1').split('\n');
    if (plainFile) {
      const lines = linesOf(plainFile);
      check('the file saved before the import is format 1 or 2, with no reference in it', /^asciitect [12]$/.test(lines[0]) && !lines.some((line) => line.startsWith('reference ') || line.startsWith('png ')), lines[0]);
    }
    if (traced) {
      ran('asciitect-cli check accepts the downloaded file', run('check', traced));
      // Format 3: the lines of format 2 (the cells, the cels) and, after the last cel, the reference block.
      const lines = linesOf(traced);
      const block = lines.findIndex((line) => line.startsWith('reference '));
      check('the file is format 4, with its cells and mirror lines and one reference line', lines[0] === 'asciitect 4' && lines.includes('cells native') && lines.includes('mirror - -') && block > 0 && lines.filter((line) => line.startsWith('reference ')).length === 1, lines.slice(0, 4).join(' / '));
      check('the reference is placed at 50 % and visible', /^reference -?\d+ -?\d+ \d+ 50 visible$/.test(lines[block] ?? ''), lines[block]);
      const length = Number(/^png (\d+)$/.exec(lines[block + 1] ?? '')?.[1]);
      const stored = Buffer.from(lines.slice(block + 2).map((line) => line.trim()).join(''), 'base64');
      check('the png line promises the bytes the base64 lines hold', length > 0 && stored.length === length, `${length} promised, ${stored.length} held`);
      // The image of the file is the one that was chosen, not reduced (64 x 32 fits), as an 8-bit RGBA PNG.
      const header = stored.subarray(12, 29);
      const kept = stored.subarray(0, 8).equals(Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a])) && header.toString('latin1', 0, 4) === 'IHDR';
      check('what the file holds is an 8-bit RGBA PNG of 64 x 32 pixels', kept && header.readUInt32BE(4) === 64 && header.readUInt32BE(8) === 32 && header[12] === 8 && header[13] === 6, kept ? JSON.stringify([...header.subarray(4, 14)]) : 'not a PNG');
    }
    // The page with the image, once the window of the export has come and gone.
    await park(b);
    const shown = await still(b);
    await ctrl(b, 'e');
    const dialog = await still(b);
    check('Ctrl+E opens the export window (the picture changes)', apart(dialog, shown));
    const focus = focusIn(page, WINDOWS.export);
    // The window opens on PNG at scale 4, the defaults of asciitect-cli render.
    await focus.press('Export');
    const png = await page.download('traced.png');
    check('Export downloads traced.png', !!png, JSON.stringify(page.downloads));
    if (png && plainFile && traced) {
      const fromPlain = page.path('from-plain.png');
      const fromTraced = page.path('from-traced.png');
      ran('asciitect-cli render of the file saved before the image ran', run('render', plainFile, fromPlain, '--frame', '0', '--scale', '4'));
      ran('asciitect-cli render of the file saved with the image ran', run('render', traced, fromTraced, '--frame', '0', '--scale', '4'));
      identical('the PNG is identical to asciitect-cli render --frame 0 --scale 4 of the saved file', png, fromTraced);
      identical('the PNG is the one of the same drawing before the image: the image is not in the export', png, fromPlain);
    }
    check('Export closed the window (the page is as before)', within(await still(b), shown));
    // Opened again: the image comes out of the file. The drawing in between is the one saved before the image, so
    // that the reopening shows (the title changes) and the image cannot be a leftover of the session.
    const first = await opened(page, plainFile, 'plain');
    check('the file saved before the image is opened, under its name, without a star', first.chose && first.title === 'plain - Asciitect', first.title);
    await park(b);
    const without = await still(b);
    check('it shows no image: its canvas is the one of the drawing before the import', near(canvasOf(without[0]), canvasOf(plain[0])), `${differing(canvasOf(without[0]), canvasOf(plain[0]))} pixels of the half-size canvas differ`);
    const second = await opened(page, traced, 'traced');
    check('the file saved with the image is opened, under its name, without a star', second.chose && second.title === 'traced - Asciitect', second.title);
    await park(b);
    const back = await still(b);
    const left = differing(canvasOf(back[0]), canvasOf(shown[0]));
    check('it shows the image again: its canvas is the one of the page after the import', apart(back.map(canvasOf), without.map(canvasOf)) && near(canvasOf(back[0]), canvasOf(shown[0])), `${left} pixels of the half-size canvas differ from the page after the import`);
    check('neither the saves nor the export left the drawing modified (leaving asks nothing)', (await page.leave()).asked.length === 0);
    silent(b);
  });

  await fileScenario('a reference is converted in the page exactly as asciitect-cli converts it', {}, async (page) => {
    const { b } = page;
    await fixedWindow(b);
    // The project of the scenario above: a new drawing with the checker imported under it, saved. Each
    // scenario has an Edge of its own, with a new profile: the workshop opens on its default settings,
    // those of asciitect-cli convert-reference.
    await click(b, REFERENCE_BUTTON);
    await still(b);
    const chose = await page.choose(REFERENCE, () => click(b, IMPORT_IMAGE));
    check('Import image takes the checker', chose && (await titleBecomes(b, 'Untitled * - Asciitect')) === 'Untitled * - Asciitect', `${JSON.stringify(page.chooser.at(-1))}: ${await b.eval('document.title')}`);
    await park(b);
    await still(b, 1000, 60000);
    await ctrl(b, 's');
    await typeText(b, 'traced');
    await enter(b);
    const traced = await page.download('traced.asciitect');
    check('the drawing with its reference is saved as traced.asciitect', !!traced && (await titleBecomes(b, 'traced - Asciitect')) === 'traced - Asciitect', JSON.stringify(page.downloads));
    await park(b);
    const plain = await still(b);
    const where = (name) => `clicked at ${JSON.stringify(CLICKS[name])} in a ${VIEWPORT.width} x ${VIEWPORT.height} window: has the layout moved? read CLICKS again`;
    /** Opens the workshop from the reference panel; returns how long its first result took to show. */
    const openWorkshop = async (what) => {
      await click(b, REFERENCE_BUTTON);
      const panel = await still(b);
      const t0 = await timedClick(b, CONVERT_REFERENCE);
      await park(b); // off the columns: no hover or tooltip comes after the result
      const shown = await restAfter(b, t0);
      check(`${what}: Convert reference… opens the workshop, its result over the drawing (the picture changes)`, apart(shown.pictures, panel) && apart(shown.pictures, plain), where(CONVERT_REFERENCE));
      return shown;
    };
    const first = await openWorkshop('first time');
    console.log(`   measure: from Convert reference… to the first result shown: ${first.ms} ms (pictures every ${first.step} ms)`);
    await timedClick(b, APPLY);
    check('Apply closes the workshop and puts a new layer in the drawing (the title has a star)', (await titleBecomes(b, 'traced * - Asciitect')) === 'traced * - Asciitect', `${await b.eval('document.title')}: ${where(APPLY)}`);
    await park(b);
    await still(b);
    await ctrl(b, 's');
    await typeText(b, 'converted');
    await enter(b);
    const converted = await page.download('converted.asciitect');
    check('the converted drawing is saved as converted.asciitect', !!converted, JSON.stringify(page.downloads));
    if (converted && traced) {
      check('the converted drawing is not the drawing before (Apply added its layer)', !same(converted, traced));
      const ref = page.path('by-the-cli.asciitect');
      ran('asciitect-cli convert-reference of traced.asciitect ran', run('convert-reference', traced, ref));
      identical('the file is identical, byte for byte, to asciitect-cli convert-reference of the saved project: the page and the desktop compute the same cells', converted, ref);
      ran('asciitect-cli check accepts the downloaded file', run('check', converted));
    }
    // A slider moved in the workshop: how long its full result takes to show; then Escape changes nothing.
    await park(b);
    const saved = await still(b);
    const again = await openWorkshop('second time');
    const t0 = await timedClick(b, CONTRAST);
    const moved = await restAfter(b, t0);
    check('a click on the Contrast slider computes another result (the picture changes)', apart(moved.pictures, again.pictures), where(CONTRAST));
    console.log(`   measure: from a click on a slider to its full result shown: ${moved.ms} ms (pictures every ${moved.step} ms)`);
    await escape(b);
    await park(b);
    check('Escape closes the workshop and leaves the drawing as saved (no star, the page as before)', within(await still(b), saved) && (await b.eval('document.title')) === 'converted - Asciitect', await b.eval('document.title'));
    silent(b);
  });

  await fileScenario('a drawing of three frames is saved again byte for byte, its GIF export is that of asciitect-cli', {}, async (page) => {
    const { b } = page;
    const { title } = await opened(page, ANIMATION, 'animation');
    check('animation is shown under its name, without a star', title === 'animation - Asciitect', title);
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

  await fileScenario('a drawing with moving layers is saved again byte for byte, its GIF export is that of asciitect-cli and of the golden GIF', {}, async (page) => {
    const { b } = page;
    const { title } = await opened(page, MOTION, 'motion');
    check('motion is shown under its name, without a star', title === 'motion - Asciitect', title);
    await ctrl(b, 's');
    await enter(b);
    identical('motion saved again is the same file, byte for byte', await page.download('motion.asciitect'), MOTION);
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
    const gif = await page.download('motion.gif');
    check('Export downloads motion.gif', !!gif, JSON.stringify(page.downloads));
    if (gif) {
      const ref = page.path('reference.gif');
      ran('asciitect-cli export-gif ran', run('export-gif', MOTION, ref, '--scale', '4', '--loop', 'on'));
      identical('the GIF is identical to asciitect-cli export-gif --scale 4 --loop on', gif, ref);
      identical('the GIF is the golden GIF of the Rust tests', gif, GOLDEN_MOTION_GIF);
    }
    check('Export closed the window (the page is as before)', within(await still(b), plain));
    silent(b);
  });

  await fileScenario('a drawing with live effects is saved again byte for byte, its GIF export is that of asciitect-cli', {}, async (page) => {
    const { b } = page;
    const { title } = await opened(page, EFFECTS, 'effects');
    check('effects is shown under its name, without a star', title === 'effects - Asciitect', title);
    await ctrl(b, 's');
    await enter(b);
    identical('effects saved again is the same file, byte for byte', await page.download('effects.asciitect'), EFFECTS);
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
    const gif = await page.download('effects.gif');
    check('Export downloads effects.gif', !!gif, JSON.stringify(page.downloads));
    if (gif) {
      const ref = page.path('reference.gif');
      ran('asciitect-cli export-gif ran', run('export-gif', EFFECTS, ref, '--scale', '4', '--loop', 'on'));
      identical('the GIF, Hue and Replace glyph included, is identical to asciitect-cli export-gif --scale 4 --loop on', gif, ref);
    }
    check('Export closed the window (the page is as before)', within(await still(b), plain));
    silent(b);
  });

  // The program in the page moves the cells as asciitect-cli does: Jitter and Scatter place each cell
  // by the draws of `noise`, Wave by the sine table, Trails reads the frames before. A draw that
  // differed by one in the browser would put a cell elsewhere, and the GIF would not be the same bytes.
  await fileScenario('a drawing with motion effects is saved again byte for byte, its GIF export is that of asciitect-cli', {}, async (page) => {
    const { b } = page;
    const { title } = await opened(page, MOTION_EFFECTS, 'motion-effects');
    check('motion-effects is shown under its name, without a star', title === 'motion-effects - Asciitect', title);
    await ctrl(b, 's');
    await enter(b);
    identical('motion-effects saved again is the same file, byte for byte', await page.download('motion-effects.asciitect'), MOTION_EFFECTS);
    await park(b);
    const plain = await still(b);
    await ctrl(b, 'e');
    const png = await still(b);
    const focus = focusIn(page, WINDOWS.export);
    await focus.press('GIF tab');
    const prepared = await still(b, 1000, 60000);
    check('the GIF tab shows its own window (the picture changes)', apart(prepared, png));
    await focus.press('Export', { animated: true });
    const gif = await page.download('motion-effects.gif');
    check('Export downloads motion-effects.gif', !!gif, JSON.stringify(page.downloads));
    if (gif) {
      const ref = page.path('reference.gif');
      ran('asciitect-cli export-gif ran', run('export-gif', MOTION_EFFECTS, ref, '--scale', '4', '--loop', 'on'));
      identical('the GIF, Scatter, Trails, Jitter and Wave included, is identical to asciitect-cli export-gif --scale 4 --loop on', gif, ref);
    }
    check('Export closed the window (the page is as before)', within(await still(b), plain));
    silent(b);
  });

  // The cost of the canvas on the motion reference of R5c (the drawing of
  // crates/asciitect_app/tests/canvas_timing.rs, written here rather than kept in the repository: some
  // thirty megabytes). Each frame of the page is timed inside requestAnimationFrame, where egui updates
  // the canvas, uploads it and draws the window: the budget is 40 ms, a frame of 25 per second.
  await fileScenario('the motion reference plays and takes strokes within 40 ms a frame', {
    inject: [FRAME_TIMER, `try { localStorage.setItem('asciitect-preferences', 'asciitect-preferences 1\\nonion 1\\nonion-before 5\\nonion-after 5\\n'); } catch {}`],
  }, async (page) => {
    const { b } = page;
    const file = page.path('motion-reference.asciitect');
    writeMotionReference(file);
    ran('asciitect-cli check reads the motion reference', run('check', file));
    await page.choose(file, () => ctrl(b, 'o'));
    let title;
    for (let i = 0; i < 600 && title !== 'motion-reference - Asciitect'; i++) { title = await b.eval('document.title'); await sleep(100); }
    check('the motion reference is open', title === 'motion-reference - Asciitect', title);
    await sleep(2000);
    /** The `count` slowest frames timed since the last call, in ms: their median and the slowest. */
    const slowest = async (count) => {
      const times = (await b.eval('window.__frames.splice(0)')).sort((x, y) => y - x).slice(0, count);
      return { median: times[Math.floor(times.length / 2)] ?? 0, max: times[0] ?? 0, frames: times.length };
    };
    const shown = ({ median, max, frames }) => `median ${median.toFixed(1)} ms, slowest ${max.toFixed(1)} ms over ${frames} frames`;
    // (1) Playback: the frame changes every 40 ms; the slowest third of the page's frames are those
    // that drew a new one.
    await b.eval('window.__frames.length = 0');
    await press(b, ' ', 'Space', 32, 8);
    await sleep(4000);
    await press(b, ' ', 'Space', 32, 8);
    const played = await b.eval('window.__frames.length');
    const playback = await slowest(Math.max(1, Math.floor(played / 3)));
    console.log(`  playback of the motion reference: ${shown(playback)}`);
    check('a frame of playback of the motion reference takes under 40 ms (median of the frames that drew one)', playback.median < 40 && playback.frames >= 20, shown(playback));
    await sleep(500);
    // A stroke of `moves` segments, one a frame, on the current layer.
    const strokeOf = async (moves) => {
      const [x, y] = [420, 200];
      await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x, y, button: 'none' });
      await sleep(300);
      await b.send('Input.dispatchMouseEvent', { type: 'mousePressed', x, y, button: 'left', buttons: 1, clickCount: 1 });
      await sleep(300);
      await b.eval('window.__frames.length = 0');
      for (let i = 1; i <= moves; i++) {
        await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: x + i * 8, y, button: 'left', buttons: 1 });
        await sleep(80);
      }
      const segments = await slowest(moves);
      await b.send('Input.dispatchMouseEvent', { type: 'mouseReleased', x: x + moves * 8, y, button: 'left', clickCount: 1 });
      await sleep(1000);
      return segments;
    };
    // What a frame costs when the drawing does not change: the pointer passing over the canvas.
    await b.eval('window.__frames.length = 0');
    for (let i = 1; i <= 20; i++) {
      await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 420 + i * 8, y: 260, button: 'none' });
      await sleep(80);
    }
    console.log(`  the pointer passing over the canvas, nothing drawn: ${shown(await slowest(20))}`);
    // (3) The top layer, still, above the two moving ones.
    for (let i = 0; i < 3; i++) await key(b, 'PageUp', 'PageUp', 33);
    const above = await strokeOf(20);
    console.log(`  stroke on a still layer above moving ones, onion skin at span 5: ${shown(above)}`);
    check('a stroke segment on a still layer above moving ones takes under 40 ms, onion skin at span 5', above.median < 40, shown(above));
    // (2) A moving layer, held still under the stroke.
    await key(b, 'PageDown', 'PageDown', 34);
    const moving = await strokeOf(20);
    console.log(`  stroke on a moving layer, onion skin at span 5: ${shown(moving)}`);
    check('a stroke segment on a moving layer takes under 40 ms, onion skin at span 5', moving.median < 40, shown(moving));
    check('the drawing took the strokes (a star in the title)', (await b.eval('document.title')) === 'motion-reference * - Asciitect', await b.eval('document.title'));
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
    const { panel, hovered } = await openFonts(b, plain, 'first time');
    await escape(b);
    check('Escape closes it, and the pointer is still on the button (the hovered picture is back)', within(await still(b), hovered), 'the pointer rests on the Fonts button');
    await openFonts(b, plain, 'second time');
    const focus = focusIn(page, WINDOWS.fonts);
    const chose = await page.choose(OUTLINE_FONT, () => focus.press('Import', { focusLost: true }));
    check('Import opens the file chooser, for bitmap and outline fonts alike', chose && allFonts(page.chooser.at(-1).accept), JSON.stringify(page.chooser.at(-1)));
    const converted = await still(b, 1000, 60000);
    check('the font is converted (the picture comes to rest on a new window)', apart(converted, panel));
    await focus.press('Apply');
    const applied = await still(b);
    await escape(b); // closes a window that is still open; changes nothing otherwise
    check('Apply closed the font window (Escape has nothing left to close)', within(await still(b), applied) && apart(applied, converted));
    await openFonts(b, applied, 'after Apply');
    const before = await still(b);
    await rightClick(b, FONT_ROW);
    check('a right click on the Document font row opens its menu (the picture changes)', apart(await still(b), before), `clicked at ${JSON.stringify(CLICKS[FONT_ROW])}: has the layout moved? read CLICKS again`);
    await click(b, FONT_EXPORT);
    const file = await page.download('animation.asciifont');
    check('Export .asciifont downloads animation.asciifont', !!file, JSON.stringify(page.downloads));
    if (file) {
      const ref = page.path('reference.asciifont');
      ran('asciitect-cli import-font ran', run('import-font', OUTLINE_FONT, ref));
      sameGlyphs('the font has the characters and pixels of asciitect-cli import-font at the same settings (so Apply applied it)', file, ref);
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
    check('the title is unchanged', (await b.eval('document.title')) === 'Untitled - Asciitect', await b.eval('document.title'));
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
    // The page writes its settings a second after they change: look for them for up to 5 seconds.
    let stored = null;
    for (let i = 0; i < 50; i++) {
      stored = await b.eval(`localStorage.getItem('asciitect-preferences')`);
      if (typeof stored === 'string' && /\nexport-format txt\n/.test(stored)) break;
      await sleep(100);
    }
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

  await fileScenario('a selection that floats is work to lose: the browser asks, and stops asking once it is put down', {}, async (page) => {
    const { b } = page;
    await fixedWindow(b);
    await stroke(b);
    await ctrl(b, 's');
    await typeText(b, 'saved');
    await enter(b);
    check('the drawing is saved (the title has no star)', !!(await page.download('saved.asciitect')) && (await titleBecomes(b, 'saved - Asciitect')) === 'saved - Asciitect', await b.eval('document.title'));
    await letter(b, 'm'); // the Select tool
    await sleep(300);
    const mouse = (type, x, y, buttons) => b.send('Input.dispatchMouseEvent', { type, x, y, button: type === 'mouseMoved' && !buttons ? 'none' : 'left', buttons, clickCount: 1 });
    // A rectangle on cells nothing was drawn on, then a press inside it that moves: the selection is
    // lifted and floats above the drawing for as long as the button is down.
    await mouse('mouseMoved', 600, 336, 0);
    await mouse('mousePressed', 600, 336, 1);
    for (let i = 1; i <= 6; i++) await mouse('mouseMoved', 600 + i * 12, 336 + i * 12, 1);
    await mouse('mouseReleased', 680, 416, 0);
    await sleep(400);
    check('selecting changed nothing in the drawing (the title has no star)', (await b.eval('document.title')) === 'saved - Asciitect', await b.eval('document.title'));
    await mouse('mousePressed', 640, 376, 1);
    for (let i = 1; i <= 4; i++) await mouse('mouseMoved', 640 + i * 8, 376 - i * 6, 1);
    await sleep(500);
    check('lifting the selection changed nothing in the drawing yet (the title has no star)', (await b.eval('document.title')) === 'saved - Asciitect', await b.eval('document.title'));
    const lifted = await page.leave(false);
    check('with the selection floating, leaving shows the confirmation of the browser', lifted.asked[0] === 'beforeunload' && !lifted.left, JSON.stringify(lifted));
    check('answering "stay" keeps the page', (await b.eval('location.href')).startsWith(main.url), await b.eval('location.href'));
    await mouse('mouseReleased', 672, 352, 0);
    await sleep(500);
    check('putting the selection down on empty cells left the drawing as saved (the title has no star)', (await b.eval('document.title')) === 'saved - Asciitect', await b.eval('document.title'));
    const down = await page.leave();
    check('nothing floats and nothing is unsaved: leaving asks nothing', down.asked.length === 0 && down.left, JSON.stringify(down));
    silent(b);
  });

  await fileScenario('a second request for a file replaces the first: its late answer is not taken', {}, async (page) => {
    const { b } = page;
    await ctrl(b, 'o');
    check('Ctrl+O opens a chooser', await page.choosersOpened(1), String(page.chooser.length));
    await ctrl(b, 'o');
    check('a second Ctrl+O opens a second chooser', await page.choosersOpened(2), String(page.chooser.length));
    const [first, second] = page.chooser;
    check('the two choosers are two different inputs', first.node !== second.node, JSON.stringify(page.chooser));
    // The first chooser answers late: the second request has begun.
    await b.send('DOM.setFileInputFiles', { files: [ANIMATION], backendNodeId: first.node });
    await sleep(1500);
    check('the late answer of the first request opens nothing (the title is unchanged)', (await b.eval('document.title')) === 'Untitled - Asciitect', await b.eval('document.title'));
    await b.send('DOM.setFileInputFiles', { files: [SAMPLE], backendNodeId: second.node });
    check('the answer of the second request opens its file', (await titleBecomes(b, 'sample - Asciitect')) === 'sample - Asciitect', await b.eval('document.title'));
    await b.send('DOM.setFileInputFiles', { files: [ANIMATION], backendNodeId: first.node });
    await sleep(1500);
    check('the first chooser answering once more changes nothing', (await b.eval('document.title')) === 'sample - Asciitect', await b.eval('document.title'));
    silent(b);
  });

  await fileScenario('a font above 16 MiB is refused as soon as it is chosen, one of 16 MiB is converted', { inject: [READS] }, async (page) => {
    const { b } = page;
    /** What the page has read of the files called font.ttf, as "method:size". */
    const readOfFont = async () => b.eval(`window.__reads.filter((r) => r.name === 'font.ttf').map((r) => r.kind + ':' + r.size)`);
    await fixedWindow(b);
    const LIMIT = 16 * 1024 * 1024;
    const font = readFileSync(OUTLINE_FONT);
    // Every file is called font.ttf, so that a refusal that names it reads the same whatever its size.
    const file = page.path('font.ttf');
    const padded = (size) => writeFileSync(file, Buffer.concat([font, Buffer.alloc(size - font.length)]));
    await opened(page, ANIMATION, 'animation');
    await park(b);
    const plain = await still(b);
    await openFonts(b, plain, 'for the import');
    const focus = focusIn(page, WINDOWS.fonts);
    const before = await still(b);
    // A refusal leaves the keyboard focus on the Import button (a conversion that follows takes it away).
    padded(LIMIT + 1);
    check('Import opens the chooser, outline fonts included', await page.choose(file, () => focus.press('Import')) && allFonts(page.chooser.at(-1).accept), JSON.stringify(page.chooser.at(-1)));
    const refused = await still(b);
    check('a font of 16 MiB and one byte is refused (the picture changes)', apart(refused, before));
    check('the page refused it before reading it (no read of font.ttf)', JSON.stringify(await readOfFont()) === '[]', JSON.stringify(await readOfFont()));
    // The refusal is the page's own, made before the file is read: the words are those of a file far
    // above any limit (the importer, which would read it, words its refusal differently).
    writeFileSync(file, Buffer.alloc(65 * 1024 * 1024));
    check('the chooser opens again', await page.choose(file, () => focus.press('Import')), String(page.chooser.length));
    const refusedFar = await still(b);
    check('a font of 65 MiB gets the same words as one of 16 MiB and one byte (so the limit is 16 MiB, not 64)', within(refused, refusedFar) && within(refusedFar, refused));
    check('the page refused it before reading it too (still no read of font.ttf)', JSON.stringify(await readOfFont()) === '[]', JSON.stringify(await readOfFont()));
    // The refusal is not a broken import: the same font, whole, is converted.
    copyFileSync(OUTLINE_FONT, file);
    check('the chooser opens a third time', await page.choose(file, () => focus.press('Import', { focusLost: true })), String(page.chooser.length));
    const converted = await still(b, 1000, 60000);
    check('the font itself is converted (the picture comes to rest on a new window)', apart(converted, refused) && apart(converted, before));
    check('the page read exactly that font (the counter sees reads)', JSON.stringify(await readOfFont()) === JSON.stringify([`arrayBuffer:${font.length}`]), JSON.stringify(await readOfFont()));
    // And at the limit exactly it is still taken.
    padded(LIMIT);
    check('the chooser opens a fourth time', await page.choose(file, () => focus.press('Import', { focusLost: true })), String(page.chooser.length));
    const atLimit = await still(b, 1000, 60000);
    // The first import stays in "Yours": the list gains a row ("font 2"), so the whole window differs.
    // The resting pictures are compared region by region, each way (every picture of one is one of the
    // other): the settings under the list are those of the first import and are not blank (they differ
    // from the pictures before the import and after the refusal), the second row of Yours was empty and
    // now holds a row, and the third is still empty, so exactly one row came.
    const both = (of, x, y) => within(x.map(of), y.map(of)) && within(y.map(of), x.map(of));
    const differs = (of, x, y) => apart(x.map(of), y.map(of));
    const row2 = regionOf(YOURS_ROW_2), row3 = regionOf(YOURS_ROW_3);
    check('the settings of the 16 MiB import are those of the first import', both(settingsOf, atLimit, converted), 'the settings region differs between the two conversions');
    check('and they are shown (not blank: they differ from the pictures before the import and after the refusal)', differs(settingsOf, atLimit, before) && differs(settingsOf, atLimit, refused) && differs(settingsOf, converted, before), 'the settings region is blank');
    const emptyRows = converted.every((p) => near(row2(p), row3(p)));
    check('Yours held one row before (its second and third places show the same, empty list)', emptyRows, 'the rows of Yours');
    check('Yours gained exactly one row (its second place is filled now, its third is still empty)', emptyRows && differs(row2, atLimit, converted) && both(row3, atLimit, converted), 'the rows of Yours');
    // The menu of a row of Yours exports it too: the file is the font as asciitect-cli converts it.
    const menuOpened = await still(b);
    await rightClick(b, YOURS_ROW);
    check('a right click on a row of Yours opens its menu (the picture changes)', apart(await still(b), menuOpened), `clicked at ${JSON.stringify(CLICKS[YOURS_ROW])}: has the layout moved? read CLICKS again`);
    page.downloads.length = 0;
    await click(b, YOURS_EXPORT);
    for (let i = 0; i < 50 && page.downloads.length === 0; i++) await sleep(100);
    const exported = page.downloads[0] && page.path(page.downloads[0]);
    check('Export .asciifont of a row of Yours downloads an .asciifont', !!exported && exported.endsWith('.asciifont'), JSON.stringify(page.downloads));
    if (exported) {
      const ref = page.path('reference.asciifont');
      ran('asciitect-cli import-font ran', run('import-font', OUTLINE_FONT, ref));
      sameGlyphs('the font of the row has the characters and pixels of asciitect-cli import-font at the same settings', exported, ref);
    }
    check('the page read it whole, since it is not above the limit', (await readOfFont()).includes(`arrayBuffer:${LIMIT}`), JSON.stringify(await readOfFont()));
    rmSync(file, { force: true });
    silent(b);
  });

  await fileScenario('opening while the drawing is modified asks first, and the chooser opens once the changes are discarded', {}, async (page) => {
    const { b } = page;
    await fixedWindow(b);
    await stroke(b);
    await titleBecomes(b, 'Untitled * - Asciitect');
    await park(b);
    const drawn = await still(b);
    await ctrl(b, 'o');
    const asked = await still(b);
    check('Ctrl+O on a modified drawing opens a window (the picture changes)', apart(asked, drawn));
    check('no chooser of the browser has opened yet', page.chooser.length === 0, String(page.chooser.length));
    const focus = focusIn(page, WINDOWS.unsaved);
    const chose = await page.choose(SAMPLE, () => focus.press('Discard changes', { focusLost: true }));
    check('Discard changes then opens the chooser of the browser', chose, String(page.chooser.length));
    check('and the file chosen replaces the drawing, without a star', (await titleBecomes(b, 'sample - Asciitect')) === 'sample - Asciitect', await b.eval('document.title'));
    silent(b);
  });

  await fileScenario('a name typed with spaces and its extension is saved under the name alone', {}, async (page) => {
    const { b } = page;
    await stroke(b);
    await titleBecomes(b, 'Untitled * - Asciitect');
    await ctrl(b, 's');
    await typeText(b, '  castle.asciitect  ');
    await enter(b);
    const file = await page.download('castle.asciitect');
    check('the download is called exactly castle.asciitect', !!file && page.started.length === 1 && page.started[0] === 'castle.asciitect', JSON.stringify(page.started));
    check('the title is castle, without a star', (await titleBecomes(b, 'castle - Asciitect')) === 'castle - Asciitect', await b.eval('document.title'));
    if (file) ran('asciitect-cli check accepts the downloaded file', run('check', file));
    silent(b);
  });

  // A text that comes from another program reaches the page as a "paste" event on the document, which
  // eframe turns into the paste of the program. The bench sends that event itself, with the text in a
  // DataTransfer: Ctrl+V would make a headless Edge read (and a Ctrl+C write) the real clipboard of
  // Windows, which press() refuses. The text is two lines of signs that change under a flip.
  await fileScenario('a text pasted from elsewhere is laid, flipped with Shift+H and saved as drawn', {}, async (page) => {
    const { b } = page;
    await park(b); // no hovered cell: the paste goes to the top-left corner of the drawing
    await sleep(300);
    const before = await still(b);
    await b.eval(`(() => { const dt = new DataTransfer(); dt.setData('text/plain', '/(\\r\\n[_');
      document.dispatchEvent(new ClipboardEvent('paste', { clipboardData: dt, bubbles: true, cancelable: true }));
      return true; })()`);
    await sleep(500);
    check('the pasted text floats above the drawing (the picture changes)', apart(await still(b), before));
    await enter(b); // lays the paste
    check('Enter lays it: the drawing is modified (the title has a star)', (await titleBecomes(b, 'Untitled * - Asciitect')) === 'Untitled * - Asciitect', await b.eval('document.title'));
    await ctrl(b, 'a');
    await press(b, 'H', 'KeyH', 72, 8); // Shift+H: flips the selection, here the whole canvas
    await sleep(500);
    await ctrl(b, 's');
    await enter(b);
    const file = await page.download('Untitled.asciitect');
    check('Ctrl+S then Enter downloads Untitled.asciitect', !!file, JSON.stringify(page.downloads));
    if (file) {
      const out = page.path('pasted.txt');
      ran('asciitect-cli export-text ran', run('export-text', file, out, '--frame', '0'));
      // The export keeps the spaces before a line (they place the drawing) and drops those after it.
      const lines = readFileSync(out, 'utf8').split(/\r?\n/).filter((line) => line.trim() !== '');
      check('the drawing is exactly the two flipped lines: ")\\" over "_]"', JSON.stringify(lines.map((line) => line.trim())) === JSON.stringify([')\\', '_]']), JSON.stringify(lines));
      const indent = (line) => line.length - line.trimStart().length;
      // Ctrl+A made the canvas the selection, so the flip moved the two-column block to the right edge:
      // both lines are indented, and by the same amount. An indent of 0 would prove nothing.
      check('both lines moved to the same indent (Ctrl+A flipped the whole canvas, not a line of it)', lines.length === 2 && indent(lines[0]) > 0 && indent(lines[0]) === indent(lines[1]), JSON.stringify(lines));
    }
    silent(b);
  });

  // A drawing in mirror: the toggle of the tool options and the glyph `/` are reached by position (the
  // page has no accessibility tree), in the window of VIEWPORT. One click of the pencil on the left half
  // of the 80 x 25 canvas must put a `/` there and its turned copy, a `\`, on the other side of the
  // axis, which the file then keeps as `asciitect 3` and `mirror 80 -`.
  await fileScenario('a drawing in mirror is saved with its axis and found again when it is opened', {}, async (page) => {
    const { b } = page;
    await fixedWindow(b);
    const at = async (x, y) => {
      await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x, y, button: 'none' });
      await sleep(200);
      await b.send('Input.dispatchMouseEvent', { type: 'mousePressed', x, y, button: 'left', buttons: 1, clickCount: 1 });
      await b.send('Input.dispatchMouseEvent', { type: 'mouseReleased', x, y, button: 'left', clickCount: 1 });
      await sleep(400);
    };
    // The toggle at half scale: the part of the picture that shows whether it is lit.
    const toggle = (pic) => {
      const rows = [];
      for (let y = 36; y < 54; y++) rows.push(pic.subarray((y * 640 + 436) * 3, (y * 640 + 454) * 3));
      return Buffer.concat(rows);
    };
    await park(b);
    const off = toggle((await still(b))[0]);
    await at(CLICKS[MIRROR_TOGGLE].x, CLICKS[MIRROR_TOGGLE].y);
    await at(CLICKS[SLASH_GLYPH].x, CLICKS[SLASH_GLYPH].y);
    await at(373, 336); // column 10, row 5 of the canvas (its top-left corner is at 289, 293)
    await park(b);
    const lit = toggle((await still(b))[0]);
    check('the Mirror left-right toggle lights up (its picture changes)', !off.equals(lit));
    check('the stroke made the drawing modified (the title has a star)', (await titleBecomes(b, 'Untitled * - Asciitect')) === 'Untitled * - Asciitect', await b.eval('document.title'));
    await ctrl(b, 's');
    await enter(b);
    const file = await page.download('Untitled.asciitect');
    check('Ctrl+S then Enter downloads Untitled.asciitect', !!file, JSON.stringify(page.downloads));
    if (file) {
      const text = readFileSync(file, 'utf8');
      const lines = text.split(/\r?\n/);
      const head = lines.slice(0, 4);
      check('the file is format 3 with its canvas, cells and one axis in the middle', JSON.stringify(head) === JSON.stringify(['asciitect 3', 'canvas 80 25', 'cells native', 'mirror 80 -']), JSON.stringify(head));
      // A cell is "glyph:ink:background", or "." when empty. The glyph ids of the default font are the code points.
      const first = lines.indexOf('cel 0 0') + 1;
      const written = [];
      for (let r = 0; r < 25; r++) lines[first + r].trim().split(/\s+/).forEach((cell, c) => { if (cell !== '.') written.push(`${r},${c}=${cell.split(':')[0]}`); });
      check('one slash (47) on the left and its turned copy, a backslash (92), on the mirrored column', JSON.stringify(written) === JSON.stringify(['5,10=47', '5,69=92']), JSON.stringify(written));
      ran('asciitect-cli check accepts the downloaded file', run('check', file));
      const { chose, title } = await opened(page, file, 'Untitled');
      check('the file is opened again under its name, without a star', chose && title === 'Untitled - Asciitect', `${chose} ${title}`);
      await park(b);
      const again = toggle((await still(b))[0]);
      check('the toggle is lit again: the axis came back with the file', again.equals(lit) && !again.equals(off));
    }
    silent(b);
  });

  // The brush: `]` grows the tip of the pencil by one, and a stroke with a larger tip paints a band of
  // several rows of cells where the tip of 1 paints one. The page is only read through its pictures: each
  // stroke is a horizontal line of the pointer, and the band is the number of pixel rows of its strip that
  // differ from the strip before the stroke, counted in cells (the default font is 8 x 8, shown at 1x).
  // The tip of 3 is round: three rows of cells.
  await scenario('the brush: ] twice makes the pencil paint a wider band', {}, async (b) => {
    await waitState(b, 'running');
    await fixedWindow(b);
    await sleep(500);
    const strip = async (y) => decode(await b.screenshot(null, { clip: { x: 320, y, width: 200, height: 90, scale: 1 } }));
    /** The height of the changed part of the strip: from its first changed pixel row to its last. */
    const band = (before, after) => {
      let first = -1, last = -1;
      for (let y = 0; y < 90; y++) {
        for (let x = 0; x < 200; x++) {
          const i = (y * 200 + x) * 3;
          if (Math.abs(before[i] - after[i]) > SAME_LEVEL || Math.abs(before[i + 1] - after[i + 1]) > SAME_LEVEL || Math.abs(before[i + 2] - after[i + 2]) > SAME_LEVEL) {
            if (first < 0) first = y;
            last = y;
            break;
          }
        }
      }
      return first < 0 ? 0 : last - first + 1;
    };
    /** A horizontal stroke of the pencil at `y`, then the pointer rests away from the canvas. */
    const line = async (y) => {
      await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 340, y, button: 'none' });
      await sleep(300);
      await b.send('Input.dispatchMouseEvent', { type: 'mousePressed', x: 340, y, button: 'left', buttons: 1, clickCount: 1 });
      for (let i = 1; i <= 10; i++) await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 340 + i * 15, y, button: 'left', buttons: 1 });
      await b.send('Input.dispatchMouseEvent', { type: 'mouseReleased', x: 490, y, button: 'left', clickCount: 1 });
      await park(b);
    };
    await park(b);
    const blank1 = await strip(306), blank3 = await strip(396);
    await line(336);
    const rows1 = band(blank1, await strip(306));
    await press(b, ']', 'BracketRight', 221, 0, ']');
    await sleep(200);
    await press(b, ']', 'BracketRight', 221, 0, ']');
    await sleep(200);
    await line(436);
    const rows3 = band(blank3, await strip(396));
    // The default font is 8 x 8 and the canvas is shown at 1x, so a cell is 8 pixel rows and the glyph of
    // the pencil inks 7 of them: a band of n cell rows is 8 * (n - 1) + 7 pixel rows high.
    const cellRows = (rows) => (rows + 1) / 8;
    check('the pencil of tip 1 paints one row of cells', cellRows(rows1) === 1, `${rows1} pixel rows`);
    check('after ] twice (tip 3, round) the same stroke paints exactly three rows of cells', cellRows(rows3) === 3, `${rows3} pixel rows, ${cellRows(rows3)} cell rows`);
    check('the console is silent', noisy(b).length === 0, JSON.stringify(noisy(b)));
  });

  // The box (K) joins its lines by itself: a second box drawn across the first makes a cross where
  // their edges meet. The bench reads the cells through the saved file and asciitect-cli export-text.
  await fileScenario('a box drawn across another joins their lines into crosses', {}, async (page) => {
    const { b } = page;
    /** A drag of the tool from (x0, y0) to (x1, y1), then the pointer rests away from the canvas. */
    const drag = async (x0, y0, x1, y1) => {
      await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: x0, y: y0, button: 'none' });
      await sleep(300);
      await b.send('Input.dispatchMouseEvent', { type: 'mousePressed', x: x0, y: y0, button: 'left', buttons: 1, clickCount: 1 });
      for (let i = 1; i <= 10; i++) {
        await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: Math.round(x0 + ((x1 - x0) * i) / 10), y: Math.round(y0 + ((y1 - y0) * i) / 10), button: 'left', buttons: 1 });
      }
      await b.send('Input.dispatchMouseEvent', { type: 'mouseReleased', x: x1, y: y1, button: 'left', clickCount: 1 });
      await park(b);
    };
    await letter(b, 'k');
    await sleep(300);
    // The default drawing is 80 x 25 cells of 8 x 8 pixels at 1x: these boxes are a few cells apart
    // everywhere. The right edge of the first crosses the top of the second, and the left edge of the
    // second crosses the bottom of the first: two crosses, and each box keeps its four corners.
    await drag(340, 312, 440, 392);
    await drag(390, 347, 490, 427);
    check('the two boxes put the star in the tab title', (await titleBecomes(b, 'Untitled * - Asciitect')) === 'Untitled * - Asciitect', await b.eval('document.title'));
    await ctrl(b, 's');
    await typeText(b, 'boxes');
    await enter(b);
    const file = await page.download('boxes.asciitect');
    check('Ctrl+S downloads boxes.asciitect', !!file, JSON.stringify(page.downloads));
    if (file) {
      const out = page.path('boxes.txt');
      ran('asciitect-cli export-text ran', run('export-text', file, out, '--frame', '0'));
      const text = readFileSync(out, 'utf8');
      const count = (ch) => text.split(ch).length - 1;
      const drawn = text.split('\n').filter((l) => l.trim()).join('\n');
      check('the two crossings are crosses', count('┼') === 2, `${count('┼')} crosses:\n${drawn}`);
      const corners = ['┌', '┐', '└', '┘'].map(count);
      check('each box keeps its four corners', corners.every((n) => n === 2), `${corners.join(' ')}`);
      const tees = ['├', '┤', '┬', '┴'].map(count);
      check('no tee where nothing ends on a line', tees.every((n) => n === 0), `${tees.join(' ')}`);
    }
    silent(b);
  });

  // The gradient (D) ranks its characters by the ink they really have in the document's font. A drag
  // on an empty drawing fills it all (the Fill zone of a blank page): the pressed cell and everything
  // before it get the lightest character, the released cell and everything after it the darkest. The
  // dither swing stays under half a rank, so the two ends are exact. The bench reads the cells through
  // the saved file and asciitect-cli export-text.
  await fileScenario('the gradient goes from the lightest character of the font to the darkest', {}, async (page) => {
    const { b } = page;
    // The default ramp as the default font ranks it: a space first, '#' last.
    const RAMP = ' .-:=+%*@#';
    await letter(b, 'd');
    await sleep(300);
    // The default drawing is 80 x 25 cells of 8 x 8 pixels at 1x: this stroke starts a few cells in
    // from the left edge and ends far from the right one.
    await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 340, y: 320, button: 'none' });
    await sleep(300);
    await b.send('Input.dispatchMouseEvent', { type: 'mousePressed', x: 340, y: 320, button: 'left', buttons: 1, clickCount: 1 });
    for (let i = 1; i <= 10; i++) await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 340 + i * 15, y: 320, button: 'left', buttons: 1 });
    await b.send('Input.dispatchMouseEvent', { type: 'mouseReleased', x: 490, y: 320, button: 'left', clickCount: 1 });
    await park(b);
    check('the gradient puts the star in the tab title', (await titleBecomes(b, 'Untitled * - Asciitect')) === 'Untitled * - Asciitect', await b.eval('document.title'));
    await ctrl(b, 's');
    await typeText(b, 'gradient');
    await enter(b);
    const file = await page.download('gradient.asciitect');
    check('Ctrl+S downloads gradient.asciitect', !!file, JSON.stringify(page.downloads));
    if (file) {
      const out = page.path('gradient.txt');
      ran('asciitect-cli export-text ran', run('export-text', file, out, '--frame', '0'));
      const rows = readFileSync(out, 'utf8').replace(/\r/g, '').split('\n').filter((l) => l.length > 0);
      const shown = rows.map((l) => `|${l}|`).join('\n');
      check('the whole drawing is filled: 25 rows ending in #', rows.length === 25 && rows.every((l) => l.endsWith('#')), shown);
      check('every row starts with the lightest character', rows.every((l) => l.slice(0, 3) === '   '), shown);
      check('# is near the end and never near the start', rows.every((l) => !l.slice(0, 20).includes('#') && l.length >= 70 && l.slice(-5) === '#####'), shown);
      const used = new Set(rows.join(''));
      check('every cell holds a character of the ramp', [...used].every((ch) => RAMP.includes(ch)), [...used].join(''));
      check('the stroke passes through the middle of the ramp', ['-', ':', '=', '+'].every((ch) => used.has(ch)), [...used].join(''));
    }
    silent(b);
  });

  // Big letters (J) write a text in a FIGlet font: a click anchors them, the panel at the right takes
  // the keyboard in its field, the letters float on the drawing as they are typed, Place makes them a
  // paste and Enter sets it down. The bench reads the cells through the saved file and asciitect-cli
  // export-text: the render of "Hi" in Standard, the font of a first use, as figlet itself gives it
  // (the bar of the H and the stem of the i smush into one column).
  await fileScenario('big letters write "Hi" in the FIGlet font Standard', {}, async (page) => {
    const { b } = page;
    const HI = [
      ' _   _ _',
      '| | | (_)',
      '| |_| | |',
      '|  _  | |',
      '|_| |_|_|',
    ];
    await letter(b, 'j');
    await sleep(300);
    // The default drawing is 80 x 25 cells of 8 x 8 pixels at 1x: this cell is far from every edge.
    await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 340, y: 300, button: 'none' });
    await sleep(300);
    await b.send('Input.dispatchMouseEvent', { type: 'mousePressed', x: 340, y: 300, button: 'left', buttons: 1, clickCount: 1 });
    await b.send('Input.dispatchMouseEvent', { type: 'mouseReleased', x: 340, y: 300, button: 'left', clickCount: 1 });
    await park(b);
    const opened = await still(b);
    await typeText(b, 'Hi');
    check('the letters typed in the panel show on the drawing (the picture changes)', apart(await still(b), opened));
    // Enter in the field starts a new line: Tab leaves it, then Enter places (the font row Tab may
    // reach is Standard, already the one chosen).
    await key(b, 'Tab', 'Tab', 9);
    await enter(b); // Place: the letters float as a paste
    await enter(b); // sets the paste down
    check('the letters set down put the star in the tab title', (await titleBecomes(b, 'Untitled * - Asciitect')) === 'Untitled * - Asciitect', await b.eval('document.title'));
    await ctrl(b, 's');
    await typeText(b, 'hi');
    await enter(b);
    const file = await page.download('hi.asciitect');
    check('Ctrl+S downloads hi.asciitect', !!file, JSON.stringify(page.downloads));
    if (file) {
      const out = page.path('hi.txt');
      ran('asciitect-cli export-text ran', run('export-text', file, out, '--frame', '0'));
      const rows = readFileSync(out, 'utf8').replace(/\r/g, '').split('\n').map((l) => l.trimEnd()).filter((l) => l.length > 0);
      const indent = Math.min(...rows.map((l) => l.length - l.trimStart().length));
      const drawn = rows.map((l) => l.slice(indent));
      const shown = drawn.map((l) => `|${l}|`).join('\n');
      check('the cells hold the Standard render of "Hi", and nothing else', drawn.join('\n') === HI.join('\n'), shown);
    }
    silent(b);
  });

  // The filter Replace glyph: the Filters button at the end of the tab row of the right column, its
  // list, then the panel over that column, whose From and To buttons open the glyphs of the font under
  // them. All reached by position (see CLICKS) in the window of VIEWPORT. Four `#` are pasted, the
  // filter turns them into `@`, and the bench reads the cells through the saved file and
  // asciitect-cli export-text: no `#` left, as many `@` as there were `#`.
  await fileScenario('the filter Replace glyph turns every # of the drawing into @', {}, async (page) => {
    const { b } = page;
    await fixedWindow(b);
    const at = (point) => clickAt(b, point);
    await park(b); // no hovered cell: the paste goes to the top-left corner of the drawing
    await sleep(300);
    await b.eval(`(() => { const dt = new DataTransfer(); dt.setData('text/plain', '#.#\\r\\n##');
      document.dispatchEvent(new ClipboardEvent('paste', { clipboardData: dt, bubbles: true, cancelable: true }));
      return true; })()`);
    await sleep(500);
    await enter(b); // lays the paste
    check('the four # laid put the star in the tab title', (await titleBecomes(b, 'Untitled * - Asciitect')) === 'Untitled * - Asciitect', await b.eval('document.title'));
    const before = await still(b);
    await at(CLICKS[FILTERS_BUTTON]);
    await at(CLICKS[REPLACE_GLYPH]);
    await park(b);
    const opened = await still(b);
    check('Filters, then Replace glyph, opens the panel of the filter (the picture changes)', apart(opened, before), `clicked at ${JSON.stringify(CLICKS[FILTERS_BUTTON])} then ${JSON.stringify(CLICKS[REPLACE_GLYPH])}: has the layout moved? read CLICKS again`);
    await at(CLICKS[FILTER_FROM]);
    await at(CLICKS[FROM_HASH]);
    await at(CLICKS[FILTER_TO]);
    await at(CLICKS[TO_AT]);
    await park(b);
    const previewed = await still(b);
    check('the # and @ chosen show on the drawing before Apply (the picture changes)', apart(previewed, opened));
    await at(CLICKS[FILTER_APPLY]);
    await park(b);
    await ctrl(b, 's');
    await typeText(b, 'filtered');
    await enter(b);
    const file = await page.download('filtered.asciitect');
    check('Ctrl+S downloads filtered.asciitect', !!file, JSON.stringify(page.downloads));
    if (file) {
      const out = page.path('filtered.txt');
      ran('asciitect-cli export-text ran', run('export-text', file, out, '--frame', '0'));
      const text = readFileSync(out, 'utf8');
      const count = (ch) => text.split(ch).length - 1;
      const lines = text.replace(/\r/g, '').split('\n').map((l) => l.trim()).filter((l) => l);
      const drawn = lines.join('\n');
      check('no # is left', count('#') === 0, drawn);
      check('as many @ as there were #, in their places', count('@') === 4 && drawn === '@.@\n@@', drawn);
    }
    silent(b);
  });

  // A live effect laid and animated by hand: four red `#` pasted, the timeline opened, the frame
  // duplicated twice, then Effects, Add effect, Hue / Saturation, its settings shown, Hue animated and set
  // to 180 on the last frame and to -180 on the first. All reached by position (see CLICKS) in the
  // window of VIEWPORT. The saved file keeps the effect and its two keys; asciitect-cli renders the
  // first two frames apart (the middle frame is half a turn from the ends), and the GIF of the page is
  // the one of asciitect-cli. Then Apply, from the menu of the row, writes the effect into the cells:
  // the file saved after it has no effect left, other cells, and the same three pictures.
  await fileScenario('a live effect laid and animated in the Effects tab is saved, exported as asciitect-cli does, then applied', {}, async (page) => {
    const { b } = page;
    await fixedWindow(b);
    const at = (point) => clickAt(b, point);
    // Presses at `from` and lets go at `toX` on the same line, through frames of the page between.
    const drag = async ({ x, y }, toX) => {
      await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x, y, button: 'none' });
      await sleep(200);
      await b.send('Input.dispatchMouseEvent', { type: 'mousePressed', x, y, button: 'left', buttons: 1, clickCount: 1 });
      await sleep(100);
      for (let i = 1; i <= 6; i++) {
        await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: x + ((toX - x) * i) / 6, y, button: 'left', buttons: 1 });
        await sleep(50);
      }
      await b.send('Input.dispatchMouseEvent', { type: 'mouseReleased', x: toX, y, button: 'left', clickCount: 1 });
      await sleep(400);
    };
    // Far past either end of the slider, still inside the page.
    const [LEAST, MOST] = [VIEWPORT.width - 300, VIEWPORT.width - 1];
    const where = clickedAt;
    await at(CLICKS[COLOR_12]); // the white of a new drawing has no hue to turn
    await park(b); // no hovered cell: the paste goes to the top-left corner of the drawing
    await sleep(300);
    await b.eval(`(() => { const dt = new DataTransfer(); dt.setData('text/plain', '#.#\\r\\n##');
      document.dispatchEvent(new ClipboardEvent('paste', { clipboardData: dt, bubbles: true, cancelable: true }));
      return true; })()`);
    await sleep(500);
    await enter(b); // lays the paste
    check('the four # laid put the star in the tab title', (await titleBecomes(b, 'Untitled * - Asciitect')) === 'Untitled * - Asciitect', await b.eval('document.title'));
    await at(CLICKS[ANIMATE_BUTTON]); // the timeline opens: the layout is then the one of an animation
    await at(CLICKS[DUPLICATE_FRAME]);
    await at(CLICKS[DUPLICATE_FRAME]);
    await park(b);
    const before = await still(b);
    await at(CLICKS[EFFECTS_TAB]);
    await at(CLICKS[ADD_EFFECT]);
    await at(CLICKS[HUE_ENTRY]);
    await at(CLICKS[HUE_SETTINGS]);
    await park(b);
    const laid = await still(b);
    check('Effects, Add effect, Hue / Saturation and its settings change the picture', apart(laid, before), where(EFFECTS_TAB, ADD_EFFECT, HUE_ENTRY, HUE_SETTINGS));
    await at(CLICKS[LAST_FRAME]);
    await at(CLICKS[HUE_DIAMOND]);
    await drag(CLICKS[HUE_SLIDER], MOST);
    await at(CLICKS[FIRST_FRAME]);
    await drag(CLICKS[HUE_SLIDER], LEAST);
    await at(CLICKS[HUE_SETTINGS]); // hides the settings again, so that the menu of the row opens
    await park(b);
    await ctrl(b, 's');
    await typeText(b, 'live');
    await enter(b);
    const live = await page.download('live.asciitect');
    check('Ctrl+S downloads live.asciitect', !!live, JSON.stringify(page.downloads));
    if (!live) { silent(b); return; }
    const liveText = readFileSync(live, 'utf8').replace(/\r/g, '');
    check('the file keeps Hue / Saturation and its two keys, -180 on the first frame and 180 on the last',
      /^effect hue on$/m.test(liveText) && /^param 0 key 0 -180 /m.test(liveText) && /^param 0 key 2 180 /m.test(liveText),
      `${liveText.split('\n').filter((l) => /^(effect|param)/.test(l)).join(' | ')}; ${where(LAST_FRAME, HUE_DIAMOND, HUE_SLIDER, FIRST_FRAME, HUE_SLIDER)}`);
    const rendered = (file, frame) => {
      const out = page.path(`${frame}-${Math.random().toString(16).slice(2)}.png`);
      ran(`asciitect-cli render --frame ${frame} ran`, run('render', file, out, '--frame', String(frame)));
      return out;
    };
    // A whole turn: the first and last frames look alike, the middle one is half a turn away.
    const pictures = [0, 1, 2].map((frame) => rendered(live, frame));
    check('asciitect-cli renders the first two frames apart: the hue moves', !same(pictures[0], pictures[1]));
    await park(b);
    const plain = await still(b);
    await ctrl(b, 'e');
    const png = await still(b);
    const focus = focusIn(page, WINDOWS.export);
    await focus.press('GIF tab');
    const prepared = await still(b, 1000, 60000);
    check('the GIF tab shows its own window (the picture changes)', apart(prepared, png));
    await focus.press('Export', { animated: true });
    const gif = await page.download('live.gif');
    check('Export downloads live.gif', !!gif, JSON.stringify(page.downloads));
    if (gif) {
      const ref = page.path('reference.gif');
      ran('asciitect-cli export-gif ran', run('export-gif', live, ref, '--scale', '4', '--loop', 'on'));
      identical('the GIF of the page is that of asciitect-cli export-gif --scale 4 --loop on', gif, ref);
    }
    check('Export closed the window (the page is as before)', within(await still(b), plain));
    await at(CLICKS[HUE_MENU]);
    await at(CLICKS[HUE_MENU_APPLY]);
    await park(b);
    await ctrl(b, 's');
    await typeText(b, 'applied');
    await enter(b);
    const applied = await page.download('applied.asciitect');
    check('Ctrl+S downloads applied.asciitect', !!applied, JSON.stringify(page.downloads));
    if (applied) {
      const appliedText = readFileSync(applied, 'utf8').replace(/\r/g, '');
      const cels = (text) => text.slice(text.indexOf('\ncel '));
      check('Apply leaves no effect in the file', !/^effect /m.test(appliedText), where(HUE_MENU, HUE_MENU_APPLY));
      check('Apply wrote the effect into the cells (they changed)', cels(appliedText) !== cels(liveText));
      for (const frame of [0, 1, 2]) {
        check(`frame ${frame} looks the same after Apply`, same(rendered(applied, frame), pictures[frame]));
      }
    }
    silent(b);
  });

  // A motion effect laid by hand: twelve rows of `#.#.#.#.` pasted, the timeline opened, the frame
  // duplicated twice, then Effects, Add effect, Wave, as it comes (its rows sway and the sway travels
  // down from frame to frame). The file saved keeps Wave and is reopened; asciitect-cli renders its
  // first two frames apart, and the GIF the page exports from the reopened file is the one of
  // asciitect-cli, byte for byte. Then Apply, from the menu of the row, writes the wave into the cells:
  // the file saved after it has no effect left, other cells, and the same three pictures.
  await fileScenario('a Wave laid by hand is saved, reopened, exported as asciitect-cli does, then applied', {}, async (page) => {
    const { b } = page;
    await fixedWindow(b);
    const at = (point) => clickAt(b, point);
    await park(b); // no hovered cell: the paste goes to the top-left corner of the drawing
    await sleep(300);
    const rows = Array.from({ length: 12 }, () => '#.#.#.#.').join('\\r\\n');
    await b.eval(`(() => { const dt = new DataTransfer(); dt.setData('text/plain', '${rows}');
      document.dispatchEvent(new ClipboardEvent('paste', { clipboardData: dt, bubbles: true, cancelable: true }));
      return true; })()`);
    await sleep(500);
    await enter(b); // lays the paste
    check('the rows laid put the star in the tab title', (await titleBecomes(b, 'Untitled * - Asciitect')) === 'Untitled * - Asciitect', await b.eval('document.title'));
    await at(CLICKS[ANIMATE_BUTTON]);
    await at(CLICKS[DUPLICATE_FRAME]);
    await at(CLICKS[DUPLICATE_FRAME]);
    await park(b);
    const before = await still(b);
    await at(CLICKS[EFFECTS_TAB]);
    await at(CLICKS[ADD_EFFECT]);
    await at(CLICKS[WAVE_ENTRY]);
    await park(b);
    check('Effects, Add effect and Wave change the picture', apart(await still(b), before), clickedAt(EFFECTS_TAB, ADD_EFFECT, WAVE_ENTRY));
    await ctrl(b, 's');
    await typeText(b, 'wave');
    await enter(b);
    const wave = await page.download('wave.asciitect');
    check('Ctrl+S downloads wave.asciitect', !!wave, JSON.stringify(page.downloads));
    if (!wave) { silent(b); return; }
    const waveText = readFileSync(wave, 'utf8').replace(/\r/g, '');
    check('the file is of format 8 and keeps Wave, as it comes', waveText.startsWith('asciitect 8\n') && /^effect wave on$/m.test(waveText) && !/^param /m.test(waveText),
      `${waveText.split('\n').filter((l) => /^(asciitect|effect|param)/.test(l)).join(' | ')}; ${clickedAt(WAVE_ENTRY)}`);
    const rendered = (file, frame) => {
      const out = page.path(`${frame}-${Math.random().toString(16).slice(2)}.png`);
      ran(`asciitect-cli render --frame ${frame} ran`, run('render', file, out, '--frame', String(frame)));
      return out;
    };
    const pictures = [0, 1, 2].map((frame) => rendered(wave, frame));
    check('asciitect-cli renders the first two frames apart: the wave travels', !same(pictures[0], pictures[1]));
    const { chose, title } = await opened(page, wave, 'wave');
    check('Ctrl+O reopens wave.asciitect, shown under its name without a star', chose && title === 'wave - Asciitect', `${chose} ${title}`);
    await park(b);
    const plain = await still(b);
    await ctrl(b, 'e');
    const png = await still(b);
    const focus = focusIn(page, WINDOWS.export);
    await focus.press('GIF tab');
    const prepared = await still(b, 1000, 60000);
    check('the GIF tab shows its own window (the picture changes)', apart(prepared, png));
    await focus.press('Export', { animated: true });
    const gif = await page.download('wave.gif');
    check('Export downloads wave.gif', !!gif, JSON.stringify(page.downloads));
    if (gif) {
      const ref = page.path('reference.gif');
      ran('asciitect-cli export-gif ran', run('export-gif', wave, ref, '--scale', '4', '--loop', 'on'));
      identical('the GIF of the reopened file is that of asciitect-cli export-gif --scale 4 --loop on', gif, ref);
    }
    check('Export closed the window (the page is as before)', within(await still(b), plain));
    await at(CLICKS[WAVE_MENU]);
    await at(CLICKS[WAVE_MENU_APPLY]);
    await park(b);
    await ctrl(b, 's');
    await typeText(b, 'applied');
    await enter(b);
    const applied = await page.download('applied.asciitect');
    check('Ctrl+S downloads applied.asciitect', !!applied, JSON.stringify(page.downloads));
    if (applied) {
      const appliedText = readFileSync(applied, 'utf8').replace(/\r/g, '');
      const cels = (text) => text.slice(text.indexOf('\ncel '));
      check('Apply leaves no effect in the file', !/^effect /m.test(appliedText), clickedAt(WAVE_MENU, WAVE_MENU_APPLY));
      check('Apply wrote the wave into the cells (they changed)', cels(appliedText) !== cels(waveText));
      for (const frame of [0, 1, 2]) {
        check(`frame ${frame} looks the same after Apply`, same(rendered(applied, frame), pictures[frame]));
      }
    }
    silent(b);
  });

  // What backup.mjs takes from here: the same observed page, the same tables of buttons, the same pictures.
  return { WINDOWS, prepare, focusIn, still, seen, apart, within, park, ctrl, enter, silent };
}
