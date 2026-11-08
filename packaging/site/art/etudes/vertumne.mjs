// Vertumnus (Arcimboldo, 1590-91), drawn from memory: the emperor as the god of the seasons, a
// face made of fruit, vegetables and flowers, each one drawn in characters, on a dark ground.
// A face made of things, the way a picture here is made of glyphs; it winks.
import { Canvas } from '../project-text.mjs';
import { BG, TAU, art, loop, mirror, stamp } from '../glyph-kit.mjs';

export const meta = {
  title: 'Vertumnus',
  category: 'painting',
  rights: 'free',
  note: 'Un visage de fruits et de légumes dessinés en caractères ; il fait un clin d’œil, les épis se balancent et les raisins brillent.',
};

const COLS = 64;
const ROWS = 36;
const FRAMES = 24;

const COLORS = {
  grape: '#7a4a9a', grape2: '#a878c8', grapeHi: '#e0c8f0',
  wheat: '#e0b850', wheat2: '#b08a30',
  leaf: '#5a9a3a', leaf2: '#3a6a2a',
  gourd: '#e8a040', gourd2: '#b06a20',
  pear: '#c8c050', pear2: '#8a8a30', pearHi: '#f0eca0',
  apple: '#d84a3a', apple2: '#9a2a2a', appleHi: '#ffb0a0',
  pod: '#7ac04a', pupil: '#2a1a3a', pupilHi: '#ffffff',
  cherry: '#c0203a', stem: '#6a8a3a',
  chestnut: '#8a5a2a', burr: '#a8a048',
  corn: '#f0d870', husk: '#8ab050',
  onion: '#e8e0d0', onion2: '#b8a890',
  pumpkin: '#e07a28', pumpkin2: '#a04a18',
  rose: '#e86a8a', lily: '#f4f0e0', millet: '#c8a868',
};

// Each piece: its drawing and the color of each of its characters.
const GRAPES = art(String.raw`
  _\|/_
 (o)(o)o
(o)(@)(o)
 (o)(o)@
  (o)(o)
   (@)`);
const grapeColor = (ch) => (ch === '@' ? COLORS.grapeHi : ch === 'o' ? COLORS.grape2 : '_\\|/'.includes(ch) ? COLORS.leaf : COLORS.grape);
const WHEAT = [art(String.raw`
 \ | /  \|/
 \\|//  \|/
  \|/  \\|//
   \\  //
    \\//`), art(String.raw`
  | | |  \|
  \\|//  \|/
  \\|// \\|//
   \\  //
    \\//`)];
const GOURD = art(String.raw`
  _.-------------._
 (  ~ ~  ~  ~ ~  ~ )-.
  '-._____________.-' '`);
const BROW = art(String.raw`
,,,,,,`);
const EYE_OPEN = art(String.raw`
 _.-._
<(@°)>
 '-.-'`);
const EYE_SHUT = art(String.raw`
 _.-._
<====>
 '-.-'`);
const PEAR = art(String.raw`
   |
   /\
  /  \
 /  ° \
(      )
(  .   )
 \____/`);
const APPLE = art(String.raw`
 .--.
/ °  \
\  @ /
 '--'`);
const LIPS = art(String.raw`
 _/ \_
(o)(o)`);
const CHIN = art(String.raw`
 \*/*\*/
 */*\*\*
  \*/*/`);
const CORN = art(String.raw`
 /\
(oo)
(oo)
(oo)
(oo)\
 \/ \ `);
const CHEST = art(String.raw`
   .--''''''''''''''''''''--.
 .'  (  )  (   )  (   )  (  '.
/   (    )(     )(     )(    ) \
|   (    )(     )(     )(    )  |
 \   '--'  '---'  '---'  '--'  /`);
const ROSE = art(String.raw`
 _@_
(@*@)
 '@'`);

/** A uniform pseudo-random number in [0, 1) for a cell and a key. */
function hash(x, y, k) {
  let h = Math.imul(x + 11, 374761393) ^ Math.imul(y + 7, 668265263) ^ Math.imul(k + 3, 1274126177);
  h = Math.imul(h ^ (h >>> 13), 1103515245);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
}

/** Whether a cell is in the head and shoulders: an egg on a neck on broad shoulders. */
const inBust = (x, y) => ((x - 32) / 15.5) ** 2 + ((y - 12.5) / 12.5) ** 2 < 1 || (y >= 22 && y < 31 && Math.abs(x - 32) < 7 + (y - 22) ** 2 * 0.22);

/** The small fruit, berries, leaves and grain packed between the large pieces, dimmer than
 * them so that the face reads first. */
function filler(x, y) {
  const n = hash(x, y, 3);
  const m = hash(x, y, 4);
  if (y < 8) {
    const ch = n < 0.35 ? 'o' : n < 0.5 ? '@' : n < 0.7 ? '~' : n < 0.85 ? '|' : '`';
    return [ch, ch === '~' || ch === '`' ? '#2f5a26' : ch === '|' ? '#7a6230' : m < 0.5 ? '#4a2c62' : '#5e3a78'];
  }
  if (y < 23) {
    const ch = n < 0.25 ? '°' : n < 0.45 ? 'o' : n < 0.6 ? ',' : n < 0.75 ? '~' : n < 0.85 ? '%' : "'";
    const ink = ch === '°' ? (m < 0.5 ? '#8a4a2a' : '#7a6a2a') : ch === 'o' ? (m < 0.5 ? '#3e6a2a' : '#7a2a2a') : '#2f4a26';
    return [ch, ink];
  }
  const ch = n < 0.4 ? ':' : n < 0.6 ? ';' : n < 0.8 ? '*' : '"';
  return [ch, ch === '*' ? '#5a5a2a' : '#6a5a3a'];
}

export function draw(font) {
  const frames = loop(FRAMES, (f) => {
    const t = f / FRAMES;
    const cv = new Canvas(COLS, ROWS, BG);
    // Reserve the cells of every large piece (from the first to the last character of each of
    // its lines) so that the packing stops at their edges.
    const reserved = new Set();
    const piece = (x0, y0, lines, color) => {
      lines.forEach((line, r) => {
        const chars = [...line];
        const a = chars.findIndex((c) => c !== ' ');
        if (a < 0) return;
        const b = chars.length - 1 - [...chars].reverse().findIndex((c) => c !== ' ');
        for (let c = a; c <= b; c++) reserved.add(`${x0 + c},${y0 + r}`);
      });
      stamp(cv, x0, y0, lines, color);
    };
    // The shoulders: a pumpkin chest, leeks and onions, flowers.
    piece(17, 30, CHEST, (ch) => ('()'.includes(ch) ? COLORS.pumpkin : COLORS.pumpkin2));
    piece(12, 27, ROSE, (ch) => (ch === '*' ? COLORS.lily : ch === '@' ? COLORS.rose : COLORS.leaf));
    piece(46, 27, ROSE, (ch) => (ch === '*' ? COLORS.wheat : ch === '@' ? COLORS.lily : COLORS.leaf));
    for (let y = 26; y < 31; y++) {
      cv.set(17, y, y === 26 ? 'v' : '|', COLORS.onion);
      cv.set(18, y, y === 26 ? 'v' : '|', COLORS.leaf);
      cv.set(45, y, y === 26 ? 'v' : '|', COLORS.leaf);
    }
    piece(20, 26, art(String.raw`
 ( )
(   )
 '-'`), COLORS.onion2);
    // The neck and the chin: chestnut burrs and millet.
    piece(28, 22, CHIN, (ch) => (ch === '*' ? COLORS.burr : COLORS.chestnut));
    // The mouth: two cherries for lips.
    piece(29, 20, LIPS, (ch) => (ch === 'o' ? COLORS.appleHi : '()'.includes(ch) ? COLORS.cherry : COLORS.stem));
    // The cheeks: apples.
    piece(21, 15, APPLE, (ch) => (ch === '°' ? COLORS.appleHi : ch === '@' ? COLORS.apple2 : COLORS.apple));
    piece(37, 15, mirror(APPLE), (ch) => (ch === '°' ? COLORS.appleHi : ch === '@' ? COLORS.apple2 : COLORS.apple));
    // The nose: a pear.
    piece(28, 11, PEAR, (ch) => (ch === '|' ? COLORS.stem : ch === '°' ? COLORS.pearHi : ch === '.' ? COLORS.pear2 : COLORS.pear));
    // The eyes: pea pods; the right one winks.
    const wink = f >= 15 && f <= 17;
    const eyeColor = (ch) => (ch === '@' ? COLORS.pupil : ch === '°' ? COLORS.pupilHi : COLORS.pod);
    piece(23, 10, EYE_OPEN, eyeColor);
    piece(35, 10, wink ? EYE_SHUT : EYE_OPEN, eyeColor);
    // The eyebrows: ears of grain, lifting with the wink.
    piece(23, 9, BROW, COLORS.wheat2);
    piece(35, wink ? 8 : 9, BROW, COLORS.wheat2);
    // The ear: a cob of corn in its husk.
    piece(44, 12, CORN, (ch) => (ch === 'o' ? COLORS.corn : COLORS.husk));
    // The forehead: a gourd.
    piece(22, 6, GOURD, (ch) => (ch === '~' ? COLORS.gourd2 : COLORS.gourd));
    // The hair: grapes on both sides, wheat swaying between them, leaves.
    const shine = Math.floor(t * 4) % 2;
    piece(16, 1, GRAPES, (ch) => (ch === '@' && shine ? COLORS.grape2 : grapeColor(ch)));
    piece(39, 1, mirror(GRAPES), (ch) => (ch === '@' && !shine ? COLORS.grape2 : grapeColor(ch)));
    piece(26, 0, WHEAT[Math.floor(t * 6) % 2], (ch) => (ch === '|' ? COLORS.wheat2 : COLORS.wheat));
    const sway = Math.round(Math.sin(TAU * t));
    piece(13 + sway, 7, art(String.raw`
 _,-~~,
'-~~-,_)`), COLORS.leaf);
    piece(45 - sway, 7, mirror(art(String.raw`
 _,-~~,
'-~~-,_)`)), COLORS.leaf2);
    // Pack the rest of the bust with small things.
    for (let y = 0; y < ROWS; y++) {
      for (let x = 0; x < COLS; x++) {
        if (!inBust(x, y) || reserved.has(`${x},${y}`) || cv.get(x, y).g !== null) continue;
        const [ch, ink] = filler(x, y);
        cv.set(x, y, ch, ink);
      }
    }
    return { ms: 120, cels: [cv] };
  });
  return { cols: COLS, rows: ROWS, font, layers: [{ name: 'Vertumnus' }], frames };
}
