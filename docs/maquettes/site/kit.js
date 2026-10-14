// Mockup kit: draws cell art with the real Asciitect font and builds the application stand-in.
(function () {
  'use strict';
  const F = window.FONT, C = 8;
  const FONTS = {
    stock: F,
    brick: Object.assign({}, F, { 35: [0xFF, 0x88, 0x88, 0xFF, 0x22, 0x22, 0xFF, 0x00] }),
    diamond: Object.assign({}, F, { 35: [0x18, 0x3C, 0x7E, 0xFF, 0x7E, 0x3C, 0x18, 0x00] }),
  };
  // Resurrect 64, the application's default palette.
  const RES = '2e222f 3e3546 625565 966c6c ab947a 694f62 7f708a 9babb2 c7dcd0 ffffff 6e2727 b33831 ea4f36 f57d4a ae2334 e83b3b fb6b1d f79617 f9c22b 7a3045 9e4539 cd683d e6904e fbb954 4c3e24 676633 a2a947 d5e04b fbff86 165a4c 239063 1ebc73 91db69 cddf6c 313638 374e4a 547e64 92a984 b2ba90 0b5e65 0b8a8f 0eaf9b 30e1b9 8ff8e2 323353 484a77 4d65b4 4d9be6 8fd3ff 45293f 6b3e75 905ea9 a884f3 eaaded 753c54 a24b6f cf657f ed8099 831c5d c32454 f04f78 f68181 fca790 fdcbb0'.split(' ').map(c => '#' + c);

  function rng(seed) { let s = seed >>> 0; return function () { s = (Math.imul(s, 1664525) + 1013904223) >>> 0; return s / 4294967296; }; }
  function mk(w, h, bg) {
    const c = new Array(w * h);
    for (let i = 0; i < w * h; i++) c[i] = { ch: ' ', fg: '#fff', bg: bg || null };
    return {
      w, h, c,
      set(x, y, ch, fg, bg) { x = Math.round(x); y = Math.round(y); if (x < 0 || y < 0 || x >= w || y >= h) return; const k = c[y * w + x]; if (ch != null) k.ch = ch; if (fg) k.fg = fg; if (bg) k.bg = bg; },
      get(x, y) { return (x < 0 || y < 0 || x >= w || y >= h) ? null : c[y * w + x]; },
    };
  }
  function paint(cv, g, s, font) {
    font = font || F; cv.width = g.w * C * s; cv.height = g.h * C * s;
    const x = cv.getContext('2d');
    for (let j = 0; j < g.h; j++) for (let i = 0; i < g.w; i++) {
      const k = g.c[j * g.w + i];
      if (k.bg) { x.fillStyle = k.bg; x.fillRect(i * C * s, j * C * s, C * s, C * s); }
      if (k.ch === ' ') continue;
      const rows = font[k.ch.charCodeAt(0)]; if (!rows) continue;
      x.fillStyle = k.fg;
      for (let r = 0; r < C; r++) { const m = rows[r]; if (!m) continue; for (let b = 0; b < C; b++) if (m & (128 >> b)) x.fillRect((i * C + b) * s, (j * C + r) * s, s, s); }
    }
  }
  function skyBands(g, sky, rows) {
    for (let y = 0; y < rows; y++) {
      const t = y / rows * (sky.length - 1), bi = Math.min(sky.length - 2, Math.floor(t)), fr = t - bi;
      for (let x = 0; x < g.w; x++) { g.set(x, y, ' ', null, sky[bi]); if (fr > .5 && ((x + y) & 1)) g.set(x, y, fr > .75 ? '=' : '-', sky[bi + 1]); }
    }
  }

  function camp(w, h) {
    const g = mk(w, h, '#2e222f'), r = rng(11), hz = Math.round(h * .62);
    skyBands(g, ['#2e222f', '#323353', '#484a77', '#6b3e75', '#a24b6f', '#cf657f', '#f68181'], hz);
    for (let i = 0; i < w * .55; i++) g.set(r() * w | 0, r() * hz * .42 | 0, '.+*'[r() * 3 | 0], r() > .5 ? '#ffffff' : '#c7dcd0');
    const mx = Math.round(w * .72), my = Math.round(hz * .36), R = h >= 24 ? Math.max(3.2, h * .11) : Math.max(1.6, h * .12);
    for (let dy = -6; dy <= 6; dy++) for (let dx = -6; dx <= 6; dx++) {
      const d = Math.hypot(dx, dy);
      if (d <= R) g.set(mx + dx, my + dy, ' ', null, (dx > R * .3 || dy > R * .45) ? '#f9c22b' : '#fbff86');
      else if (d <= R + 1.1) g.set(mx + dx, my + dy, '.', '#fbff86');
    }
    g.set(mx - 1, my, 'o', '#d5e04b');
    const far = x => hz - Math.round(h * .2 * (.55 + .3 * Math.sin(x * .17 + .6) + .22 * Math.sin(x * .41 + 2)));
    const near = x => hz - Math.round(h * .13 * (.5 + .45 * Math.sin(x * .11 + 3.4) + .25 * Math.sin(x * .33)));
    for (let x = 0; x < w; x++) {
      for (let y = far(x); y < hz; y++) g.set(x, y, y === far(x) ? '^' : ' ', '#fca790', '#753c54');
      for (let y = near(x); y < hz; y++) g.set(x, y, y === near(x) ? (near(x + 1) < near(x) ? '/' : near(x + 1) > near(x) ? '\\' : '_') : ' ', '#a24b6f', '#45293f');
      if (r() < .55) { g.set(x, hz - 1, 'A', '#1ebc73', '#165a4c'); if (r() < .6) g.set(x, hz - 2, '^', '#239063'); }
      else g.set(x, hz - 1, '"', '#239063', '#165a4c');
    }
    for (let y = hz; y < h; y++) {
      const d = (y - hz) / (h - hz), bg = d < .34 ? '#0b8a8f' : d < .67 ? '#0b5e65' : '#323353';
      for (let x = 0; x < w; x++) { g.set(x, y, ' ', null, bg); if (r() < .16) g.set(x, y, r() < .5 ? '~' : '-', d < .34 ? '#30e1b9' : '#0eaf9b'); }
      const wd = 1 + ((y - hz) & 1);
      for (let dx = -wd; dx <= wd; dx++) g.set(mx + dx, y, '~', '#fbff86', ((y - hz) & 1) ? null : '#e6904e');
    }
    const top = x => h - 3 + Math.round(1.1 * Math.sin(x * .35 + 1)) + (x > w * .34 ? Math.round((x - w * .34) / (w * .1) * 3) : 0);
    for (let x = 0; x < w * .46; x++) for (let y = top(x); y < h; y++) g.set(x, y, y === top(x) ? (x & 1 ? '"' : ',') : ' ', '#547e64', '#2e222f');
    const fx = Math.round(w * .15), fy = top(fx) - 1;
    g.set(fx, fy, '^', '#f9c22b', '#fb6b1d'); g.set(fx - 1, fy, '(', '#f79617', '#ae2334'); g.set(fx + 1, fy, ')', '#f79617', '#ae2334');
    g.set(fx, fy - 1, '*', '#fbff86', '#f57d4a'); g.set(fx, fy - 2, "'", '#fbb954'); g.set(fx + 1, fy - 3, '.', '#fbb954');
    for (let dx = -1; dx <= 1; dx++) g.set(fx + dx, fy + 1, '=', '#cd683d', '#4c3e24');
    const tx = Math.round(w * .28), ty = top(tx) - 1;
    [['/', -2], [' ', -1], ['|', 0], [' ', 1], ['\\', 2]].forEach(a => g.set(tx + a[1], ty, a[0], '#fdcbb0', '#9e4539'));
    [['/', -1], ['_', 0], ['\\', 1]].forEach(a => g.set(tx + a[1], ty - 1, a[0], '#fdcbb0', '#cd683d'));
    g.set(tx, ty - 2, 'A', '#fdcbb0', '#e6904e');
    return g;
  }

  function dungeon(w, h) {
    const g = mk(w, h, '#1b1420'), r = rng(5);
    const rooms = [[.03, .08, .27, .4], [.38, .04, .24, .36], [.7, .08, .27, .5], [.03, .58, .3, .36], [.4, .54, .22, .4], [.69, .68, .28, .27]]
      .map(a => [Math.round(a[0] * w), Math.round(a[1] * h), Math.round(a[2] * w), Math.round(a[3] * h)]);
    const mid = q => [q[0] + (q[2] >> 1), q[1] + (q[3] >> 1)];
    rooms.forEach(q => { for (let y = q[1]; y < q[1] + q[3]; y++) for (let x = q[0]; x < q[0] + q[2]; x++) { const edge = x === q[0] || y === q[1] || x === q[0] + q[2] - 1 || y === q[1] + q[3] - 1; g.set(x, y, edge ? '#' : '.', edge ? '#7f708a' : '#4a4250', edge ? '#3e3546' : '#2e222f'); } });
    const carve = (x, y) => { const k = g.get(x, y); if (!k) return; if (k.ch === '#') g.set(x, y, '+', '#fbb954', '#4c3e24'); else if (k.ch === ' ') g.set(x, y, '.', '#4a4250', '#2e222f'); };
    [[0, 1], [1, 2], [0, 3], [3, 4], [4, 5], [2, 5]].forEach(l => {
      const a = mid(rooms[l[0]]), b = mid(rooms[l[1]]);
      for (let x = Math.min(a[0], b[0]); x <= Math.max(a[0], b[0]); x++) carve(x, a[1]);
      for (let y = Math.min(a[1], b[1]); y <= Math.max(a[1], b[1]); y++) carve(b[0], y);
    });
    const spot = i => { const q = rooms[i]; return [q[0] + 1 + (r() * (q[2] - 2) | 0), q[1] + 1 + (r() * (q[3] - 2) | 0)]; };
    const put = (i, ch, fg, bg) => { const p = spot(i); g.set(p[0], p[1], ch, fg, bg); };
    const pool = mid(rooms[4]);
    for (let dy = 0; dy < 2; dy++) for (let dx = -1; dx < 2; dx++) g.set(pool[0] + dx, pool[1] + dy + 1, '~', '#4d9be6', '#323353');
    const hero = mid(rooms[0]);
    for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
      const k = g.get(x, y), d = Math.hypot(x - hero[0], y - hero[1]);
      if (d > 4.6 || k.ch === ' ') continue;
      if (k.ch === '.') g.set(x, y, '.', '#e6904e', d < 2.5 ? '#676633' : '#4c3e24'); else if (k.ch === '#') g.set(x, y, '#', '#c7dcd0', '#625565');
    }
    g.set(hero[0], hero[1], '@', '#ffffff');
    put(1, 'g', '#91db69'); put(1, 'g', '#91db69'); put(3, 'g', '#91db69'); put(2, 'D', '#e83b3b'); put(4, 'r', '#ab947a');
    [0, 1, 2, 2, 3, 5].forEach(i => put(i, '$', '#f9c22b')); put(3, '!', '#ed8099'); put(5, '!', '#ed8099'); put(5, '>', '#8fd3ff');
    return g;
  }

  function skyline(w, h) {
    const g = mk(w, h, '#323353'), r = rng(23);
    skyBands(g, ['#323353', '#484a77', '#4d65b4', '#4d9be6', '#8fd3ff'], h);
    for (let i = 0; i < w * .4; i++) g.set(r() * w | 0, r() * h * .3 | 0, '.+'[r() * 2 | 0], '#c7dcd0');
    let x = 0;
    while (x < w) {
      const bw = 3 + (r() * 4 | 0), bh = Math.round(h * (.28 + r() * .5)), col = r() < .5 ? '#2e222f' : '#3e3546';
      for (let i = 0; i < bw && x + i < w; i++) for (let y = h - bh; y < h; y++) {
        g.set(x + i, y, ' ', null, col);
        if (i > 0 && i < bw - 1 && y > h - bh && ((y - (h - bh)) & 1)) g.set(x + i, y, '#', r() < .45 ? '#f9c22b' : '#625565');
      }
      if (r() < .4) g.set(x + (bw >> 1), h - bh - 1, '|', '#c7dcd0');
      x += bw + (r() < .3 ? 1 : 0);
    }
    return g;
  }

  function slime(_w, _h, d) {
    const f = +d.f || 0, w = 16, h = 11, g = mk(w, h, '#161b22');
    const hh = [6, 5, 6, 7][f % 4], hw = [5.2, 6.2, 5.2, 4.4][f % 4], cx = 8, by = 9.5;
    const inside = (x, y) => { const dx = (x + .5 - cx) / hw, dy = (by - (y + .5)) / hh; return y <= 9 && dy >= 0 && dx * dx + dy * dy <= 1; };
    for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
      if (!inside(x, y)) continue;
      const edge = !inside(x - 1, y) || !inside(x + 1, y) || !inside(x, y - 1);
      const dx = (x + .5 - cx) / hw, dy = (by - (y + .5)) / hh;
      g.set(x, y, edge ? ':' : ' ', '#165a4c', edge ? '#239063' : (dx < -.15 && dy > .5 ? '#91db69' : '#1ebc73'));
    }
    const ey = Math.round(by - hh * .5);
    g.set(5, ey, 'o', '#2e222f', '#cddf6c'); g.set(10, ey, 'o', '#2e222f', '#cddf6c'); g.set(7, ey + 1, '_', '#165a4c'); g.set(8, ey + 1, '_', '#165a4c');
    for (let x = Math.round(cx - hw); x < cx + hw; x++) g.set(x, 10, '=', '#3e3546');
    return g;
  }

  function banner(_w, _h, d) {
    const text = d.text || 'ASCII', pad = d.pad === '0' ? 0 : 1, g = mk(text.length * 8 + 2 * pad, 8 + 2 * pad, null);
    for (let i = 0; i < text.length; i++) { const rows = F[text.charCodeAt(i)]; for (let r = 0; r < 8; r++) for (let b = 0; b < 8; b++) if (rows[r] & (128 >> b)) g.set(pad + i * 8 + b, pad + r, d.ch || '#', d.fg || '#58a6ff', d.bg || '#14263b'); }
    return g;
  }

  function sheet() {
    const g = mk(16, 6, null);
    for (let i = 0; i < 95; i++) g.set(i % 16, i / 16 | 0, String.fromCharCode(32 + i), '#e6edf3', ((i % 16) + (i / 16 | 0)) & 1 ? '#161b22' : '#1c232c');
    g.set(14, 5, '~', '#0d1117', '#58a6ff');
    return g;
  }
  const ARTS = { camp, dungeon, skyline, slime, banner, sheet };

  function glyphBig(cv, ch, s, font, hot) {
    const rows = font[ch.charCodeAt(0)]; cv.width = cv.height = 8 * s + 1;
    const x = cv.getContext('2d'); x.fillStyle = '#283039'; x.fillRect(0, 0, cv.width, cv.height);
    for (let r = 0; r < 8; r++) for (let b = 0; b < 8; b++) { x.fillStyle = (rows[r] & (128 >> b)) ? '#e6edf3' : '#161b22'; x.fillRect(b * s + 1, r * s + 1, s - 1, s - 1); }
    if (hot) { x.strokeStyle = '#58a6ff'; x.lineWidth = 3; x.strokeRect(hot[0] * s + 2, hot[1] * s + 2, s - 3, s - 3); }
  }

  const TOOLS = ['M4 16l1-4 8-8 3 3-8 8z', 'M7 16h9M5 12l6-6 4 4-6 6H7z', 'M4 16L16 4', 'M4 5h12v10H4z', 'M5 10l5-5 5 5-5 5zM16 14v2', 'M12 4l4 4-2 2-4-4zM10 6l-6 6v4h4l6-6', 'M4 4h3M9 4h3M14 4h2v2M16 8v3M16 13v3h-2M12 16H9M7 16H4v-2M4 12V9M4 7V4', 'M5 5h10M10 5v11', 'M9 9m-5 0a5 5 0 1 0 10 0a5 5 0 1 0-10 0M13 13l4 4'];
  function timeline() {
    const layers = ['Fire', 'Camp', 'Trees', 'Lake', 'Sky'], n = 24;
    return '<div class="tl-layers"><div class="tl-head">&#9664; &#9654; &#8635;<span style="margin-left:auto">120 ms</span></div>'
      + layers.map((l, i) => '<div class="tl-row' + (i === 0 ? ' on' : '') + '"><u></u>' + l + '</div>').join('') + '</div>'
      + '<div class="tl-frames"><div class="tl-nums">' + Array.from({ length: n }, (_, i) => '<span class="' + (i === 2 ? 'cur' : '') + '">' + (i + 1) + '</span>').join('') + '</div>'
      + layers.map((l, li) => '<div class="tl-cells">' + Array.from({ length: n }, (_, i) => '<b class="' + ((i < 8 && (li < 2 || i % 4 === 0)) ? 'k' : '') + (i === 2 ? ' cur' : '') + '"></b>').join('') + '</div>').join('') + '</div>';
  }
  function app(o) {
    const art = o.art || 'camp', aw = +o.w || 42, ah = +o.h || 24, tab = o.tab || 'typo', wd = +o.wd || 1176, ht = +o.ht || 700;
    const right = tab === 'typo'
      ? '<canvas data-glyph="~" data-s="26" data-hot="5,3"></canvas><p class="am-note"><b>~</b> U+007E &middot; used 41&times; in this frame</p><canvas data-art="sheet" data-s="2"></canvas><p class="am-note">default.asciifont &middot; 8 &times; 8 &middot; 95 glyphs</p>'
      : '<canvas data-art="' + art + '" data-w="32" data-h="18" data-s="1" style="margin-top:9px;outline:1px solid var(--line)"></canvas><div class="am-kv">Frame<b>3 / 8</b></div><div class="am-kv">Duration<b>120 ms</b></div><div class="am-kv">Loop<b>on</b></div><div class="am-kv">Onion skin<b>&plusmn;1 frame</b></div>';
    return '<div class="am" style="width:' + wd + 'px;height:' + ht + 'px">'
      + '<div class="am-top"><i><canvas data-raw="A" data-s="2" data-fg="#0d1117"></canvas></i><span>File</span><span>Edit</span><span>View</span><span>Frame</span><span>Layer</span><span>Font</span><em>campfire.asciitect</em><span class="z" style="margin-left:18px">200%</span></div>'
      + '<div class="am-body"><div class="am-tools">' + TOOLS.map((p, i) => '<i class="' + (i === 0 ? 'on' : '') + '"><svg viewBox="0 0 20 20"><path d="' + p + '"/></svg></i>').join('') + '</div>'
      + '<div class="am-colors"><div class="am-sv"></div><div class="am-hue"></div><div class="am-hex"><b style="background:#f9c22b"></b><b style="background:#fb6b1d"></b><span>#F9C22B</span></div><div class="am-pal">' + RES.map(c => '<b style="background:' + c + '"></b>').join('') + '</div></div>'
      + '<div class="am-canvas"><canvas data-art="' + art + '" data-w="' + aw + '" data-h="' + ah + '" data-s="2"></canvas>' + (o.cursor ? '<svg class="am-cur" viewBox="0 0 20 20"><path d="M3 2l14 8-6 2-2 6z"/></svg>' : '') + '<div class="am-status">' + aw + ' &times; ' + ah + ' cells &middot; ' + aw * 16 + ' &times; ' + ah * 16 + ' px &middot; frame 3 / 8</div></div>'
      + '<div class="am-right"><div class="am-tabs"><span class="' + (tab === 'typo' ? 'on' : '') + '">Typographer</span><span class="' + (tab === 'anim' ? 'on' : '') + '">Animation</span></div>' + right + '</div></div>'
      + '<div class="am-time">' + timeline() + '</div></div>';
  }

  function init() {
    document.querySelectorAll('[data-app]').forEach(e => { e.innerHTML = app(e.dataset); });
    document.querySelectorAll('[data-timeline]').forEach(e => { e.innerHTML = timeline(); });
    document.querySelectorAll('canvas[data-art]').forEach(cv => { const d = cv.dataset; paint(cv, ARTS[d.art](+d.w || 0, +d.h || 0, d), +d.s || 2, FONTS[d.font || 'stock']); });
    document.querySelectorAll('canvas[data-glyph]').forEach(cv => { const d = cv.dataset; glyphBig(cv, d.glyph, +d.s || 20, FONTS[d.font || 'stock'], d.hot ? d.hot.split(',').map(Number) : null); });
    document.querySelectorAll('canvas[data-raw]').forEach(cv => { const d = cv.dataset, g = mk(1, 1, null); g.set(0, 0, d.raw, d.fg || '#e6edf3'); paint(cv, g, +d.s || 2, FONTS[d.font || 'stock']); });
  }
  window.K = { init, ARTS, RES };
})();
