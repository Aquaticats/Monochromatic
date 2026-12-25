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
  cloneSummaries,
  closeSemanticBridge,
  openSemanticFile,
  propagateEffects,
  scanDirectSummaries,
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
 Functions that each hand their parameter to the next, the last of which
 writes to it.

 @param functions - Functions in the chain

 @param calleeFirst - Whether each is declared above the one that calls it,
 which is the order this repository writes

 @returns Source text
 */
function callChain({
  functions,
  calleeFirst,
}: {
  readonly functions: number;
  readonly calleeFirst: boolean;
},): string {
  /**
   Declarations with the caller of each above it.
   */
  const callerFirst = Array.from(
    { length: functions, },
    function functionAt(_unused, index,) {
      return `export function f${String(index,)}(items: string[]): void { ${
        index === (functions - 1) ? "items.push('x');" : `f${String(index + 1,)}(items);`
      } }\n`;
    },
  );
  return (calleeFirst ? callerFirst.toReversed() : callerFirst).join('',);
}

/**
 Copies of a file's summaries one timing carries effects through, so it lasts
 long enough to be read.
 */
const COPIES_PER_TIMING = 25;

/**
 What each function of a file does by itself, before any call is followed.
 */
type DirectSummaries = ReturnType<typeof scanDirectSummaries>['fileSummaries'];

/**
 Scans one chain of calls, without following any of them.

 @param functions - Functions in the chain

 @param calleeFirst - Whether each is declared above the one that calls it

 @returns Summary of each function by itself
 */
function scanChain({
  functions,
  calleeFirst,
}: {
  readonly functions: number;
  readonly calleeFirst: boolean;
},): DirectSummaries {
  /**
   File holding the chain, opened with nothing remembered.
   */
  const { session, } = openFresh(writeSubject({
    name: `chain-${calleeFirst ? 'callee' : 'caller'}-first-${String(functions,)}`,
    sourceText: callChain({
      functions,
      calleeFirst,
    },),
  },),);
  return scanDirectSummaries({
    project: session.project,
    sourceFile: session.sourceFile,
    allOmittedKeys: new Set<string>(),
    buildIndex: function refuseExternal(): never {
      throw new Error('A chain of calls within one file asks for no external implementation.',);
    },
  },).fileSummaries;
}

/**
 Makes the source of summaries no effect has been carried through yet, which
 scans each size once.

 @param calleeFirst - Whether each function is declared above its caller

 @returns Maker of fresh copies of the summaries at a size
 */
function uncarriedChains(calleeFirst: boolean,): (functions: number,) => readonly DirectSummaries[] {
  /**
   Scans already made, by size.
   */
  const scanned = new Map<number, DirectSummaries>();
  return function copiesAtSize(functions: number,): readonly DirectSummaries[] {
    /**
     Summaries of this size, scanned on the first round that asks.
     */
    const direct = scanned.get(functions,) ?? scanChain({
      functions,
      calleeFirst,
    },);
    scanned.set(
      functions,
      direct,
    );
    return Array.from(
      { length: COPIES_PER_TIMING, },
      function copy() {
        return cloneSummaries(direct,);
      },
    );
  };
}

/**
 Functions in the smaller of the two chains effects are carried through.
 */
const FUNCTIONS_IN_CARRIED_CHAIN = 400;

/**
 Counts the functions a write is known to reach.

 @param summaries - Summaries of one file after carrying

 @returns Functions whose summary writes to a parameter
 */
function functionsWrittenThrough(summaries: DirectSummaries,): number {
  return [...summaries.values(),]
    .filter(function writes(summary,): boolean {
      return summary.mutated
        .size > 0;
    },)
    .length;
}

/**
 Carries effects along every call: the work that is timed.

 @param copies - Summaries of one file, one copy for each repetition
 */
function carry(copies: readonly DirectSummaries[],): void {
  copies.forEach(function carryThrough(summaries,) {
    propagateEffects(summaries,);
  },);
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
         Each function hands its parameter to the next and the last one writes
         to it, so what the last does has to reach every one before it. This
         times the whole analysis. Carrying the write along the calls, which is
         the smallest part of it at this size, is timed on its own after this.
         */
        const measurement = expectLinearTimeGrowth({
          grow: subjects({
            shape: 'calls',
            sourceText: (functions,) =>
              callChain({
                functions,
                calleeFirst: false,
              },),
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

    ...[true, false,].map(function chainTest(calleeFirst,) {
      /**
       Order the functions of the chain are declared in, in words.
       */
      const order = calleeFirst ? 'callee first' : 'caller first';
      return it({
        name: `carries a write back along a chain of calls declared ${order} in time that grows with the chain`,
        fn: async () => {
          /**
           Summaries of each size, before anything is carried.
           */
          const chains = uncarriedChains(calleeFirst,);
          /**
           One timing's copies, to show the write does reach every function.
           */
          const reached = chains(FUNCTIONS_IN_CARRIED_CHAIN,);
          carry(reached,);
          expect(reached.map(functionsWrittenThrough,),).toEqual(reached.map(() => FUNCTIONS_IN_CARRIED_CHAIN),);
          /**
           Carrying took one pass over every function for each step of the
           chain when the functions were visited callers first, which is the
           order the scan lists a file that declares callees first.
           */
          const measurement = expectLinearTimeGrowth({
            grow: chains,
            run: carry,
            size: FUNCTIONS_IN_CARRIED_CHAIN,
            maxRatio: MAX_GROWTH_PER_DOUBLING,
          },);
          printMeasurement({
            shape: `carrying, ${order}`,
            measurement,
          },);
        },
      },);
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
