/**
 Time to read and to write a config file grows with the entries in it, not
 with its square.

 A config store answers each read from the file on disk and each write by
 reading, changing and writing the whole file, so each timing runs one shape
 at two sizes in turns on this thread's processor time and checks the ratio of
 the two, never an absolute time. Work in proportion to the input measures
 near 2 and work in proportion to its square near 4.

 @module
 */

import {
  mkdirSync,
  writeFileSync,
} from 'node:fs';
import {
  join,
} from 'node:path';

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  usingTempDirectorySync,
} from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  expectLinearTimeGrowth,
  type TwoSizeMeasurement,
} from '@monochromatic-dev/test-harness-core-expect/ts';

import {
  type Conf,
  createConf,
} from '../dist/final/neutral/index.mjs';

//region Bound

/**
 Time ratio per doubling that separates the two growths. Runs on 2026-12-25
 on Beam and Google Cloud measured reading one key at 2.06 to 2.46 and
 setting many values at 2.12 to 2.40. Before the single-copy write, setting
 many values measured 4.16.
 */
const MAX_GROWTH_PER_DOUBLING = 3;

//endregion Bound

//region Fixtures

/**
 Disposable folder holding the config files of every size.
 */
using fixture = usingTempDirectorySync({ prefix: 'conf-growth-', },);

/**
 Config entries numbered by key, as a configuration file holds.

 @param count - Entries to write

 @param prefix - Key prefix, so separate files hold separate entries

 @returns Entries keyed by numbered names
 */
function numberedEntries({
  count,
  prefix,
}: {
  readonly count: number;
  readonly prefix: string;
},): Record<string, number> {
  return Object.fromEntries(Array.from(
    { length: count, },
    function entryAt(_unused, index,): [string, number] {
      return [`${prefix}${String(index,)}`, index,];
    },
  ),);
}

/**
 Writes one config file of the requested size and opens a store over it.

 @param name - Distinguishes this fixture's folder from the others

 @param count - Entries written to the file

 @returns Store bound to the written config file
 */
function storeWithEntries({
  name,
  count,
}: {
  readonly name: string;
  readonly count: number;
},): Conf {
  /**
   Folder holding this size's config file.
   */
  const directory = join(
    fixture.path,
    `${name}-${String(count,)}`,
  );
  mkdirSync(
    directory,
    { recursive: true, },
  );
  writeFileSync(
    join(
      directory,
      'config.json',
    ),
    JSON.stringify(
      numberedEntries({
        count,
        prefix: 'key',
      },),
      undefined,
      '\t',
    ),
  );
  return createConf({ cwd: directory, },);
}

/**
 Inputs already made, by size, so building a fixture lands on no timed call.

 @param make - Builds the input for a size

 @returns Producer returning one cached input per size
 */
function cachedBySize<Input>(make: (size: number,) => Input,): (size: number,) => Input {
  /**
   Inputs made so far, by size.
   */
  const made = new Map<number, Input>();
  return function inputOfSize(size: number,): Input {
    /**
     Input of this size, made on the first round that asks.
     */
    const existing = made.get(size,);
    if (existing !== undefined)
      return existing;
    /**
     Newly made input for this size.
     */
    const created = make(size,);
    made.set(
      size,
      created,
    );
    return created;
  };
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

//endregion Fixtures

await describe({
  name: '',
  concurrency: 1,
  children: [
    it({
      name: 'reads one key of a large config in time that grows with its entries',
      fn: async () => {
        /**
         Stores already made, by size.
         */
        const stores = cachedBySize(function storeAtSize(count: number,): Conf {
          return storeWithEntries({
            name: 'get',
            count,
          },);
        },);
        /**
         Timings of the two sizes. A read parses the whole file and walks every
         entry to strip bookkeeping before answering for one key.
         */
        const measurement = expectLinearTimeGrowth({
          grow: stores,
          run: (store,) => store.get('key0',),
          size: 30_000,
          repeats: 15,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'get one key',
          measurement,
        },);
      },
    },),

    it({
      name: 'sets very many values in time that grows with their number',
      fn: async () => {
        /**
         Stores and their replacement values, by size.
         */
        const inputs = cachedBySize(function inputAtSize(count: number,) {
          return {
            store: storeWithEntries({
              name: 'set',
              count,
            },),
            values: numberedEntries({
              count,
              prefix: 'value',
            },),
          };
        },);
        /**
         Timings of the two sizes. A multi-item write copies the store once per
         entry, so copying the growing copy each time would take the square of
         the entries.
         */
        const measurement = expectLinearTimeGrowth({
          grow: inputs,
          run: ({
            store,
            values,
          },) => store.set({ values, },),
          size: 4_000,
          repeats: 15,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'set many values',
          measurement,
        },);
      },
    },),
  ],
},);
