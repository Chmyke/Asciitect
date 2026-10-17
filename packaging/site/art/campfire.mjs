// The campfire the films of the showcase open: the sunset of the mockup, colored cell
// backgrounds and all, brought to life. It is not a gallery piece, so the rule of the glyph
// pieces (one plain background, check-glyph-art.mjs) does not apply to it.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { TAU, rng } from './glyph-kit.mjs';
import { readProject } from './project-text.mjs';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../..');

/** The campfire of docs/maquettes/site (the drawing the film opens), in eight frames: the fire
 * flickers and throws embers, the water ripples, the sun's halo turns, a few stars twinkle. */
export function campfire() {
  const base = readProject(fs.readFileSync(path.join(ROOT, 'docs/maquettes/site/campfire.asciitect'), 'utf8'));
  const still = base.frames[0].cels[0];
  const { cols: w, rows: h } = base;
  const FRAMES = 8;
  // Where the generator of the mockup (docs/maquettes/site/kit.js, `camp`) put things.
  const hz = Math.round(h * 0.62);
  const mx = Math.round(w * 0.72);
  const my = Math.round(hz * 0.36);
  const R = Math.max(3.2, h * 0.11);
  const top = (x) => h - 3 + Math.round(1.1 * Math.sin(x * 0.35 + 1)) + (x > w * 0.34 ? Math.round(((x - w * 0.34) / (w * 0.1)) * 3) : 0);
  const fx = Math.round(w * 0.15);
  const fy = top(fx) - 1;
  const water = new Set(['#0b8a8f', '#0b5e65', '#323353']);
  const sea = (y) => {
    const d = (y - hz) / (h - hz);
    return d < 0.34 ? '#0b8a8f' : d < 0.67 ? '#0b5e65' : '#323353';
  };
  const r = rng(7);
  const ripples = [];
  for (let y = hz; y < h; y++) {
    for (let x = 0; x < w; x++) {
      const k = still.get(x, y);
      if (water.has(k.bg) && r() < 0.17) ripples.push({ x, y, p: Math.floor(r() * FRAMES), long: r() < 0.5 });
    }
  }
  const stars = [];
  for (let y = 0; y < hz; y++) {
    for (let x = 0; x < w; x++) {
      const k = still.get(x, y);
      if ('.+*'.includes(String.fromCodePoint(k.g ?? 32)) && Math.hypot(x - mx, y - my) > R + 2 && r() < 0.4) {
        stars.push({ x, y, g: k.g, fg: k.fg, p: Math.floor(r() * FRAMES) });
      }
    }
  }
  const embers = [0, 3, 5].map((p, i) => ({ p, drift: [0, 1, -1][i] }));
  const frames = [];
  for (let f = 0; f < FRAMES; f++) {
    const cv = still.clone();
    // Water: clear the ripples of the still drawing, then draw each ripple at its phase.
    for (let y = hz; y < h; y++) {
      for (let x = 0; x < w; x++) {
        const k = cv.get(x, y);
        if (water.has(k.bg)) Object.assign(k, { g: null, fg: null });
      }
    }
    for (const rp of ripples) {
      const t = (f + rp.p) % FRAMES;
      const fg = sea(rp.y) === '#0b8a8f' ? '#30e1b9' : '#0eaf9b';
      const glyph = [null, '-', '~', '~', '-', null, null, null][t];
      if (!glyph || !water.has(cv.get(rp.x + (t >= 3 ? 1 : 0), rp.y)?.bg)) continue;
      cv.set(rp.x + (t >= 3 ? 1 : 0), rp.y, rp.long || glyph === '-' ? glyph : '-', fg);
    }
    // The sun's path on the water, shimmering.
    for (let y = hz; y < h; y++) {
      const odd = (y - hz + (f >> 1)) & 1;
      const wd = 1 + odd;
      for (let dx = -2; dx <= 2; dx++) {
        const k = cv.get(mx + dx, y);
        const keep = still.get(mx + dx, y);
        if (k.fg === '#fbff86' || keep.bg === '#e6904e') Object.assign(k, { g: null, fg: null });
      }
      for (let dx = -wd; dx <= wd; dx++) cv.set(mx + dx, y, '~', '#fbff86', odd ? sea(y) : '#e6904e');
      for (let dx = -2; dx <= 2; dx++) if (Math.abs(dx) > wd) cv.get(mx + dx, y).bg = sea(y);
    }
    // The halo of the sun turns.
    for (let dy = -6; dy <= 6; dy++) {
      for (let dx = -6; dx <= 6; dx++) {
        const d = Math.hypot(dx, dy);
        if (d <= R || d > R + 1.1) continue;
        const k = Math.floor(((Math.atan2(dy, dx) + Math.PI) / TAU) * 16);
        const c = cv.get(mx + dx, my + dy);
        if ((k + f) % 4 === 0) Object.assign(c, { g: null, fg: null });
        else cv.set(mx + dx, my + dy, '.', '#fbff86');
      }
    }
    // Stars: a short glint each, at their own time.
    for (const s of stars) {
      const t = (f + s.p) % FRAMES;
      if (t === 0) cv.set(s.x, s.y, '*', '#ffffff');
      else if (t === 1) cv.set(s.x, s.y, '+', '#ffffff');
      else cv.set(s.x, s.y, s.g, s.fg);
    }
    // The fire.
    const flame = [
      ['^', '(', ')', '*'],
      ['A', '{', ')', '^'],
      ['^', '(', '}', '*'],
      ['^', '{', '}', "'"],
      ['A', '(', ')', '*'],
      ['^', '(', '}', '^'],
      ['A', '{', ')', '*'],
      ['^', '(', ')', "'"],
    ][f];
    const hot = f % 2 ? '#fbff86' : '#f9c22b';
    cv.set(fx, fy, flame[0], hot, f % 3 ? '#fb6b1d' : '#ea4f36');
    cv.set(fx - 1, fy, flame[1], '#f79617', '#ae2334');
    cv.set(fx + 1, fy, flame[2], '#f79617', '#ae2334');
    const lean = [0, 0, -1, 0, 1, 0, 0, 0][f];
    Object.assign(cv.get(fx, fy - 1), { g: null, fg: null, bg: sea(fy - 1) });
    cv.set(fx + lean, fy - 1, flame[3], '#fbff86', '#f57d4a');
    for (const e of embers) {
      const t = (f + e.p) % FRAMES;
      const ey = fy - 2 - Math.floor(t / 2);
      const ex = fx + (t >= 4 ? e.drift : 0);
      if (t < 6) cv.set(ex, ey, t < 2 ? "'" : '.', ['#fbff86', '#fbb954', '#fbb954', '#f79617', '#cd683d', '#9e4539'][t]);
    }
    frames.push({ ms: 120, cels: [cv] });
  }
  return { cols: w, rows: h, palette: base.palette, font: base.font, layers: base.layers, frames };
}
