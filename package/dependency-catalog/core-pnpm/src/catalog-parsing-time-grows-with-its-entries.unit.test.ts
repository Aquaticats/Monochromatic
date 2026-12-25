/**
 Time to parse and flatten a pnpm workspace catalog grows with its entries,
 not with their square.

 A caller supplies the workspace YAML whose catalog entries it does not
 choose. Each timing parses one catalog at two sizes in turns on this thread's
 processor time and checks the ratio of the two, never an absolute time. Work
 in proportion to the entries measures near 2 and work in proportion to their
 square near 4.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  expectLinearTimeGrowth,
  type TwoSizeMeasurement,
} from '@monochromatic-dev/test-harness-core-expect/ts';

import {
  flattenCatalogEntries,
  parseCatalogFromYaml,
} from '../dist/final/node/index.mjs';

//region Bound

/**
 Time ratio per doubling that separates the two growths. The bound is the
 repository's usual one; a Google Cloud run on 2026-12-25 measured 2.47 for
 the catalog parse and flatten.
 */
const MAX_GROWTH_PER_DOUBLING = 3;

/**
 Default catalog entries the smaller timed parse reads.
 */
const CATALOG_ENTRY_COUNT = 2_000;

//endregion Bound

/**
 Package key of the catalog entry at a position.

 @param index - Position of the entry

 @returns Package name
 */
function packageNameOf(index: number,): string {
  return `package-${String(index,)}`;
}

/**
 Range value of the catalog entry at a position.

 @param index - Position of the entry

 @returns Range text
 */
function rangeOf(index: number,): string {
  return `^${String(index,)}.0.0`;
}

/**
 Builds workspace YAML carrying one default catalog entry per key.

 @param entryCount - Entries to write

 @returns Workspace text
 */
function catalogYaml({ entryCount, }: { readonly entryCount: number; },): string {
  /**
   Lines of the workspace file.
   */
  const lines = ['catalog:',];
  for (let index = 0; index < entryCount; index += 1) {
    lines.push(
      `  '${packageNameOf(index,)}': '${rangeOf(index,)}'`,
    );
  }
  return `${lines.join('\n',)}\n`;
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

await describe({
  name: parseCatalogFromYaml.name,
  concurrency: 1,
  children: [
    it({
      name: 'parses and flattens a large default catalog in time that grows with its entries',
      fn: async () => {
        /**
         Workspace files already made, by size.
         */
        const made = new Map<number, {
          readonly content: string;
          readonly entryCount: number;
        }>();
        /**
         Timings of the two sizes.
         */
        const measurement = expectLinearTimeGrowth({
          grow: (entryCount,) => {
            /**
             Workspace of this size, made on the first round that asks.
             */
            const existing = made.get(entryCount,);
            if (existing !== undefined)
              return existing;
            /**
             Newly made workspace for this size.
             */
            const created = {
              content: catalogYaml({ entryCount, },),
              entryCount,
            };
            made.set(
              entryCount,
              created,
            );
            return created;
          },
          run: ({
            content,
            entryCount,
          },) => {
            /**
             Parsed catalog document.
             */
            const document = parseCatalogFromYaml(content,);
            /**
             Flat catalog entries in map order.
             */
            const entries = flattenCatalogEntries({ document, },);
            expect(entries.length,).toBe(entryCount,);
            /**
             Position of the last entry in the document.
             */
            const last = entryCount - 1;
            expect(entries.at(-1,),).toEqual({
              catalogKey: packageNameOf(last,),
              catalogValue: rangeOf(last,),
            },);
          },
          size: CATALOG_ENTRY_COUNT,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'catalog entries',
          measurement,
        },);
      },
    },),
  ],
},);
