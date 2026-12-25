/**
 Time to read and to write a TOML document grows with the document, not with
 its square.

 Each timing runs one shape at two sizes in turns on this thread's processor
 time and checks the ratio of the two, never an absolute time. Work in
 proportion to the input measures near 2 and work in proportion to its square
 near 4.

 @module
 */

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  expectLinearTimeGrowth,
  type TwoSizeMeasurement,
} from '@monochromatic-dev/test-harness-core-expect/ts';

import {
  parseTomlEdit,
  tomlGet,
  tomlSet,
  tomlStringify,
  type TomlEditState,
} from '@monochromatic-dev/toml-edit-core';

//region Bound

/**
 Time ratio per doubling that separates the two growths. Ten runs of this file
 on 2026-12-24, on a 30-thread host whose load average was 44 to 75, measured
 parsing at 1.93 to 2.68, parsing with comments above every key at 1.58 to
 2.47, with one comment at the top at 1.82 to 2.68, setting and writing at
 1.91 to 2.20 and reading one value at 1.68 to 2.27. The same shapes measured
 3.29 and more when their code took the square of the input.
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
 Writes a document with as many root keys, entries of one inline table and
 elements of one array of tables.

 @param entries - Entries of each kind

 @returns TOML source
 */
function everyKindOfEntry(entries: number,): string {
  /**
   Entries of the inline table.
   */
  const inline = Array.from(
    { length: entries, },
    function inlineAt(_unused, index,) {
      return `k${String(index,)} = ${String(index,)}`;
    },
  )
    .join(', ',);
  /**
   Elements of the array of tables, each under its own header.
   */
  const elements = Array.from(
    { length: entries, },
    function elementAt(_unused, index,) {
      return `[[item]]\nname = "n${String(index,)}"\n`;
    },
  )
    .join('',);
  return `${flatFile(entries,)}t = { ${inline} }\n${elements}`;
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

/**
 Times parsing one shape of document at two sizes, fails when the time grows
 faster than the document, and prints what was measured.

 @param shape - What the document is, for the printed line

 @param grow - Source at a given size

 @param size - Size of the smaller document
 */
function expectParseGrowsWithDocument({
  shape,
  grow,
  size,
}: {
  readonly shape: string;
  readonly grow: (size: number,) => string;
  readonly size: number;
},): void {
  /**
   Timings of the two sizes.
   */
  const measurement = expectLinearTimeGrowth({
    grow,
    run: (source,) => parseTomlEdit({ source, },),
    size,
    maxRatio: MAX_GROWTH_PER_DOUBLING,
  },);
  printMeasurement({
    shape,
    measurement,
  },);
}

await describe({
  name: '',
  concurrency: 1,
  children: [
    it({
      name: 'parses a configuration file in time that grows with it',
      fn: async () => {
        // Keys and table headers without a comment: every key and header walks
        // the block building and the comment lookups with nothing to find.
        expectParseGrowsWithDocument({
          shape: 'parse',
          grow: (keys,) => configurationFile({ keys, },),
          size: 4_000,
        },);
      },
    },),

    it({
      name: 'parses a file with comments above every key in time that grows with it',
      fn: async () => {
        // Many comments and many keys: looking for a key's comments by walking
        // or copying the whole comment list takes keys times comments.
        expectParseGrowsWithDocument({
          shape: 'parse with comments',
          grow: (keys,) =>
            configurationFile({
              keys,
              commentLines: 16,
            },),
          size: 1_000,
        },);
      },
    },),

    it({
      name: 'parses a file with one comment at its top in time that grows with it',
      fn: async () => {
        // The one comment is the nearest one before every key, so each key asks
        // whether it is attached: reading all the text between them to answer
        // takes the square of the file.
        expectParseGrowsWithDocument({
          shape: 'parse with one comment',
          grow: (keys,) => `# what this file is for\n\n${flatFile(keys,)}`,
          size: 4_000,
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
      name: 'reads one value of a large document in time that grows with it',
      fn: async () => {
        /**
         Documents already parsed, by size, so only the read is prepared once
         per size rather than once per round.
         */
        const parsed = new Map<number, TomlEditState>();
        /**
         Timings of the two sizes. A read builds the whole document as a plain
         object first: the keys, the inline table and the array of tables are
         each written by their own path, any of which could copy what is built
         so far to add the next entry.
         */
        const measurement = expectLinearTimeGrowth({
          grow: (entries,) => {
            /**
             Document of this size, parsed on the first round that asks.
             */
            const edit = parsed.get(entries,) ?? parseTomlEdit({ source: everyKindOfEntry(entries,), },);
            parsed.set(
              entries,
              edit,
            );
            return edit;
          },
          run: (edit,) =>
            tomlGet({
              edit,
              path: ['key0',],
            },),
          size: 8_000,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'get one value',
          measurement,
        },);
      },
    },),
  ],
},);
