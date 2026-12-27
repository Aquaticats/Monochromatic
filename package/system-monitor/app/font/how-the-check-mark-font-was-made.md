# How the check mark font was made

`check-mark.otf` has a single sign,
the check mark `✓`,
which Slint writes in front of what is switched on in a menu.
Roboto Flex does not have it.
The shape is the check mark of a selected graph in `ui/graph.slint`,
so it is this program's own work and needs no license of anyone else.

It was drawn on 2026-12-27 by this code,
run in `package/typeface/aquaticat`,
which has `opentype.js`,
with the path of the font as its argument:

```js
// node --input-type=module -e "<this code>" ../../system-monitor/app/font/check-mark.otf
import { writeFileSync } from 'node:fs';
import opentype from 'opentype.js';

// The line of the check mark in `ui/graph.slint`: M0.5 3L3 5.5L7.5 0.5, 1.75 thick, in a box of 8 by 6.
const line = [[0.5, 3], [3, 5.5], [7.5, 0.5]];
const half = 1.75 / 2;
// One step of that box in units of the font, of which 1000 are the size of the letters.
const step = 85;
const middleOfCapitals = 355;
const across = (x) => Math.round(60 + x * step);
const up = (y) => Math.round(middleOfCapitals + (3 - y) * step);

const [start, corner, end] = line;
const along = ([ax, ay], [bx, by]) => {
  const long = Math.hypot(bx - ax, by - ay);
  return [(bx - ax) / long, (by - ay) / long];
};
const first = along(start, corner);
const second = along(corner, end);
// Where the two sides meet at the corner.
const bend = half / (1 + first[0] * second[0] + first[1] * second[1]);
const beside = ([x, y], [dx, dy], side) => [x - dy * half * side, y + dx * half * side];
const atTheCorner = (side) => [
  corner[0] - (first[1] + second[1]) * bend * side,
  corner[1] + (first[0] + second[0]) * bend * side,
];
const outline = [
  beside(start, first, 1), atTheCorner(1), beside(end, second, 1),
  beside(end, second, -1), atTheCorner(-1), beside(start, first, -1),
];

const path = new opentype.Path();
outline.forEach(([x, y], position) => path[position === 0 ? 'moveTo' : 'lineTo'](across(x), up(y)));
path.close();
const font = new opentype.Font({
  familyName: 'Monochromatic Check Mark',
  styleName: 'Regular',
  unitsPerEm: 1000,
  ascender: 928,
  descender: -244,
  glyphs: [
    new opentype.Glyph({ name: '.notdef', unicode: 0, advanceWidth: 800, path: new opentype.Path() }),
    new opentype.Glyph({ name: 'checkmark', unicode: 0x2713, advanceWidth: 800, path }),
  ],
});
writeFileSync(process.argv[1], Buffer.from(font.toArrayBuffer()));
```
