/**
 Time to parse, edit, and write a JSONC document grows with the document, not
 with its square.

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
  jsoncSet,
  jsoncStringify,
  parseJsoncEdit,
  type JsoncEditState,
  type StringJsonc,
} from '../dist/final/neutral/index.mjs';

//region Bound

/**
 Time ratio per doubling that separates the two growths. The bound is the
 repository's usual one; three GitHub runs on 2026-12-25 measured 1.93 to 2.18
 for parse, 1.62 to 2.15 for parse with comments, and 1.88 to 1.96 for set and
 write.
 */
const MAX_GROWTH_PER_DOUBLING = 3;

/**
 Padding characters every string value carries, so parsing a document of few
 keys still clears the clock floor and copies each value once per key.
 */
const VALUE_PADDING_LENGTH = 64;

/**
 Repeating padding prefix every value carries.
 */
const VALUE_PADDING = 'x'.repeat(VALUE_PADDING_LENGTH,);

/**
 Parses each timed round does on the source, so one parse's time at the base
 size clears the clock floor without making the source string huge.
 */
const PARSES_PER_TIMED_RUN = 4;

/**
 Set-and-write operations each timed round does on one parsed document, so
 one document's time clears the clock floor without making the document huge.
 */
const SET_AND_WRITE_REPEATS = 64;

//endregion Bound

/**
 Brands source text parsed as JSONC in this test.

 @param source - JSONC source text

 @returns Same text with the JSONC brand
 */
function asJsonc(source: string,): StringJsonc {
  return source as StringJsonc;
}

/**
 Writes a configuration document with one value per key.

 @param keys - Keys in the document

 @param commentLines - Comment lines above each key

 @returns JSONC source
 */
function configurationFile({
  keys,
  commentLines = 0,
}: {
  readonly keys: number;
  readonly commentLines?: number;
},): string {
  /**
   Entries of the object, each with its comment lines and value.
   */
  const entries = Array.from(
    { length: keys, },
    function entryAt(_unused, index,) {
      return `${'// what this key is for\n'.repeat(commentLines,)}  "key${String(index,)}": "${
        VALUE_PADDING
      }${String(index,)}"`;
    },
  ).join(',\n',);
  return `{\n${entries}\n}\n`;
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
   Sources already made, by size, so their string creation does not land on a
   timed call.
   */
  const made = new Map<number, StringJsonc>();
  /**
   Timings of the two sizes.
   */
  const measurement = expectLinearTimeGrowth({
    grow: (keys,) => {
      /**
       Source of this size, made on the first round that asks.
       */
      const source = made.get(keys,) ?? asJsonc(grow(keys,),);
      made.set(
        keys,
        source,
      );
      return source;
    },
    run: (source,) => (function parseMany(): JsoncEditState {
      /**
       Last parsed document of this round.
       */
      let parsed = parseJsoncEdit({ source, },);
      for (let parse = 1; parse < PARSES_PER_TIMED_RUN; parse += 1)
        parsed = parseJsoncEdit({ source, },);
      return parsed;
    })(),
    size,
    maxRatio: MAX_GROWTH_PER_DOUBLING,
  },);
  printMeasurement({
    shape,
    measurement,
  },);
}

await describe({
  name: 'jsonc-edit documents',
  concurrency: 1,
  children: [
    it({
      name: 'parses a configuration file in time that grows with it',
      fn: async () => {
        // Keys and values without comments: every key, colon, and value walks
        // the source once, while rebuilding the text already read for each key
        // would take the square of the file.
        expectParseGrowsWithDocument({
          shape: 'parse',
          grow: (keys) => configurationFile({ keys, },),
          size: 4_000,
        },);
      },
    },),

    it({
      name: 'parses a file with a comment above every key in time that grows with it',
      fn: async () => {
        // Many comments and many keys: looking for a key's comments by copying
        // or walking the whole comment list would take keys times comments.
        expectParseGrowsWithDocument({
          shape: 'parse with comments',
          grow: (keys) =>
            configurationFile({
              keys,
              commentLines: 1,
            },),
          size: 4_000,
        },);
      },
    },),

    it({
      name: 'writes a large document back in time that grows with it',
      fn: async () => {
        /**
         Documents already parsed, by size, so only the write is prepared once
         per size rather than once per round.
         */
        const parsed = new Map<number, JsoncEditState>();
        /**
         Timings of the two sizes.
         */
        const measurement = expectLinearTimeGrowth({
          grow: (keys,) => {
            /**
             Document of this size, parsed on the first round that asks.
             */
            const edit = parsed.get(keys,)
              ?? parseJsoncEdit({ source: asJsonc(configurationFile({ keys, },),), },);
            parsed.set(
              keys,
              edit,
            );
            return {
              edit,
              keys,
            };
          },
          run: ({
            edit,
            keys,
          },) => {
            // Replacing one key copies the entry array once and the writer
            // joins every entry, either of which could rebuild what it already
            // holds for each key.
            /**
             Last written document of this round.
             */
            let written = '';
            for (let write = 0; write < SET_AND_WRITE_REPEATS; write += 1) {
              /**
               Document with its first value replaced.
               */
              const next = jsoncSet({
                state: edit,
                path: ['key0',],
                value: keys,
              },);
              written = jsoncStringify({ state: next, },);
            }
            return written;
          },
          size: 2_000,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'set and write',
          measurement,
        },);
      },
    },),
  ],
},);
