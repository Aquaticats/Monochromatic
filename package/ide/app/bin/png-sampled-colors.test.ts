/* oxlint-disable no-restricted-syntax/no-regex -- why-regex: fixed error wording checked against known strings; input-bound: one assertion message from sampledColors; backtracking-safety: literal words with no quantifiers. */
/* oxlint-disable test-import/require-eventual-artifact -- The IDE's TypeScript scripts ship as source that Node strips at run time; the package builds a Rust executable and no JavaScript artifact for these tests to import. */
// Checks of the sampled-color probe the drawn-window checks read PNG screenshots with.
// What: every PNG scanline filter is undone before colors are sampled, a flat and a nearly flat picture stay undrawn
// under any filter, and malformed PNGs are refused with a message naming the problem.
// Why: reading filtered scanline bytes counts deltas rather than pixels, so an undrawn picture stored with filters can
// present more than eight distinct values and pass as a drawn window.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { deflateSync } from 'node:zlib';
import { MINIMUM_DRAWN_SAMPLED_COLORS, SAMPLE_COLUMN_SPACING, sampledColors } from './png-sampled-colors.ts';

// A CRC32 of the chunk bytes, so each fixture is a PNG a decoder accepts rather than only the bytes `sampledColors` reads.
const crcTable: number[] = [];
for (let index = 0; index < 256; index++) {
  let value = index;
  for (let bit = 0; bit < 8; bit++) value = (value & 1) === 1 ? 0xED_B8_83_20 ^ (value >>> 1) : value >>> 1;
  crcTable.push(value >>> 0);
}
const crc32 = (bytes: Buffer): number => {
  let crc = 0xFF_FF_FF_FF;
  for (const byte of bytes) crc = (crcTable[(crc ^ byte) & 0xFF] ?? 0) ^ (crc >>> 8);
  return (crc ^ 0xFF_FF_FF_FF) >>> 0;
};
const chunk = (type: string, data: Buffer): Buffer => {
  const length = Buffer.alloc(4);
  length.writeUInt32BE(data.length);
  const typed = Buffer.concat([Buffer.from(type, 'latin1'), data]);
  const crc = Buffer.alloc(4);
  crc.writeUInt32BE(crc32(typed));
  return Buffer.concat([length, typed, crc]);
};

const paeth = (left: number, up: number, upLeft: number): number => {
  const estimate = (left + up) - upLeft;
  const distances = [Math.abs(estimate - left), Math.abs(estimate - up), Math.abs(estimate - upLeft)];
  return [left, up, upLeft][distances.indexOf(Math.min(...distances))] ?? 0;
};

// One 8-bit RGBA image whose pixel at (row, column) is `pixel(row, column)`, with one filter per row from `filters`.
const png = (width: number, height: number, pixel: (row: number, column: number) => [number, number, number, number], filters: readonly number[]): Buffer => {
  const header = Buffer.alloc(13);
  header.writeUInt32BE(width, 0);
  header.writeUInt32BE(height, 4);
  header[8] = 8;
  header[9] = 6;
  const stride = width * 4;
  const raw: number[] = [];
  let previous = Buffer.alloc(stride);
  for (let row = 0; row < height; row++) {
    const current = Buffer.alloc(stride);
    for (let column = 0; column < width; column++) {
      const [red, green, blue, alpha] = pixel(row, column);
      current[column * 4] = red;
      current[(column * 4) + 1] = green;
      current[(column * 4) + 2] = blue;
      current[(column * 4) + 3] = alpha;
    }
    const filter = filters[row % filters.length] ?? 0;
    raw.push(filter);
    for (let index = 0; index < stride; index++) {
      const left = index >= 4 ? current[index - 4] ?? 0 : 0;
      const up = previous[index] ?? 0;
      const upLeft = index >= 4 ? previous[index - 4] ?? 0 : 0;
      let predicted = 0;
      if (filter === 1) predicted = left;
      else if (filter === 2) predicted = up;
      else if (filter === 3) predicted = (left + up) >> 1;
      else if (filter === 4) predicted = paeth(left, up, upLeft);
      raw.push((((current[index] ?? 0) - predicted) + 256) & 0xFF);
    }
    previous = current;
  }
  return Buffer.concat([
    Buffer.from([0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]),
    chunk('IHDR', header),
    chunk('IDAT', deflateSync(Buffer.from(raw))),
    chunk('IEND', Buffer.alloc(0)),
  ]);
};

const flatPixel = (): [number, number, number, number] => [10, 20, 30, 255];
const fourColors: readonly [number, number, number, number][] = [
  [0, 0, 0, 255],
  [255, 0, 0, 255],
  [0, 255, 0, 255],
  [0, 0, 255, 255],
];
const fourColorPixel = (row: number, column: number): [number, number, number, number] =>
  fourColors[((column * 3) + (row * 5) + Math.floor(row / 2)) % fourColors.length] ?? [0, 0, 0, 255];

void test('a flat picture has one sampled color under every scanline filter', async () => {
  const measured = await Promise.all([0, 1, 2, 3, 4].map(async function measureFilter(filter) {
    return [filter, await sampledColors(png(62, 20, flatPixel, [filter]))];
  }));
  for (const [filter, count] of measured) assert.equal(count, 1, `filter ${  String(filter)}`);
});

void test('every scanline filter reconstructs the same sampled colors as no filter', async () => {
  const unfiltered = await sampledColors(png(62, 20, fourColorPixel, [0]));
  assert.equal(unfiltered, fourColors.length);
  const measured = await Promise.all([1, 2, 3, 4].map(async function measureFilter(filter) {
    return [filter, await sampledColors(png(62, 20, fourColorPixel, [filter]))];
  }));
  for (const [filter, count] of measured) assert.equal(count, unfiltered, `filter ${  String(filter)}`);
});

void test('an undrawn picture with mixed scanline filters stays below the drawn threshold', async () => {
  const picture = png(62, 20, fourColorPixel, [0, 1, 2, 3, 4]);
  const count = await sampledColors(picture);
  assert.ok(count < MINIMUM_DRAWN_SAMPLED_COLORS);
  assert.equal(count, fourColors.length);
});

void test('a drawn picture exceeds the sampled-color threshold that leaves an undrawn one below it', async () => {
  const drawn = png(62, 20, (row, column) => [
    ((row * 17) + (column * 3)) % 256,
    ((row * 5) + (column * 11)) % 256,
    ((row * 23) + (column * 7)) % 256,
    255,
  ], [0, 1, 2, 3, 4]);
  assert.ok((await sampledColors(drawn)) >= MINIMUM_DRAWN_SAMPLED_COLORS);
});

void test('samples every spacing-th column from each row\'s own offset', async () => {
  const width = SAMPLE_COLUMN_SPACING + 1;
  const height = 2;
  const sampled = png(width, height, (row, column) => [(row * 100) + column, 0, 0, 255], [0]);
  const rowsWithOffset = new Set<number>();
  for (let row = 0; row < height; row++) {
    for (let column = row % SAMPLE_COLUMN_SPACING; column < width; column += SAMPLE_COLUMN_SPACING) {
      rowsWithOffset.add((row * 100) + column);
    }
  }
  assert.equal(await sampledColors(sampled), rowsWithOffset.size);
});

void test('refuses bytes that are not an 8-bit RGBA PNG', async () => {
  await assert.rejects(sampledColors(Buffer.alloc(0)), /not a PNG/u);
  await assert.rejects(sampledColors(Buffer.from('not a png at all, just bytes')), /not a PNG/u);
  const notRgba = Buffer.from(png(2, 2, flatPixel, [0]));
  const ihdrData = 8 + 8;
  notRgba[ihdrData + 9] = 2;
  await assert.rejects(sampledColors(notRgba), /not an 8-bit RGBA PNG/u);
});

void test('refuses unknown scanline filters and truncated pixel data', async () => {
  const unknownFilterType = 5;
  const header = Buffer.alloc(13);
  header.writeUInt32BE(1, 0);
  header.writeUInt32BE(1, 4);
  header[8] = 8;
  header[9] = 6;
  const invalidFilter = Buffer.concat([
    Buffer.from([0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]),
    chunk('IHDR', header),
    chunk('IDAT', deflateSync(Buffer.from([unknownFilterType, 0, 0, 0, 0]))),
    chunk('IEND', Buffer.alloc(0)),
  ]);
  await assert.rejects(sampledColors(invalidFilter), /unknown PNG scanline filter type 5/u);
  const shortPixels = Buffer.concat([
    Buffer.from([0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]),
    chunk('IHDR', header),
    chunk('IDAT', deflateSync(Buffer.from([0]))),
    chunk('IEND', Buffer.alloc(0)),
  ]);
  await assert.rejects(sampledColors(shortPixels), /shorter than its dimensions/u);
});
