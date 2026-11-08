// The Kiss (Klimt, 1907-08), drawn from memory: the lovers wrapped in one golden mantle, his
// robe of black and silver rectangles, her dress of colored circles, his head bent over her
// upturned face, the flower meadow under them, all on a ground of gold dust. A glint of light
// runs over the gold and the patterns sparkle.
import { Canvas } from '../project-text.mjs';
import { TAU, loop } from '../glyph-kit.mjs';

export const meta = {
  title: 'The Kiss',
  category: 'painting',
  rights: 'free',
  note: 'Un reflet de lumière parcourt le manteau d’or ; les rectangles et les cercles scintillent, la poussière d’or brille au fond.',
};

const COLS = 64;
const ROWS = 36;
const FRAMES = 24;

const GOLD = { bg: '#b8862a', bg2: '#a87420', ink: '#6a4610', lit: '#ffe9a0', mid: '#e8c060' };
const DUST = { bg: '#3e3416', ink: '#8a7230', lit: '#e8c860' };
const BLACK = { bg: '#1c1a18', ink: '#5a5650' };
const SILVER = { bg: '#cfcabb', ink: '#8a8478' };
const DRESS = { bg: '#c89838', inks: ['#c83a3a', '#3a6ab8', '#8a4aa8', '#4a9a5a', '#f0e8d8'] };
const MEADOW = { bg: '#2c4a26', inks: ['#e85a7a', '#f0d040', '#6aa8e8', '#f0f0f0', '#a86ad8', '#5aa04a'] };
const SKIN = { bg: '#ecd2b4', ink: '#a87a5a', shade: '#d4b090' };
const HAIR = { bg: '#8a3a1c', ink: '#d0703a' };
const MANHAIR = { bg: '#1a1612', ink: '#3a3228' };
const IVY = '#4a9a3a';

/** A uniform pseudo-random number in [0, 1) for a cell and a key. */
function hash(x, y, k) {
  let h = Math.imul(x + 11, 374761393) ^ Math.imul(y + 7, 668265263) ^ Math.imul(k + 3, 1274126177);
  h = Math.imul(h ^ (h >>> 13), 1103515245);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
}

// The shapes, in cells.
const mantleCx = (y) => 29 + (y - 4) * 0.22;
const mantleHalf = (y) => (y < 4 ? 0 : Math.min(15, 4 + (y - 4) * 0.62));
const inMantle = (x, y) => y >= 4 && y <= 27 && Math.abs(x + 0.5 - mantleCx(y)) < mantleHalf(y);
/** His robe: the left of the mantle, a long column down to the meadow. */
const inRobe = (x, y) => inMantle(x, y) && x + 0.5 < mantleCx(y) - 1 + (y - 4) * 0.12 && y > 6;
/** Her dress: a band falling from her shoulder to her feet at the bottom right. */
const dressAxis = (y) => 37 + (y - 13) * 0.55;
const inDress = (x, y) => y >= 13 && y <= 30 && Math.abs(x + 0.5 - dressAxis(y)) < 3.2 + (y - 13) * 0.08;
const inManHair = (x, y) => ((x - 28.5) / 4.2) ** 2 + ((y - 4) / 3.2) ** 2 < 1;
const inManCheek = (x, y) => ((x - 32) / 2) ** 2 + ((y - 6.5) / 1.6) ** 2 < 1;
const inHerFace = (x, y) => ((x - 37) / 3.4) ** 2 + ((y - 10) / 2) ** 2 < 1;
const inHerHair = (x, y) => ((x - 41.5) / 3) ** 2 + ((y - 10) / 3.2) ** 2 < 1;
const inHand = (x, y) => (x >= 31 && x <= 33 && y === 9) || (x >= 35 && x <= 37 && y === 14);
const meadowTop = (x) => 27 + 2.5 * Math.sin(x / 9) + (x > 46 ? 30 : 0);

export function draw(font) {
  const frames = loop(FRAMES, (f) => {
    const t = f / FRAMES;
    const cv = new Canvas(COLS, ROWS);
    for (let y = 0; y < ROWS; y++) {
      for (let x = 0; x < COLS; x++) {
        const n = hash(x, y, 1);
        // The glint: a band of light sweeping diagonally, two passes per loop.
        const glint = Math.sin((TAU * ((2 * f) % FRAMES)) / FRAMES - (x + y * 1.4) / 7);
        const sparkle = hash(x, y, 10 + (Math.floor(f / 3) % 8)) < 0.04;
        if (inHerHair(x, y)) {
          cv.set(x, y, n < 0.3 ? '*' : n < 0.6 ? '~' : '@', n < 0.3 ? MEADOW.inks[Math.floor(n * 10) % 4] : HAIR.ink, HAIR.bg);
        } else if (inHerFace(x, y)) {
          cv.set(x, y, ' ', null, SKIN.bg);
        } else if (inManCheek(x, y)) {
          cv.set(x, y, ' ', null, SKIN.shade);
        } else if (inManHair(x, y)) {
          // His dark hair crowned with ivy.
          const ring = Math.abs(((x - 28.5) / 4.2) ** 2 + ((y - 4) / 3.2) ** 2 - 0.55) < 0.22;
          if (ring) cv.set(x, y, n < 0.5 ? '*' : '&', IVY, MANHAIR.bg);
          else cv.set(x, y, n < 0.5 ? '~' : '"', MANHAIR.ink, MANHAIR.bg);
        } else if (inHand(x, y)) {
          cv.set(x, y, x === 33 || x === 37 ? ')' : '_', SKIN.ink, SKIN.bg);
        } else if (inDress(x, y)) {
          // Her dress: circles and flowers of color on gold.
          const k = Math.floor(n * DRESS.inks.length);
          const ch = n < 0.3 ? 'O' : n < 0.5 ? 'o' : n < 0.65 ? '@' : n < 0.8 ? '°' : n < 0.9 ? '©' : '*';
          cv.set(x, y, ch, sparkle ? GOLD.lit : DRESS.inks[k], glint > 0.85 ? GOLD.mid : DRESS.bg);
        } else if (inRobe(x, y)) {
          // His robe: tiles of black and silver rectangles, gold between them.
          const tx = Math.floor(x / 3);
          const ty = Math.floor((y + (tx % 2) * 2) / 4);
          const dx = x % 3;
          const dy = (y + (tx % 2) * 2) % 4;
          const kind = hash(tx, ty, 2);
          if (dx === 2 || dy === 3 || kind < 0.2) {
            cv.set(x, y, glint > 0.7 || sparkle ? '*' : n < 0.5 ? '.' : ':', glint > 0.7 || sparkle ? GOLD.lit : GOLD.ink, GOLD.bg2);
          } else {
            const tone = kind < 0.6 ? BLACK : SILVER;
            const ch = dy === 0 ? (dx === 0 ? '┌' : '┐') : dy === 2 ? (dx === 0 ? '└' : '┘') : '│';
            cv.set(x, y, ch, sparkle && tone === SILVER ? '#ffffff' : tone.ink, tone.bg);
          }
        } else if (inMantle(x, y)) {
          // The gold of the mantle: spirals and flecks, lit as the glint passes.
          const ch = n < 0.18 ? '@' : n < 0.3 ? '6' : n < 0.42 ? '9' : n < 0.55 ? 'e' : n < 0.7 ? '°' : n < 0.85 ? '.' : ',';
          const ink = sparkle ? GOLD.lit : glint > 0.75 ? GOLD.lit : glint > 0.3 ? GOLD.mid : GOLD.ink;
          cv.set(x, y, sparkle ? '*' : ch, ink, glint > 0.9 ? GOLD.mid : GOLD.bg);
        } else if (y >= meadowTop(x) || (y >= 30 && x <= 50)) {
          // The flower meadow at the edge of which they kneel.
          const ch = n < 0.25 ? '*' : n < 0.4 ? '@' : n < 0.55 ? 'o' : n < 0.75 ? ',' : n < 0.9 ? '"' : "'";
          const ink = ch === ',' || ch === '"' || ch === "'" ? MEADOW.inks[5] : MEADOW.inks[Math.floor(hash(x, y, 3) * 5)];
          cv.set(x, y, ch, ink, MEADOW.bg);
        } else {
          // The ground of gold dust, glittering here and there.
          const tw = hash(x, y, 20 + Math.floor(f / 4) % 6);
          const ch = tw < 0.025 ? '*' : n < 0.25 ? '.' : n < 0.35 ? '`' : n < 0.4 ? '°' : ' ';
          cv.set(x, y, ch, tw < 0.025 ? DUST.lit : DUST.ink, DUST.bg);
        }
      }
    }
    // Faces: her closed eye and red lips, his ear and closed eye on her cheek.
    cv.set(36, 9, '-', SKIN.ink);
    cv.set(37, 9, '-', SKIN.ink);
    cv.set(35, 10, '/', SKIN.shade);
    cv.set(38, 11, '=', '#c83a3a');
    cv.set(34, 11, ',', SKIN.ink);
    cv.set(31, 6, '-', SKIN.ink);
    cv.set(33, 7, ')', SKIN.ink);
    return { ms: 110, cels: [cv] };
  });
  return { cols: COLS, rows: ROWS, font, layers: [{ name: 'The Kiss' }], frames };
}
