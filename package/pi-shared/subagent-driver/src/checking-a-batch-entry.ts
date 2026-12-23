/**
 The check one batch entry's values go through, so the reader of a list and the writer of its retry words check with the same
 function and the same words as every other start command.

 @module
 */

import {
  checkRunSettings,
} from './checking-the-values-of-a-run.ts';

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
