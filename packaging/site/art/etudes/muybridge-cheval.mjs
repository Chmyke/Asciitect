// Study: The Horse in Motion (Eadweard Muybridge, 1878). A horse and its jockey gallop in place
// in front of the numbered backdrop of the plate; one stride per loop, drawn from a skeleton.
import { Canvas } from '../project-text.mjs';
import { TAU, loop, mix } from '../glyph-kit.mjs';

export const meta = {
  title: 'The Horse in Motion',
  category: 'place',
  rights: 'free',
  note: 'Le cheval et son jockey galopent sur place devant la toile rayée et numérotée, une foulée par boucle.',
};

const P = {
  paper: '#cdb58a', grain: '#b8a074', line: '#5e4528', ink: '#1e130a', coat: '#3a2816', sheen: '#9a7a4e',
  far: '#6e5434', silk: '#a8875a', silkInk: '#f0e2c0', track: '#8c7350', rake: '#6e5838', dust: '#e8d8b4', label: '#2e1f10', rider: '#4a3a2a',
};
const FRAMES = 12;
const GROUND = 246;
const LINE0 = 20;
const GAP = 40;
const fract = (v) => v - Math.floor(v);
const smooth = (e0, e1, x) => {
  const t = Math.max(0, Math.min(1, (x - e0) / (e1 - e0)));
  return t * t * (3 - 2 * t);
};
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
/** Distance from (x, y) to the segment a-b. */
function seg(x, y, [ax, ay], [bx, by]) {
  const dx = bx - ax;
  const dy = by - ay;
  const t = Math.max(0, Math.min(1, ((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy || 1)));
  return Math.hypot(ax + dx * t - x, ay + dy * t - y);
}

const deg = Math.PI / 180;
const step = ([x, y], len, a) => [x + Math.sin(a) * len, y + Math.cos(a) * len];

/** One leg at phase p: on the ground and sweeping back, then folded and thrown forward. */
function leg(top, p, front) {
  const stance = 0.36;
  let a;
  let flex;
  if (p < stance) {
    a = (28 - (58 * p) / stance) * deg;
    flex = 0;
  } else {
    const s = (p - stance) / (1 - stance);
    a = (-30 + 58 * smooth(0, 1, s)) * deg;
    // The knee folds the cannon back under the forearm, never up to the horizontal.
    flex = Math.sin(Math.PI * Math.min(1, s * 1.25)) * (front ? 62 : 50) * deg;
  }
  const knee = step(top, 46, a + (front ? 0 : -12 * deg));
  // The cannon hangs from the knee: folded back, but never further than 45 degrees (fore) or 60
  // (hind) from the vertical, so that no leg lies flat.
  const cannon = Math.max(front ? a - flex : a + 14 * deg - flex, (front ? -45 : -60) * deg);
  const hoof = step(knee, 46, cannon);
  return [[top, knee, 8.5], [knee, hoof, 5.5], [hoof, step(hoof, 5, cannon + 90 * deg), 4]];
}

/** The capsules of horse and rider at time t. */
function horse(t) {
  const bob = 5 * Math.sin(TAU * t + 1.2);
  const nod = 7 * Math.sin(TAU * t + 2.4);
  const caps = [];
  const hip = [196, 150 + bob];
  const shoulder = [312, 150 + bob];
  // Legs: hind left, hind right, fore left, fore right of a transverse gallop.
  const far = (list) => list.map((c) => [...c, 'far']);
  caps.push(...far(leg([hip[0] + 8, hip[1] - 4], fract(t + 0.1), false)));
  caps.push(...far(leg([shoulder[0] + 8, shoulder[1] - 4], fract(t + 0.4), true)));
  caps.push(...leg([hip[0] - 4, hip[1]], fract(t + 0.0), false));
  caps.push(...leg([shoulder[0] - 4, shoulder[1]], fract(t + 0.3), true));
  // Body, neck and head.
  caps.push([[200, 136 + bob], [306, 132 + bob], 27]);
  caps.push([[188, 140 + bob], [206, 130 + bob], 24]);
  const poll = [360, 76 + bob + nod];
  caps.push([[318, 126 + bob], poll, 14]);
  caps.push([poll, [388, 104 + bob + nod * 1.3], 11]);
  caps.push([[poll[0] - 4, poll[1] - 6], [poll[0] - 2, poll[1] - 16], 3]);
  // The tail streams back and waves.
  const root = [176, 122 + bob];
  for (let i = 0; i < 6; i++) {
    const s = i / 6;
    const a = [root[0] - 44 * s, root[1] + 20 * s + 8 * Math.sin(TAU * (t - s * 0.6)) * s];
    const b = [root[0] - 44 * (s + 1 / 6), root[1] + 20 * (s + 1 / 6) + 8 * Math.sin(TAU * (t - (s + 1 / 6) * 0.6)) * (s + 1 / 6)];
    caps.push([a, b, 6 - 4 * s]);
  }
  // The jockey, crouched over the withers.
  const j = bob * 0.6;
  const seat = [268, 100 + j];
  caps.push([seat, [296, 74 + j], 10, 'rider']);
  caps.push([[306, 60 + j], [306, 60 + j], 9, 'rider']);
  caps.push([[300, 52 + j], [316, 54 + j], 4, 'rider']);
  caps.push([seat, [294, 112 + j], 7, 'rider']);
  caps.push([[294, 112 + j], [284, 128 + j], 5, 'rider']);
  caps.push([[298, 80 + j], [334, 100 + bob], 4, 'rider']);
  return caps;
}

function frame(t) {
  const caps = horse(t);
  // Regions, in pixels of the 512 x 288 plate (8 px a cell).
  const regionAt = (cx, cy) => {
    const x = cx * 8;
    const y = cy * 8;
    let id = null;
    for (const [a, b, r, side] of caps) {
      if (seg(x, y, a, b) < r) {
        const k = side ?? 'horse';
        if (k === 'rider' || id === null || (k === 'horse' && id === 'far')) id = k;
      }
    }
    if (id) return id;
    return y > GROUND ? 'track' : 'paper';
  };
  const lineAt = (cx) => (cx * 8 + 4 - LINE0) % GAP === 0;
  const styles = {
    paper: {
      z: 0,
      fill: (cx, cy) => {
        if (cy > 1 && lineAt(cx)) return { ch: ':', fg: P.line, bg: P.paper };
        // The shadow of the horse and dust kicked up behind the hind legs.
        if (cy === 30 && cx > 18 && cx < 46) return { ch: '_', fg: P.grain, bg: P.paper };
        const dust = Math.sin(TAU * t) * 0.5 + 0.5;
        if (cy > 26 && cx > 14 && cx < 26 && hash(cx, cy + (Math.round(t * FRAMES) % FRAMES)) < dust * 0.25) return { ch: ramp(".,'`", hash(cy, cx)), fg: P.rake, bg: P.paper };
        return { ch: hash(cx, cy) < 0.06 ? '.' : ' ', fg: P.grain, bg: P.paper };
      },
    },
    track: {
      z: 1,
      fill: (cx, cy) => {
        if (cy === 30) return { ch: '_', fg: P.line, bg: P.paper };
        const v = hash(cx * 3, cy);
        return { ch: cy === 31 ? '¯' : v < 0.3 ? '~' : v < 0.45 ? '-' : v < 0.55 ? '.' : ' ', fg: cy === 31 ? P.line : P.rake, bg: P.track };
      },
    },
    far: {
      z: 2,
      edge: P.coat,
      solid: true,
      fill: (cx, cy) => ({ ch: ramp(':;=', hash(cx, cy)), fg: P.sheen, bg: P.far }),
    },
    horse: {
      z: 3,
      edge: P.ink,
      fill: (cx, cy) => {
        // Light from above: a light sheen along the back, the rest of the coat bare.
        const light = smooth(21, 12, cy) * 0.8 + 0.3 * hash(cx, cy) - 0.1;
        const ch = light > 0.72 ? '-' : light > 0.55 ? ':' : light > 0.4 ? '.' : light > 0.3 && hash(cy, cx) < 0.3 ? "'" : ' ';
        return { ch, fg: mix(P.far, P.dust, light * 0.7), bg: P.coat };
      },
    },
    // The jockey in light silks, outlined, so that he stands out against the dark coat.
    rider: {
      z: 4,
      edge: P.ink,
      solid: true,
      fill: (cx, cy) => ({ ch: ramp(".:'", hash(cx, cy)), fg: P.silkInk, bg: P.silk }),
    },
  };
  const cel = cells(64, 36, regionAt, styles);
  // The numbers over the lines, the caption on the track.
  for (let k = 0; k * GAP + LINE0 < 512; k++) {
    const label = String(k + 1);
    const cx = Math.floor((LINE0 + k * GAP) / 8) - (label.length > 1 ? 1 : 0);
    [...label].forEach((ch, i) => cel.set(cx + i, 1, ch, P.label));
  }
  const caption = 'THE HORSE IN MOTION   MUYBRIDGE 1878';
  const x0 = Math.floor((64 - caption.length) / 2);
  [...caption].forEach((ch, i) => cel.set(x0 + i, 34, ch, P.dust, P.track));
  for (let x = x0 - 1; x <= x0 + caption.length; x++) cel.set(x, 33, ' ', null, P.track);
  return cel;
}

export function draw(font) {
  const frames = loop(FRAMES, (f) => ({ ms: 90, cels: [frame(f / FRAMES)] }));
  return { cols: 64, rows: 36, font, palette: Object.values(P), layers: [{ name: 'Plate' }], frames };
}
