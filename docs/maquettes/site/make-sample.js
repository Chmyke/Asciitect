// Writes a mockup scene as a real .asciitect project (format version 1, one layer, one frame).
const fs = require('fs');
const [, , art, cols, rows, fontFile, out] = process.argv;
global.window = {};
eval(fs.readFileSync(__dirname + '/font.js', 'utf8'));
eval(fs.readFileSync(__dirname + '/kit.js', 'utf8'));
const { ARTS, RES } = window.K;
const grid = ARTS[art](+cols, +rows, {});
const palette = RES.map(c => c.slice(1).toLowerCase());
const id = hex => { const i = palette.indexOf(hex.slice(1).toLowerCase()); if (i < 0) throw new Error('color outside the palette: ' + hex); return i; };
const fontBlock = fs.readFileSync(fontFile, 'utf8').replace(/\r\n/g, '\n').split('\n').slice(1).join('\n').trimEnd();
let text = 'asciitect 1\ncanvas ' + grid.w + ' ' + grid.h + '\npalette ' + palette.length + '\n' + palette.map(c => '  ' + c + '\n').join('')
  + fontBlock + '\nlayers 1\nlayer visible unlocked Layer 1\nframes 1\nframe 100\ntags 0\ncel 0 0\n';
for (let y = 0; y < grid.h; y++) {
  let line = ' ';
  for (let x = 0; x < grid.w; x++) {
    const k = grid.c[y * grid.w + x], ink = k.ch !== ' ';
    line += ' ' + (!ink && !k.bg ? '.' : (ink ? k.ch.charCodeAt(0) + ':' + id(k.fg) + ':' : '-:-:') + (k.bg ? id(k.bg) : '-'));
  }
  text += line + '\n';
}
fs.writeFileSync(out, text);
console.log(out, grid.w + 'x' + grid.h, text.length + ' bytes');
