/**
 Time to lint a file with the stylistic plugin grows with the file, not with its
 square.

 Each test builds one source shape at a base size and at its double, parses
 both through Oxlint's parser outside the clock, and times every rule of the
 shipped plugin over the captured tree. The base size and the doubled size sit
 far enough apart to separate linear work near 2 from quadratic work near 4,
 while the bound below leaves room for the measured run-to-run spread.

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
const STATEMENTS_IN_BASE = 300;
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
 Captures one generated source at the shape's base or doubled size.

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
 Runs all shipped stylistic rules over one captured subject.

 @param source - captured source to lint

 @returns total diagnostics reported across the plugin
 */
function runAllRules(source: ReturnType<typeof captureSubject>,): number {
  return runPluginRules({
    source,
    plugin,
    pluginName: 'stylistic',
    optionsByRule: RULE_OPTIONS,
  },);
}

/**
 Captures one subject per size once, so repeated timed rounds reuse the
 materialized parse instead of allocating fresh trees that invite GC pauses
 inside measured rounds.

 @param params - size cache, subject size, and source builder

 @returns cached captured source for that size
 */
function cachedSubject({
  cache,
  size,
  sourceText,
}: {
  readonly cache: Map<number, ReturnType<typeof captureSubject>>;
  readonly size: number;
  readonly sourceText: (size: number,) => string;
},): ReturnType<typeof captureSubject> {
  const cached = cache.get(size,);
  if (cached !== undefined)
    return cached;
  const source = captureSubject(sourceText(size,),);
  cache.set(size, source,);
  return source;
}

//endregion Fixtures

await describe({
  name: '',
  concurrency: 1,
  children: [
    it({
      name: 'linting many short statements stays linear in their count',
      fn: async () => {
        const cache = new Map<number, ReturnType<typeof captureSubject>>();
        const measurement = expectLinearTimeGrowth({
          grow: function growStatements(count,) {
            return cachedSubject({ cache, size: count, sourceText: shortStatementsSource, },);
          },
          run: runAllRules,
          size: STATEMENTS_IN_BASE,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement('short statements', measurement,);
        expect(runAllRules(captureSubject(shortStatementsSource(STATEMENTS_IN_BASE,),),),).toBeGreaterThan(0,);
      },
    },),
    it({
      name: 'linting one long member chain stays linear in its link count',
      fn: async () => {
        const cache = new Map<number, ReturnType<typeof captureSubject>>();
        const measurement = expectLinearTimeGrowth({
          grow: function growChain(links,) {
            return cachedSubject({ cache, size: links, sourceText: longChainSource, },);
          },
          run: runAllRules,
          size: CHAIN_LINKS_IN_BASE,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement('long member chain', measurement,);
        expect(runAllRules(captureSubject(longChainSource(CHAIN_LINKS_IN_BASE,),),),).toBeGreaterThan(0,);
      },
    },),
    it({
      name: 'linting deeply nested functions stays linear in their depth',
      fn: async () => {
        const cache = new Map<number, ReturnType<typeof captureSubject>>();
        const measurement = expectLinearTimeGrowth({
          grow: function growNesting(depth,) {
            return cachedSubject({ cache, size: depth, sourceText: deepNestingSource, },);
          },
          run: runAllRules,
          size: NESTING_DEPTH_IN_BASE,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement('deep nesting', measurement,);
        expect(runAllRules(captureSubject(deepNestingSource(NESTING_DEPTH_IN_BASE,),),),).toBeGreaterThan(0,);
      },
    },),
    it({
      name: 'linting many comment blocks stays linear in their count',
      fn: async () => {
        const cache = new Map<number, ReturnType<typeof captureSubject>>();
        const measurement = expectLinearTimeGrowth({
          grow: function growComments(count,) {
            return cachedSubject({ cache, size: count, sourceText: manyCommentsSource, },);
          },
          run: runAllRules,
          size: COMMENTS_IN_BASE,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement('many comments', measurement,);
        expect(runAllRules(captureSubject(manyCommentsSource(COMMENTS_IN_BASE,),),),).toBeGreaterThan(0,);
      },
    },),
  ],
},);
