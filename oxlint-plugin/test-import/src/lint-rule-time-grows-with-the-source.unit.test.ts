/**
 Time to lint a test file with the test-import plugin grows with the file, not
 with its square.

 The rule parses each import's package ownership and resolves each specifier
 lexically, so the shape that exposes its cost is a test file with many static
 imports. Every shipped rule runs through Oxlint's own parser and rule lookups
 with `RuleTester`.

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
 suite on 2026-12-25 on a rented 4-vCPU Google Cloud machine measured many
 imports at 1.81 to 1.98.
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
const IMPORTS_IN_BASE = 1_200;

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
 Runs all shipped test-import rules over one generated subject through Oxlint.

 @param code - generated subject source to lint

 @returns total diagnostics reported across the plugin
 */
function runAllRules(code: string,): number {
  return runPluginRulesThroughOxlint({
    code,
    filename: SUBJECT_FILENAME,
    plugin,
  },);
}

//endregion Fixtures

await describe({
  name: '',
  concurrency: 1,
  children: [
    it({
      name: 'linting many imports stays linear in their count',
      fn: async () => {
        const measurement = expectLinearTimeGrowth({
          grow: manyImportsSource,
          run: runAllRules,
          size: IMPORTS_IN_BASE,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement(measurement,);
        const reports = runAllRules(manyImportsSource(IMPORTS_IN_BASE,),);
        expect(reports,).toBeGreaterThan(0,);
      },
    },),
  ],
},);
