// Study: Earthrise (Apollo 8, NASA, 1968). The Earth, half in sunlight, rises over the grey
// horizon of the Moon and sinks back, turning, its clouds running faster than its land.
import { Canvas } from '../project-text.mjs';
import { TAU, loop, mix } from '../glyph-kit.mjs';

export const meta = {
  title: 'Earthrise',
  category: 'place',
  rights: 'free',
  note: 'La Terre à demi éclairée monte au-dessus de l\'horizon lunaire puis redescend, en tournant, ses nuages plus vite que ses terres.',
};

const FRAMES = 48;
const fract = (v) => v - Math.floor(v);
const hash = (x, y) => fract(Math.sin(x * 127.1 + y * 311.7) * 43758.5453);

// --- Cell renderer (the same in each study of this batch) -----------------------------------
// The picture is a map of regions, `regionAt(x, y)` in cells. Each cell is sampled 4 x 4: a cell
// inside one region takes that region's fill; a cell on a border takes the outline glyph of the
// front region (higher in `order`), placed by where the region lies in the cell, over the
// ground of the region behind.

/** The outline glyph of a region covering `n` of a cell, its samples centered at (mx, my). */
function edgeGlyph(mx, my, n) {
  const ax = Math.abs(mx);
  const ay = Math.abs(my);
  if (n < 0.2 && ax > 0.15 && ay > 0.15) return my > 0 ? '.' : "'";
  if (ay > 2 * ax) {
    const yb = my > 0 ? 1 - n : n;
    return yb < 1 / 3 ? '¯' : yb < 2 / 3 ? '-' : '_';
  }
  if (ax > 2 * ay) return n > 0.4 ? '|' : mx > 0 ? '(' : ')';
  return mx * my > 0 ? '/' : '\\';
}

/** The glyph of `chars` at `v` in [0, 1]. */
const ramp = (chars, v) => [...chars][Math.max(0, Math.min([...chars].length - 1, Math.floor(v * [...chars].length)))];

/**
 * Renders a frame. `styles[id]` = { fill(cx, cy) => { ch, fg, bg }, edge: color or (cx, cy) =>
 * color, z }; a region without `edge` blends into its neighbours without an outline.
 */
function cells(cols, rows, regionAt, styles) {
  const cv = new Canvas(cols, rows);
  const N = 4;
  for (let cy = 0; cy < rows; cy++) {
    for (let cx = 0; cx < cols; cx++) {
      const hits = new Map();
      for (let j = 0; j < N; j++) {
        for (let i = 0; i < N; i++) {
          const id = regionAt(cx + (i + 0.5) / N, cy + (j + 0.5) / N);
          const h = hits.get(id) ?? { n: 0, x: 0, y: 0 };
          h.n += 1;
          h.x += (i + 0.5) / N - 0.5;
          h.y += (j + 0.5) / N - 0.5;
          hits.set(id, h);
        }
      }
      const ids = [...hits.keys()].sort((a, b) => styles[b].z - styles[a].z);
      const front = ids[0];
      const fs = styles[front];
      const put = (k) => cv.set(cx, cy, k.ch ?? ' ', k.ch && k.ch !== ' ' ? k.fg : null, k.bg);
      if (ids.length === 1 || !fs.edge) {
        // Without an outline, the region that holds most of the cell fills it.
        const most = [...hits.entries()].sort((a, b) => b[1].n - a[1].n)[0][0];
        put(styles[most].fill(cx, cy));
        continue;
      }
      const back = ids.slice(1).sort((a, b) => hits.get(b).n - hits.get(a).n)[0];
      const h = hits.get(front);
      const n = h.n / (N * N);
      const under = styles[back].fill(cx, cy);
      if (n > 0.8 && hits.get(back).n <= 2) {
        put(fs.fill(cx, cy));
        continue;
      }
      const ink = typeof fs.edge === 'function' ? fs.edge(cx, cy) : fs.edge;
      put({ ch: edgeGlyph(h.x / h.n, h.y / h.n, n), fg: ink, bg: n > 0.5 && fs.solid ? fs.fill(cx, cy).bg : under.bg });
    }
  }
  return cv;
}
const P = {
  space: '#06080c', night: '#06080c', star: '#9aa4b8', label: '#5a6476',
  ocean: '#1f4f8f', oceanLit: '#3d78c0', land: '#8a7048', landLit: '#b89a62', cloud: '#f2f4f8', cloudDim: '#9aa8c0',
  nightInk: '#22324e', rim: '#8cc0f0',
  moon: '#5a5650', moonLit: '#8a857c', moonDark: '#34322e', moonInk: '#b8b2a6', shadow: '#24221f',
};
const R = 9.5;
const EX = 41;
const L = (() => {
  const v = [-0.7, -0.45, 0.55];
  const n = Math.hypot(...v);
  return v.map((c) => c / n);
})();
const horizon = (x) => 25.5 + ((x - 32) / 32) ** 2 * 3;
// Craters on the lunar plain: flattened by the low view, wider than tall.
const craters = Array.from({ length: 16 }, (_, i) => {
  const x = hash(i, 1) * 64;
  const y = horizon(x) + 1.5 + hash(i, 2) * 9;
  const r = 0.8 + hash(i, 3) * 1.4 * ((y - 25) / 8);
  return { x, y, rx: r * 2.6, ry: r };
});

function frame(t) {
  // The Earth rises over the horizon and sinks back, turning, its clouds faster than the land.
  const ey = 22 - 6 * Math.sin(TAU * t - Math.PI / 2) - 1;
  const spin = TAU * t;
  const sphere = (cx, cy) => {
    const dx = (cx + 0.5 - EX) / R;
    const dy = (cy + 0.5 - ey) / R;
    const z = Math.sqrt(Math.max(0, 1 - dx * dx - dy * dy));
    const light = dx * L[0] + dy * L[1] + z * L[2];
    const lon = Math.atan2(dx, z);
    const lat = Math.asin(Math.max(-1, Math.min(1, -dy)));
    return { light, lon, lat };
  };
  const regionAt = (x, y) => {
    for (const c of craters) if (((x - c.x) / c.rx) ** 2 + ((y - c.y) / c.ry) ** 2 < 1) return 'crater';
    if (y > horizon(x)) return 'moon';
    if ((x - EX) ** 2 + (y - ey) ** 2 < R * R) return 'earth';
    return 'space';
  };
  const styles = {
    space: {
      z: 0,
      fill: (cx, cy) => {
        if (hash(cx, cy) < 0.035) {
          const tw = Math.sin(TAU * (t * 3 + hash(cy, cx)));
          return { ch: tw > 0.5 ? '+' : tw > -0.3 ? '.' : '·', fg: P.star, bg: P.space };
        }
        return { ch: ' ', bg: P.space };
      },
    },
    earth: {
      z: 1,
      edge: (cx, cy) => (sphere(cx, cy).light > 0 ? P.rim : P.nightInk),
      fill: (cx, cy) => {
        const { light, lon, lat } = sphere(cx, cy);
        const land = Math.sin(2 * (lon + spin) + 1) * Math.cos(2.5 * lat) + 0.6 * Math.sin(3 * (lon + spin) - 2 * lat);
        const cl = Math.sin(4 * (lon + 2 * spin) + 3 * lat + 2 * Math.sin(2 * lat)) + 0.7 * Math.sin(5 * (lon + 2 * spin) - 2 * lat);
        if (light < 0.05) {
          // The night side: barely there, a few clouds catching earthshine.
          return { ch: cl > 1.2 ? '.' : ' ', fg: P.nightInk, bg: P.night };
        }
        // Day side: the glyphs carry the light, over the dark of space.
        const lit = Math.min(1, light * 1.3);
        const isLand = land > 0.75;
        if (cl > 0.6) return { ch: ramp("-~=o*@", (cl - 0.6) / 1.1 * 0.6 + lit * 0.4), fg: mix(P.cloudDim, P.cloud, lit), bg: P.night };
        if (isLand) return { ch: ramp(".:;%#", lit * 0.8 + 0.2 * hash(cx, cy)), fg: mix(P.land, P.landLit, lit), bg: P.night };
        return { ch: ramp(".-~=", lit * 0.7 + 0.3 * hash(cx, cy)), fg: mix(P.ocean, P.oceanLit, lit), bg: P.night };
      },
    },
    moon: {
      z: 2,
      edge: P.moonInk,
      solid: true,
      fill: (cx, cy) => {
        const far = Math.max(0, Math.min(1, (cy - 25) / 10));
        const r = hash(cx, cy);
        return { ch: ramp(far < 0.3 ? "._-" : "..,:;_", r), fg: mix(P.moon, P.moonInk, r * far), bg: P.moonDark };
      },
    },
    crater: {
      z: 3,
      edge: P.moonInk,
      fill: (cx, cy) => {
        // Inside a crater: the far wall lit, the near one in shadow.
        const c = craters.find((k) => ((cx + 0.5 - k.x) / k.rx) ** 2 + ((cy + 0.5 - k.y) / k.ry) ** 2 < 1.2) ?? craters[0];
        const lit = cx + 0.5 > c.x;
        return { ch: lit ? ':' : ' ', fg: P.moonInk, bg: lit ? P.moonDark : P.shadow };
      },
    },
  };
  const cel = cells(64, 36, regionAt, styles);
  const label = 'EARTHRISE  APOLLO 8  1968';
  [...label].forEach((ch, i) => cel.set(2 + i, 1, ch, P.label));
  return cel;
}

export function draw(font) {
  const frames = loop(FRAMES, (f) => ({ ms: 150, cels: [frame(f / FRAMES)] }));
  return { cols: 64, rows: 36, font, palette: Object.values(P), layers: [{ name: 'Earthrise' }], frames };
}
