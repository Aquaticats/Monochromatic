/**
 Time to read and to write a TOML document grows with the document, not with
 its square.

 Each timing runs one shape at two sizes in turns on this thread's processor
 time and checks the ratio of the two, never an absolute time. Work in
 proportion to the input measures near 2 and work in proportion to its square
 near 4.

 Two shapes are known reds: the package takes time with the square of the
 input on them. Their tests assert that the ratio is still above the bound,
 so they fail once the growth is mended, and whoever mends one turns its test
 into an `expectLinearTimeGrowth`.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  expectLinearTimeGrowth,
  measureTwoSizeRatio,
  type TwoSizeMeasurement,
} from '@monochromatic-dev/test-harness-core-expect/ts';

import {
  parseTomlEdit,
  tomlGet,
  tomlSet,
  tomlStringify,
} from '@monochromatic-dev/toml-edit-core';

//region Bound

/**
 Time ratio per doubling that separates the two growths. Ten runs of this file
 on 2026-12-24, on a 30-thread host whose load average was 79 to 92, measured
 parsing at 1.71 to 2.42, setting and writing at 1.94 to 2.19, the known red
 with comments at 3.76 to 4.33 and the known red of one read at 6.00 to 7.27.
 */
const MAX_GROWTH_PER_DOUBLING = 3;

/**
 Keys between one table header and the next in a generated document, so a
 document has both top-level keys and tables, as a configuration file does.
 */
const KEYS_PER_TABLE = 10;

//endregion Bound

//region Inputs

/**
 Writes a configuration file: keys in tables of a few keys each.

 @param keys - Keys in the whole document

 @param commentLines - Comment lines above each key

 @returns TOML source
 */
function configurationFile({
  keys,
  commentLines = 0,
}: {
  readonly keys: number;
  readonly commentLines?: number;
},): string {
  return Array.from(
    { length: keys, },
    function keyAt(_unused, index,) {
      /**
       Header that opens a table ahead of this key, when one is due.
       */
      const header = (index % KEYS_PER_TABLE) === 0 ? `[section${String(index,)}]\n` : '';
      return `${header}${'# what this key is for\n'.repeat(commentLines,)}key${String(index,)} = ${
        String(index,)
      }\n`;
    },
  )
    .join('',);
}

/**
 Writes keys that all belong to the root table.

 @param keys - Keys in the document

 @returns TOML source
 */
function flatFile(keys: number,): string {
  return Array.from(
    { length: keys, },
    function keyAt(_unused, index,) {
      return `key${String(index,)} = ${String(index,)}\n`;
    },
  )
    .join('',);
}

/**
 Prints what one shape measured, so a passing run shows how far the ratio
 stands from the bound.

 @param shape - What the shape is

 @param measurement - Timings of its two sizes
 */
function printMeasurement({
  shape,
  measurement: {
    base,
    doubled,
    ratio,
  },
}: {
  readonly shape: string;
  readonly measurement: TwoSizeMeasurement;
},): void {
  console.log(
    `${shape}: size ${String(base.size,)} best ${base.bestMs.toFixed(1,)} ms, size ${
      String(doubled.size,)
    } best ${doubled.bestMs.toFixed(1,)} ms, ratio ${ratio.toFixed(2,)}`,
  );
}

//endregion Inputs

await describe({
  name: '',
  concurrency: 1,
  children: [
    it({
      name: 'parses a configuration file in time that grows with it',
      fn: async () => {
        /**
         Keys and table headers without a comment: every key and header walks
         the block building and the comment lookups with nothing to find.
         */
        const measurement = expectLinearTimeGrowth({
          grow: (keys,) => configurationFile({ keys, },),
          run: (source,) => parseTomlEdit({ source, },),
          size: 4_000,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'parse',
          measurement,
        },);
      },
    },),

    it({
      name: 'writes a large table back in time that grows with it',
      fn: async () => {
        /**
         One table replaced by very many strings that each need escaping, then
         written: the replace copies the table and the writer joins and escapes
         every entry, either of which could rebuild what it already holds.
         */
        const measurement = expectLinearTimeGrowth({
          grow: (entries,) => ({
            edit: parseTomlEdit({ source: '[t]\na = 1\n', },),
            value: Object.fromEntries(Array.from(
              { length: entries, },
              function entryAt(_unused, index,): [string, string] {
                return [`k${String(index,)}`, `a "quoted" word\t${String(index,)}`,];
              },
            ),),
          }),
          run: ({
            edit,
            value,
          },) =>
            tomlStringify({
              edit: tomlSet({
                edit,
                path: ['t',],
                value,
              },),
            },),
          size: 8_000,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'set and write',
          measurement,
        },);
      },
    },),

    it({
      name: 'known red: parsing takes time with the square of the comment lines',
      fn: async () => {
        /**
         Comment lines above every key. `attachedCommentValues` copies the whole
         comment list, reversed, for each key and header, and
         `trailingCommentValue` searches it from its start, so the time is keys
         times comments.
         */
        const measurement = measureTwoSizeRatio({
          grow: (keys,) =>
            configurationFile({
              keys,
              commentLines: 16,
            },),
          run: (source,) => parseTomlEdit({ source, },),
          size: 500,
          repeats: 3,
        },);
        printMeasurement({
          shape: 'known red, parse with comments',
          measurement,
        },);
        expect(measurement.ratio,).toBeGreaterThan(MAX_GROWTH_PER_DOUBLING,);
      },
    },),

    it({
      name: 'known red: reading one value takes time with the square of the keys',
      fn: async () => {
        /**
         Many keys in one table. `tomlGet` builds the whole document as a plain
         object before it reads one value, and `materializeDocument` copies the
         object built so far to add each key. `appendInstance` copies an array
         of tables the same way, and inline tables go through the same copy.
         */
        const measurement = measureTwoSizeRatio({
          grow: (keys,) => parseTomlEdit({ source: flatFile(keys,), },),
          run: (edit,) =>
            tomlGet({
              edit,
              path: ['key0',],
            },),
          size: 500,
          repeats: 3,
        },);
        printMeasurement({
          shape: 'known red, get one value',
          measurement,
        },);
        expect(measurement.ratio,).toBeGreaterThan(MAX_GROWTH_PER_DOUBLING,);
      },
    },),
  ],
},);
