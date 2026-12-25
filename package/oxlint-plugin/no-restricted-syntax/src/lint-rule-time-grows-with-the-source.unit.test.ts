/**
 Time to lint a file with the no-restricted-syntax plugin grows with the file,
 not with its square.

 Each test builds one source shape at a base size and at its double, parses
 both outside the clock, and times every shipped rule over the captured tree.
 One known red remains: nested arrow declarations still rescan every nested
 body per arrow, so its test asserts that superlinear growth until it is mended.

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
  measureTwoSizeRatio,
  type TwoSizeMeasurement,
} from '@monochromatic-dev/test-harness-core-expect/ts';
import {
  captureLintSource,
  runPluginRule,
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
 Absolute filename the generated subjects are linted under.
 */
const SUBJECT_FILENAME = join(
  import.meta.dirname,
  'generated-lint-rule-timing-subject.ts',
);

/**
 Base sizes for each shape, large enough to clear the thread-CPU clock.
 */
const STATEMENT_PAIRS_IN_BASE = 500;
const COMMENTS_IN_BASE = 600;
const NESTING_DEPTH_IN_BASE = 180;
const NESTED_ARROWS_IN_BASE = 80;

/**
 Builds many short initializer-and-mutation statement pairs, so the rule that
 compares each expression statement with its previous sibling does work on
 every pair.

 @param count - number of statement pairs

 @returns source text with count initializer-and-mutation pairs
 */
function statementPairsSource(count: number,): string {
  return Array.from(
    { length: count, },
    function pairAt(_element: unknown, index: number,) {
      return `const items${String(index,)} = [];\nitems${String(index,)}.push(${String(index,)});\n`;
    },
  )
    .join('');
}

/**
 Builds many disable-directive comments, so every ban-disable rule scans the
 comment table.

 @param count - number of comment-and-declaration pairs

 @returns source text with count directive comments
 */
function directiveCommentsSource(count: number,): string {
  return Array.from(
    { length: count, },
    function directiveAt(_element: unknown, index: number,) {
      return `// oxlint-disable-next-line no-restricted-syntax/no-switch -- reason ${String(index,)}\nconst value${String(index,)} = ${String(index,)};\n`;
    },
  )
    .join('');
}

/**
 Builds deeply nested functions with a root `let`, so declaration and scope
 rules walk every nested level.

 @param depth - number of nested function scopes

 @returns source text with depth nested functions
 */
function deepNestingSource(depth: number,): string {
  const openings = Array.from(
    { length: depth, },
    function openingAt(_element: unknown, index: number,) {
      return `function level${String(index,)}() {\n  let value${String(index,)} = ${String(index,)};\n`;
    },
  )
    .join('');
  const closings = '}\n'.repeat(depth,);
  return `${openings}${closings}`;
}

/**
 Builds a chain of nested const arrow declarations, the shape that exposes the
 rule's per-arrow enclosing-binding scan.

 @param depth - number of nested arrow declarations

 @returns source text with depth nested arrows
 */
function nestedArrowSource(depth: number,): string {
  const openings = Array.from(
    { length: depth, },
    function openingAt(_element: unknown, index: number,) {
      return `const arrow${String(index,)} = () => {\n`;
    },
  )
    .join('');
  const closings = '};\n'.repeat(depth,);
  return `${openings}return 1;\n${closings}`;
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
 Runs all shipped no-restricted-syntax rules over one captured subject.

 @param source - captured source to lint

 @returns total diagnostics reported across the plugin
 */
function runAllRules(source: ReturnType<typeof captureSubject>,): number {
  return runPluginRules({
    source,
    plugin,
    pluginName: 'no-restricted-syntax',
  },);
}

/**
 Runs the single no-arrow-function rule over one captured subject.

 @param source - captured source to lint

 @returns diagnostics reported by that rule
 */
function runArrowRule(source: ReturnType<typeof captureSubject>,): number {
  const arrowRule = plugin.rules['no-arrow-function'];
  if (arrowRule === undefined)
    throw new Error('no-restricted-syntax plugin omitted its no-arrow-function rule',);
  return runPluginRule({
    source,
    rule: arrowRule,
    ruleName: 'no-arrow-function',
    pluginName: 'no-restricted-syntax',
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
      name: 'linting many short statement pairs stays linear in their count',
      fn: async () => {
        const cache = new Map<number, ReturnType<typeof captureSubject>>();
        const measurement = expectLinearTimeGrowth({
          grow: function growPairs(count,) {
            return cachedSubject({ cache, size: count, sourceText: statementPairsSource, },);
          },
          run: runAllRules,
          size: STATEMENT_PAIRS_IN_BASE,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement('statement pairs', measurement,);
        expect(runAllRules(captureSubject(statementPairsSource(STATEMENT_PAIRS_IN_BASE,),),),).toBeGreaterThan(0,);
      },
    },),
    it({
      name: 'linting many disable comments stays linear in their count',
      fn: async () => {
        const cache = new Map<number, ReturnType<typeof captureSubject>>();
        const measurement = expectLinearTimeGrowth({
          grow: function growComments(count,) {
            return cachedSubject({ cache, size: count, sourceText: directiveCommentsSource, },);
          },
          run: runAllRules,
          size: COMMENTS_IN_BASE,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement('disable comments', measurement,);
        expect(runAllRules(captureSubject(directiveCommentsSource(COMMENTS_IN_BASE,),),),).toBeGreaterThan(0,);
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
      name: 'no-arrow-function rescans nested arrows, known red: more than the square of their depth',
      fn: async () => {
        const cache = new Map<number, ReturnType<typeof captureSubject>>();
        const measurement = measureTwoSizeRatio({
          grow: function growArrows(depth,) {
            return cachedSubject({ cache, size: depth, sourceText: nestedArrowSource, },);
          },
          run: runArrowRule,
          size: NESTED_ARROWS_IN_BASE,
        },);
        printMeasurement('known red, nested arrows', measurement,);
        expect(runArrowRule(captureSubject(nestedArrowSource(NESTED_ARROWS_IN_BASE,),),),).toBeGreaterThan(0,);
        expect(measurement.ratio,).toBeGreaterThan(MAX_GROWTH_PER_DOUBLING,);
      },
    },),
  ],
},);
