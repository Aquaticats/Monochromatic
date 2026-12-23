/**
 A start whose time limit passes the one of a task is refused before anything is made, by the driver, by the worktree
 launcher and by a batch list's reader, and goes ahead when it names `--no-enforce-task-time-limit`. A pool that answers more slowly gives
 a run more time than its caller asked for, and that run carries the flag by itself.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  batchEntriesIn,
  BATCH_DEFAULT_WALL_SECONDS,
  FIX_BRIEF_WALL_SECONDS,
  launcherArgumentsOf,
  TASK_TIME_LIMIT_NOT_ENFORCED_WORD,
  parseDriverOptions,
  parsePoolGateOptions,
  parseRetryStartOptions,
  parseWorktreeLauncherOptions,
  retryWordsOf,
  REVIEW_WALL_SECONDS,
  RUN_WALL_SECONDS,
  TASK_TIME_LIMIT_SECONDS,
  unitCommandOf,
} from '../dist/final/node/index.mjs';

/**
 One second more than the limit, which is the smallest value that is refused.
 */
const ABOVE_THE_LIMIT = TASK_TIME_LIMIT_SECONDS + 1;

/**
 The driver's words with one time limit.

 @param wallSeconds - the time limit

 @returns the words, without the exception

 @example
 ```ts
 const words = driverWords(3_600,);
 ```
 */
function driverWords(wallSeconds: number,): readonly string[] {
  return [
    '--run-folder=/runs/a-1',
    '--working-folder=/repo',
    '--prompt-file=/runs/a.md',
    '--provider=p',
    '--model=m',
    `--wall-seconds=${String(wallSeconds,)}`,
    '--turn-cap=1',
  ];
}

/**
 The worktree launcher's words with one time limit.

 @param wallSeconds - the time limit

 @returns the words, without the exception

 @example
 ```ts
 const words = launcherWords(3_600,);
 ```
 */
function launcherWords(wallSeconds: number,): readonly string[] {
  return [
    '--name=a',
    '--branch=feat/a',
    '--prompt=/runs/a.md',
    '--cpu-percent=200',
    '--memory=1G',
    '--tasks=300',
    `--wall=${String(wallSeconds,)}`,
  ];
}

/**
 The message one refused reading throws, or no text when it is accepted.

 @param read - the reading

 @returns the message

 @example
 ```ts
 const refusal = refusalOf(() => parseDriverOptions(driverWords(7_200,),),);
 ```
 */
function refusalOf(read: () => unknown,): string {
  try {
    read();
    return '';
  }
  catch (error) {
    return String(error,);
  }
}

await describe({
  name: 'a start above the task time limit',
  children: [
    it({
      name: 'is refused by the driver, which names both limits, the split and the flag',
      fn: async () => {
        const refusal = refusalOf(() => parseDriverOptions(driverWords(ABOVE_THE_LIMIT,),));
        expect(refusal,).toContain(`--wall-seconds=${String(ABOVE_THE_LIMIT,)}`,);
        expect(refusal,).toContain('Split the brief',);
        expect(refusal,).toContain(`${String(TASK_TIME_LIMIT_SECONDS,)} seconds or less`,);
        expect(refusal,).toContain(`add ${TASK_TIME_LIMIT_NOT_ENFORCED_WORD}`,);
        expect(parseDriverOptions(driverWords(TASK_TIME_LIMIT_SECONDS,),).wallSeconds,).toBe(TASK_TIME_LIMIT_SECONDS,);
        expect(parseDriverOptions([ ...driverWords(ABOVE_THE_LIMIT,), TASK_TIME_LIMIT_NOT_ENFORCED_WORD, ],).wallSeconds,).toBe(ABOVE_THE_LIMIT,);
      },
    },),
    it({
      name: 'is refused by the worktree launcher in the same words, and goes ahead with the flag',
      fn: async () => {
        const read = (words: readonly string[],) => parseWorktreeLauncherOptions({ commandLine: words, checkoutFolder: '/repo', },);
        const refusal = refusalOf(() => read(launcherWords(ABOVE_THE_LIMIT,),));
        expect(refusal,).toContain(`--wall=${String(ABOVE_THE_LIMIT,)}`,);
        expect(refusal,).toContain(`add ${TASK_TIME_LIMIT_NOT_ENFORCED_WORD}`,);
        expect(read(launcherWords(TASK_TIME_LIMIT_SECONDS,),).wallSeconds,).toBe(TASK_TIME_LIMIT_SECONDS,);
        expect(read([ ...launcherWords(ABOVE_THE_LIMIT,), TASK_TIME_LIMIT_NOT_ENFORCED_WORD, ],).wallSeconds,).toBe(ABOVE_THE_LIMIT,);
      },
    },),
    it({
      name: 'is refused in a batch list for the entry that asks for it, unless that entry says so, and then starts with the flag',
      fn: async () => {
        const listOf = (entry: object,) => JSON.stringify([ { name: 'a', branch: 'feat/a', ...entry, }, ],);
        const refusal = refusalOf(() => batchEntriesIn({ shown: listOf({ wall: ABOVE_THE_LIMIT, },), listFile: 'batch.json', },));
        expect(refusal,).toContain('batch.json: entry 1 (a)',);
        expect(refusal,).toContain('add "noEnforceTaskTimeLimit": true to its entry',);
        const [ entry, ] = batchEntriesIn({ shown: listOf({ wall: ABOVE_THE_LIMIT, noEnforceTaskTimeLimit: true, },), listFile: 'batch.json', },);
        if (entry === undefined)
          throw new Error('the accepted list holds no entry',);
        expect(retryWordsOf({ entry, runsFolder: '/runs', deadlineSeconds: 1, },),).toContain(TASK_TIME_LIMIT_NOT_ENFORCED_WORD,);
        expect(retryWordsOf({ entry: { name: 'a', branch: 'feat/a', }, runsFolder: '/runs', deadlineSeconds: 1, },),).not
          .toContain(TASK_TIME_LIMIT_NOT_ENFORCED_WORD,);
      },
    },),
    it({
      name: 'keeps the flag of a batch entry through every command between the list and the worktree launcher',
      fn: async () => {
        const words = retryWordsOf({
          entry: { name: 'a', branch: 'feat/a', wall: ABOVE_THE_LIMIT, noEnforceTaskTimeLimit: true, },
          runsFolder: '/runs',
          deadlineSeconds: 1,
        },);
        const retried = parseRetryStartOptions(words,);
        const gated = parsePoolGateOptions(retried.words,);
        const launched = launcherArgumentsOf({ commandLine: gated.commandLine, movesTheRun: false, runsFolder: '/runs', },);
        expect(parseWorktreeLauncherOptions({ commandLine: launched.words, checkoutFolder: '/repo', },).wallSeconds,).toBe(ABOVE_THE_LIMIT,);
      },
    },),
    it({
      name: 'carries the flag by itself when only a slower pool lengthened it, and never when the caller asked for more',
      fn: async () => {
        const wordsFor = (wallSeconds: number,) =>
          launcherArgumentsOf({
            commandLine: [ `--wall=${String(wallSeconds,)}`, ],
            movesTheRun: false,
            wallFactor: 2,
            wallSeconds,
            runsFolder: '/runs',
          },).words;
        expect(wordsFor(TASK_TIME_LIMIT_SECONDS,),).toContain(TASK_TIME_LIMIT_NOT_ENFORCED_WORD,);
        expect(wordsFor(TASK_TIME_LIMIT_SECONDS / 2,),).not
          .toContain(TASK_TIME_LIMIT_NOT_ENFORCED_WORD,);
        expect(wordsFor(ABOVE_THE_LIMIT,),).not
          .toContain(TASK_TIME_LIMIT_NOT_ENFORCED_WORD,);
      },
    },),
    it({
      name: 'reaches the driver with the flag, because the launcher has already checked what its caller asked for',
      fn: async () => {
        const wordsFor = (wallSeconds: number,) =>
          unitCommandOf({
            runName: 'a',
            cpuPercent: 200,
            memory: '1G',
            taskCount: 300,
            wallSeconds,
            pathOfSession: '/bin',
            home: '/home/fixture',
            node: '/bin/node',
            driverEntry: '/pkg/drive-pi-subagent.ts',
            runFolder: '/runs/a-1',
            workingFolder: '/repo',
            promptFile: '/runs/a.md',
            scratchFolder: '/scratch',
            provider: 'p',
            model: 'm',
            idleSeconds: 0,
            turnCap: 1,
            fileSystem: { foldersAUnitCannotWrite: [], foldersAUnitMustWrite: [], },
          },).words;
        expect(wordsFor(ABOVE_THE_LIMIT,),).toContain(TASK_TIME_LIMIT_NOT_ENFORCED_WORD,);
        expect(wordsFor(TASK_TIME_LIMIT_SECONDS,),).not
          .toContain(TASK_TIME_LIMIT_NOT_ENFORCED_WORD,);
      },
    },),
    it({
      name: 'is never what this package asks for by itself',
      fn: async () => {
        for (const seconds of [ BATCH_DEFAULT_WALL_SECONDS, REVIEW_WALL_SECONDS, RUN_WALL_SECONDS, FIX_BRIEF_WALL_SECONDS, ]) {
          expect(seconds,).toBeLessThanOrEqual(TASK_TIME_LIMIT_SECONDS,);
        }
      },
    },),
  ],
},);
