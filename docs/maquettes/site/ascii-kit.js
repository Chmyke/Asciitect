// ASCII art-direction kit: every frame, rule, title and button is a grid of cells
// drawn with the real Asciitect 8x8 font (window.FONT, printable ASCII only).
(function () {
  'use strict';
  const F = window.FONT, C = 8;

  function grid(w, h, bg) {
    const c = new Array(w * h);
    for (let i = 0; i < w * h; i++) c[i] = { ch: ' ', fg: '#fff', bg: bg || null };
    const g = {
      w, h, c, dirty: new Set(),
      put(x, y, ch, fg, bg) {
        x = Math.round(x); y = Math.round(y);
        if (x < 0 || y < 0 || x >= w || y >= h) return g;
        const i = y * w + x, k = c[i], was = k.ch + k.fg + k.bg;
        if (ch != null) k.ch = ch; if (fg) k.fg = fg; if (bg) k.bg = bg === 'none' ? null : bg;
        if (k.ch + k.fg + k.bg !== was) g.dirty.add(i);
        return g;
      },
      // A frozen copy of every cell, to animate from and return to.
      snapshot() { g.base = c.map(k => Object.assign({}, k)); return g; },
      restore(x, y) { const b = g.base[y * w + x]; return g.put(x, y, b.ch, b.fg, b.bg || 'none'); },
      get(x, y) { return (x < 0 || y < 0 || x >= w || y >= h) ? null : c[y * w + x]; },
      text(x, y, s, fg, bg) { for (let i = 0; i < s.length; i++) g.put(x + i, y, s[i], fg, bg); return g; },
      center(y, s, fg, bg) { return g.text(Math.floor((w - s.length) / 2), y, s, fg, bg); },
      right(x, y, s, fg, bg) { return g.text(x - s.length + 1, y, s, fg, bg); },
      hline(x, y, n, ch, fg, bg) { for (let i = 0; i < n; i++) g.put(x + i, y, ch[i % ch.length], fg, bg); return g; },
      vline(x, y, n, ch, fg, bg) { for (let i = 0; i < n; i++) g.put(x, y + i, ch[i % ch.length], fg, bg); return g; },
      fill(x, y, ww, hh, ch, fg, bg) { for (let j = 0; j < hh; j++) for (let i = 0; i < ww; i++) g.put(x + i, y + j, typeof ch === 'function' ? ch(i, j) : ch, typeof fg === 'function' ? fg(i, j) : fg, typeof bg === 'function' ? bg(i, j) : bg); return g; },
      // o: {h,v,tl,tr,bl,br,fg,bg,fill}
      box(x, y, ww, hh, o) {
        o = Object.assign({ h: '-', v: '|', tl: '+', tr: '+', bl: '+', br: '+' }, o || {});
        if (o.fill !== undefined) g.fill(x + 1, y + 1, ww - 2, hh - 2, o.fill, o.fg, o.bg);
        g.hline(x + 1, y, ww - 2, o.top || o.h, o.fg, o.bg); g.hline(x + 1, y + hh - 1, ww - 2, o.bottom || o.h, o.fg, o.bg);
        g.vline(x, y + 1, hh - 2, o.left || o.v, o.fg, o.bg); g.vline(x + ww - 1, y + 1, hh - 2, o.v, o.fg, o.bg);
        g.put(x, y, o.tl, o.fg, o.bg); g.put(x + ww - 1, y, o.tr, o.fg, o.bg); g.put(x, y + hh - 1, o.bl, o.fg, o.bg); g.put(x + ww - 1, y + hh - 1, o.br, o.fg, o.bg);
        return g;
      },
      // Big letters: every pixel of the 8x8 glyph becomes one cell.
      // o: {ch: string|'self'|fn(px,py,i,edge), fg: color|fn, bg: color|fn, gap, shadow:{dx,dy,ch,fg,bg}, outline}
      big(x, y, s, o) {
        o = o || {};
        const gap = o.gap == null ? 1 : o.gap, font = o.font || F;
        const on = (rows, px, py) => px >= 0 && py >= 0 && px < 8 && py < 8 && (rows[py] & (128 >> px));
        const layers = o.shadow ? [o.shadow, null] : [null];
        layers.forEach(sh => {
          let cx = x;
          for (let i = 0; i < s.length; i++) {
            const rows = font[s.charCodeAt(i)] || font[32];
            let wid = 0;
            for (let py = 0; py < 8; py++) for (let px = 0; px < 8; px++) {
              if (!on(rows, px, py)) continue;
              wid = Math.max(wid, px + 1);
              const n = on(rows, px, py - 1), so = on(rows, px, py + 1), we = on(rows, px - 1, py), ea = on(rows, px + 1, py);
              const edge = !(n && so && we && ea);
              if (sh) { g.put(cx + px + sh.dx, y + py + sh.dy, sh.ch || ' ', sh.fg, sh.bg); continue; }
              let ch;
              if (o.outline) {
                if (!edge) { if (o.inner) ch = o.inner; else continue; }
                else ch = (!n || !so) && (!we || !ea) ? '+' : (!n || !so) ? '-' : '|';
              } else ch = typeof o.ch === 'function' ? o.ch(px, py, i, edge) : o.ch === 'self' ? s[i] : (o.ch || '#');
              g.put(cx + px, y + py, ch, typeof o.fg === 'function' ? o.fg(px, py, i, edge) : o.fg, typeof o.bg === 'function' ? o.bg(px, py, i, edge) : o.bg);
            }
            cx += (o.mono ? 8 : (s[i] === ' ' ? 4 : wid)) + gap;
          }
        });
        return g;
      },
    };
    return g;
  }
  function bigWidth(s, o) {
    o = o || {}; const gap = o.gap == null ? 1 : o.gap; let w = 0;
    for (let i = 0; i < s.length; i++) {
      const rows = F[s.charCodeAt(i)]; let wid = 0;
      for (let py = 0; py < 8; py++) for (let px = 0; px < 8; px++) if (rows[py] & (128 >> px)) wid = Math.max(wid, px + 1);
      w += (o.mono ? 8 : (s[i] === ' ' ? 4 : wid)) + gap;
    }
    return w - gap;
  }

  // One small canvas per (font, glyph, color, scale), so a cell is one drawImage.
  const sprites = new WeakMap();
  function sprite(font, ch, fg, s) {
    let m = sprites.get(font); if (!m) sprites.set(font, m = new Map());
    const key = ch + fg + s; let cv = m.get(key);
    if (cv === undefined) {
      const rows = font[ch.charCodeAt(0)]; cv = null;
      if (rows) {
        cv = document.createElement('canvas'); cv.width = cv.height = C * s; const x = cv.getContext('2d'); x.fillStyle = fg;
        for (let r = 0; r < C; r++) { const q = rows[r]; if (!q) continue; for (let b = 0; b < C; b++) if (q & (128 >> b)) x.fillRect(b * s, r * s, s, s); }
      }
      m.set(key, cv);
    }
    return cv;
  }
  function cell(x, k, i, j, s, font) {
    const n = C * s;
    x.clearRect(i * n, j * n, n, n);
    if (k.bg) { x.fillStyle = k.bg; x.fillRect(i * n, j * n, n, n); }
    if (k.ch === ' ') return;
    const sp = sprite(font, k.ch, k.fg, s); if (sp) x.drawImage(sp, i * n, j * n);
  }
  const drawn = [];
  function draw(cv, g, s, font) {
    font = font || F; cv.width = g.w * C * s; cv.height = g.h * C * s;
    const x = cv.getContext('2d');
    for (let j = 0; j < g.h; j++) for (let i = 0; i < g.w; i++) cell(x, g.c[j * g.w + i], i, j, s, font);
    g.dirty.clear();
    if (!g.ctx) drawn.push(g);
    Object.assign(g, { ctx: x, s, font, cv }); cv._g = g;
    return cv;
  }
  // Repaints only the cells changed since the last paint.
  function flush() { drawn.forEach(g => { if (!g.dirty.size) return; g.dirty.forEach(i => cell(g.ctx, g.c[i], i % g.w, Math.floor(i / g.w), g.s, g.font)); g.dirty.clear(); }); }

  // Animations are pure functions of time, so a frame can be rendered at any t.
  // "#t=1200" in the URL freezes the page at 1200 ms (used to film it).
  const anims = []; let now = 0, frozen = /t=\d+/.test(location.hash);
  function animate(fn) { anims.push(fn); }
  function hash(a, b, c) { let h = (a * 374761393 + (b || 0) * 668265263 + (c || 0) * 2147483647) | 0; h = Math.imul(h ^ (h >>> 13), 1274126177); return ((h ^ (h >>> 16)) >>> 0) / 4294967296; }
  const NOISE = '.,:;+*#%&@$?!=~^';
  // A layer of temporary changes over a grid: cells set this frame stay changed,
  // cells set last frame but not this one return to the snapshot.
  function layer(g) {
    if (!g.base) g.snapshot();
    let prev = new Map(), next = new Map();
    return {
      set(x, y, ch, fg, bg) { if (x < 0 || y < 0 || x >= g.w || y >= g.h) return; next.set(y * g.w + x, [ch, fg, bg]); },
      commit() {
        prev.forEach((_, i) => { if (!next.has(i)) g.restore(i % g.w, Math.floor(i / g.w)); });
        next.forEach((v, i) => { const b = g.base[i]; g.put(i % g.w, Math.floor(i / g.w), v[0] == null ? b.ch : v[0], v[1] || b.fg, v[2] || b.bg || 'none'); });
        prev = next; next = new Map();
      },
    };
  }
  // opts.ignoreReducedMotion: mockups only, so a viewer whose system turns animations
  // off still sees them. A published page must keep honoring the setting.
  function start(opts) {
    const m = /t=(\d+)/.exec(location.hash), still = !(opts && opts.ignoreReducedMotion) && matchMedia('(prefers-reduced-motion: reduce)').matches;
    const step = t => { now = t; anims.forEach(fn => fn(t)); flush(); };
    if (m) { step(+m[1]); document.title = 'frame ' + m[1]; return; }
    if (still) return;
    // A timer rather than requestAnimationFrame: about 20 frames a second is the look,
    // and browsers already slow timers down in background tabs.
    const t0 = performance.now();
    setInterval(() => step(performance.now() - t0), 50);
  }

  // Draws a grid behind an element, sized to it in whole cells.
  function mount(el, painter, s) {
    s = s || 2; const cell = C * s;
    el.style.position = el.style.position || 'relative';
    el.style.isolation = 'isolate';
    const r = el.getBoundingClientRect();
    const cols = Math.ceil(r.width / cell), rows = Math.ceil(r.height / cell);
    el.style.minHeight = rows * cell + 'px';
    const g = grid(cols, rows, null);
    painter(g, cols, rows, el);
    const cv = draw(document.createElement('canvas'), g, s);
    cv.style.cssText = 'position:absolute;left:0;top:0;z-index:-1;image-rendering:pixelated;pointer-events:none';
    el.prepend(cv); el._g = g;
    return g;
  }

  // A canvas showing a fixed grid (for titles and labels).
  function canvas(g, s) { const cv = draw(document.createElement('canvas'), g, s || 2); cv.style.imageRendering = 'pixelated'; cv.style.display = 'block'; return cv; }

  // One or more lines of text in the 8x8 font. Lines are separated by "~~".
  function textGrid(t, fg, bg, padX, padY) {
    const lines = t.split('~~'); padX = padX || 0; padY = padY || 0;
    const w = Math.max(...lines.map(l => l.length)) + 2 * padX, g = grid(w, lines.length + 2 * padY, bg);
    lines.forEach((l, j) => g.text(padX, padY + j, l, fg));
    return g;
  }

  function tile(cols, rows, painter, s) { const g = grid(cols, rows, null); painter(g); return draw(document.createElement('canvas'), g, s || 2).toDataURL(); }

  function init(painters) {
    document.querySelectorAll('[data-t]').forEach(e => {
      const d = e.dataset, cols = d.colors ? d.colors.split(',') : null;
      const g = textGrid(d.t, d.fg || '#fff', d.bg || null, +d.px || 0, +d.py || 0);
      if (cols) g.c.forEach((k, i) => { if (k.ch !== ' ') k.fg = cols[(i % g.w + (i / g.w | 0)) % cols.length]; });
      const cv = canvas(g, +d.s || 2); cv.className = (e.className + ' at').trim(); cv.style.cssText += ';' + e.style.cssText; e.replaceWith(cv);
    });
    // Fixed canvases first: they change the layout that the mounted frames measure.
    document.querySelectorAll('canvas[data-draw]').forEach(cv => { const p = painters[cv.dataset.draw]; if (p) { const g = p(cv.dataset); draw(cv, g, +cv.dataset.s || 2); } });
    document.querySelectorAll('[data-paint]').forEach(e => { const p = painters[e.dataset.paint]; if (p) mount(e, p, +e.dataset.s || 2); });
  }

  window.A = { grid, draw, mount, canvas, textGrid, tile, init, bigWidth, F, animate, start, hash, flush, NOISE, layer, time: () => now, frozen: () => frozen };
})();
