/**
 Time to lint a test file with the test-import plugin grows with the file, not
 with its square.

 The rule parses each import's package ownership and resolves each specifier
 lexically, so the shape that exposes its cost is a test file with many static
 imports. Parsing sits outside the clock and every shipped rule runs over the
 captured tree.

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
 Absolute filename of the generated test subject, inside this built package so
 the rule finds a package that declares a build task and checks its imports.
 */
const SUBJECT_FILENAME = join(
  import.meta.dirname,
  'generated-lint-rule-timing-subject.unit.test.ts',
);

/**
 Number of imports in the base subject, large enough to clear the thread-CPU
 clock.
 */
const IMPORTS_IN_BASE = 1200;

/**
 Builds a test file with the requested number of relative source imports.

 @param count - number of import declarations

 @returns source text with count rejected relative imports
 */
function manyImportsSource(count: number,): string {
  return Array.from(
    { length: count, },
    function importAt(_element: unknown, index: number,) {
      return `import type { Thing${String(index,)} } from './source-${String(index,)}.ts';\n`;
    },
  )
    .join('');
}

/**
 Captures one generated test subject.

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
 Prints the measurement beside the bound.

 @param measurement - measured base, doubled, and ratio
 */
function printMeasurement(measurement: TwoSizeMeasurement,): void {
  console.log(
    `many imports: size ${String(measurement.base.size,)} best ${measurement.base.bestMs.toFixed(1,)} ms (worst ${
      measurement.base.worstMs.toFixed(1,)
    }), size ${String(measurement.doubled.size,)} best ${measurement.doubled.bestMs.toFixed(1,)} ms (worst ${
      measurement.doubled.worstMs.toFixed(1,)
    }), ratio ${measurement.ratio.toFixed(2,)}`,
  );
}

/**
 Runs all shipped test-import rules over one captured subject.

 @param source - captured source to lint

 @returns total diagnostics reported across the plugin
 */
function runAllRules(source: ReturnType<typeof captureSubject>,): number {
  return runPluginRules({
    source,
    plugin,
    pluginName: 'test-import',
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
      name: 'linting many imports stays linear in their count',
      fn: async () => {
        const cache = new Map<number, ReturnType<typeof captureSubject>>();
        const measurement = expectLinearTimeGrowth({
          grow: function growImports(count,) {
            return cachedSubject({ cache, size: count, sourceText: manyImportsSource, },);
          },
          run: runAllRules,
          size: IMPORTS_IN_BASE,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement(measurement,);
        expect(runAllRules(captureSubject(manyImportsSource(IMPORTS_IN_BASE,),),),).toBeGreaterThan(0,);
      },
    },),
  ],
},);
