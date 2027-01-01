/**
 The lines one pass of the resume loop writes and the rounds it finds silent: the pure functions behind the command, held against
 the gate's own parser and against the words the session's script wrote.

 The shape of the line about the cut rounds is not this module's to choose: `waitingRoundsOf` in
 `whether-a-held-batch-may-start-this-pass.ts` reads it out of a log, and a line of another shape reads as no round waiting, which
 lets a held batch start. So the tests here read every line this module builds through that parser and never through a pattern of
 the module's own.

 @module
 */

import {
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  SILENT_ROUND_SECONDS,
  batchFileOf,
  cutLineOf,
  keepingNoneLineOf,
  resumeAnswerOf,
  resumeCommandSaidNothingLineOf,
  roundIsNamedIn,
  roundsInAList,
  runningRoundNamesOf,
  silentRoundLineOf,
  uncountedBatchLineOf,
  waitingRoundsOf,
} from '../dist/final/node/index.mjs';

//region The clock reading every line is built at

// The lines carry the clock of the computer that writes them, so these tests run in a zone of their own, five hours behind UTC all
// year (the sign of an `Etc` zone is POSIX's, the other way round), and say the same wherever they run. Each test file is a
// process of its own, so no other file sees it.
Reflect.set(process.env, 'TZ', 'Etc/GMT+5',);

/**
 The reading the lines of these tests are written at, which is the clock's own form and no round figure.
 */
const AT = new Date('2026-12-07T19:00:00-05:00',);

/**
 How old a line may be and still speak for the loop's last pass, as the gate reads it.
 */
const LINE_AGE_SECONDS = 420;

//endregion The clock reading every line is built at

//region Reading a line the way the gate reads it

/**
 Wraps a folder of this test's own so the test throws it away when it ends, however the test ends.

 @param path - the folder the test made

 @returns the folder, which disposes of itself

 @example
 ```ts
 await using folder = await throwingAway(await mkdtemp(join(scratchRoot(), 'pi-a-',),),);
 ```
 */
async function throwingAway(path: string,): Promise<{
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Reads what the gate of held batches takes out of one line this module wrote.

 @param line - the line

 @returns how many cut rounds the gate answers wait, and what it says

 @example
 ```ts
 const read = gateReadingOf({ line: cutLineOf({ at: AT, why: 'the pool cut 0 run(s)', file: '/runs/a.json', kept: 0, ofRounds: 2 }) },);
 ```
 */
function gateReadingOf({ line, }: { readonly line: string },): {
  readonly waiting: number;
  readonly said: string;
} {
  return waitingRoundsOf({
    lines: [line,],
    nowSeconds: AT.getTime() / 1_000,
    lineAgeSeconds: LINE_AGE_SECONDS,
  },);
}

//endregion Reading a line the way the gate reads it

await describe({
  name: '',
  children: [
    describe({
      name: cutLineOf.name,
      children: [
        it({
          name: 'writes the two counts the gate reads, so a pass that keeps 2 of 3 leaves 1 round waiting',
          fn: async () => {
            /**
             The line a pass that kept two of three rounds writes.
             */
            const line = cutLineOf({
              at: AT,
              why: 'the pool cut 0 run(s) in the last 5 minutes; 18 round(s) are running against a ceiling of 20 and a step of 6; this pass starts at most 2',
              file: '/runs/batch-of-2026-12-07-a.json',
              kept: 2,
              ofRounds: 3,
            },);
            expect(line,).toContain(' the pool cut 0 run(s) in the last 5 minutes;',);
            expect(line,).toContain('/runs/batch-of-2026-12-07-a.json keeps 2 of 3 round(s)',);
            /**
             What the gate answers for it.
             */
            const read = gateReadingOf({ line, },);
            expect(read.waiting,).toBe(1,);
            expect(read.said,).toBe('the resume loop\'s last pass kept 2 of 3 cut round(s)',);
          },
        },),
        it({
          name: 'writes keeps 0 of 3 for a pass that starts none, which the gate reads as 3 rounds waiting',
          fn: async () => {
            /**
             The line such a pass writes.
             */
            const line = cutLineOf({
              at: AT,
              why: 'the pool cut 0 run(s) in the last 5 minutes; 20 round(s) are running against a ceiling of 20 and a step of 6; this pass starts at most 0',
              file: '/runs/batch-of-2026-12-07-a.json',
              kept: 0,
              ofRounds: 3,
            },);
            /**
             What the gate answers for it.
             */
            const read = gateReadingOf({ line, },);
            expect(read.waiting,).toBe(3,);
            expect(read.said,).toBe('the resume loop\'s last pass kept 0 of 3 cut round(s)',);
          },
        },),
        it({
          name: 'starts with the clock reading the gate parses, which is the form its own window is read against',
          fn: async () => {
            /**
             The line a pass writes.
             */
            const line = cutLineOf({
              at: AT,
              why: 'the pool cut 1 run(s) in the last 5 minutes',
              file: '/runs/batch-of-2026-12-07-a.json',
              kept: 1,
              ofRounds: 1,
            },);
            expect(line,).toBe('2026-12-07T19:00:00-05:00 the pool cut 1 run(s) in the last 5 minutes; the batch list /runs/batch-of-2026-12-07-a.json keeps 1 of 1 round(s)',);
          },
        },),
      ],
    },),
    describe({
      name: keepingNoneLineOf.name,
      children: [
        it({
          name: 'says in words that nothing of the list started, and carries no second count the gate could read',
          fn: async () => {
            /**
             The line such a pass writes.
             */
            const line = keepingNoneLineOf({
              at: AT,
              file: '/runs/batch-of-2026-12-07-a.json',
              ofRounds: 3,
            },);
            expect(line,).toBe('2026-12-07T19:00:00-05:00 this pass starts none of the 3 round(s) of /runs/batch-of-2026-12-07-a.json, and the list is left whole for the next pass',);
          },
        },),
      ],
    },),
    describe({
      name: uncountedBatchLineOf.name,
      children: [
        it({
          name: 'keeps no round and names what the counting met, so a loop that cannot count never reads as one that found nothing waiting',
          fn: async () => {
            /**
             The line a pass writes when the pace command could not answer.
             */
            const line = uncountedBatchLineOf({
              at: AT,
              said: 'systemctl exited 1: Failed to connect to bus',
              file: '/runs/batch-of-*-a.json',
              ofRounds: 4,
            },);
            /**
             What the gate answers for it.
             */
            const read = gateReadingOf({ line, },);
            expect(read.waiting,).toBe(4,);
            expect(line,).toContain('the pool cut could not be counted (systemctl exited 1: Failed to connect to bus)',);
            expect(line,).toContain('keeps 0 of 4 round(s)',);
          },
        },),
      ],
    },),
    describe({
      name: resumeAnswerOf.name,
      children: [
        it({
          name: 'counts the rounds a resume pass named and reads the batch list its BATCH line carries',
          fn: async () => {
            expect(resumeAnswerOf({
              printed: [
                'resumes: a-round | ended 17:50 | run 1 | uncommitted 2',
                'left for a person, ended 4 times: fourth-end',
                'resumes: another-round | ended 18:02 | run 2 | uncommitted 0',
                'BATCH rounds-resumed-at-175045',
              ].join('\n',),
            },),).toEqual({
              rounds: 2,
              batch: 'rounds-resumed-at-175045',
            },);
          },
        },),
        it({
          name: 'answers no batch for a pass that named none, whose own line says so',
          fn: async () => {
            expect(resumeAnswerOf({ printed: 'nothing to resume\n', },),).toEqual({ rounds: 0, },);
          },
        },),
      ],
    },),
    describe({
      name: runningRoundNamesOf.name,
      children: [
        it({
          name: 'reads the run name of each pi- unit and leaves every other unit out',
          fn: async () => {
            expect(runningRoundNamesOf({
              listing: [
                'pi-a-round.service loaded active running a run',
                'launch-batch-of-2026-12-07-a.service loaded active running a batch',
                'pi-another-round.service loaded active running a run',
                '',
              ].join('\n',),
            },),).toEqual(['a-round', 'another-round',],);
          },
        },),
      ],
    },),
    describe({
      name: roundIsNamedIn.name,
      children: [
        it({
          name: 'reads the name the record puts after the line\'s last colon, and no other name',
          fn: async () => {
            expect(roundIsNamedIn({
              text: '2026-12-07T18:00:00-05:00 A RUNNING ROUND HAS BEEN SILENT FOR 45 MINUTES: a-round\n',
              name: 'a-round',
            },),).toBe(true,);
            expect(roundIsNamedIn({
              text: '2026-12-07T18:00:00-05:00 A RUNNING ROUND HAS BEEN SILENT FOR 45 MINUTES: a-round-2\n',
              name: 'a-round',
            },),).toBe(false,);
            expect(roundIsNamedIn({
              text: '',
              name: 'a-round',
            },),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: resumeCommandSaidNothingLineOf.name,
      children: [
        it({
          name: 'says a pass that found nothing to resume, so a log without a line about a batch is no silence a reader must read twice',
          fn: async () => {
            expect(resumeCommandSaidNothingLineOf({ at: AT, },),).toBe('2026-12-07T19:00:00-05:00 the resume command printed no line at all, so this pass found nothing to resume and starts nothing',);
            // The line is no cut round's line: a pass that resumed nothing leaves no count for the gate to read, and the gate
            // answers the loop's silence rather than a count of nothing.
            expect(waitingRoundsOf({
              lines: [resumeCommandSaidNothingLineOf({ at: AT, },),],
              nowSeconds: AT.getTime() / 1_000,
              lineAgeSeconds: LINE_AGE_SECONDS,
            },).waiting,).toBe(0,);
          },
        },),
      ],
    },),
    describe({
      name: silentRoundLineOf.name,
      children: [
        it({
          name: 'prints the silence in whole minutes in the words the session\'s script wrote',
          fn: async () => {
            expect(silentRoundLineOf({
              at: AT,
              silenceSeconds: SILENT_ROUND_SECONDS + 60,
              name: 'a-round',
            },),).toBe('2026-12-07T19:00:00-05:00 A RUNNING ROUND HAS BEEN SILENT FOR 46 MINUTES: a-round',);
            expect(silentRoundLineOf({
              at: AT,
              silenceSeconds: 59,
              name: 'a-round',
            },),).toBe('2026-12-07T19:00:00-05:00 A RUNNING ROUND HAS BEEN SILENT FOR 0 MINUTES: a-round',);
          },
        },),
      ],
    },),
    describe({
      name: 'SILENT_ROUND_SECONDS',
      children: [
        it({
          name: 'is the forty-five minutes the session\'s own record states',
          fn: async () => {
            expect(SILENT_ROUND_SECONDS,).toBe(45 * 60,);
          },
        },),
      ],
    },),
    describe({
      name: 'a batch list of a runs folder',
      children: [
        it({
          name: 'is found by the batch name whatever day its own name holds, and its entries are counted',
          fn: async () => {
            /**
             A folder of this test's own.
             */
            /**
             The folder the test made, which it throws away.
             */
            const made = await mkdtemp(join(scratchRoot(), 'pi-resume-batch-list-',),);
            await using folder = await throwingAway(made,);
            /**
             A list written on another day than the one this test names.
             */
            const file = join(folder.path, 'batch-of-2026-12-01-a-round.json',);
            await writeFile(file, `${JSON.stringify([{ name: 'a', branch: 'feat/a', }, { name: 'b', branch: 'feat/b', },],)}\n`,);
            expect(await batchFileOf({
              runsFolder: folder.path,
              batch: 'a-round',
            },),).toEqual({ file, },);
            expect(await roundsInAList({ file, },),).toEqual({ rounds: 2, },);
          },
        },),
        it({
          name: 'answers what kept a name from naming one list, for a name no list carries and one two lists carry',
          fn: async () => {
            /**
             A folder of this test's own.
             */
            /**
             The folder the test made, which it throws away.
             */
            const made = await mkdtemp(join(scratchRoot(), 'pi-resume-batch-names-',),);
            await using folder = await throwingAway(made,);
            expect(await batchFileOf({
              runsFolder: folder.path,
              batch: 'a-round',
            },),).toEqual({ said: `no batch list in ${folder.path} carries the name a-round`, },);
            await writeFile(join(folder.path, 'batch-of-2026-12-01-a-round.json',), '[]\n',);
            await writeFile(join(folder.path, 'batch-of-2026-12-02-a-round.json',), '[]\n',);
            expect(await batchFileOf({
              runsFolder: folder.path,
              batch: 'a-round',
            },),).toEqual({
              said: 'batch-of-2026-12-01-a-round.json and batch-of-2026-12-02-a-round.json all carry the name a-round, and one batch name names one list',
            },);
            expect(await roundsInAList({ file: join(folder.path, 'no-such-list.json',), },),).toHaveProperty('said',);
          },
        },),
      ],
    },),
  ],
},);
