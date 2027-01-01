/**
 Time to lint a file with the stylistic plugin grows with the file, not with its
 square.

 Each test builds one source shape at a base size and at its double, then times
 every rule of the shipped plugin through Oxlint's own parser and rule lookups
 with `RuleTester`. The base size and the doubled size sit far enough apart to
 separate linear work near 2 from quadratic work near 4, while the bound below
 leaves room for the measured run-to-run spread.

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
import { runPluginRulesThroughOxlint, } from '@monochromatic-dev/oxlint-plugin-test-support/ts';

import plugin from '../dist/final/node/index.mjs';

//region Bound

/**
 Time ratio per doubling that separates linear work from quadratic work.
 Linear work measures near 2 and quadratic work near 4. Five runs of this
 suite on 2026-12-25 on a rented 4-vCPU Google Cloud machine measured short
 statements at 2.00 to 2.04, the long member chain at 1.76 to 2.03, deep
 nesting at 1.92 to 2.02, and many comments at 1.79 to 1.97.
 */
const MAX_GROWTH_PER_DOUBLING = 3;

//endregion Bound

//region Fixtures

/**
 Absolute filename the generated subjects are linted under; it sits inside a
 built package so path-based plugin rules treat it as real source.
 */
const SUBJECT_FILENAME = join(
  import.meta.dirname,
  'generated-lint-rule-timing-subject.ts',
);

/**
 Rule options the plugin needs to run its configurable comment-prefix rule.
 */
const RULE_OPTIONS = { 'require-asterisk-prefix': ['always',], } as const;

/**
 One base size per source shape, large enough to clear the thread-CPU clock.
 */
const STATEMENTS_IN_BASE = 1_500;
const CHAIN_LINKS_IN_BASE = 400;
const NESTING_DEPTH_IN_BASE = 160;
const COMMENTS_IN_BASE = 300;

/**
 Builds many short statements, each declaration carrying two declarators and a
 two-element array literal so the per-line and statement-boundary rules all do
 work on every line.

 @param count - number of generated declarations

 @returns source text with count lines
 */
function shortStatementsSource(count: number,): string {
  return Array.from(
    { length: count, },
    function lineAt(_element: unknown, index: number,) {
      return `const first${String(index,)} = [${String(index,)}, ${String(index,)}], second${
        String(index,)
      } = ${String(index,)};\n`;
    },
  )
    .join('');
}

/**
 Builds one long member chain whose link count grows with the input.

 @param links - number of chained member accesses

 @returns source text with one long chain expression
 */
function longChainSource(links: number,): string {
  const chain = Array.from(
    { length: links, },
    function linkAt(_element: unknown, index: number,) {
      return `.next${String(index,)}`;
    },
  )
    .join('');
  return `declare const root: Record<string, unknown>;\nconst result = root${chain};\n`;
}

/**
 Builds deeply nested functions, each opening with a same-line body statement
 and an inner declaration, so body-boundary and indentation rules walk every
 depth.

 @param depth - number of nested function scopes

 @returns source text with depth nested functions
 */
function deepNestingSource(depth: number,): string {
  const openings = Array.from(
    { length: depth, },
    function openingAt(_element: unknown, index: number,) {
      return `function level${String(index,)}() { const value${String(index,)} = ${String(index,)};\n`;
    },
  )
    .join('');
  const closings = '}\n'.repeat(depth,);
  return `${openings}${closings}`;
}

/**
 Builds many TSDoc comment blocks, each body missing its asterisk prefix so the
 comment rule reports on every one while the other rules traverse the file.

 @param count - number of documented declarations

 @returns source text with count documented declarations
 */
function manyCommentsSource(count: number,): string {
  return Array.from(
    { length: count, },
    function documentedAt(_element: unknown, index: number,) {
      return `/**\nValue ${String(index,)}.\n*/\nconst documented${String(index,)} = ${String(index,)};\n`;
    },
  )
    .join('');
}

/**
 Prints one shape's measurement so a passing run records the ratio and spread
 beside the bound.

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
 Runs all shipped stylistic rules over one generated subject through Oxlint.

 @param code - generated subject source to lint

 @returns total diagnostics reported across the plugin
 */
function runAllRules(code: string,): number {
  return runPluginRulesThroughOxlint({
    code,
    filename: SUBJECT_FILENAME,
    plugin,
    optionsByRule: RULE_OPTIONS,
  },);
}

//endregion Fixtures

await describe({
  name: '',
  concurrency: 1,
  children: [
    it({
      name: 'linting many short statements stays linear in their count',
      fn: async () => {
        const measurement = expectLinearTimeGrowth({
          grow: shortStatementsSource,
          run: runAllRules,
          size: STATEMENTS_IN_BASE,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement('short statements', measurement,);
        const reports = runAllRules(shortStatementsSource(STATEMENTS_IN_BASE,),);
        expect(reports,).toBeGreaterThan(0,);
      },
    },),
    it({
      name: 'linting one long member chain stays linear in its link count',
      fn: async () => {
        const measurement = expectLinearTimeGrowth({
          grow: longChainSource,
          run: runAllRules,
          size: CHAIN_LINKS_IN_BASE,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement('long member chain', measurement,);
        const reports = runAllRules(longChainSource(CHAIN_LINKS_IN_BASE,),);
        expect(reports,).toBeGreaterThan(0,);
      },
    },),
    it({
      name: 'linting deeply nested functions stays linear in their depth',
      fn: async () => {
        const measurement = expectLinearTimeGrowth({
          grow: deepNestingSource,
          run: runAllRules,
          size: NESTING_DEPTH_IN_BASE,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement('deep nesting', measurement,);
        const reports = runAllRules(deepNestingSource(NESTING_DEPTH_IN_BASE,),);
        expect(reports,).toBeGreaterThan(0,);
      },
    },),
    it({
      name: 'linting many comment blocks stays linear in their count',
      fn: async () => {
        const measurement = expectLinearTimeGrowth({
          grow: manyCommentsSource,
          run: runAllRules,
          size: COMMENTS_IN_BASE,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement('many comments', measurement,);
        const reports = runAllRules(manyCommentsSource(COMMENTS_IN_BASE,),);
        expect(reports,).toBeGreaterThan(0,);
      },
    },),
  ],
},);
