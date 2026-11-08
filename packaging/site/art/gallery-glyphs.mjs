// The gallery drawn with characters: each piece is 64 x 36 cells of the built-in font on one
// plain background (BG). Only the glyphs and their colors make the picture, and only they move.
import { Canvas } from './project-text.mjs';
import { BG, TAU, art, clamp, edge, loop, mirror, mix, pick, rng, rule, stamp, trace } from './glyph-kit.mjs';

const W = 64;
const H = 36;

// --- Aquarium ------------------------------------------------------------------------------

const FISH_BIG = ['  .----.   ', ' / o    \\ /', '<   )))  < ', ' \\      / \\', "  '----'   "];
const FISH_MID = ['<°)))><'];
const FISH_SMALL = ['<><'];
const CHEST = ['  .---------.', ' /___________\\', ' |    [o]    |', ' |___________|'];
const ROCKS = ['      __', '   __/  \\__', ' _/  \\     \\_', '/     \\      \\'];

/**
 * An aquarium: a big fish patrols back and forth, a school and two loners cross, a jellyfish
 * pulses, bubbles rise from the chest, the weed sways and the surface rolls. 48 frames: every
 * motion comes back to its start, so the loop has no seam.
 */
export function aquarium(font) {
  const F = 48;
  const r = rng(11);
  const sand = ['#e3c48a', '#c9a66b', '#a68a5b', '#7d6a4a', '#5c4d36'];
  const weeds = [
    { x: 5, h: 11, c: '#3fb950' },
    { x: 8, h: 7, c: '#2ea043' },
    { x: 19, h: 13, c: '#56d364' },
    { x: 22, h: 8, c: '#2ea043' },
    { x: 37, h: 10, c: '#3fb950' },
    { x: 58, h: 14, c: '#56d364' },
    { x: 61, h: 9, c: '#2ea043' },
  ];
  // The sand: its surface rolls gently, pebbles and shells are scattered in it.
  const sandY = (x) => 31.4 + 0.8 * Math.sin(x * 0.23) + 0.5 * Math.sin(x * 0.61 + 1);
  const ground = (x) => edge(sandY(x)).row;
  const decor = new Canvas(W, H);
  for (let x = 0; x < W; x++) {
    const { row: top, ch } = edge(sandY(x));
    decor.set(x, top, ch, sand[0]);
    for (let y = top + 1; y < H; y++) {
      const d = (y - top) / (H - top);
      const v = r();
      decor.set(x, y, v < 0.03 ? 'o' : v < 0.09 ? ',' : v < 0.4 ? '.' : v < 0.52 ? ':' : v < 0.57 ? "'" : null, pick(sand, d + 0.2));
    }
  }
  stamp(decor, 1, 27, ROCKS, (ch, col, row) => ['#8b949e', '#6e7681', '#545d68', '#484f58'][row]);
  decor.set(28, ground(28), '*', '#f78166');
  decor.set(50, ground(50), '@', '#d2a8ff');
  stamp(decor, 41, 27, CHEST, (ch) => ('[o]'.includes(ch) ? '#e3b341' : '#bb8009'));
  // The light from above: faint slanted rays that come and go.
  const rays = [6, 18, 33, 47];
  const school = [0, 4, 8].map((dx, i) => ({ dx, dy: [0, -2, 1][i] }));
  const frames = loop(F, (f) => {
    const water = new Canvas(W, H, BG);
    // Each phase is taken modulo its own period, so that rounding cannot tell a frame from the
    // same frame one loop later.
    for (let x = 0; x < W; x++) {
      const top = edge(2.2 + 0.85 * Math.sin(TAU * (x / 16 - (f % 16) / 16)) + 0.3 * Math.sin(TAU * (x / 7 + (f % 12) / 12)));
      water.set(x, top.row, top.ch, '#58a6ff');
      if (Math.sin(TAU * (x / 11 + (f % 24) / 24)) > 0.85) water.set(x, 3, '.', '#1f6feb');
    }
    rays.forEach((x0, i) => {
      const glow = 0.5 + 0.5 * Math.sin(TAU * ((f % F) / F + i / rays.length));
      for (let y = 4; y < 26; y++) {
        if ((y + i) % 3 === 0) continue;
        water.set(x0 + Math.floor((y - 4) / 2), y, '\\', mix(BG, '#1f3d63', glow * (1 - (y - 4) / 26)));
      }
    });
    const plants = decor.clone();
    for (const wd of weeds) {
      for (let k = 0; k < wd.h; k++) {
        const y = ground(wd.x) - 1 - k;
        const sway = (k + Math.floor(f / 4) + wd.x) % 2;
        plants.set(wd.x + (k > wd.h / 2 && sway ? 1 : 0), y, sway ? ')' : '(', mix(wd.c, '#0f5323', k / wd.h / 2));
      }
    }
    const fish = new Canvas(W, H);
    // The big one patrols at a steady pace and turns at each end.
    const t = (f % F) / F;
    const going = t < 0.5;
    const bx = 14 + Math.round(30 * (going ? t * 2 : 2 - t * 2));
    stamp(fish, bx, 16, going ? mirror(FISH_BIG) : FISH_BIG, (ch) => (ch === 'o' ? '#ffffff' : ch === ')' || ch === '(' ? '#ffa657' : '#f0883e'));
    // The school crosses to the right, the loners to the left; each wraps around off screen.
    const wrap = (x0, speed, len, period) => ((Math.round(x0 + speed * f) % period) + period) % period - len;
    for (const s of school) stamp(fish, wrap(s.dx, 2, 3, 96), 8 + s.dy, mirror(FISH_SMALL), '#e3b341');
    stamp(fish, wrap(40, -1.5, 0, 72), 23, FISH_MID, (ch) => (ch === '°' ? '#ffffff' : '#ff7b72'));
    stamp(fish, wrap(10, -3, 0, 72), 12, FISH_SMALL, '#79c0ff');
    // The jellyfish pulses and drifts up and down.
    const jx = 51;
    const jy = 8 + Math.round(2 * Math.sin((TAU * f) / F));
    const open = Math.floor(f / 3) % 4 < 2;
    stamp(fish, jx, jy, open ? [' .-""-.', '(______)'] : ['  .--.', ' (____)'], '#f778ba');
    for (let k = 0; k < 4; k++) {
      for (const tx of [1, 3, 4, 6]) fish.set(jx + tx, jy + 2 + k, (k + Math.floor(f / 3) + tx) % 2 ? '(' : ')', mix('#d2a8ff', '#6e40c9', k / 4));
    }
    // Bubbles leave the chest and grow as they rise; each comes back to the chest on time.
    const bubbles = new Canvas(W, H);
    for (let i = 0; i < 6; i++) {
      const p = ((f / F + i / 6) % 1);
      const y = 27 - Math.round(p * 24);
      const x = 47 + Math.round(1.2 * Math.sin(TAU * (p * 3 + i * 0.37)));
      bubbles.set(x, y, p < 0.3 ? '.' : p < 0.7 ? 'o' : 'O', mix('#a5d6ff', '#58a6ff', p));
    }
    for (let i = 0; i < 3; i++) {
      const p = ((f / F + i / 3 + 0.15) % 1);
      bubbles.set(bx < 30 ? 9 : 9, 26 - Math.round(p * 22), p < 0.5 ? '.' : 'o', '#79c0ff');
    }
    return { ms: 90, cels: [water, plants, fish, bubbles] };
  });
  return { cols: W, rows: H, font, layers: [{ name: 'Water' }, { name: 'Decor' }, { name: 'Fish' }, { name: 'Bubbles' }], frames };
}


// --- Lighthouse ----------------------------------------------------------------------------

const TOWER = art(String.raw`
    .
   /^\
  |(o)|
 [=====]
  |   |
  |===|
  |===|
  |   |
 /     \
 |=====|
 |=====|
 |     |
/       \
|=======|
|=======|
|  .-.  |
|  | |  |`);
const ISLAND = art(String.raw`
      __/'''''''''''\__
    _/  ^     ^   ^    \_
  _/ ^     ^      ^  ^   \__
 /    ^  ^    ^ ^     ^     \_`);
const MOON = art(String.raw`
  .--.
 /  .'
|  (
 \  '.
  '--'`);
const BOAT = art(String.raw`
   |\
   | \
   |__\
\_______/`);
const FLASH = art(String.raw`
\ | /

-- --

/ | \ `);

/**
 * A lighthouse on its rock at night. Its beam turns: long to one side, then the other, with a
 * flash when it faces us. The sea rolls, the moon shines on it, a sailboat rocks, the stars
 * twinkle and the surf breaks on the rock. 40 frames, one turn of the lamp.
 */
export function lighthouse(font) {
  const F = 40;
  const r = rng(5);
  const SEA = 22;
  const lamp = [12, 5];
  const stars = Array.from({ length: 70 }, () => ({ x: Math.floor(r() * W), y: Math.floor(r() * (SEA - 1)), p: Math.floor(r() * F), big: r() < 0.2 }));
  const frames = loop(F, (f) => {
    // The sky: stars that glint each at its own time, and the moon.
    const sky = new Canvas(W, H, BG);
    for (const s of stars) {
      if (s.x > 47 && s.x < 58 && s.y < 11) continue;
      const t = (f + s.p) % F;
      const ch = t < 2 ? (s.big ? '*' : '+') : s.big ? '+' : t % 7 === 0 ? "'" : '.';
      sky.set(s.x, s.y, ch, t < 2 ? '#ffffff' : s.big ? '#c9d1d9' : '#6e7681');
    }
    stamp(sky, 50, 3, MOON, '#f2e6b3');
    // The sea: wave crests in rows that get longer towards us, the moon's path, the boat.
    const sea = new Canvas(W, H);
    for (let y = SEA; y < H; y++) {
      const d = (y - SEA) / (H - SEA);
      const k = 0.9 - d * 0.55;
      const speed = 1 + d;
      for (let x = 0; x < W; x++) {
        const v = Math.sin(x * k + y * 1.7 - (TAU * f * Math.round(speed * 2)) / F) + 0.5 * Math.sin(x * k * 2.3 + y * 3.1 + (TAU * f) / F);
        if (v > 0.75) sea.set(x, y, '~', mix('#1f4b7a', '#58a6ff', d));
        else if (v > 0.1) sea.set(x, y, '-', mix('#152a42', '#1f6feb', d * 0.8));
        else if (v > -0.25) sea.set(x, y, '.', mix('#101c2b', '#1c3557', d));
        // The moon's path on the water.
        const off = Math.round(1.5 * Math.sin(y * 1.3 + (TAU * f) / 10));
        if (Math.abs(x - 52 - off) <= 1 + d * 2 && v > -0.2) sea.set(x, y, v > 0.6 ? '=' : '-', mix('#f2e6b3', '#8b7d4a', d));
      }
    }
    const bob = Math.round(Math.sin((TAU * f) / 20));
    stamp(sea, 36, 23 + bob, BOAT, (ch, col, row) => (row < 3 ? '#e6edf3' : '#bb8009'));
    // The lighthouse, its rock, and the surf at the foot of the rock.
    const light = new Canvas(W, H);
    stamp(light, 0, 18, ISLAND, (ch) => (ch === '^' ? '#545d68' : '#8b949e'));
    stamp(light, lamp[0] - 4, 2, TOWER, (ch, col, row) => (ch === '=' && row > 3 ? '#f85149' : row === 2 && col > 2 && col < 6 ? '#ffe484' : '#e6edf3'));
    for (const [x, y, p] of [[29, 21, 0], [27, 22, 13], [30, 23, 26], [3, 22, 7]]) {
      const t = (f + p) % F;
      if (t < 6) stamp(light, x - 1, y - Math.floor(t / 2), [["'.'", ". ' .", "'   '"][Math.floor(t / 2)]], t < 2 ? '#ffffff' : '#8b949e');
    }
    // The beam: its length on screen is the cosine of its turn; it is brightest towards us.
    const beam = new Canvas(W, H);
    const a = (TAU * f) / F;
    const reach = Math.cos(a) * 54;
    const toward = Math.sin(a);
    const dir = Math.sign(reach) || 1;
    const glow = 0.7 + 0.3 * Math.max(0, toward);
    for (let d = 2; d <= Math.abs(reach); d++) {
      const x = lamp[0] + dir * d;
      const spread = 0.35 + d * 0.16;
      const fade = glow * (1 - d / 60);
      const color = mix('#5c4500', '#fff2b2', fade);
      const top = rule(lamp[1] + 0.5 - spread);
      const bottom = rule(lamp[1] + 0.5 + spread);
      beam.set(x, top.row, top.ch, color);
      beam.set(x, bottom.row, bottom.ch, color);
      for (let y = top.row + 1; y < bottom.row; y++) if ((x + y) % 2 === 0) beam.set(x, y, d < 14 ? '=' : d < 30 ? '-' : '.', mix('#3d2e00', '#f2cc60', fade * 0.85));
    }
    if (Math.abs(Math.cos(a)) < 0.35 && toward > 0) {
      stamp(beam, lamp[0] - 2, lamp[1] - 2, FLASH, '#fff2b2');
    }
    return { ms: 100, cels: [sky, sea, light, beam] };
  });
  return { cols: W, rows: H, font, layers: [{ name: 'Sky' }, { name: 'Sea' }, { name: 'Lighthouse' }, { name: 'Beam' }], frames };
}

// --- Planet --------------------------------------------------------------------------------

/** Smooth value noise in three dimensions, in [-1, 1]: the continents of the planet. */
function noise3(seed) {
  const hash = (x, y, z) => {
    let h = Math.imul(x, 374761393) ^ Math.imul(y, 668265263) ^ Math.imul(z, 2147483647) ^ seed;
    h = Math.imul(h ^ (h >>> 13), 1274126177);
    return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
  };
  const smooth = (t) => t * t * (3 - 2 * t);
  const one = (x, y, z) => {
    const [x0, y0, z0] = [Math.floor(x), Math.floor(y), Math.floor(z)];
    const [u, v, w] = [smooth(x - x0), smooth(y - y0), smooth(z - z0)];
    let s = 0;
    for (let k = 0; k < 8; k++) {
      const [i, j, l] = [k & 1, (k >> 1) & 1, (k >> 2) & 1];
      s += hash(x0 + i, y0 + j, z0 + l) * (i ? u : 1 - u) * (j ? v : 1 - v) * (l ? w : 1 - w);
    }
    return s * 2 - 1;
  };
  return (x, y, z) => one(x, y, z) * 0.6 + one(x * 2.1, y * 2.1, z * 2.1) * 0.3 + one(x * 4.3, y * 4.3, z * 4.3) * 0.15;
}

const MOON_SMALL = art(String.raw`
.-.
( )
'-'`);

/**
 * A ringed planet turning once, lit from the upper left. Only the density of the characters
 * shades it: . - ~ for the seas, . : + x * for the lands, the night side lit by its cities.
 * The edges of the ring and the rim are drawn as lines of characters that follow the curve.
 * A moon goes round it, in front and then behind; the ring's dust drifts and a single star
 * twinkles. 48 frames.
 */
export function planet(font) {
  const F = 48;
  const r = rng(3);
  const cx = 30;
  const cy = 18;
  const R = 11.5;
  const land = noise3(17);
  const light = (() => {
    const v = [-0.45, -0.45, 0.8];
    const n = Math.hypot(...v);
    return v.map((c) => c / n);
  })();
  const tilt = 0.35;
  const stars = Array.from({ length: 90 }, () => {
    const [x, y] = [Math.floor(r() * W), Math.floor(r() * H)];
    r(); // a third draw per star, so that the sky keeps the stars it was laid out with
    return { x, y, big: r() < 0.15 };
  });
  // The one star that twinkles, high on the right, where neither the ring nor the moon pass.
  const twinkler = { x: 52, y: 4 };
  const seaRamp = [['.', '#123e6b'], ['-', '#1a5591'], ['-', '#1f6feb'], ['~', '#388bfd'], ['~', '#79c0ff']];
  const landRamp = [['.', '#2d5a27'], [':', '#3f7d33'], ['+', '#56a33f'], ['x', '#8cc152'], ['*', '#c3d977']];
  const iceRamp = [['.', '#484f58'], [':', '#8b949e'], ['+', '#c9d1d9'], ['*', '#ffffff']];
  // The ring, in its own plane: inner and outer radius, flattening and slant on screen.
  const ring = { inner: 15, gap: [18.2, 19], outer: 22, flat: 0.32, slant: -0.28 };
  const toRing = (dx, dy) => {
    const c = Math.cos(-ring.slant);
    const s = Math.sin(-ring.slant);
    const u = dx * c - dy * s;
    const v = (dx * s + dy * c) / ring.flat;
    return { rho: Math.hypot(u, v), front: v > 0, theta: Math.atan2(v, u) };
  };
  const frames = loop(F, (f) => {
    const spin = (TAU * f) / F;
    const space = new Canvas(W, H, BG);
    for (const s of stars) space.set(s.x, s.y, s.big ? '+' : '.', s.big ? '#8b949e' : '#484f58');
    // Twice per turn the twinkler brightens, flashes with four rays, and fades back.
    const t = f % 24;
    const flash = t === 1 || t === 2;
    space.set(twinkler.x, twinkler.y, flash ? '*' : '+', flash ? '#ffffff' : t === 0 || t === 3 ? '#c9d1d9' : '#8b949e');
    if (flash) {
      const ray = t === 1 ? '#8b949e' : '#484f58';
      space.set(twinkler.x - 1, twinkler.y, '-', ray);
      space.set(twinkler.x + 1, twinkler.y, '-', ray);
      space.set(twinkler.x, twinkler.y - 1, '|', ray);
      space.set(twinkler.x, twinkler.y + 1, '|', ray);
    }
    // A shooting star once per turn, high on the left.
    if (f >= 30 && f < 36) {
      const t = f - 30;
      for (let k = 0; k < 5; k++) space.set(2 + t * 3 - k, 2 + Math.floor((t * 3 - k) / 3), k === 0 ? '*' : k < 2 ? '=' : '-', mix('#ffffff', '#30363d', k / 5));
    }
    const body = new Canvas(W, H);
    const back = new Canvas(W, H);
    const front = new Canvas(W, H);
    for (let y = 0; y < H; y++) {
      for (let x = 0; x < W; x++) {
        const dx = x + 0.5 - cx;
        const dy = y + 0.5 - cy;
        const d2 = dx * dx + dy * dy;
        const onDisk = d2 <= R * R;
        // The ring's dust, between its edges and around its gap, drifting with the turn.
        const g = toRing(dx, dy);
        const inBand = (g.rho > ring.inner + 0.5 && g.rho < ring.gap[0] - 0.4) || (g.rho > ring.gap[1] + 0.4 && g.rho < ring.outer - 0.5);
        if (inBand && (g.front || !onDisk) && (Math.floor(g.theta * 14 - (18 * f) / F) + Math.floor(g.rho * 2)) % 3 === 0) {
          (g.front ? front : back).set(x, y, g.rho < ring.gap[0] ? ':' : '.', g.front ? '#a8865a' : '#6b5a3e');
        }
        if (!onDisk) continue;
        // The sphere: its normal, the light on it, and the point of the turning ground under it.
        const n = [dx / R, dy / R, Math.sqrt(1 - d2 / (R * R))];
        const lit = clamp(n[0] * light[0] + n[1] * light[1] + n[2] * light[2], 0, 1);
        const [tx, ty] = [n[0] * Math.cos(tilt) + n[1] * Math.sin(tilt), -n[0] * Math.sin(tilt) + n[1] * Math.cos(tilt)];
        const [bx, bz] = [tx * Math.cos(spin) + n[2] * Math.sin(spin), -tx * Math.sin(spin) + n[2] * Math.cos(spin)];
        const lat = Math.abs(ty);
        const h = land(bx * 1.7 + 5, ty * 1.7 + 5, bz * 1.7 + 5);
        const b = Math.pow(lit, 0.8);
        if (b < 0.07) {
          // The night side: dark, but the cities glow.
          if (h > 0.06 && lat < 0.8 && (Math.floor(bx * 40) + Math.floor(bz * 40) + Math.floor(ty * 40)) % 5 === 0) body.set(x, y, '.', '#e3b341');
          else body.set(x, y, '.', '#21262d');
          continue;
        }
        const ramp = lat > 0.82 - h * 0.1 ? iceRamp : h > 0.06 ? landRamp : seaRamp;
        const [ch, color] = pick(ramp, b);
        body.set(x, y, ch, color);
      }
    }
    // The edges of the ring and of its gap, drawn as lines; the far half hides behind the disk.
    for (const rho of [ring.inner, ring.gap[0], ring.gap[1], ring.outer]) {
      const points = [];
      for (let k = 0; k <= 720; k++) {
        const t = (TAU * k) / 720;
        const [u, v] = [rho * Math.cos(t), rho * ring.flat * Math.sin(t)];
        points.push([cx + u * Math.cos(ring.slant) - v * Math.sin(ring.slant), cy + u * Math.sin(ring.slant) + v * Math.cos(ring.slant)]);
      }
      for (const c of trace(points)) {
        const isFront = Math.sin((TAU * c.i) / 720) > 0;
        const covered = (c.x + 0.5 - cx) ** 2 + (c.y + 0.5 - cy) ** 2 <= R * R;
        if (!isFront && covered) continue;
        (isFront ? front : back).set(c.x, c.y, c.ch, isFront ? '#e9d7a6' : '#8a7550');
      }
    }
    // The rim of the planet: lit on the side of the sun, a faint line on the night side.
    const rim = [];
    for (let k = 0; k <= 720; k++) rim.push([cx + (R + 0.4) * Math.cos((TAU * k) / 720), cy + (R + 0.4) * Math.sin((TAU * k) / 720)]);
    for (const c of trace(rim)) {
      if (front.get(c.x, c.y)?.g) continue;
      const [ux, uy] = [Math.cos((TAU * c.i) / 720), Math.sin((TAU * c.i) / 720)];
      const lit = clamp(ux * light[0] + uy * light[1] + 0.35, 0, 1);
      body.set(c.x, c.y, c.ch, mix('#21262d', '#79c0ff', lit));
    }
    // The moon: one turn per loop, on a slanted orbit, behind the planet for half of it.
    const m = (TAU * f) / F + 0.6;
    const mx = Math.round(cx + Math.cos(m) * 26 - 1);
    const my = Math.round(cy + Math.sin(m) * 7 - Math.cos(m) * 2 - 1);
    const behind = Math.sin(m) < 0;
    const moon = new Canvas(W, H);
    stamp(moon, mx, my, MOON_SMALL, (ch, col, row) => {
      const [x, y] = [mx + col, my + row];
      if (behind && ((x + 0.5 - cx) ** 2 + (y + 0.5 - cy) ** 2 <= (R + 1) ** 2 || front.get(x, y)?.g)) return null;
      return col + row < 2 ? '#e6edf3' : '#8b949e';
    });
    return { ms: 90, cels: [space, back, body, front, moon] };
  });
  return { cols: W, rows: H, font, layers: [{ name: 'Space' }, { name: 'Ring behind' }, { name: 'Planet' }, { name: 'Ring in front' }, { name: 'Moon' }], frames };
}
