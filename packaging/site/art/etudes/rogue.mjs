// Rogue (1980): the @ walks a round of its dungeon, rooms joined by corridors, past a sleeping
// dragon, and comes back to where it started. Drawn as the game drew itself, in characters.
import { Canvas } from '../project-text.mjs';
import { BG, loop, mix } from '../glyph-kit.mjs';

export const meta = {
  title: 'Rogue',
  category: 'character',
  rights: 'free',
  note: "Le @ fait le tour du donjon par les couloirs, passe près du dragon qui dort (ses z montent) et revient à sa place.",
};

const COLS = 64;
const ROWS = 36;
const C = {
  wall: '#c8b48a', door: '#d08a3a', floor: '#4b5563', lit: '#9aa5b4', hall: '#6b5f4a', hallLit: '#b8a47e',
  hero: '#ffe066', dragon: '#e0483a', z: '#8fb3ff', gold: '#ffd23f', potion: '#c86bff', scroll: '#f2f2e6',
  food: '#9bd46a', weapon: '#7fd3e6', armor: '#7fa0e6', stairs: '#f0f0f0', trap: '#ff6a6a', text: '#c9d1d9', label: '#7d8590',
};

// Rooms: walls on the edge of the box, floor inside. Doors sit in the walls.
const ROOMS = [
  { x0: 3, y0: 3, x1: 20, y1: 11 },
  { x0: 38, y0: 2, x1: 60, y1: 12 },
  { x0: 22, y0: 21, x1: 46, y1: 32 },
  { x0: 4, y0: 21, x1: 16, y1: 30 },
];
const DOORS = [[20, 7], [38, 7], [50, 12], [33, 21], [22, 27], [16, 27], [10, 21], [10, 11]];
// Corridors, as runs from cell to cell.
const HALLS = [
  [[21, 7], [37, 7]],
  [[50, 13], [50, 17], [33, 17], [33, 20]],
  [[21, 27], [17, 27]],
  [[10, 20], [10, 12]],
];
// The round of the @: waypoints joined by straight steps, back to the start.
const ROUND = [[10, 7], [20, 7], [38, 7], [45, 7], [45, 9], [50, 9], [50, 17], [33, 17], [33, 25], [36, 25], [36, 30], [27, 30], [27, 27], [10, 27], [10, 24], [10, 7]];
const ITEMS = [
  [6, 5, '*', 'gold'], [16, 9, '!', 'potion'], [56, 4, '%', 'stairs'], [42, 11, '?', 'scroll'], [58, 10, ')', 'weapon'],
  [25, 23, ']', 'armor'], [44, 31, '*', 'gold'], [7, 28, ':', 'food'], [14, 23, '^', 'trap'], [29, 31, '!', 'potion'],
];
const DRAGON = [40, 27];

function steps(points) {
  const out = [];
  for (let i = 0; i + 1 < points.length; i++) {
    let [x, y] = points[i];
    const [bx, by] = points[i + 1];
    while (x !== bx || y !== by) {
      out.push([x, y]);
      x += Math.sign(bx - x);
      y += Math.sign(by - y);
    }
  }
  return out;
}

const PATH = steps(ROUND);
const HALL_CELLS = HALLS.flatMap((h) => [...steps(h), h[h.length - 1]]);

function roomOf(x, y) {
  return ROOMS.find((r) => x > r.x0 && x < r.x1 && y > r.y0 && y < r.y1);
}

function message(x, y) {
  const room = roomOf(x, y);
  if (room === ROOMS[2]) return Math.hypot(x - DRAGON[0], y - DRAGON[1]) < 6 ? 'The dragon snores. You hold your breath.' : 'You see a sleeping dragon.';
  if (room === ROOMS[1]) return 'You see the stairs down.';
  if (room === ROOMS[3]) return 'You feel a draft.';
  if (room === ROOMS[0]) return 'Welcome to the Dungeons of Doom.';
  return '';
}

function write(cv, x, y, text, color) {
  [...text].forEach((ch, i) => cv.set(x + i, y, ch, color));
}

export function draw(font) {
  const n = PATH.length;
  const frames = loop(n, (f) => {
    const [hx, hy] = PATH[f % n];
    const cv = new Canvas(COLS, ROWS, BG);
    const near = (x, y) => Math.max(0, 1 - Math.hypot(x - hx, y - hy) / 5);
    const here = roomOf(hx, hy);
    for (const r of ROOMS) {
      for (let y = r.y0; y <= r.y1; y++) {
        for (let x = r.x0; x <= r.x1; x++) {
          const edgeY = y === r.y0 || y === r.y1;
          const edgeX = x === r.x0 || x === r.x1;
          if (edgeY) cv.set(x, y, '-', C.wall);
          else if (edgeX) cv.set(x, y, '|', C.wall);
          else cv.set(x, y, '.', r === here ? mix(C.floor, C.lit, 0.5 + near(x, y)) : C.floor);
        }
      }
    }
    for (const [x, y] of HALL_CELLS) cv.set(x, y, '#', mix(C.hall, C.hallLit, near(x, y) * 1.5));
    for (const [x, y] of DOORS) cv.set(x, y, '+', C.door);
    for (const [x, y, ch, kind] of ITEMS) cv.set(x, y, ch, C[kind]);
    cv.set(56, 4, '%', C.stairs);
    // The dragon sleeps; three z rise from it, one after the other, three times per round.
    cv.set(DRAGON[0], DRAGON[1], 'D', C.dragon);
    for (let k = 0; k < 3; k++) {
      const u = ((f / n) * 3 + k / 3) % 1;
      const zx = DRAGON[0] + 1 + Math.round(u * 3);
      const zy = DRAGON[1] - 1 - Math.floor(u * 4);
      cv.set(zx, zy, u < 0.5 ? 'z' : 'Z', mix(C.z, '#2a3550', u));
    }
    cv.set(hx, hy, '@', C.hero);
    write(cv, 1, 0, message(hx, hy), C.text);
    // The status line of the game, at the bottom.
    const status = [['Level:', '1'], ['Gold:', '42'], ['Hp:', '12(12)'], ['Str:', '16(16)'], ['Arm:', '4'], ['Exp:', '1/0']];
    let x = 1;
    for (const [label, value] of status) {
      write(cv, x, 34, label, C.label);
      write(cv, x + label.length + 1, 34, value, C.text);
      x += label.length + value.length + 3;
    }
    return { ms: 70, cels: [cv] };
  });
  return { cols: COLS, rows: ROWS, font, layers: [{ name: 'dungeon' }], frames };
}
