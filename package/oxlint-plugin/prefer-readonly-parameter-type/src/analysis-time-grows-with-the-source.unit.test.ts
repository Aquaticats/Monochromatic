/**
 Time to analyse a source file for what its functions do with their parameters
 grows with the file, not with its square.

 The linter runs this analysis on every file it reads, so each timing runs one
 shape of source at two sizes in turns on this thread's processor time and
 checks the ratio of the two, never an absolute time. Work in proportion to
 the source measures near 2 and work in proportion to its square near 4. The
 program that answers what each name means runs beside this one and its time
 is not counted: what is compared is the analysis itself.

 One shape is a known red: a long chain of aliases takes more than the square
 of its length. Its test asserts that the ratio is still above the bound, so it
 fails once the growth is mended, and whoever mends it turns it into an
 `expectLinearTimeGrowth`.

 @module
 */

import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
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
  mkdirSync,
  mkdtempSync,
  writeFileSync,
} from 'node:fs';
import { join, } from 'node:path';

import {
  buildEffectSummaryIndex,
  clearEffectSummaryCache,
  clearFinalEffectIndexCache,
  closeSemanticBridge,
  openSemanticFile,
} from '../dist/final/node/index.mjs';

//region Bound

/**
 Time ratio per doubling that separates the two growths. Six runs of this file
 on 2026-12-24, on a 30-thread host whose load average was 103 to 150,
 measured the call chain at 1.92 to 2.28, the few aliases at 1.64 to 2.10 and
 the known red at 8.27 to 9.61. The call chain measured 3.40 when each
 function read every other's name, and the few aliases 50 before the walk
 answered each root once.
 */
const MAX_GROWTH_PER_DOUBLING = 3;

//endregion Bound

//region Fixtures

/**
 Folder this run writes its source files and caches under.
 */
const SCRATCH = mkdtempSync(join(
  scratchRoot(),
  'readonly-analysis-growth-',
),);

/**
 Analyses started so far, so each gets a cache folder of its own and none reads
 what another stored.
 */
const analyses = { started: 0, };

/**
 A source file in a project of its own, written where the analysis can open it.

 @param name - Shape and size, the folder's name

 @param sourceText - Source of the file

 @returns Path and text of the file
 */
function writeSubject({
  name,
  sourceText,
}: {
  readonly name: string;
  readonly sourceText: string;
},): {
  readonly fileName: string;
  readonly sourceText: string;
} {
  /**
   Folder holding the file and its project's configuration.
   */
  const folder = join(
    SCRATCH,
    name,
  );
  mkdirSync(
    folder,
    { recursive: true, },
  );
  writeFileSync(
    join(
      folder,
      'tsconfig.json',
    ),
    JSON.stringify({
      compilerOptions: {
        strict: true,
        target: 'esnext',
        module: 'nodenext',
        noEmit: true,
        types: [],
      },
      include: ['*.ts',],
    },),
  );
  /**
   Path of the analysed file.
   */
  const fileName = join(
    folder,
    'subject.ts',
  );
  writeFileSync(
    fileName,
    sourceText,
  );
  return {
    fileName,
    sourceText,
  };
}

/**
 Opens one source file with nothing remembered from an earlier analysis.

 @param subject - File to open

 @returns What the analysis is asked about, and where it may store its cache
 */
function openFresh(subject: {
  readonly fileName: string;
  readonly sourceText: string;
},): {
  readonly session: ReturnType<typeof openSemanticFile>;
  readonly cacheRootOverride: string;
} {
  closeSemanticBridge();
  clearEffectSummaryCache();
  clearFinalEffectIndexCache();
  analyses.started += 1;
  return {
    session: openSemanticFile({
      fileName: subject.fileName,
      sourceText: subject.sourceText,
      hasBOM: false,
    },),
    cacheRootOverride: join(
      SCRATCH,
      `cache-${String(analyses.started,)}`,
    ),
  };
}

/**
 Analyses one opened file: the work that is timed.

 @param opened - File opened by `openFresh`

 @returns Index of what each function does
 */
function analyse({
  session,
  cacheRootOverride,
}: ReturnType<typeof openFresh>,): unknown {
  return buildEffectSummaryIndex({
    project: session.project,
    activeSourceFile: session.sourceFile,
    cacheRootOverride,
  },);
}

/**
 Makes the opener of one shape of source, which writes each size once.

 @param shape - Name of the shape

 @param sourceText - Source at a size

 @returns Opener of the file at a size, with nothing remembered
 */
function subjects({
  shape,
  sourceText,
}: {
  readonly shape: string;
  readonly sourceText: (size: number,) => string;
},): (size: number,) => ReturnType<typeof openFresh> {
  /**
   Files already written, by size.
   */
  const written = new Map<number, ReturnType<typeof writeSubject>>();
  return function subjectOfSize(size: number,): ReturnType<typeof openFresh> {
    /**
     File of this size, written on the first round that asks.
     */
    const subject = written.get(size,) ?? writeSubject({
      name: `${shape}-${String(size,)}`,
      sourceText: sourceText(size,),
    },);
    written.set(
      size,
      subject,
    );
    return openFresh(subject,);
  };
}

/**
 A function whose parameter is handed down a chain of constants, the last of
 which is written to.

 @param length - Constants after the first

 @returns Source text
 */
function aliasChain(length: number,): string {
  /**
   Each constant naming the one before it.
   */
  const links = Array.from(
    { length, },
    function linkAt(_unused, index,) {
      return `  const a${String(index + 1,)} = a${String(index,)};\n`;
    },
  )
    .join('',);
  return `export function write(items: string[]): void {\n  const a0 = items;\n${links}  a${
    String(length,)
  }.push('x');\n}\n`;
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
  name: buildEffectSummaryIndex.name,
  concurrency: 1,
  children: [
    it({
      name: 'analyses very many functions that call one another in time that grows with them',
      fn: async () => {
        /**
         Each function hands its parameter to the next, declared after it, and
         the last one writes to it, so what the last does has to reach every
         one before it. Declared the other way round, the fixed point takes one
         pass for each function, which shows only past some 1,600 of them and
         is too slow to time here.
         */
        const measurement = expectLinearTimeGrowth({
          grow: subjects({
            shape: 'calls',
            sourceText: (functions,) =>
              Array.from(
                { length: functions, },
                function functionAt(_unused, index,) {
                  return `export function f${String(index,)}(items: string[]): void { ${
                    index === (functions - 1) ? "items.push('x');" : `f${String(index + 1,)}(items);`
                  } }\n`;
                },
              )
                .join('',),
          },),
          run: analyse,
          size: 400,
          repeats: 3,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'call chain',
          measurement,
        },);
      },
    },),

    it({
      name: 'analyses a chain of aliases without doubling its time with each, known red: more than the square of it',
      fn: async () => {
        /**
         One opener for both sizes of chain, so each file is written once.
         */
        const chains = subjects({
          shape: 'aliases',
          sourceText: aliasChain,
        },);
        /**
         A few constants that each name the one before. Asking every source of
         a value for its own sources once per path to it doubled the time with
         each constant: twenty took twenty seconds. This comes first and alone
         decides if that returns, since the long chain below would then not
         end.
         */
        const few = expectLinearTimeGrowth({
          grow: chains,
          run: analyse,
          size: 8,
          repeats: 3,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'few aliases',
          measurement: few,
        },);
        /**
         A long chain still takes more than the square of its length: the
         sources of each constant are listed again, asking the compiler once
         for each link, for every constant of the chain.
         */
        const long = measureTwoSizeRatio({
          grow: chains,
          run: analyse,
          size: 24,
          repeats: 3,
        },);
        printMeasurement({
          shape: 'known red, long alias chain',
          measurement: long,
        },);
        expect(long.ratio,).toBeGreaterThan(MAX_GROWTH_PER_DOUBLING,);
      },
    },),
  ],
},);

closeSemanticBridge();
