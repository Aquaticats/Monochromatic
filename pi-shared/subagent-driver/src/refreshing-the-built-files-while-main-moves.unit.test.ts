/**
 The run of the service: one pass over the built files, another pass for each move of `main` that lands while a pass runs, and the bound
 and the words that stop it.

 Every case here answers the two questions the run asks with a record of its own, so a case can land a move inside a pass without a
 repository, a build or a clock.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  PASSES_PER_RUN,
  type PiPluginsRefresh,
  linesOfWhatAPersonCanDo,
  rebuildWhileMainMoves,
} from '../dist/final/node/index.mjs';

//region Stand-ins for one pass and for the commit the branch stands at

/**
 A commit the fixtures call the first one main stood at.
 */
const FIRST = 'a'.repeat(40,);

/**
 A commit the fixtures call the one a move landed on.
 */
const SECOND = 'b'.repeat(40,);

/**
 A third commit, for a branch that moves twice under one run.
 */
const THIRD = 'c'.repeat(40,);

/**
 What one pass a fixture counts as current answers: every built file is the one its commit would produce.
 */
function aPassFor({ head, lines = [], current = true, }: {
  readonly head?: string;
  readonly lines?: readonly string[];
  readonly current?: boolean;
} = {},): PiPluginsRefresh {
  return {
    lines,
    rebuilt: [],
    failed: [],
    current,
    ...(head === undefined ? {} : { head, }),
  };
}

/**
 What one look at the commit answers: the commit, or nothing when a look could read none.
 */
type CommitAnswer = {
  /**
   The commit the branch stands at, absent when the look read none.
   */
  readonly head?: string;
};

/**
 The record of one run: the lines it said, and the passes and commits it asked for.
 */
type WhatTheRunSaid = {
  readonly said: string[];
  readonly asked: string[];
};

/**
 Runs one run of the service against answers a case names.

 @param input - the passes to answer, the commits to answer, and the clock

 @returns the run's answer and its record

 @example
 ```ts
 const { run, record } = await runWith({ heads: [{ head: FIRST, }, { head: FIRST, }], },);
 ```
 */
async function runWith({
  passes,
  heads,
  passesAllowed = PASSES_PER_RUN,
  deadlineMilliseconds = 300_000,
  clock,
}: {
  readonly passes: readonly PiPluginsRefresh[];
  readonly heads: readonly CommitAnswer[];
  readonly passesAllowed?: number;
  readonly deadlineMilliseconds?: number;
  readonly clock?: readonly number[];
},): Promise<{ readonly run: Awaited<ReturnType<typeof rebuildWhileMainMoves>>; readonly record: WhatTheRunSaid }> {
  /**
   The record this run writes into.
   */
  const record: WhatTheRunSaid = { said: [], asked: [], };
  /**
   How many answers have been given, one count each for the passes, the looks at the commit and the clock.
   */
  const given = { pass: 0, look: 0, tick: 0, };
  /**
   What the run answered.
   */
  const run = await rebuildWhileMainMoves({
    mainCheckout: '/repo',
    refresh: async function refresh() {
      record.asked.push(`pass ${String(given.pass,)}`,);
      /**
       The answer this pass was given, which the last one is repeated for when a case names fewer.
       */
      const answered = passes[Math.min(given.pass, passes.length - 1,)] ?? aPassFor();
      given.pass += 1;
      return answered;
    },
    readTheCommit: async function readTheCommit() {
      /**
       The commit this look was given, which the last one is repeated for when a case names fewer.
       */
      const answered = heads[Math.min(given.look, heads.length - 1,)] ?? {};
      given.look += 1;
      return answered;
    },
    say: function say(line,) {
      record.said.push(line,);
    },
    passes: passesAllowed,
    deadlineMilliseconds,
    now: clock === undefined
      ? Date.now
      : function now() {
        /**
         The clock's answer for this look, which the last one is repeated for when a case names fewer.
         */
        const answered = clock[Math.min(given.tick, clock.length - 1,)] ?? 0;
        given.tick += 1;
        return answered;
      },
  },);
  return { run, record, };
}

//endregion

await describe({
  name: '',
  children: [
    describe({
      name: rebuildWhileMainMoves.name,
      children: [
        it({
          name: 'takes one pass when main stood still while it ran',
          fn: async () => {
            const { run, record, } = await runWith({
              passes: [aPassFor({ head: FIRST, },),],
              heads: [{ head: FIRST, }],
            },);
            expect(run.passes,).toBe(1,);
            expect(run.heads,).toEqual([FIRST,],);
            expect(run.current,).toBe(true,);
            expect(run.endedBecause,).toBe('main-stood-still',);
            expect(record.said,).toEqual([],);
          },
        },),
        it({
          name: 'takes another pass for a move of main that landed during a pass',
          fn: async () => {
            const { run, record, } = await runWith({
              passes: [aPassFor({ head: FIRST, },), aPassFor({ head: SECOND, },),],
              heads: [{ head: SECOND, }, { head: SECOND, }],
            },);
            expect(run.passes,).toBe(2,);
            expect(run.heads,).toEqual([FIRST, SECOND,],);
            expect(run.current,).toBe(true,);
            expect(run.endedBecause,).toBe('main-stood-still',);
            expect(record.said,).toHaveLength(1,);
            expect(record.said[0],).toContain(FIRST,);
            expect(record.said[0],).toContain(SECOND,);
            expect(record.said[0],).toContain('runs again',);
          },
        },),
        it({
          name: 'says each pass line in the order the passes said them',
          fn: async () => {
            const { record, } = await runWith({
              passes: [
                aPassFor({ head: FIRST, lines: ['first line',], },),
                aPassFor({ head: SECOND, lines: ['second line',], },),
              ],
              heads: [{ head: SECOND, }, { head: SECOND, }],
            },);
            expect(record.said[0],).toBe('first line',);
            expect(record.said[1],).toContain('moved from',);
            expect(record.said[2],).toBe('second line',);
          },
        },),
        it({
          name: 'stops at its bound of passes and names the move it left unbuilt',
          fn: async () => {
            const { run, record, } = await runWith({
              passes: [aPassFor({ head: FIRST, },), aPassFor({ head: SECOND, },), aPassFor({ head: THIRD, },),],
              heads: [{ head: SECOND, }, { head: THIRD, }, { head: THIRD, }],
              passesAllowed: 2,
            },);
            expect(run.passes,).toBe(2,);
            expect(run.heads,).toEqual([FIRST, SECOND,],);
            expect(run.current,).toBe(false,);
            expect(run.endedBecause,).toBe('the-passes-ran-out',);
            // One line per move seen, then the line naming the bound and what it left.
            expect(record.said,).toHaveLength(3,);
            expect(record.said[2],).toContain('moved during every one of the 2 rebuild passes',);
            expect(record.said[2],).toContain(SECOND,);
            expect(record.said[2],).toContain('refresh-pi-plugins',);
          },
        },),
        it({
          name: 'stops at its own time bound and names the commit main stood at',
          fn: async () => {
            const { run, record, } = await runWith({
              passes: [aPassFor({ head: FIRST, },), aPassFor({ head: SECOND, },),],
              heads: [{ head: SECOND, }, { head: SECOND, }],
              deadlineMilliseconds: 1_000,
              clock: [0, 5_000,],
            },);
            expect(run.passes,).toBe(1,);
            expect(run.current,).toBe(false,);
            expect(run.endedBecause,).toBe('the-deadline-passed',);
            expect(record.said[1],).toContain('bound of 1 s',);
            expect(record.said[1],).toContain(SECOND,);
            expect(record.said[1],).toContain(FIRST,);
          },
        },),
        it({
          name: 'stops after one pass when no pass could read the commit',
          fn: async () => {
            const { run, } = await runWith({
              passes: [aPassFor({ lines: ['pi plugins: could not read the commit',], current: false, },),],
              heads: [{ head: FIRST, }],
            },);
            expect(run.passes,).toBe(1,);
            expect(run.current,).toBe(false,);
            expect(run.endedBecause,).toBe('the-commit-could-not-be-read',);
          },
        },),
        it({
          name: 'stops when the commit cannot be read after a pass',
          fn: async () => {
            const { run, } = await runWith({
              passes: [aPassFor({ head: FIRST, },),],
              heads: [{}],
            },);
            expect(run.passes,).toBe(1,);
            expect(run.current,).toBe(false,);
            expect(run.endedBecause,).toBe('the-commit-could-not-be-read',);
          },
        },),
      ],
    },),
    describe({
      name: linesOfWhatAPersonCanDo.name,
      children: [
        it({
          name: 'names the commit that mends a working tree holding changes no commit covers',
          fn: async () => {
            const lines = linesOfWhatAPersonCanDo({
              mainCheckout: '/repo',
              stopping: { changedPaths: 2, installDiffers: false, },
            },);
            expect(lines,).toHaveLength(1,);
            expect(lines[0],).toContain('2 changed path(s)',);
            expect(lines[0],).toContain('commit or discard',);
            expect(lines[0],).toContain('pants --no-pantsd export-codegen //package/pi-shared/subagent-driver:refresh-pi-plugins',);
          },
        },),
        it({
          name: 'names the install that mends dependencies not installed from the lock file',
          fn: async () => {
            const lines = linesOfWhatAPersonCanDo({
              mainCheckout: '/repo',
              stopping: { changedPaths: 0, installDiffers: true, },
            },);
            expect(lines,).toHaveLength(1,);
            expect(lines[0],).toContain('pnpm-lock.yaml',);
            expect(lines[0],).toContain('pnpm install --frozen-lockfile',);
          },
        },),
        it({
          name: 'names both when both hold',
          fn: async () => {
            const lines = linesOfWhatAPersonCanDo({
              mainCheckout: '/repo',
              stopping: { changedPaths: 1, installDiffers: true, },
            },);
            expect(lines,).toHaveLength(2,);
          },
        },),
        it({
          name: 'says nothing when neither holds',
          fn: async () => {
            const lines = linesOfWhatAPersonCanDo({
              mainCheckout: '/repo',
              stopping: { installDiffers: false, },
            },);
            expect(lines,).toEqual([],);
          },
        },),
      ],
    },),
  ],
},);
