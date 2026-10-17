// Famous pictures redrawn in glyphs for the gallery of the showcase page. Each piece paints its
// picture with the kit of glyph-paint.mjs (from memory of the work, nothing is traced): flat
// grounds, and strokes about one cell apart so that each cell holds one stroke and becomes one
// glyph. The works are in the public domain, except Skull On Fire, a painting of the game
// Minecraft by Kristoffer Zetterstrand, redrawn here as a tribute: its shapes are read pixel by
// pixel from a copy of the painting, its glyphs are drawn the same way as the others.
import {
  TAU, bounds, fbm, fract, glyphs, inside, lines, memo, mix, nearest, noise, paint, ramp, rgb, rng, smooth, spline,
} from './glyph-paint.mjs';

const W = 512;
const H = 288;
const COLS = 64;
const ROWS = 36;

/** Turns a piece into a project: one layer, one cel per frame. */
export function build(piece, font) {
  const sets = Object.fromEntries(Object.entries(piece.sets).map(([k, chars]) => [k, glyphs(font, chars)]));
  const frames = [];
  for (let f = 0; f < piece.frames; f++) {
    const t = f / piece.frames;
    const cel = paint({
      cols: COLS, rows: ROWS, font, picture: piece.picture(t), ground: piece.ground(t), palette: piece.palette, sets, set: piece.set, cover: piece.cover,
    });
    if (piece.after) piece.after(cel, t);
    frames.push({ ms: typeof piece.ms === 'function' ? piece.ms(f) : piece.ms, cels: [cel] });
  }
  return { cols: COLS, rows: ROWS, font, palette: piece.palette, layers: [{ name: piece.layer }], frames };
}

const colors = (P) => Object.fromEntries(Object.entries(P).map(([k, v]) => [k, rgb(v)]));
/** Paints `ink` over `c` where `a` (in [0, 1]) covers it. */
const over = (c, ink, a) => (a > 0 ? mix(c, ink, a) : c);

// --- The Great Wave off Kanagawa (Hokusai, about 1831) -------------------------------------

function greatWave() {
  const P = {
    paper: '#efe3c6', paper2: '#d9c7a0', dusk: '#a89a7e', cloud: '#7e725e',
    ink: '#0c1b36', deep: '#163463', blue: '#27568f', mid: '#4a7cb4', light: '#86acd3', pale: '#bcd2e3',
    white: '#fbf7ec', fuji: '#6f88a4', fuji2: '#3b516e',
  };
  const C = colors(P);
  const back = spline([[-30, 300], [18, 232], [60, 160], [110, 96], [172, 48], [240, 22], [300, 26], [346, 46], [372, 72], [386, 102]], 14);
  const hollow = spline([[386, 102], [358, 92], [324, 90], [294, 105], [274, 134], [268, 171], [282, 211], [308, 247], [344, 300]], 14);
  const body = [...back, ...hollow.slice(1)];
  const lip = hollow.slice(0, Math.floor(hollow.length * 0.42));
  const lipLen = nearest(lip, ...lip[lip.length - 1]).s;
  const crest = back.slice(Math.floor(back.length * 0.5));
  const rightTop = spline([[392, 300], [420, 236], [452, 194], [486, 170], [520, 162]], 10);
  const rightBody = [...rightTop, [520, 300]];
  const inBodyBox = bounds(body);
  const nearLipBox = bounds(lip, 30);
  // Fields of the still shapes, computed once.
  const inBody = memo((x, y) => (inBodyBox(x, y) && inside(body, x, y) ? 1 : 0), W, H);
  const dBack = memo((x, y) => nearest(back, x, y).d, W, H);
  const dHollow = memo((x, y) => nearest(hollow, x, y).d, W, H);
  const dCrest = memo((x, y) => nearest(crest, x, y).d, W, H);
  const lipD = memo((x, y) => (nearLipBox(x, y) ? nearest(lip, x, y).d : 99), W, H);
  const lipS = memo((x, y) => (nearLipBox(x, y) ? nearest(lip, x, y).s : 0), W, H);
  const inRight = memo((x, y) => (x > 388 && inside(rightBody, x, y) ? 1 : 0), W, H);
  const dRight = memo((x, y) => nearest(rightTop, x, y).d, W, H);
  const spray = Array.from({ length: 90 }, (_, i) => {
    const r = rng(7 + i * 31);
    return { s: r(), off: 4 + r() * 30, speed: 0.5 + r() * 0.8, phase: r() };
  });

  /** Foam: speckles in the water, drifting with the wave. */
  const foam = (x, y, t) => noise(x / 5 + t * 2, y / 4, 20) * smooth(0.3, 0.7, noise(x / 30, y / 30, 19));
  const fujiTop = (x) => 172 + Math.abs(x - 346) * 0.82 - (x - 346) ** 2 * 0.0006;
  const seaTop = (x, t) => 238 + 4 * Math.sin(x / 13 + t * TAU) + 2 * Math.sin(x / 5.3);
  const frontTop = (x, t) => 206 + ((x - 205) / 52) ** 2 * 46 + 2 * Math.sin(t * TAU);

  /** The flat color under the strokes. */
  const ground = (t) => (x, y) => {
    if (y > frontTop(x, t)) return C.blue;
    if (inBody(x, y)) return y < 124 && dCrest(x, y) < 22 ? C.white : C.deep;
    if (inRight(x, y)) return C.deep;
    if (y > seaTop(x, t)) return C.blue;
    if (y > fujiTop(x) && y < 250) return y < 192 ? C.white : C.fuji;
    return y < 8 ? C.cloud : y < 16 ? C.dusk : C.paper;
  };

  const picture = (t) => {
    const drops = spray.map((d) => {
      const s = fract(d.s + t * d.speed * 0.25);
      const at = lip[Math.min(lip.length - 1, Math.floor(s * lip.length))];
      const fall = fract(d.phase + t);
      return [at[0] + 6 + d.off * 0.9 + fall * 20, at[1] - d.off * 0.6 + fall * fall * 34];
    });
    return (x, y) => {
      // Sky: paper, a dark band at the top, a few streaks of cloud.
      let c = y < 8 ? C.cloud : y < 16 ? C.dusk : C.paper;
      if (y >= 16) c = over(c, C.paper2, lines(y + 4, 8, 1.2) * smooth(0.55, 0.7, fbm(x / 60, y / 18, 3)) * smooth(140, 40, y));
      // Mount Fuji, far away under the wave: snow cap, ridges falling from the top.
      const top = fujiTop(x);
      if (y > top && y < 250) {
        if (y < 192 + 3 * Math.sin(x * 0.4)) c = over(C.white, C.fuji, lines(x - 346, 9, 1.4) * smooth(180, 192, y));
        else c = over(C.fuji, C.fuji2, lines(Math.atan2(x - 346, y - 150) * 70, 8, 1.6));
      }
      // The sea behind: rows of little crests.
      const sea = seaTop(x, t);
      if (y > sea) c = over(C.blue, C.light, lines(y - sea + 3 * Math.sin(x / 6 + t * TAU), 8, 1.5));
      // Flecks of foam riding the little crests.
      if (y > sea && noise(x / 9 - t * 3, (y - sea) / 8, 21) > 0.68 && lines(y - sea + 3 * Math.sin(x / 6 + t * TAU), 8, 1.5) > 0.5) c = C.white;
      // The wave on the right: lines along its back, foam at the crest.
      if (inRight(x, y)) {
        const d = dRight(x, y);
        c = d < 6 + 4 * noise(x / 7 - t * 2, 0, 22) ? C.white : over(C.deep, d < 16 ? C.pale : C.mid, lines(d, 8, 1.8));
        if (d < 12 && d > 4 && foam(x, y, t) > 0.6) c = C.white;
      }
      // The big wave: streaks running along its back, a white net at the crest, a pale inner face.
      if (inBody(x, y)) {
        const d = dBack(x, y);
        const h = dHollow(x, y);
        const wobble = 2.5 * Math.sin(d / 23 + y / 40) + 1.5 * Math.sin(TAU * t + d / 11);
        c = over(C.deep, ramp([C.white, C.pale, C.light, C.mid, C.blue], d / 80), lines(d + wobble, 8, 1.8));
        if (h < 14) c = over(c, C.pale, lines(h, 7, 1.5));
        // White caps breaking along the back, flecks scattered in the water.
        if (d < 9 && y < 220 && noise(d / 4 + t * 2, (x + y) / 14, 23) > 0.45) c = C.white;
        if (d > 9 && foam(x, y, t) > 0.72) c = C.pale;
        if (d < 1.6) c = C.ink;
        // The crest: white foam full of bubbles of every size.
        if (y < 124 && dCrest(x, y) < 22) {
          const kx = Math.floor(x / 8);
          const ky = Math.floor(y / 8);
          const r0 = 1.2 + 2.2 * noise(kx * 1.7, ky * 1.3, 24);
          const ox = 2 * (noise(kx, ky, 25) - 0.5);
          const ring = Math.abs(Math.hypot(fract(x / 8) * 8 - 4 - ox, fract(y / 8) * 8 - 4) - r0);
          c = ring < 0.8 && noise(kx * 0.9, ky * 1.1 + t * 2, 26) > 0.25 ? C.mid : C.white;
        }
      }
      // The small wave in front, shaped like the mountain, foam on its peak.
      const ft = frontTop(x, t);
      if (y > ft) {
        const cap = 5 + 5 * noise(x / 6, t * 3, 27);
        c = y - ft < cap ? C.white : over(C.blue, C.pale, lines(y - ft + 2, 8));
        if (y - ft > cap && y - ft < cap + 8 && foam(x, y, t) > 0.55) c = C.white;
      }
      // Claws of foam reaching from the lip into the hollow, outlined in blue.
      if (!inBody(x, y)) {
        const d = lipD(x, y);
        if (d < 30) {
          const s = lipS(x, y);
          const along = s / lipLen;
          const finger = Math.pow(0.5 + 0.5 * Math.cos(TAU * (s / 13 + 0.12 * Math.sin(t * TAU + along * 4))), 3);
          const reach = 3 + 21 * finger * (0.35 + along);
          if (d < reach) c = reach - d < 1.8 ? C.mid : C.pale;
        }
      }
      // Spray thrown off the crest.
      for (const [i, [sx, sy]] of drops.entries()) if ((x - sx) ** 2 + (y - sy) ** 2 < (i % 3 ? 2.2 : 4)) c = i % 2 ? C.mid : C.light;
      return c;
    };
  };

  return {
    layer: 'Wave',
    frames: 8,
    ms: 140,
    palette: Object.values(P),
    picture,
    ground,
    cover: 0.55,
    sets: { main: " .,:;'`~-_|/\\()<>^vo°·¸╱╲─│╭╮╯╰" },
  };
}

// --- The Starry Night (van Gogh, 1889) -----------------------------------------------------

function starryNight() {
  const P = {
    night: '#0f2058', deep: '#1c3f8f', blue: '#3466bd', sky: '#6094da', light: '#9cc0ea', pale: '#d2e4f2', teal: '#7ec4c4',
    white: '#fbf8e2', yellow: '#f7de5e', gold: '#e2a636', orange: '#d0782a', hill: '#6fb0b4', hill2: '#173e5e',
    house: '#1c2850', roof: '#93a8dc', lamp: '#f5cf50', cypress: '#0b150e', cypress2: '#3a5a31', cypress3: '#86934a',
  };
  const C = colors(P);
  // Stars and moon sit in the middle of a cell, so that their core is one glyph.
  const stars = [[148, 36, 9], [236, 76, 7], [332, 28, 8], [404, 84, 10], [460, 132, 7], [108, 116, 7], [196, 156, 6], [372, 148, 7], [292, 180, 5]];
  const moon = [468, 44, 13];
  const swirls = [[216, 104, 64, 1], [316, 118, 50, -1]];
  const hillTop = (x) => 198 + 12 * Math.sin(x / 58 + 0.5) + 6 * Math.sin(x / 21);
  const roofs = (x) => 226 + 5 * Math.sin(x / 70);
  const cypress = (x, y) => {
    const c = 74 + 9 * Math.sin(y / 42) + 4 * Math.sin(y / 13);
    const half = 7 + 42 * Math.pow(y / H, 0.9) + 6 * Math.sin(y / 8 + x / 40);
    return (x - c) / half;
  };
  const psiField = memo((x, y) => {
    let psi = y + 9 * Math.sin(x / 46 + 1) + 5 * Math.sin(x / 19 + y / 31);
    for (const [sx, sy, R, dir] of swirls) {
      const dx = x - sx;
      const dy = (y - sy) * 1.2;
      const r = Math.hypot(dx, dy);
      const w = smooth(R, R * 0.45, r);
      if (w > 0) psi = psi * (1 - w) + (r + dir * (Math.atan2(dy, dx) / TAU) * 9) * w;
    }
    return psi;
  }, W, H);
  const swirlOf = (x, y) => Math.max(...swirls.map(([sx, sy, R]) => smooth(R * 0.95, R * 0.6, Math.hypot(x - sx, (y - sy) * 1.2))));

  const ground = () => (x, y) => {
    if (Math.abs(cypress(x, y)) < 1) return C.cypress;
    if (y > roofs(x)) return C.house;
    if (y > hillTop(x)) return C.hill2;
    if (Math.hypot(x - moon[0], y - moon[1]) < moon[2]) return C.yellow;
    if (stars.some(([sx, sy]) => Math.hypot(x - sx, y - sy) < 4)) return C.gold;
    return swirlOf(x, y) > 0.6 ? C.blue : C.deep;
  };

  const picture = (t) => (x, y) => {
    // The sky flows in strokes, level lines of a stream wrapping around the swirls; families
    // of color interleave like brush strokes, white where the stream turns.
    const psi = psiField(x, y);
    const family = Math.floor(psi / 8 + 0.5);
    const tone = noise(family * 0.7, x / 50, 3);
    const swirl = swirlOf(x, y);
    const ink = swirl > 0.5 ? (tone > 0.35 ? C.white : C.pale) : tone > 0.62 ? C.pale : tone > 0.4 ? C.light : tone > 0.2 ? C.sky : C.teal;
    let c = over(swirl > 0.6 ? C.blue : C.deep, ink, lines(psi - t * 8, 8, swirl > 0.5 ? 2.2 : 2) * (swirl > 0.5 ? 1 : smooth(0.1, 0.22, noise(x / 12, family, 5))));
    // Stars: a white core, rings of yellow light around it, breathing.
    for (const [i, [sx, sy, r0]] of stars.entries()) {
      const r = Math.hypot(x - sx, y - sy);
      const R = r0 * (2.7 + 0.4 * Math.sin(TAU * (t + i / 7)));
      if (r < 3) c = C.white;
      else if (r < 5) c = C.gold;
      else if (r < R) c = over(c, r < R * 0.6 ? C.yellow : C.gold, lines(r - 5 - t * 6, 6, 2));
    }
    // The moon: a yellow crescent in rings of gold.
    const [mx, my, mr] = moon;
    const r = Math.hypot(x - mx, y - my);
    if (r < mr * 2.5) c = over(c, C.gold, lines(r - t * 6, 6, 2) * smooth(mr * 2.5, mr * 1.2, r));
    if (r < mr) c = Math.hypot(x - mx - 6, y - my + 4) > mr * 0.8 ? C.yellow : C.deep;
    // Hills rolling under the sky.
    const hill = hillTop(x);
    if (y > hill) c = over(C.hill2, C.hill, lines(y - hill + 3 * Math.sin(x / 25), 8, 1.8));
    // The village: houses two cells wide, a roof / \ over lit windows, the church spire.
    const top = roofs(x);
    if (y > top) {
      const col = Math.floor(x / 16);
      const wx = x - col * 16;
      const eave = Math.ceil((top + 4) / 8) * 8 + (noise(col, 0, 4) > 0.5 ? 8 : 0);
      c = C.house;
      if (y < eave && Math.abs(y - (eave - 8 + Math.abs(wx - 8))) < 1.3) c = C.roof;
      const wy = y - eave;
      if (wy > 0 && Math.abs(fract(wx / 8) - 0.5) < 0.2 && Math.abs(fract(wy / 8) - 0.5) < 0.2 && noise(col * 3.1 + Math.floor(wx / 8), Math.floor(wy / 8), 8) > 0.4) c = C.lamp;
    }
    const spire = Math.abs(x - 260);
    if (y > 136 + spire * 7 && y < top + 8 && spire < 9) c = Math.abs(spire - (y - 136) / 7) < 1.3 || spire < 1 ? C.roof : C.house;
    // The cypress in front: a dark flame climbing out of the frame.
    const u = cypress(x, y);
    if (Math.abs(u) < 1) {
      const lick = lines(u * 16 + y / 12 - t * 4, 8, 1.8);
      c = over(C.cypress, noise(u * 3, y / 30, 9) > 0.5 ? C.cypress3 : C.cypress2, lick);
    }
    return c;
  };

  return {
    layer: 'Night',
    frames: 8,
    ms: 150,
    palette: Object.values(P),
    picture,
    ground,
    cover: 0.5,
    sets: { main: " .,:;'`~-_|/\\()<>^°·╱╲─│╭╮╯╰" },
    after: (cel, t) => {
      for (const [i, [sx, sy]] of stars.entries()) cel.set(Math.floor(sx / 8), Math.floor(sy / 8), (i + Math.floor(t * 8)) % 3 ? '*' : '+', P.white, P.gold);
    },
  };
}

// --- Red Fuji, or Fine Wind, Clear Morning (Hokusai, about 1831) ---------------------------

function redFuji() {
  const P = {
    sky0: '#1c3c82', sky1: '#3567b2', sky2: '#77a3d6', sky3: '#b9d2ea', cloud: '#f6f3ea', cloud2: '#c9d8e8',
    brown: '#3f1d15', rust: '#76291a', red: '#a63d29', red2: '#b9573a', snow: '#f4f0e6',
    green: '#2c5c3e', green2: '#1d4230', moss: '#7fb05e', fir: '#4f8f52',
  };
  const C = colors(P);
  const SKY = [C.sky0, C.sky1, C.sky2, C.sky3];
  const slope = (x) => {
    if (x < 284) return 50 + 212 * Math.pow((284 - x) / 300, 0.74);
    if (x > 316) return 50 + 168 * Math.pow((x - 316) / 214, 0.8);
    return 50 + 3 * Math.abs(Math.sin((x - 284) / 6));
  };
  const forest = (x) => 240 + 7 * Math.sin(x / 37) + 4 * Math.sin(x / 11);
  // Banks of mackerel cloud, low in the sky, thicker on the left.
  const bank = (x, y) => y > 100 && y < 214 && fbm(x / 60, y / 18, 31, 3) - smooth(360, 100, x) * 0.14 - smooth(110, 180, y) * 0.05 < 0.47;
  const band = (y) => Math.min(3, Math.floor(y / 64));

  const ground = () => (x, y) => {
    if (y > forest(x)) return C.green2;
    const top = slope(x);
    if (y > top) return (y - 50) / 200 < 0.3 ? C.brown : C.red;
    return bank(x, y) ? C.cloud : SKY[band(y)];
  };
  const picture = (t) => (x, y) => {
    // Sky: four bands of blue, each fraying into the next in strokes.
    const b = band(y);
    const into = smooth(b * 64 + 24, b * 64 + 64, y);
    let c = over(SKY[b], SKY[Math.min(3, b + 1)], lines(y + 2 * Math.sin(x / 30), 8, 1.6) * (noise(x / 14, Math.floor(y / 8), 32) < into ? 1 : 0));
    // The clouds: white banks, their scales drawn in blue, drifting two pixels a frame (one
    // pixel is too little to change a glyph).
    if (bank(x, y)) {
      const u = x - t * 16;
      const scale = Math.floor(y / 8) * 8 + 6 - 3 * Math.abs(Math.sin((Math.PI * (u + (Math.floor(y / 8) % 2) * 4)) / 8));
      c = over(C.cloud, C.cloud2, smooth(1.3, 0.4, Math.abs(y - scale)));
    }
    // The mountain: ridges falling from the summit, dark red above with snow in the gullies.
    const top = slope(x);
    if (y > top) {
      const v = (y - 50) / 200;
      const phi = Math.atan2(x - 300, y - 30);
      const ridge = lines(phi * 140, 7, 1.8);
      c = v < 0.3 ? over(C.brown, C.rust, ridge) : over(C.red, v > 0.62 ? C.red2 : C.rust, ridge);
      const snowLine = 72 + 34 * noise(phi * 8, 0, 5);
      if (y < snowLine && lines(phi * 90, 7, 2.4) > 0.5) c = C.snow;
    }
    // The forest at the foot: rows of firs.
    if (y > forest(x)) {
      const lx = (fract(x / 8 + Math.floor(y / 8) * 0.5) - 0.5) * 8;
      const ly = fract(y / 8) * 8;
      c = Math.abs(ly - 1 - Math.abs(lx) * 0.9) < 1.2 && Math.abs(lx) < 3.5 ? (noise(x / 20, y / 10, 4) > 0.45 ? C.moss : C.fir) : C.green2;
    }
    return c;
  };

  return {
    layer: 'Fuji',
    frames: 8,
    ms: 160,
    palette: Object.values(P),
    picture,
    ground,
    cover: 0.55,
    sets: { main: " .,:;'`~-_|/\\()<>^v°·╱╲─│╭╮╯╰" },
  };
}

// --- Wanderer above the Sea of Fog (Friedrich, 1818) ---------------------------------------

function wanderer() {
  const P = {
    sky: '#c8d0d5', sky2: '#9fadb7', cream: '#e9e2d0', white: '#f6f4ee', fog: '#d7dcdd', fog2: '#aab5bb', fog3: '#7d8b95',
    mount: '#8796a2', mount2: '#5a6a77', rock: '#4c4741', rock2: '#28241f', rock3: '#80786e', tree: '#33443a',
    coat: '#1b261f', coat2: '#4a5d50', hair: '#8e5f3c', hair2: '#c99258', cane: '#2b1f15',
  };
  const C = colors(P);
  const horizon = (x) => 122 + 6 * Math.sin(x / 50);
  const ridge = (x) => (x < 230 ? 108 + 12 * noise(x / 22, 0, 2) + (230 - x) * 0.04 : x > 410 && x < 452 ? 96 + Math.abs(x - 431) * 0.1 : 116 + 8 * noise(x / 18, 1, 2));
  // Crags breaking through the fog, jagged, with firs on their crests.
  const peak = (x, x0, w, y0) => {
    const u = (x - x0) / w;
    if (Math.abs(u) > 1) return 999;
    const teeth = Math.abs(fract(x / 23 + 0.3 * noise(x / 30, x0, 3)) - 0.5) * 2;
    return y0 + 40 * u * u + 16 * teeth + 6 * noise(x / 5, x0, 4);
  };
  const crag = (x) => Math.min(peak(x, 84, 84, 150), peak(x, 150, 40, 176), peak(x, 424, 66, 168), peak(x, 488, 40, 186));
  const rockTop = (x) => 226 + 14 * noise(x / 12, 4, 3) + ((x - 256) / 130) ** 2 * 50;
  const isHair = (x, y) => ((x - 256) / 11) ** 2 + ((y - 70) / 12) ** 2 < 1 + 0.35 * noise(x / 3, y / 3, 6);
  const isCoat = (x, y) => (y > 84 && y < 180 && Math.abs(x - 256) < Math.min(9 + (y - 82) * 1.2, 21 + (y - 90) * 0.06)) || (y > 96 && y < 150 && Math.abs(x - 279 - (y - 96) * 0.1) < 4);
  const isLeg = (x, y) => (y >= 178 && y < 232 && Math.abs(x - 247 + (y - 178) * 0.05) < 5) || (y >= 178 && y < 206 && Math.abs(x - 264 - (y - 178) * 0.42) < 5) || (y >= 204 && y < 224 && Math.abs(x - 276 + (y - 204) * 0.2) < 5)
    || ((x - 241) / 7) ** 2 + ((y - 231) / 3.5) ** 2 < 1 || ((x - 270) / 7) ** 2 + ((y - 223) / 3.5) ** 2 < 1;
  const isCane = (x, y) => y > 146 && y < 232 && Math.abs(x - (284 + (y - 146) * 0.24)) < 1.1;
  const isFigure = (x, y) => isHair(x, y) || isCoat(x, y) || isLeg(x, y);

  const ground = () => (x, y) => {
    if (isFigure(x, y)) return C.coat;
    if (y > rockTop(x)) return C.rock;
    if (y > crag(x)) return C.rock3;
    if (y > horizon(x)) return C.fog;
    if (y > ridge(x)) return C.mount;
    return C.sky;
  };
  const picture = (t) => (x, y) => {
    // Sky: soft streaks of cloud.
    let c = over(C.sky, C.sky2, lines(y + 3 * Math.sin(x / 50), 8, 1.4) * smooth(0.5, 0.62, noise(x / 40, y / 8, 1)));
    if (y > ridge(x)) c = over(C.mount, C.mount2, lines(x * 0.5 + y, 8, 1.4));
    // The sea of fog: rolling lines drifting across, darker in the hollows between banks.
    if (y > horizon(x)) {
      const drift = x - t * 64;
      const bank = fbm(drift / 64, y / 20, 5, 3, 8);
      const wave = y + 4 * Math.sin(drift / 24) + 3 * Math.sin(drift / 9 + y / 7);
      c = over(C.fog, bank > 0.5 ? C.fog2 : C.fog3, lines(wave, 8, 1.6));
    }
    const k = crag(x);
    if (y > k) {
      c = over(C.rock3, C.rock, lines(x * 0.8 - y, 7, 1.6));
      // Firs: little spikes standing on the crest.
      const lx = fract(x / 8) - 0.5;
      if (y < k + 8 && Math.abs(lx) < (y - k) / 16) c = C.tree;
    }
    // The rock he stands on.
    if (y > rockTop(x)) c = over(C.rock, y - rockTop(x) < 3 ? C.rock3 : C.rock2, lines(x * 0.6 + y * 0.8, 8, 1.6));
    // The wanderer, seen from behind, the wind in his hair, his cane.
    if (isCane(x, y)) c = C.cane;
    if (isLeg(x, y)) c = C.coat;
    if (isCoat(x, y)) c = x > 262 ? C.coat : over(C.coat, C.coat2, lines(x - 256, 6, 1.2));
    if (isHair(x, y)) c = noise(x / 3, y / 3, 6) > 0.5 ? C.hair2 : C.hair;
    return c;
  };

  return {
    layer: 'Wanderer',
    frames: 8,
    ms: 160,
    palette: Object.values(P),
    picture,
    ground,
    cover: 0.5,
    sets: { main: " .,:;'`~-_=+|/\\()<>^o°·╱╲─│╭╮╯╰" },
  };
}

// --- Skull On Fire (after the painting of Minecraft by Kristoffer Zetterstrand) ------------

// The painting, 62 x 62 of its pixels, read from a copy of it: S sky, b halo of the moon,
// M m moon (light, dark), h H hill (dark, lighter), g G l L grass (dark to light), x X B W w
// bone (dark to white), K sockets and nose, r o y fire (red to yellow).
const SKULL = String.raw`
SSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSxSSSxSSSSSS
SSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSrrSSSSSSSSSSSSSSSSSS
SSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSrrSSSSSSSSSSSSSSSSSS
SSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSrryySSSSSSSSSSSSSSSSSS
SSSSSSSSSSSSSSSSSSSSSSSSSSSrrSSSSSSSSSSSrryySSSSSSSSSSSSSSSSSS
SSSSSSSSSbSSSSSSSSSSSSSSSSSrrSSSSSSSSSSSooyySSSSSSSSSSSSSSSSSS
SSSSSSbbSbbbSSSSSSSSSSSSSSryySSSSSSrrSSSooyySSSSSSSSSSSSSSSSSS
SSSSbbbbbbbbbbbSSSSSSSSSSSoyySSSSSSrrSSSooyySSSSSSSSSSSSSSSSSS
SSSbbbSbbbbbbbSbbSSSSSSSSSoyySSSSrrrrSSSooyySSSSSSSSSSSSSSSSSS
bSSbbbbbbSbbbbbbbbSSSSSSSSoyySSSSrryySSSyywwooKKrrrSSSSSSSSSSS
bSSSbbbbSbbbbbbbbSbSSSSSSSywwoSSSooyySSSyywwyyKKrrrSSSSSSSSSSS
bbSbbbbbbbbbbbbbbbbSSSSSSSywwoSSSooyyWooyywwyyKKrrrSSSSSSSSSSS
SSSbSbbbbbbbbbbbbbSSSSSSooywwyKKxooyywBKwwwwyrrryyySSSSSSSSSSS
SbSbbbbmmMMMMMMbbbbSSSSSooywwyKBWooyyBBBwwwwyrrryyySSSSSSSSSSS
SSbbbbbmmMMMMMMbbbbSSSSSyywwwyWwWooyyXBwwwwKorrryyySSSSSSSSSSS
SSbbbbbmmMMMMMMbbbbbSSSSooywKWwwWyywwoowwwwwwoooyyySSSSSSSSSSS
SSSSbbbmmMMMMMMbbbbbSSSSooyWWWWwWyywwooWwwwwwoooyyySSSSSSSSSSS
bSSbbbbmmMMMMMMbbbbbSSSSSSKWWwWooyywwyyWwwwwWoooyyyBSSSSSSSSSS
SSbbbbbmmMMmMMMbbbbbSSSSSSBWwwWooyywwyyWwwwWWoooyyyBBSSSSSSSSS
SSSbbbbmmMMMmMMbbbSbSSSSSSWwwwWyywwwwyyWwwWwWWooyyyXXXSSSSSSSS
SbSbbbbmmmmmmmmbbbbbSSSSSBWwwwwyWwwwwyywwwwwwWyywwwoooSSSSSSSS
SSSbbbbbbbbbbbbbbbbbSSSrrWwwwwwooyyyyoowwwwwwWWywwwoooxSSSSSSS
SSSSSSbbbbbbbbbbbbbSSSSrrWwwwwWooyyyyoowwwwwwWWywwwoooxSSSSSSS
SSSSSSSSSbbbbSbbbbSSSSSoowwwwwwwBBBBWWwwwwwwWWWywwwyyyxSSSSSSS
bSSSSSSSSSbbbSSbbSbSSSSooWwwwwwwBwwwwwwwwwWWWWWywwwyyyxSSSSSSS
SSSSSSSSSSSSSSSSSSSSSSSooBwwwwwwwwwwwwwwwwWWwWWWwwwyyyxSSSSSSS
SSSSSSSSSSSSSSSSSSSSSSSooBwwWWwwwwwwwwWWwWwWWWWWwwwyyyxSSSSSSS
SSSShSSSSSSSSSSSSSSSSSSyyBwwWWWwwwwwwWWWwWWwWBBwwwwyyyxSSSSSSS
SSShhhhShhhhSSSSSSSSSSSyyWwWWWBBWWWWWBBWBWWWWWXwwwwyyyxSSSSSSS
hShhhhhhhhhhhhSSSSSSSooyWwWxxxXBBWWBXBxKKKKBWBBKyyyoooxSSSSSSS
hhhhhhhhhhhhhSSSSSSSSooyWBKKKxKxBWWXBKKKKKrrrWBKyyyoooxSSSSSSS
hhhhhhhhhhShhhhhhSSSSyywWKKKKKKKBwwBXxKKKKoooKBByyyoooxSSSSSSS
hhhhhhhhhhSShhhhhSSSSyywWXBByyKKXwwWBxxKKKKxxBWBxxxxxxKSSSSSSS
hhhhhhhhhhhhhhhhhSSSSooyWKWWooxKBwWWWxXKKKKBBWWBxxxxxxxSSSSSSS
hhhhhhhhhhhhhhhhhhSSSooyWWWKooXWBwwWWXxxKKXWWBWBxxxXXXxSSSSSSS
hhhhhhhhhhhhhhhhhhhSShSSWWWWWWBBwWWWBWXXXxBWWBWBxKxxXxSSSSSSSS
hhhhhhhhhhhhhhhhhhhhhhSSWWBWBBWBWKKWWWwWXXXBBwWBxKXXxxSSSSSSSS
hhhhhhhhhhhhhhhhhhhhhhSSBWBBWWXBXKKKWWBwwWBBWwWWBKBBxSSSSSSSSS
hhhhhhhhhhhhhhhhhhhhhhhxBBBWBBBWxKxKKWBWBWWWWWWBBWWXxHSSSSSSSS
hhhhhhhhhhhhhhhhhhhhhhHHBXxxxBBBKKBxKWBBXXBBBWWBWBxxHhhSSSShhh
hhhhhhhhhhhhhhhhhhhhhhhhBXXBxxBWxKXKKBBxKXXBXWWBBxxxHhhhhhShhh
hhhhhHhhhhhhhhhhhhhhhhhhxBBBBxBWKxKKKWBBBBBXBBBXxKXKHhhhhhhhhh
HhhhhhHhhhhhhhhhHhhHHhHhHxXXBBBBWKWXKWBWXBBXXxxxBBrrhhhhhhhhhh
HHHhHhhhhhHhhHhhHhHhHHHhHHgxxBrrxWBWWWWBBXxKKXxxBBrrShhhhhhhSS
HHHhhhhhHHhHHhHHhHhHhhhHHHHgKKrrxBWWWWWBXXKKKXxxBKKyhhhhhhhhSS
hhhhhhhhhhhhhhhhHHHHhHHHHHHhrryyxWWWBBBXXxKKxBBXBBKyhhhHhHhhhh
hHHHHhHHHHHHhhhHHHHgggHHhHHHrryyxWBBBBWXXxKxBBXXwwyyHhhhHHhhhH
gHHHHHHHHHHHHHHHHHgggggGggggooyyXXXxXxXxxxxXWBXKyyoohHHHHHhHgg
lllGGGGGGGGGllGGGGGGGGggggGlooyyXWWXWxWxxxBWWBXyyyooHGhHHHGggg
ggggGGGgGGGGGGGGllGGGgGGgGGGooyyxWWXWxWKxXXwWXxXxggggggggggggg
llGgggggggggGGGGGGgGGlGGGGGGooyyXWXBWXWXxBWWBxxxggggxggggggggg
GGGGlGGGGGGGGGGGGGGGGGGGGGGGyywwooWWBxWXBBWWxxxHGGGgggggggggGG
LLllllllllllGGGGGGGllllGlGGGyywwooBBWBBWBBBBXxggggggggGHGGgGll
lllllllllllGGGGGGGllllGGGGooyywwyyXXWXBBWBBBxgggggggggGhGGGGll
GGxGGGGGGGGGGGGGGlGGGGGGllooyywwyyxxBBXBBBBxKHggggggGlllllllLl
lGGlllLllGGGGGGGGGGGGgGgGlyywwwwyyXXWWWxBBxKKHHgGGlllllLlllLLl
lGGGGGlGGGGGGGGGllLlLllGllyywwwwyyXXWwWBBXKKKKxxGGLlLlLLlLlLBl
GGGGGGGGGGGlGGGlLllllllLlLyywwwwyyXXWWBBLggxGlGGllllllllLlllLl
lllllllGGGGGGGGGGGGGGGllllooyyyyoogglLlLlLLLLlllllllllllllllll
lllllllGGGGGGGGGGGGGlGllllooyyyyooLLLLLLLLLLLLLLLlLLBBLLlLLLll
lllllGGGGGGGGGllLlGlllLGGllGGlllLLLLLLLLLLLLLlLlLLLllGlGGGGGlG
ggggGGlGGGGGGllXlllllLGGllllGlllllLLLlLLLLLLLLLLLLlGGGGggGgGGl
`.trim().split('\n');

function skullOnFire() {
  const P = {
    S: '#0f2562', b: '#1d4a9a', M: '#e4ecf5', m: '#8fb0dc', h: '#121e1d', H: '#263f2b',
    g: '#396030', G: '#5c8e2e', l: '#7ca341', L: '#a2b753',
    x: '#636e65', X: '#868f7f', B: '#aab199', W: '#cdd1b7', w: '#ecf0db', K: '#141412',
    r: '#db110f', o: '#f0620f', y: '#f3ea19', haze: '#4f7ccc',
  };
  const C = colors(P);
  const N = SKULL.length;
  // Two pixels of the painting per side of a cell: its 31 x 31 cells start at cell (16, 3).
  const PX = 4;
  const X0 = 16 * 8;
  const Y0 = 3 * 8;
  const FIRE = 'roy';
  const ZONE = {
    S: 'sky', b: 'sky', M: 'moon', m: 'moon', h: 'hill', H: 'hill', g: 'grass', G: 'grass', l: 'grass', L: 'grass',
    x: 'bone', X: 'bone', B: 'bone', W: 'bone', w: 'bone', K: 'socket', r: 'fire', o: 'fire', y: 'fire',
  };
  const hash = (a, b) => fract(Math.sin(a * 127.1 + b * 311.7) * 43758.5453);
  /**
   * The letter of pixel (i, j) of the painting. Beside it the scene goes on: a pixel there
   * takes the letter of a pixel near the edge, on the same row or column, but only sky, hill or
   * grass, so that the skull, its flames and the halo of the moon stay in the painting.
   */
  const at = (i, j) => {
    const ii = i < 0 ? Math.floor(hash(i, j) * 6) : i >= N ? N - 1 - Math.floor(hash(i, j) * 6) : i;
    const jj = j < 0 ? Math.floor(hash(j, i) * 4) : j >= N ? N - 1 - Math.floor(hash(j, i) * 4) : j;
    const k = SKULL[jj][ii];
    if (ii === i && jj === j) return k;
    return 'ShHgGlL'.includes(k) ? k : jj < N / 2 ? 'S' : 'G';
  };
  /** The letter of pixel (i, j) at time t: the flames flicker as they rise. */
  const lit = (i, j, t) => {
    const k = at(i, j);
    const level = FIRE.indexOf(k);
    if (level < 0) return k;
    const n = noise(i / 2, j / 2 + t * 8, 51, 0, 8);
    const next = level + (n > 0.66 ? 1 : n < 0.3 ? -1 : 0);
    if (next >= 0) return FIRE[Math.min(2, next)];
    // A red tip that dies down shows what is above it.
    for (let up = j - 1; up >= j - 6; up--) if (!FIRE.includes(at(i, up))) return at(i, up);
    return k;
  };
  /**
   * The cell holding pixel (x, y): its zone is the most common zone of its four pixels, its
   * letter the most common letter of that zone among them.
   */
  const cellAt = (x, y, t) => {
    const i = 2 * Math.floor((x - X0) / 8);
    const j = 2 * Math.floor((y - Y0) / 8);
    const ks = [lit(i, j, t), lit(i + 1, j, t), lit(i, j + 1, t), lit(i + 1, j + 1, t)];
    const most = (list) => list.reduce((a, b) => (list.filter((q) => q === b).length > list.filter((q) => q === a).length ? b : a));
    const zone = most(ks.map((k) => ZONE[k]));
    return { zone, letter: most(ks.filter((k) => ZONE[k] === zone)) };
  };
  // One stroke per cell, in a tone next to the cell's color, its shape set by the letter: rows
  // of sky, hatching on the bone, blades of grass, tongues of fire. `sparse` keeps the stroke in
  // only some of the cells.
  const sparse = (x, y, p) => (hash(Math.floor(x / 8) + 0.5, Math.floor(y / 8) + 0.5) < p ? 1 : 0);
  const none = () => 0;
  // Lines of `lines` fall on multiples of 8: the + 4 brings a stroke to the middle of its cell,
  // the diagonals already cross their cell corner to corner.
  const row = (x, y) => lines(y + 4 + 2 * Math.sin(x / 40), 8, 1.6);
  const slash = (x, y) => lines(x + y, 8, 1.5);
  const back = (x, y) => lines(x - y, 8, 1.5);
  const dash = (x, y) => lines(y + 4, 8, 1.5) * (Math.abs(fract(x / 8) - 0.5) < 0.3 ? 1 : 0);
  const blade = (x, y) => lines(x + 4 + 2 * noise(Math.floor(x / 8), Math.floor(y / 8), 52) - 1, 8, 1.4) * (fract(y / 8) < 0.6 ? 1 : 0);
  const tongue = (x, y, t) => lines(x + 4 + 1.5 * Math.sin(TAU * t + y / 5), 8, 1.6);
  const INK = {
    S: [C.haze, (x, y) => row(x, y) * sparse(x, y, 0.6)],
    b: [C.m, row],
    M: [C.m, dash],
    m: [C.M, dash],
    h: [C.g, (x, y) => slash(x, y) * sparse(x, y, 0.5)],
    H: [C.G, slash],
    g: [C.l, blade],
    G: [C.L, blade],
    l: [C.g, blade],
    L: [C.G, blade],
    x: [C.K, back],
    X: [C.K, back],
    B: [C.x, slash],
    W: [C.X, slash],
    w: [C.B, dash],
    K: [C.x, none],
    r: [C.y, tongue],
    o: [C.y, tongue],
    y: [C.o, tongue],
  };

  const ground = (t) => (x, y) => C[cellAt(x, y, t).letter];
  const picture = (t) => (x, y) => {
    const k = lit(Math.floor((x - X0) / PX), Math.floor((y - Y0) / PX), t);
    const { zone, letter } = cellAt(x, y, t);
    // A pixel of another zone than its cell keeps its own color, so the glyph takes the shape
    // of the edge; inside a zone, the cell draws its stroke.
    if (ZONE[k] !== zone) return C[k];
    const [tone, stroke] = INK[letter];
    return over(C[letter], tone, stroke(x, y, t));
  };

  return {
    layer: 'Skull',
    frames: 10,
    ms: 100,
    palette: Object.values(P),
    picture,
    ground,
    cover: [0.25, 0.65],
    sets: { main: " .,:;'\"`~-_|/\\()<>^!°·╱╲─│╭╮╯╰" },
  };
}

export const PIECES = {
  'great-wave': greatWave,
  'red-fuji': redFuji,
  'starry-night': starryNight,
  wanderer,
  'skull-on-fire': skullOnFire,
};
