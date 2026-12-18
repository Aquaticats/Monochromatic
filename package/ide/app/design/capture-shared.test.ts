/* oxlint-disable no-restricted-syntax/no-regex -- why-regex: fixed literal format or wording checked against known strings; input-bound: one line or a short completed output; backtracking-safety: linear patterns with no nested quantifiers. */
/* oxlint-disable test-import/require-eventual-artifact -- The IDE's TypeScript scripts ship as source that Node strips at run time; the package builds a Rust executable and no JavaScript artifact for these tests to import. */
// Checks of the capture helpers the two design scripts share.
// What: the PNG flat-frame probe and the settled-screenshot loop, exercised without a compositor: a screenshot is a
//       real file the fake control socket writes.
// Why: the settle rule decides which frame a capture script records, and both scripts now record through it.
import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { homedir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { deflateSync } from 'node:zlib';
import { READY_DEADLINE_MS, SETTLE_DRAWN_ATTEMPTS, flat, settleScreenshot, waitForCompositor } from './capture-shared.ts';

// A CRC32 of the chunk bytes, so the fixture is a PNG a decoder accepts rather than only the bytes `flat` reads.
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

// One 8-bit RGBA image whose pixel at (row, column) is `pixel(row, column)` and whose rows use `filters` in rotation.
const png = (size: number, pixel: (row: number, column: number) => [number, number, number, number], filters: readonly number[] = [0]): Buffer => {
  const header = Buffer.alloc(13);
  header.writeUInt32BE(size, 0);
  header.writeUInt32BE(size, 4);
  header[8] = 8;
  header[9] = 6;
  const stride = size * 4;
  const raw: number[] = [];
  let previous = Buffer.alloc(stride);
  for (let row = 0; row < size; row++) {
    const current = Buffer.alloc(stride);
    for (let column = 0; column < size; column++) {
      const values = pixel(row, column);
      current.set(values, column * 4);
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

// A disposable directory below the private agent scratch root, removed with the test that made it.
const scratch = (): string => {
  const root = join(homedir(), 'temp', 'agent');
  mkdirSync(root, { recursive: true });
  return mkdtempSync(join(root, 'ide-capture-shared-'));
};

void test(
  'the readiness wait returns once the compositor answers ok',
  async () => {
    let asked = 0;
    await waitForCompositor({ control: async () => {
        asked += 1;
        return asked < 2 ? 'busy' : 'ok';
      }, deadline: Date.now() + READY_DEADLINE_MS });
    assert.equal(asked, 2, 'a compositor that is not up yet is asked again');
  }
);

void test(
  'a compositor that died at startup is reported with its socket error',
  async () => {
    // A compositor killed while it starts closes its socket instead of answering, which is not a slow compositor.
    await assert.rejects(
      waitForCompositor({ control: async () => {
        throw new Error('connect ENOENT /captures/control.sock');
      }, deadline: Date.now() }),
      { message: /connect ENOENT \/captures\/control.sock/u }
    );
  }
);

void test(
  'an undrawn window is one flat color',
  async () => {
    assert.equal(
      await flat(png(12, () => [0, 0, 0, 255])),
      true,
      'a single color is what an undrawn window looks like'
    );
  }
);

void test(
  'an undrawn picture stored with mixed scanline filters stays flat',
  async () => {
    const colors: readonly [number, number, number, number][] = [
      [0, 0, 0, 255],
      [255, 0, 0, 255],
      [0, 255, 0, 255],
      [0, 0, 255, 255],
    ];
    const picture = png(62, (row, column) =>
      colors[((column * 3) + (row * 5) + Math.floor(row / 2)) % colors.length] ?? [0, 0, 0, 255], [0, 1, 2, 3, 4]);
    assert.equal(await flat(picture), true);
  }
);

void test(
  'a drawn window holds more sampled colors than a flat one',
  async () => {
    // The probe samples one pixel per row here, so each row carries its own color.
    assert.equal(
      await flat(png(12, (row) => [row * 20, 0, 0, 255])),
      false,
      'twelve sampled colors are not a flat frame'
    );
  }
);

void test(
  'the settled-frame loop returns once two screenshots agree',
  async () => {
    const directory = scratch();
    {
      using _finallyCleanup = {
        [Symbol.dispose]() {

          rmSync(directory, { recursive: true, force: true });
    
        }
      };

      const path = join(directory, 'frame.png');
      const drawn = png(12, (row) => [row * 20, 0, 0, 255]);
      let taken = 0;
      await settleScreenshot({
        path,
        attempts: 40,
        intervalMs: 0,
        control: async (line) => {
          assert.equal(line, `screenshot ${  path}`);
          taken += 1;
          // The first draws are transitional, then the frame holds.
          writeFileSync(path, taken < 3 ? Buffer.concat([drawn, Buffer.from([taken])]) : drawn);
          return 'ok';
        },
      });
      // A frame may still be the first draw for `SETTLE_DRAWN_ATTEMPTS` screenshots, so the first pair that counts
      // is the one after that, which is the next screenshot.
      assert.equal(taken, SETTLE_DRAWN_ATTEMPTS + 2, 'the loop stops at the first pair that agrees after the first draws');
    
    }
  }
);

void test(
  'a frame that never settles fails the loop instead of recording a transitional screenshot',
  async () => {
    const directory = scratch();
    {
      using _finallyCleanup = {
        [Symbol.dispose]() {

          rmSync(directory, { recursive: true, force: true });
    
        }
      };

      const path = join(directory, 'frame.png');
      const drawn = png(12, (row) => [row * 20, 0, 0, 255]);
      let taken = 0;
      await assert.rejects(
        settleScreenshot({
          path,
          attempts: 6,
          intervalMs: 0,
          control: async () => {
            taken += 1;
            writeFileSync(path, Buffer.concat([drawn, Buffer.from([taken])]));
            return 'ok';
          },
        }),
        { message: `frame never settled: ${  path}` }
      );
      assert.equal(taken, 6, 'every allowed attempt is spent before the loop gives up');
    
    }
  }
);
/* oxlint-enable test-import/require-eventual-artifact */
/* oxlint-enable no-restricted-syntax/no-regex */
