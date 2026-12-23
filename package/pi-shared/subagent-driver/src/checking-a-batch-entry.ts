/**
 The check one batch entry's values go through, so the reader of a list and the writer of its retry words check with the same
 function and the same words as every other start command.

 @module
 */

import type { BatchEntry, } from './batch-list.ts';
import {
  checkRunSettings,
} from './checking-the-values-of-a-run.ts';
import {
  BATCH_DEFAULT_CPU_PERCENT,
  BATCH_DEFAULT_MEMORY,
  BATCH_DEFAULT_TASK_COUNT,
  BATCH_DEFAULT_WALL_SECONDS,
} from './run-settings-of-one-run.ts';

/**
 Writes how one batch entry names the wall clock in a refusal.

 @param seconds - the wall clock in seconds

 @returns the field as JSON writes it

 @example
 ```ts
 const shown = limitOfABatchEntryWall(7_200);
 ```
 */
function limitOfABatchEntryWall(seconds: number,): string {
  return `"wall": ${String(seconds,)}`;
}

/**
 The word that says how one entry allows its one task to last longer than the task time limit.
 */
const BATCH_TASK_LIMIT_EXCEPTION = '"noEnforceTaskTimeLimit": true to its entry';

/**
 Checks the values one entry of a batch list names, as the list reader reads them.

 @param entry - the entry, of any shape

 @param errorOf - builds the error the list reader answers a refused entry with

 @example
 ```ts
 checkABatchEntry({ entry: { name: 'a', branch: 'feat/a' }, errorOf: Error });
 ```
 */
export function checkABatchEntry({
  entry,
  errorOf,
}: {
  readonly entry: object;
  readonly errorOf: (message: string,) => Error;
},): void {
  checkRunSettings({
    values: {
      name: ('name' in entry) ? entry.name : undefined,
      branch: ('branch' in entry) ? entry.branch : undefined,
      ...(('base' in entry) ? { base: entry.base, } : {}),
      ...(('prompt' in entry) ? { promptFile: entry.prompt, } : {}),
      ...(('cpuPercent' in entry) ? { cpuPercent: entry.cpuPercent, } : {}),
      ...(('memory' in entry) ? { memory: entry.memory, } : {}),
      ...(('tasks' in entry) ? { taskCount: entry.tasks, } : {}),
      wallSeconds: ('wall' in entry) ? entry.wall : undefined,
      noEnforceTaskTimeLimit: ('noEnforceTaskTimeLimit' in entry) ? entry.noEnforceTaskTimeLimit : undefined,
      ...(('run' in entry) ? { runNumber: entry.run, } : {}),
      ...(('session' in entry) ? { session: entry.session, } : {}),
      ...(('provider' in entry) ? { provider: entry.provider, } : {}),
      ...(('model' in entry) ? { model: entry.model, } : {}),
    },
    required: [
      'name',
      'branch',
    ],
    wallRule: 'limit-only',
    taskLimit: {
      limitOf: limitOfABatchEntryWall,
      exception: BATCH_TASK_LIMIT_EXCEPTION,
    },
    errorOf,
  },);
}

/**
 Checks the values one entry's retry words hand to the retrying start, with the defaults the entry leaves out.

 @param entry - the entry

 @param runsFolder - folder the runs live in

 @param deadlineSeconds - how long the retrying start keeps asking for a slot

 @param periodSeconds - seconds between asks for a slot

 @param errorOf - builds the error the batch answers a refused entry with

 @example
 ```ts
 checkARetryEntry({ entry: { name: 'a', branch: 'feat/a' }, runsFolder: '/runs', deadlineSeconds: 7_200, periodSeconds: 30, errorOf: Error });
 ```
 */
export function checkARetryEntry({
  entry,
  runsFolder,
  deadlineSeconds,
  periodSeconds,
  errorOf,
}: {
  readonly entry: BatchEntry;
  readonly runsFolder: string;
  readonly deadlineSeconds: number;
  readonly periodSeconds: number;
  readonly errorOf: (message: string,) => Error;
},): void {
  checkRunSettings({
    values: {
      name: entry.name,
      branch: entry.branch,
      deadlineSeconds,
      periodSeconds,
      runsFolder,
      ...((entry.base === undefined) ? {} : { base: entry.base, }),
      ...((entry.prompt === undefined) ? {} : { promptFile: entry.prompt, }),
      cpuPercent: entry.cpuPercent ?? BATCH_DEFAULT_CPU_PERCENT,
      memory: entry.memory ?? BATCH_DEFAULT_MEMORY,
      taskCount: entry.tasks ?? BATCH_DEFAULT_TASK_COUNT,
      wallSeconds: entry.wall ?? BATCH_DEFAULT_WALL_SECONDS,
      noEnforceTaskTimeLimit: entry.noEnforceTaskTimeLimit,
      ...((entry.run === undefined) ? {} : { runNumber: entry.run, }),
      ...((entry.session === undefined) ? {} : { session: entry.session, }),
      ...((entry.sessionOf === undefined) ? {} : { sessionOf: entry.sessionOf, }),
      ...((entry.provider === undefined) ? {} : { provider: entry.provider, }),
      ...((entry.model === undefined) ? {} : { model: entry.model, }),
    },
    required: [
      'name',
      'branch',
      'deadlineSeconds',
      'periodSeconds',
      'runsFolder',
      'cpuPercent',
      'memory',
      'taskCount',
      'wallSeconds',
    ],
    taskLimit: {
      limitOf: limitOfABatchEntryWall,
      exception: BATCH_TASK_LIMIT_EXCEPTION,
    },
    errorOf,
  },);
}
