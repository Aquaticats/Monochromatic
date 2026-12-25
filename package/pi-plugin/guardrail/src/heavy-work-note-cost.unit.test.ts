/**
 What the note before heavy work adds to an ordinary command: the reading of its words, and no reading of the computer.

 @module
 */

import { analyzeShellCommand, } from '@monochromatic-dev/agent-harness-shared-shell-command-analyzer/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  noteBeforeHeavyWork,
  NO_NOTE,
} from '../dist/final/node/index.mjs';
import { standInComputer, } from './fixture.stand-in-computer.ts';

//region Measure

/**
 A command of the usual kind: nothing heavy, several programs, and a search that names a folder.
 */
const ORDINARY = 'git status --short && rg --line-number "foo" package/a/src | head -20';

/**
 Calls timed together, enough that the processor time of them is far above the clock's step.
 */
const CALLS = 2_000;

/**
 Turns of the control and the measured calls, of which the middle one counts.
 */
const TURNS = 7;

/**
 Most processor time the note may take for an ordinary command, as a multiple of parsing that command once,
 which every guard of a shell call does anyway.

 One and a half times the highest measured middle ratio, rounded up to a half.
 Measured 2026-12-25: middle ratios 1.60 to 2.45 over seven runs of seven turns each
 on a rented machine of 8 processors (Node 26.15.1),
 and about 13 with twelve further readings of the command's words put in.
 */
const MOST_TIMES_A_PARSE = 4;

/**
 Processor time one piece of work takes.

 @param work - what to run

 @returns microseconds of processor time, in the process and in the system for it

 @example
 ```ts
 await processorTimeOf(async function run() {});
 ```
 */
async function processorTimeOf(work: () => Promise<void>,): Promise<number> {
  /**
   Time used before the work.
   */
  const before = process.cpuUsage();
  await work();
  /**
   Time the work used.
   */
  const used = process.cpuUsage(before,);
  return used.user + used.system;
}

//endregion Measure

await describe({
  name: 'what the note before heavy work adds to an ordinary command',
  concurrency: 1,
  children: [
    it({
      name: `takes at most ${String(MOST_TIMES_A_PARSE,)} times the processor time of parsing it, and reads nothing of the computer`,
      fn: async function testCost() {
        /**
         A loaded computer, whose reading would show.
         */
        const computer = standInComputer({ memory: 90, },);
        /**
         Calls of the note.
         */
        async function note(): Promise<void> {
          /**
           What each call got.
           */
          const notes = await Promise.all(Array.from(
            { length: CALLS, },
            async function one() {
              return await noteBeforeHeavyWork({
                command: ORDINARY,
                cwd: '/repo',
                sources: computer.sources,
              },);
            },
          ),);
          expect(notes.every(function isNone(answer,) {
            return answer === NO_NOTE;
          },),).toBe(true,);
        }
        /**
         The same number of parses, each awaited as a note is.
         */
        async function parse(): Promise<void> {
          /**
           What each parse found.
           */
          const parsed = await Promise.all(Array.from(
            { length: CALLS, },
            async function one() {
              return await Promise.resolve(analyzeShellCommand(ORDINARY,),);
            },
          ),);
          expect(parsed.every(function isParsed(analysis,) {
            return analysis.parsed;
          },),).toBe(true,);
        }
        await parse();
        await note();
        /**
         Ratio of each turn, the control and the note taking turns so that both meet the same load.
         */
        const ratios: number[] = [];
        for (let turn = 0; turn < TURNS; turn += 1) {
          /**
           Time of the parses of this turn.
           */
          // oxlint-disable-next-line eslint/no-await-in-loop -- the control and the note take turns, so no two are timed at once.
          const parses = await processorTimeOf(parse,);
          // oxlint-disable-next-line eslint/no-await-in-loop -- the note's turn follows the control's.
          ratios.push((await processorTimeOf(note,)) / parses,);
        }
        /**
         The middle ratio, which one disturbed turn cannot move.
         */
        const middle = ratios.toSorted(function ascending(
          left,
          right,
        ) {
          return left - right;
        },)[Math.floor(TURNS / 2,)] ?? Number.POSITIVE_INFINITY;
        console.log(`ratios of the note to one parse: ${ratios.map(function rounded(ratio,) {
          return ratio.toFixed(2,);
        },)
          .join(' ',)}`,);
        expect(middle,).toBeLessThanOrEqual(MOST_TIMES_A_PARSE,);
        expect(computer.reads,).toStrictEqual([],);
      },
    },),
  ],
},);
