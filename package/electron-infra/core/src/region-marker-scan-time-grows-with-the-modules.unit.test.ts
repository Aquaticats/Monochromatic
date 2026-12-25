/**
 Time to name the unmarked substantial modules of a package grows with the modules it is handed and with their lines,
 not with their square.

 A caller hands in the listing of its product modules and the text of each, whose count and length it does not
 choose: the package's source folder has as many modules as it has. Each timing runs one shape at two sizes in turns
 on this thread's processor time and checks the ratio of the two, never an absolute time. Work in proportion to the
 listing measures near 2 and work in proportion to its square near 4.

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
  type ModuleText,
  SUBSTANTIAL_MODULE_LINE_COUNT,
  unmarkedSubstantialModules,
} from '../dist/final/node/index.mjs';

//region Bound

/**
 Time ratio per doubling that separates the two growths for the module listing. The bound is one and a half times the
 highest ratio measured on unchanged code, rounded up to a half: five Google Cloud runs on 2026-12-25 on an
 n4-standard-2 (2 vCPUs, 8 GiB) measured 1.87 to 2.09.
 */
const LISTING_MAX_GROWTH_PER_DOUBLING = 3.5;

/**
 Time ratio per doubling that separates the two growths for one module's text. The bound is one and a half times the
 highest ratio measured on unchanged code, rounded up to a half: the same five Google Cloud runs measured 1.65 to 2.74.
 */
const LONG_MODULE_MAX_GROWTH_PER_DOUBLING = 4.5;

/**
 Modules the smaller timed listing holds.
 */
const MODULE_COUNT = 3_000;

/**
 Lines each module of the timed listing holds, one over the substantial threshold so every module is counted.
 */
const LINES_PER_MODULE = SUBSTANTIAL_MODULE_LINE_COUNT + 1;

/**
 Lines the smaller timed long module holds.
 */
const LONG_MODULE_LINE_COUNT = 400_000;

//endregion Bound

/**
 One line of a fixture module, with its number so no two lines are equal.

 @param lineNumber - Position of the line in its module

 @returns Source line
 */
function sourceLineOf(lineNumber: number,): string {
  return `export const value${String(lineNumber,)} = ${String(lineNumber,)};`;
}

/**
 Text of a fixture module of a fixed line count, with no region marker.

 @param lineCount - Lines the module holds

 @returns Module text
 */
function unmarkedTextOf({ lineCount, }: { readonly lineCount: number; },): string {
  /**
   Lines of the module.
   */
  const lines: string[] = [];
  for (let lineNumber = 0; lineNumber < lineCount; lineNumber += 1) {
    lines.push(sourceLineOf(lineNumber,),);
  }
  return `${lines.join('\n',)}\n`;
}

/**
 File name the guard reports a fixture module of a listing by.

 @param position - Position of the module in the listing

 @returns Module path
 */
function modulePathOf(position: number,): string {
  return `module-${String(position,)}.ts`;
}

/**
 Prints what one shape measured, so a passing run shows how far the ratio stands from the bound.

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
  name: unmarkedSubstantialModules.name,
  concurrency: 1,
  children: [
    it({
      name: 'names the unmarked modules of a long listing in time that grows with its modules',
      fn: async () => {
        /**
         Listings already made, by module count.
         */
        const made = new Map<number, readonly ModuleText[]>();
        /**
         Timings of the two sizes.
         */
        const measurement = expectLinearTimeGrowth({
          grow: (moduleCount,) => {
            /**
             Listing of this size, made on the first round that asks.
             */
            const existing = made.get(moduleCount,);
            if (existing !== undefined)
              return existing;
            /**
             Module text every module of the listing carries.
             */
            const text = unmarkedTextOf({ lineCount: LINES_PER_MODULE, },);
            /**
             Newly made listing for this size.
             */
            const created = Array.from(
              { length: moduleCount, },
              function moduleAt(_unused, position,): ModuleText {
                return {
                  path: modulePathOf(position,),
                  text,
                };
              },
            );
            made.set(
              moduleCount,
              created,
            );
            return created;
          },
          run: (modules,) => {
            /**
             File names of the unmarked substantial modules.
             */
            const found = unmarkedSubstantialModules({
              lineCountThreshold: SUBSTANTIAL_MODULE_LINE_COUNT,
              modules,
            },);
            expect(found.length,).toBe(modules.length,);
            expect(found.at(-1,),).toBe(modulePathOf(modules.length - 1,),);
          },
          size: MODULE_COUNT,
          maxRatio: LISTING_MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'modules in the listing',
          measurement,
        },);
      },
    },),
    it({
      name: 'counts the lines of one long module in time that grows with its text',
      fn: async () => {
        /**
         Modules already made, by line count.
         */
        const made = new Map<number, readonly ModuleText[]>();
        /**
         Timings of the two sizes.
         */
        const measurement = expectLinearTimeGrowth({
          grow: (lineCount,) => {
            /**
             Module of this size, made on the first round that asks.
             */
            const existing = made.get(lineCount,);
            if (existing !== undefined)
              return existing;
            /**
             Newly made module for this size.
             */
            const created: readonly ModuleText[] = [{
              path: 'long.ts',
              text: unmarkedTextOf({ lineCount, },),
            },];
            made.set(
              lineCount,
              created,
            );
            return created;
          },
          run: (modules) => {
            /**
             File names of the unmarked substantial modules.
             */
            const found = unmarkedSubstantialModules({
              lineCountThreshold: SUBSTANTIAL_MODULE_LINE_COUNT,
              modules,
            },);
            expect(found,).toEqual(['long.ts',],);
          },
          size: LONG_MODULE_LINE_COUNT,
          maxRatio: LONG_MODULE_MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'lines of one module',
          measurement,
        },);
      },
    },),
  ],
},);
