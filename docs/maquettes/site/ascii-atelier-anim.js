// Animations of the "atelier" board. Every effect is a function of time t (ms),
// written into a layer over a grid, so a frozen frame (#t=...) matches the live page.
// Rules (Mickael, 2026-10-17): quiet; only glyphs change, in their own color, at most
// a slight fade. Then: only the background moves, as a texture of many glyphs drawn
// from several Perlin noises that scroll and combine.

// The background: slow Perlin layers and turning Voronoi cells, warped together and
// mapped to a ramp of glyphs and a few close shades of the page color.
const NoiseField = (() => {
  const perm = new Uint8Array(512), base = Array.from({ length: 256 }, (_, i) => i);
  for (let i = 255; i > 0; i--) { const j = Math.floor(A.hash(i, 77) * (i + 1)); [base[i], base[j]] = [base[j], base[i]]; }
  for (let i = 0; i < 512; i++) perm[i] = base[i & 255];
  const fade = t => t * t * t * (t * (t * 6 - 15) + 10), lerp = (a, b, t) => a + t * (b - a);
  const grad = (h, x, y, z) => { h &= 15; const u = h < 8 ? x : y, v = h < 4 ? y : h === 12 || h === 14 ? x : z; return ((h & 1) ? -u : u) + ((h & 2) ? -v : v); };
  function perlin(x, y, z) {
    const X = Math.floor(x) & 255, Y = Math.floor(y) & 255, Z = Math.floor(z) & 255;
    x -= Math.floor(x); y -= Math.floor(y); z -= Math.floor(z);
    const u = fade(x), v = fade(y), w = fade(z);
    const a = perm[X] + Y, aa = perm[a] + Z, ab = perm[a + 1] + Z, b = perm[X + 1] + Y, ba = perm[b] + Z, bb = perm[b + 1] + Z;
    return lerp(lerp(lerp(grad(perm[aa], x, y, z), grad(perm[ba], x - 1, y, z), u), lerp(grad(perm[ab], x, y - 1, z), grad(perm[bb], x - 1, y - 1, z), u), v),
      lerp(lerp(grad(perm[aa + 1], x, y, z - 1), grad(perm[ba + 1], x - 1, y, z - 1), u), lerp(grad(perm[ab + 1], x, y - 1, z - 1), grad(perm[bb + 1], x - 1, y - 1, z - 1), u), v), w);
  }
  // Voronoi cells: one point per square, each circling slowly around its own spot,
  // the whole pattern turning around the page center. Returns 1 on a cell wall,
  // falling to 0 inside a cell.
  function walls(x, y, t, cy) {
    const ang = t * .000006, c = Math.cos(ang), sn = Math.sin(ang);
    const rx = ((x - 45) * c - (y - cy) * sn) / 12, ry = ((x - 45) * sn + (y - cy) * c) / 12;
    const ix = Math.floor(rx), iy = Math.floor(ry); let f1 = 9, f2 = 9;
    for (let dy = -1; dy <= 1; dy++) for (let dx = -1; dx <= 1; dx++) {
      const cx = ix + dx, cyy = iy + dy, ph = A.hash(cx, cyy, 3) * 6.283, sp = (A.hash(cx, cyy, 4) - .5) * .0005;
      const px = cx + .5 + .32 * Math.cos(ph + t * sp), py = cyy + .5 + .32 * Math.sin(ph + t * sp);
      const d = Math.hypot(rx - px, ry - py);
      if (d < f1) { f2 = f1; f1 = d; } else if (d < f2) f2 = d;
    }
    return Math.exp(-(f2 - f1) * 7);
  }
  // Three Perlin layers drifting slowly (a swell rising, a layer sliding left, a fine
  // grain), plus the Voronoi walls, seen through a soft warp so nothing stays straight.
  function value(x, y, t, cy) {
    const wx = x + 5 * perlin(x * .025, y * .025, 50 + t * .00002), wy = y + 5 * perlin(x * .025 + 31, y * .025, 80 + t * .00002);
    const n = .58 * perlin(wx * .045, wy * .065 + t * .00006, t * .00003)
      + .3 * perlin(wx * .12 + t * .00012, wy * .12, 7.31 + t * .00004)
      + .17 * perlin(wx * .29, wy * .29 - t * .0002, 13.7);
    return .8 * n + .55 * (walls(wx, wy, t, cy) - .3);
  }
  const RAMP = ' .,:;-~=+*x%#', COLS = ['#141a22', '#171e27', '#1b232e', '#1f2835', '#242e3c'];
  // loop > 0 blends t with t - loop so that frame loop equals frame 0 (for GIFs).
  function paint(g, t, y0, y1, loop) {
    const cy = g.h / 2, a = loop ? (t % loop) / loop : 0, t2 = loop ? (t % loop) - loop : 0, t1 = loop ? t % loop : t;
    for (let y = y0; y < y1; y++) for (let x = 0; x < g.w; x++) {
      let v = value(x, y, t1, cy); if (loop) v = (1 - a) * v + a * value(x, y, t2, cy);
      const u = Math.max(0, Math.min(.999, .5 + v * 1.25));
      g.put(x, y, RAMP[Math.floor(u * RAMP.length)], COLS[Math.floor(u * COLS.length)]);
    }
  }
  return { paint };
})();

// Every other effect stays written but switched off; flip one to bring it back.
const ATELIER_EFFECTS = { background: true, headings: false, title: false, windows: false, glyph: false, frames: false, small: false };

function animateAtelier(o) {
  'use strict';
  const { P, DESK, BRICK, mix, BG, AC, TX, MU } = o;
  const H = A.hash, N = '.,:;+*=~^';
  const noise = (a, b, c) => N[Math.floor(H(a, b, c) * N.length)];
  const $ = q => document.querySelector(q), $$ = q => Array.from(document.querySelectorAll(q));
  const gridOf = el => el && (el._g || el);
  // A glyph a little fainter than its own color.
  const faint = (g, x, y, t) => { const b = g.base[y * g.w + x]; return mix(b.fg, b.bg || BG, t); };

  if (ATELIER_EFFECTS.headings) {
  // 1. Headings decode themselves when they come into view; later, one letter
  //    now and then swaps for another glyph for a blink.
  $$('canvas.at').forEach((cv, idx) => {
    const g = cv._g, L = A.layer(g), cells = [];
    g.c.forEach((k, i) => { if (k.ch !== ' ') cells.push(i); });
    let start = 250 + idx * 110;
    if (!A.frozen()) start = Infinity;
    const seen = () => { const r = cv.getBoundingClientRect(); return r.bottom > 0 && r.top < innerHeight - 40; };
    const period = 7000 + H(idx, 7) * 5000;
    A.animate(t => {
      if (start === Infinity && seen()) start = t + 150;
      cells.forEach((i, n) => {
        const x = i % g.w, y = Math.floor(i / g.w), at = start + n * 22 + H(idx, n) * 260;
        if (t < start) L.set(x, y, ' ');
        else if (t < at) L.set(x, y, noise(idx, n, Math.floor(t / 80)), faint(g, x, y, .45));
      });
      const cyc = Math.floor(t / period), local = t - cyc * period;
      if (t > start + cells.length * 22 + 600 && local < 240) {
        const i = cells[Math.floor(H(idx, cyc) * cells.length)];
        L.set(i % g.w, Math.floor(i / g.w), noise(idx, cyc, 1), faint(g, i % g.w, Math.floor(i / g.w), .2));
      }
      L.commit();
    });
  });

  }

  if (ATELIER_EFFECTS.title) {
  // 2. The title: a few faint glyphs surface on the blocks and sink back.
  (() => {
    const g = gridOf($('canvas[data-draw=title]')), L = A.layer(g), px = [];
    g.base.forEach((k, i) => { if (k.bg === AC || k.bg === '#8fc5ff') px.push(i); });
    const sites = Array.from({ length: 9 }, (_, n) => px[Math.floor(H(n, 99) * px.length)]);
    A.animate(t => {
      sites.forEach((i, n) => {
        const p = 3200 + H(n, 3) * 3600, l = (t + H(n, 4) * p) % p, b = g.base[i];
        if (l < 900) L.set(i % g.w, Math.floor(i / g.w), '.:.'[Math.floor(l / 300)], mix(b.bg, '#ffffff', .14));
      });
      L.commit();
    });
  })();

  }

  // 3. The desktop: the noise texture scrolls. Live, only the rows on screen are
  //    computed; frozen, the whole page, looping every 9.6 s.
  if (ATELIER_EFFECTS.background) {
    const desk = $('.desk'), g = gridOf(desk), LOOP = A.frozen() ? 9600 : 0;
    A.animate(t => {
      let y0 = 0, y1 = g.h;
      if (!A.frozen()) { const top = desk.getBoundingClientRect().top; y0 = Math.max(0, Math.floor(-top / 16) - 1); y1 = Math.min(g.h, Math.ceil((innerHeight - top) / 16) + 1); }
      NoiseField.paint(g, t, y0, y1, LOOP);
    });
  }

  if (ATELIER_EFFECTS.windows) {
  // 4. Active windows: one cell of the frame changes glyph and walks around it.
  $$('.win[data-active]').forEach((el, idx) => {
    const g = el._g, L = A.layer(g), w = g.w - 2, h = g.h - 1, per = [];
    for (let x = 0; x < w; x++) per.push([x, 0]); for (let y = 1; y < h; y++) per.push([w - 1, y]);
    for (let x = w - 2; x >= 0; x--) per.push([x, h - 1]); for (let y = h - 2; y > 0; y--) per.push([0, y]);
    const SWAP = { '=': '-', '-': '.', '|': ':', ':': '.' };
    A.animate(t => {
      const head = Math.floor((t / 70 + idx * 37) % per.length);
      for (let i = 0; i < 3; i++) { const [x, y] = per[(head - i + per.length) % per.length], b = g.base[y * g.w + x]; if (SWAP[b.ch]) L.set(x, y, SWAP[b.ch]); }
      L.commit();
    });
  });

  }

  if (ATELIER_EFFECTS.glyph) {
  // 5. Live glyph: the number sign turns into a brick pixel by pixel, and the
  //    dungeon drawn with it follows on every step. Then it turns back.
  (() => {
    const cv = $('canvas[data-draw=glyph]'), g = cv._g, stock = A.F[35], brick = BRICK[35], diff = [];
    for (let r = 0; r < 8; r++) for (let b = 0; b < 8; b++) if (!!(stock[r] & (128 >> b)) !== !!(brick[r] & (128 >> b))) diff.push([r, b]);
    diff.sort((p, q) => H(p[0], p[1], 5) - H(q[0], q[1], 5));
    const target = $('.pair figure:nth-child(2) canvas[data-art]'), art = K.ARTS.dungeon(32, 16), dg = A.grid(32, 16);
    art.c.forEach((k, i) => dg.put(i % 32, Math.floor(i / 32), k.ch, k.fg, k.bg || 'none'));
    A.draw(target, dg, 2, BRICK);
    const hashes = []; dg.c.forEach((k, i) => { if (k.ch === '#') hashes.push(i); });
    const label = $('.gwin p b'), OFF = '#161b22'; let lastK = -1;
    A.animate(t => {
      const per = 9600, l = t % per, D = diff.length;
      const k = l < 900 ? 0 : l < 4100 ? Math.ceil((l - 900) / 3200 * D) : l < 5700 ? D : l < 8900 ? D - Math.ceil((l - 5700) / 3200 * D) : 0;
      if (k === lastK) return; lastK = k;
      const rows = stock.slice(); diff.slice(0, k).forEach(([r, b]) => { rows[r] ^= 128 >> b; });
      const cur = l > 900 && l < 4100 ? diff[k - 1] : l > 5700 && l < 8900 ? diff[k] : null;
      for (let r = 0; r < 8; r++) for (let b = 0; b < 8; b++) {
        const on = rows[r] & (128 >> b), hot = cur && cur[0] === r && cur[1] === b;
        g.put(1 + b, 1 + r, hot ? ':' : ' ', on ? OFF : MU, on ? TX : OFF);
      }
      dg.font = Object.assign({}, A.F, { 35: rows }); hashes.forEach(i => dg.dirty.add(i));
      if (label) label.textContent = '# U+0023 · ' + k + ' / ' + D + ' pixels';
    });
  })();

  }

  if (ATELIER_EFFECTS.frames) {
  // 6. Animation section: the frames play; the others barely fade.
  (() => {
    const frames = $$('.frames canvas'), tl = $('canvas[data-draw=timeline]'), g = tl._g;
    let last = -1;
    A.animate(t => {
      const f = Math.floor(t / 240) % 4; if (f === last) return; last = f;
      frames.forEach((c, i) => { c.style.opacity = i === f ? 1 : .72; });
      const src = P.timeline({ cur: f }); src.c.forEach((k, i) => g.put(i % g.w, Math.floor(i / g.w), k.ch, k.fg, k.bg || 'none'));
    });
  })();

  }

  if (ATELIER_EFFECTS.small) {
  // 7. Small things: the glyph of a feature key, an icon or a button letter swaps
  //    now and then, in its own color; the status bar cursor blinks.
  const scramble = (g, cells, seed, period, dur, delay) => {
    const L = A.layer(g);
    A.animate(t => {
      const l = (t + period - delay) % period;
      if (l < dur) cells.forEach(([x, y], n) => L.set(x, y, noise(seed, n, Math.floor(t / 110))));
      L.commit();
    });
  };
  $$('canvas[data-draw=key]').forEach((cv, i) => scramble(cv._g, [[1, 1]], i, 9000, 440, 1200 + i * 900));
  (() => { const cv = $('canvas[data-draw=icons]'), list = ['#', '*', '>', 'Aa', 'v']; list.forEach((c, i) => { const x = Math.floor(1 + (5 - c.length) / 2); scramble(cv._g, c.split('').map((_, j) => [x + j, i * 8 + 2]), 40 + i, 8800, 330, 1900 + i * 1700); }); })();
  $$('canvas[data-draw=buttons], canvas[data-draw=buttons2]').forEach((cv, i) => scramble(cv._g, [[2 + 9, 0]], 70 + i, 8000, 330, 3100 + i * 1500));
  (() => {
    const g = $('canvas[data-draw=status]')._g, L = A.layer(g);
    g.text(40, 1, 'READY', MU); g.snapshot();
    A.animate(t => { if (Math.floor(t / 600) % 2 === 0) L.set(45, 1, '_', MU); L.commit(); });
  })();
  }
}
