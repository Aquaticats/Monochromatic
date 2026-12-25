/**
 Time for a coverage gate to project a run grows with the input it reads, not
 with its square.

 Both gates read `NODE_V8_COVERAGE` JSON, project its ranges onto a package's
 source files, and write a baseline, so each timing drives one fixture at two
 sizes in turns on this thread's processor time and checks the ratio of the
 two, never an absolute time. Work in proportion to the input measures near 2
 and work in proportion to its square near 4.

 @module
 */

import {
  mkdir,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { pathToFileURL, } from 'node:url';

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  expectLinearTimeGrowthAsync,
  type TwoSizeMeasurement,
} from '@monochromatic-dev/test-harness-core-expect/ts';

import {
  runFunctionCoverageGate,
  runLineCoverageGate,
} from '../dist/final/node/index.mjs';

//region Bound

/**
 Time ratio per doubling that separates the two growths. The bound is the
 repository's usual one; three GitHub runs on 2026-12-25 measured 1.82 to 1.95
 for the line gate and 1.98 to 2.19 for the function gate.
 */
const MAX_GROWTH_PER_DOUBLING = 3;

/**
 Subject package path the function gate's fixture stands in.
 */
const SUBJECT_PACKAGE_PATH = 'package/fixture/widget';

/**
 Summary title both fixtures print.
 */
const SUMMARY_TITLE = 'fixture coverage growth:';

//endregion Bound

/**
 One line-coverage fixture's paths.
 */
type LineFixture = {
  readonly subjectEntryUrl: string;
  readonly coverageDir: string;
  readonly baselinePath: string;
};

/**
 One function-coverage fixture's paths.
 */
type FunctionFixture = {
  readonly coverageDir: string;
  readonly baselinePath: string;
};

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
 Writes one line-coverage fixture whose source and coverage ranges both have
 the requested number of lines.

 @param root - Test scratch folder

 @param lines - Code lines in the target source

 @returns Paths the line gate is driven with
 */
async function writeLineFixture({
  root,
  lines,
}: {
  readonly root: string;
  readonly lines: number;
},): Promise<LineFixture> {
  /**
   Fixture package root inside the scratch folder.
   */
  const packageRoot = join(
    root,
    `line-package-${String(lines,)}`,
  );
  /**
   Folder holding this fixture's coverage JSON.
   */
  const coverageDir = join(
    root,
    `line-coverage-${String(lines,)}`,
  );
  /**
   Source lines, one statement each.
   */
  const sourceLines = Array.from(
    { length: lines, },
    function sourceLineAt(_unused, index,) {
      return `const value${String(index,)} = ${String(index,)};`;
    },
  );
  /**
   Target source text.
   */
  const source = `${sourceLines.join('\n',)}\n`;
  await mkdir(
    join(
      packageRoot,
      'src',
    ),
    { recursive: true, },
  );
  await mkdir(
    coverageDir,
    { recursive: true, },
  );
  /**
   Path of the target source file.
   */
  const targetPath = join(
    packageRoot,
    'src',
    'widget.ts',
  );
  await writeFile(
    targetPath,
    source,
  );
  /**
   Running offset of the line being encoded in a range.
   */
  const cursor = { next: 0, };
  /**
   Coverage function entries, each covering one source line.
   */
  const functions = sourceLines.map(function functionForLine(line, index,) {
    /**
     Offset of this line's first character.
     */
    const start = cursor.next;
    cursor.next += line.length + 1;
    return {
      functionName: `value${String(index,)}`,
      ranges: [{
        startOffset: start,
        endOffset: start + line.length,
        count: 1,
      },],
      isBlockCoverage: false,
    };
  },);
  await writeFile(
    join(
      coverageDir,
      'coverage-1.json',
    ),
    JSON.stringify({
      result: [{
        url: pathToFileURL(targetPath,)
          .href,
        functions,
      },],
    },),
  );
  return {
    subjectEntryUrl: pathToFileURL(join(
      packageRoot,
      'src',
      'index.ts',
    ),)
      .href,
    coverageDir,
    baselinePath: join(
      root,
      `line-baseline-${String(lines,)}.json`,
    ),
  };
}

/**
 Writes one function-coverage fixture whose single target script has the
 requested number of functions.

 @param root - Test scratch folder

 @param functions - Functions the coverage script reports

 @returns Paths the function gate is driven with
 */
async function writeFunctionFixture({
  root,
  functions,
}: {
  readonly root: string;
  readonly functions: number;
},): Promise<FunctionFixture> {
  /**
   Folder holding this fixture's coverage JSON.
   */
  const coverageDir = join(
    root,
    `function-coverage-${String(functions,)}`,
  );
  await mkdir(
    coverageDir,
    { recursive: true, },
  );
  await writeFile(
    join(
      coverageDir,
      'coverage-1.json',
    ),
    JSON.stringify({
      result: [{
        url: pathToFileURL(join(
          '/repo',
          SUBJECT_PACKAGE_PATH,
          'src',
          'widget.ts',
        ),)
          .href,
        functions: Array.from(
          { length: functions, },
          function functionAt(_unused, index,) {
            return {
              functionName: `f${String(index,)}`,
              ranges: [{ count: 1, },],
            };
          },
        ),
      },],
    },),
  );
  return {
    coverageDir,
    baselinePath: join(
      root,
      `function-baseline-${String(functions,)}.json`,
    ),
  };
}

await describe({
  name: 'coverage gates',
  concurrency: 1,
  children: [
    it({
      name: 'projects a long source file in time that grows with its lines',
      fn: async () => {
        /**
         Scratch folder this test writes its fixtures under.
         */
        await using scratch = await mkdtempDisposable(join(
          scratchRoot(),
          'coverage-line-growth-',
        ),);
        /**
         Fixtures already written, by size, so setup leaves the timed call.
         */
        const made = new Map<number, Promise<LineFixture>>();
        /**
         Timings of the two sizes.
         */
        const measurement = await expectLinearTimeGrowthAsync({
          grow: (lines,) => {
            /**
             Fixture of this size, written on the first round that asks.
             */
            const fixture = made.get(lines,)
              ?? writeLineFixture({
                root: scratch.path,
                lines,
              },);
            made.set(
              lines,
              fixture,
            );
            return fixture;
          },
          run: async ({
            subjectEntryUrl,
            coverageDir,
            baselinePath,
          },) =>
            runLineCoverageGate({
              subjectEntryUrl,
              summaryTitle: SUMMARY_TITLE,
              nonTargetFragments: ['.test.',],
              argv: [
                'write',
                coverageDir,
                baselinePath,
              ],
            },),
          size: 20_000,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'line coverage',
          measurement,
        },);
      },
    },),

    it({
      name: 'counts many covered functions in time that grows with their number',
      fn: async () => {
        /**
         Scratch folder this test writes its fixtures under.
         */
        await using scratch = await mkdtempDisposable(join(
          scratchRoot(),
          'coverage-function-growth-',
        ),);
        /**
         Fixtures already written, by size, so setup leaves the timed call.
         */
        const made = new Map<number, Promise<FunctionFixture>>();
        /**
         Timings of the two sizes.
         */
        const measurement = await expectLinearTimeGrowthAsync({
          grow: (functions,) => {
            /**
             Fixture of this size, written on the first round that asks.
             */
            const fixture = made.get(functions,)
              ?? writeFunctionFixture({
                root: scratch.path,
                functions,
              },);
            made.set(
              functions,
              fixture,
            );
            return fixture;
          },
          run: async ({
            coverageDir,
            baselinePath,
          },) =>
            runFunctionCoverageGate({
              subjectPackagePath: SUBJECT_PACKAGE_PATH,
              excludedSourcePaths: [],
              argv: [
                'write',
                coverageDir,
                baselinePath,
              ],
            },),
          size: 50_000,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'function coverage',
          measurement,
        },);
      },
    },),
  ],
},);
