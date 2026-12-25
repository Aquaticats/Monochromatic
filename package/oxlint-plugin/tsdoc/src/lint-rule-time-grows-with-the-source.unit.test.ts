/**
 Time to lint a file with the TSDoc plugin grows with the file, not with its
 square.

 Each test builds one source shape at a base size and at its double, parses
 both outside the clock, and times every rule of the shipped plugin over the
 captured tree. Comment bodies carry a fresh batch marker so the plugin's
 process-local comment cache cannot hide parsing work repeated rounds would
 otherwise skip.

 @module
 */

import { join, } from 'node:path';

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
  captureLintSource,
  runPluginRules,
} from '@monochromatic-dev/oxlint-plugin-test-support/ts';

import plugin from '../dist/final/node/index.mjs';

//region Bound

/**
 Time ratio per doubling that separates linear work from quadratic work.
 Linear work measures near 2 and quadratic work near 4; the measured spread of
 this suite is recorded beside this bound once the rented run reports it.
 */
const MAX_GROWTH_PER_DOUBLING = 3;

//endregion Bound

//region Fixtures

/**
 Absolute filename the generated subjects are linted under; it does not carry
 an ignored test extension, so every TSDoc rule visits the file.
 */
const SUBJECT_FILENAME = join(
  import.meta.dirname,
  'generated-lint-rule-timing-subject.ts',
);

/**
 Base sizes for the comment shapes, large enough to clear the thread-CPU clock.
 */
const EXPORTED_FUNCTIONS_IN_BASE = 200;
const TAGS_IN_BASE = 150;

/**
 Monotonic batch marker embedded in comment bodies so every captured file has
 comment texts the process-local parse cache has never seen.
 */
const batch = { next: 0, };

/**
 Returns a fresh batch number for one generated comment set.

 @returns batch marker for the next captured source
 */
function nextBatch(): number {
  batch.next += 1;
  return batch.next;
}

/**
 Builds many exported functions, each carrying a TSDoc block with parameter and
 return tags so every rule finds a comment to inspect.

 @param count - number of exported functions

 @returns source text with count documented exports
 */
function documentedExportsSource(count: number,): string {
  const batchNumber = nextBatch();
  return Array.from(
    { length: count, },
    function documentedAt(_element: unknown, index: number,) {
      return `/**\n * Value ${String(index,)} in batch ${String(batchNumber,)}.\n * @param input - The input value.\n * @returns The value unchanged.\n */\nexport function value${String(index,)}(input: number,): number {\n  return input;\n}\n`;
    },
  )
    .join('');
}

/**
 Builds one exported function whose single TSDoc block carries many parameter
 tags, so comment parsing and tag validation see a long block.

 @param count - number of parameter tag lines

 @returns source text with one long TSDoc block
 */
function longTsdocBlockSource(count: number,): string {
  const batchNumber = nextBatch();
  const tags = Array.from(
    { length: count, },
    function tagAt(_element: unknown, index: number,) {
      return ` * @param item${String(index,)} - Item ${String(index,)} in batch ${String(batchNumber,)}.`;
    },
  )
    .join('\n');
  return `/**\n * Validated in batch ${String(batchNumber,)}.\n${tags}\n * @returns The input value.\n */\nexport function documented(input: number,): number {\n  return input;\n}\n`;
}

/**
 Captures one generated subject.

 @param sourceText - generated subject source

 @returns captured source with materialized parser tables
 */
function captureSubject(sourceText: string,) {
  return captureLintSource({
    sourceText,
    filename: SUBJECT_FILENAME,
  },);
}

/**
 Prints one shape's measurement beside the bound.

 @param shape - human-readable shape name

 @param measurement - measured base, doubled, and ratio
 */
function printMeasurement(
  shape: string,
  measurement: TwoSizeMeasurement,
): void {
  console.log(
    `${shape}: size ${String(measurement.base.size,)} best ${measurement.base.bestMs.toFixed(1,)} ms (worst ${
      measurement.base.worstMs.toFixed(1,)
    }), size ${String(measurement.doubled.size,)} best ${measurement.doubled.bestMs.toFixed(1,)} ms (worst ${
      measurement.doubled.worstMs.toFixed(1,)
    }), ratio ${measurement.ratio.toFixed(2,)}`,
  );
}

/**
 Runs all shipped TSDoc rules over one captured subject.

 @param source - captured source to lint

 @returns total diagnostics reported across the plugin
 */
function runAllRules(source: ReturnType<typeof captureSubject>,): number {
  return runPluginRules({
    source,
    plugin,
    pluginName: 'tsdoc',
  },);
}

//endregion Fixtures

await describe({
  name: '',
  concurrency: 1,
  children: [
    it({
      name: 'linting many documented exports stays linear in their count',
      fn: async () => {
        const measurement = expectLinearTimeGrowth({
          grow: function growExports(count,) {
            return captureSubject(documentedExportsSource(count,),);
          },
          run: runAllRules,
          size: EXPORTED_FUNCTIONS_IN_BASE,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement('documented exports', measurement,);
        expect(runAllRules(captureSubject(documentedExportsSource(EXPORTED_FUNCTIONS_IN_BASE,),),),).toBeGreaterThan(0,);
      },
    },),
    it({
      name: 'linting one long TSDoc block stays linear in its tag count',
      fn: async () => {
        const measurement = expectLinearTimeGrowth({
          grow: function growTags(count,) {
            return captureSubject(longTsdocBlockSource(count,),);
          },
          run: runAllRules,
          size: TAGS_IN_BASE,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement('long TSDoc block', measurement,);
        expect(runAllRules(captureSubject(longTsdocBlockSource(TAGS_IN_BASE,),),),).toBeGreaterThan(0,);
      },
    },),
  ],
},);
