// Nighthawks (Hopper, 1942): the all-night diner seen from the dark street, its long window of
// yellow-green light narrowing to the right, the counter, three customers and the man in white.
// The sign on the roof buzzes, the counterman goes about his work, steam rises from the urns.
import { Canvas } from '../project-text.mjs';
import { TAU, art, clamp, loop, mix, rng } from '../glyph-kit.mjs';

export const meta = {
  title: 'Nighthawks',
  category: 'painting',
  rights: 'protected',
  note: 'L\'enseigne grésille, le serveur va et vient derrière le comptoir, la vapeur monte des percolateurs, la fumée d\'une cigarette.',
};

const COLS = 64;
const ROWS = 36;
const FRAMES = 40;
const WIN = { x0: 8, x1: 61 };

const C = {
  street: '#0c1714', street2: '#14261f', walk: '#2b4438', walk2: '#3f6250', facade: '#1c2a24', facade2: '#2c3d33',
  brick: '#4a2f24', roof: '#1a2621', neon: '#e9e2b8', neonOff: '#55604f', light: '#d9e2a8', light2: '#bfcf8e',
  wall: '#cfae55', wall2: '#a9873c', door: '#6d4a26', counter: '#7b321f', counter2: '#a2492a', top: '#e8dcb0',
  urn: '#b9bfb6', urn2: '#7d847d', suit: '#1f2a3a', suit2: '#33435a', hat: '#141a24', skin: '#e3b48c',
  red: '#c8302a', hair: '#d4562c', white: '#f3f1e6', glass: '#5d8a6f', steam: '#f6f6ee', frame: '#24382f',
};

/** Writes a sprite whose lines are `lines`; `color(ch, row)` gives each glyph its color. */
function sprite(cv, x, y, lines, color) {
  lines.forEach((line, j) => [...line].forEach((ch, i) => ch !== ' ' && cv.set(x + i, y + j, ch, color(ch, j))));
}

// The customers and the counterman, from the waist up above the counter. Raw strings never end
// on a backslash (it would escape the closing quote): a space follows it.
const LONER = art(String.raw`
   ___
 _/###\_
   (##)
  /####\
 /######\
 |######|`);
const MAN = art(String.raw`
   ___
 _/###\_
   (o_)
  /#\/#\
 /######\
 |######|`);
const WOMAN = art(String.raw`
  ,~~~,
 (~( o)
  ~) (
  /%%%\
 /%%%%%\
 |%%%%%|`);
const WAITER = [
  art(String.raw`
   _
  [_]
  (o )
 /WWW\
/WWWWW\
|WWWWW|`),
  art(String.raw`

    _
   [_]
 _(o )
/ WWW\__
 WWWWWW `),
];

/** The window: its top and bottom rows at column x. */
const winTop = () => 11;
const winBottom = () => 27;
/** The top of the counter at column x. */
const counterAt = () => 23;

export function draw(font) {
  const r = rng(1942);
  const flicker = Array.from({ length: FRAMES }, (_, f) => (f > 6 && f < 9) || f === 23 || (f > 30 && f < 32));
  const grit = Array.from({ length: 60 }, () => ({ x: Math.floor(r() * COLS), y: 31 + Math.floor(r() * 5), ch: ".,'`_-"[Math.floor(r() * 6)] }));
  const frames = loop(FRAMES, (f) => {
    const n = f % FRAMES;
    const t = n / FRAMES;
    const cv = new Canvas(COLS, ROWS);
    // Night: the street, the dark facade above the diner and its windows.
    for (let y = 0; y < ROWS; y++) {
      for (let x = 0; x < COLS; x++) {
        let bg = y < 7 ? C.facade : y < winTop(x) - 1 ? C.roof : y < 33 ? C.street2 : C.street;
        // The pool of light the window throws on the sidewalk.
        if (y > winBottom(x) && y < 33 && x > WIN.x0 - 2 && x < WIN.x1 + 2) bg = mix(C.walk2, C.walk, Math.round(clamp((y - winBottom(x)) / 4, 0, 1) * 3) / 3);
        cv.set(x, y, ' ', null, bg);
      }
    }
    for (let x = 2; x < COLS; x += 7) {
      for (let y = 1; y < 5; y++) cv.set(x, y, y === 1 ? '_' : '|', C.facade2);
      for (let y = 1; y < 5; y++) cv.set(x + 4, y, y === 1 ? '_' : '|', C.facade2);
      for (let i = 1; i < 4; i++) cv.set(x + i, 1, '_', C.facade2);
      for (let i = 1; i < 4; i++) cv.set(x + i, 4, i === 2 ? '+' : '-', C.facade2);
      cv.set(x + 2, 3, ':', '#3d5244');
    }
    for (let x = 0; x < COLS; x++) cv.set(x, 6, '=', C.brick);
    // The sign on the roof, buzzing: its letters drop out a few frames and come back.
    const sign = '  ONLY 5c  CIGARS  ';
    const sx = 30;
    for (let i = 0; i < sign.length; i++) {
      const ch = sign[i];
      const off = flicker[n] && (i + n) % 3 !== 0;
      cv.set(sx + i, 8, ch === ' ' ? '-' : ch, ch === ' ' || off ? C.neonOff : C.neon, C.roof);
    }
    for (let i = -1; i <= sign.length; i++) {
      cv.set(sx + i, 7, '_', C.neonOff);
      cv.set(sx + i, 9, '¯', C.neonOff);
    }
    // The window: a long band of light narrowing to the right, the ceiling lamps, the back
    // wall and its door, the counter with its pale top and cherry front.
    for (let x = WIN.x0; x < WIN.x1; x++) {
      const top = winTop(x);
      const bottom = winBottom(x);
      const desk = counterAt(x);
      for (let y = top; y < bottom; y++) {
        const bg = y < top + 2 ? C.light : y < desk - 1 ? (x > 22 && x < 27 ? C.door : C.wall) : y < desk ? C.light2 : C.counter;
        cv.set(x, y, ' ', null, bg);
        if (y === top) cv.set(x, y, x % 4 === 1 ? 'o' : '-', '#fbf7d8');
        else if (y === top + 2 && x % 2 === 0 && y < desk - 1) cv.set(x, y, '.', C.wall2);
        else if (y === desk) cv.set(x, y, '=', C.top, C.counter2);
        else if (y === desk + 1) cv.set(x, y, '-', C.counter2);
        else if (y > desk + 1) cv.set(x, y, x % 5 === 2 && y === bottom - 2 ? 'T' : x % 5 === 2 && y > bottom - 2 ? '|' : ':', x % 5 === 2 ? '#c9c3a8' : C.counter2);
      }
    }
    for (let y = winTop() + 2; y < counterAt() - 1; y++) cv.set(23, y, '|', '#4a3016');
    cv.set(25, 17, 'o', '#e0c070');
    // The coffee urns, at the back on the right.
    for (const ux of [52, 56]) {
      const uy = counterAt(ux) - 6;
      [' __ ', '(  )', '|##|', '|##|', '|__|'].forEach((line, j) => {
        [...line].forEach((ch, i) => cv.set(ux + i, uy + j, ch === ' ' ? ' ' : ch, ch === '#' ? C.urn2 : C.urn, i > 0 && i < 3 && j > 0 ? C.urn2 : null));
      });
    }
    // The counterman in white, going along the counter and back, bent over his work at the ends.
    const wx = Math.round(28 + 5 * Math.sin(t * TAU));
    const pose = Math.abs(Math.cos(t * TAU)) > 0.8 ? 1 : 0;
    sprite(cv, wx, 17, WAITER[pose], (ch, j) => (ch === 'o' ? '#7a4b33' : ch === '(' || ch === ')' ? C.skin : C.white));
    // The customers, seated at the counter: the man alone, the couple.
    const suit = (ch, j) => (j < 2 ? C.hat : ch === 'o' ? '#5a3a2a' : j === 2 ? C.skin : ch === '#' ? C.suit2 : C.suit);
    sprite(cv, 14, 17, LONER, (ch, j) => (j === 2 ? (ch === '#' ? '#2a1e18' : C.skin) : suit(ch, j)));
    sprite(cv, 37, 17, MAN, suit);
    sprite(cv, 45, 17, WOMAN, (ch, j) => (j < 3 && (ch === '~' || ch === ',') ? C.hair : ch === 'o' ? '#5a2a20' : j < 3 ? C.skin : C.red));
    // Steam from the urns, the cigarette smoke of the man of the couple: curls that climb, four
    // times per loop, so that the loop has no seam.
    const puff = (x0, y0, height, phase, color) => {
      for (let k = -1; k < height; k++) {
        const u = (k + ((t * 4) % 1)) / height;
        if (u < 0 || u >= 1) continue;
        const x = Math.round(x0 + Math.sin(u * 5 + phase + t * TAU * 2) * 0.8);
        const y = Math.round(y0 - u * height);
        cv.set(x, y, "°~'.,`"[Math.floor(u * 6)], u > 0.7 ? mix(color, C.wall, 0.5) : color);
      }
    };
    puff(53, 16, 3, 0, C.steam);
    puff(57, 16, 3, 2, C.steam);
    puff(43, 19, 4, 1, '#f0eee0');
    // The glass: the frame of the window, its corner post on the left.
    for (let x = WIN.x0 - 1; x <= WIN.x1; x++) {
      cv.set(x, winTop(x) - 1, '_', C.glass, C.frame);
      cv.set(x, winBottom(x), '¯', C.glass, C.frame);
    }
    for (const x of [WIN.x0 - 1, WIN.x1]) for (let y = winTop(x) - 1; y <= winBottom(x); y++) cv.set(x, y, '|', C.glass, C.frame);
    // The empty street, a little grit, the curb, a lamp post on the corner.
    for (const g of grit) cv.set(g.x, g.y, g.ch, '#2f4a3c');
    for (let x = 0; x < COLS; x++) cv.set(x, 33, x % 9 === 4 ? '+' : '_', '#3a5546');
    for (let y = 11; y < 33; y++) cv.set(3, y, y < 13 ? '"' : '|', '#2f4a3c');
    return { ms: 120, cels: [cv] };
  });
  return { cols: COLS, rows: ROWS, font, layers: [{ name: 'Diner' }], frames };
}
