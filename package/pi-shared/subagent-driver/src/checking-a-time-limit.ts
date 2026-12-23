/**
 The time-limit readers that call the one check of a run's values, so a command line option and a batch entry are refused by the
 same check and in the same words.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  checkRunSettings,
} from './checking-the-values-of-a-run.ts';
import type { RequiredOption, } from './required-option-values.ts';

/**
 Builds a plain error for a refusal whose command names no error class of its own.

 @param message - what is wrong with the value

 @returns the error to throw

 @example
 ```ts
 const error = plainErrorOf('--wall=7200 is above the limit');
 ```
 */
function plainErrorOf(message: string,): Error {
  return new Error(message,);
}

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
 Reads a time limit and refuses one above the task's, unless the caller named the exception.

 @param option - the time limit's option as the command line wrote it

 @param notEnforced - whether the command line names `--no-enforce-task-time-limit`

 @returns the time limit in seconds

 @throws the error the option builds, when the limit is missing, unusable, or above the task's without the exception

 @example
 ```ts
 const wallSeconds = secondsWithinTheTaskTimeLimit({ option: { value: '3600', name: 'wall', usage, errorOf, }, notEnforced: false, },);
 ```
 */
export function secondsWithinTheTaskTimeLimit({
  option,
  notEnforced,
}: {
  readonly option: RequiredOption;
  readonly notEnforced: boolean;
}): number {
  /**
   The checked values, with the time limit present.
   */
  const checked = checkRunSettings({
    values: {
      wallSeconds: option.value,
      noEnforceTaskTimeLimit: notEnforced,
    },
    required: ['wallSeconds',],
    optionNames: { wallSeconds: option.name, },
    errorOf: option.errorOf,
    usage: option.usage,
  },);
  return checked.wallSeconds;
}

/**
 Says why an entry of a batch list may not ask for the time it names.

 @param entry - the entry as the list holds it, of any shape

 @returns the one sentence of the refusal, or none when the entry names no limit, one that fits, or the exception

 @example
 ```ts
 const refusals = taskTimeLimitRefusalsOfABatchEntry({ name: 'a', branch: 'feat/a', wall: 60, },);
 ```
 */
export function taskTimeLimitRefusalsOfABatchEntry(entry: object,): readonly string[] {
  /**
   The time limit the entry names, when it names one.
   */
  const wall = ('wall' in entry) ? entry.wall : undefined;
  /**
   Whether the entry says that its one task needs longer than the limit.
   */
  const notEnforced = ('noEnforceTaskTimeLimit' in entry) && (entry.noEnforceTaskTimeLimit === true);
  try {
    checkRunSettings({
      values: {
        wallSeconds: wall,
        noEnforceTaskTimeLimit: notEnforced,
      },
      wallRule: 'limit-only',
      errorOf: plainErrorOf,
      taskLimit: {
        limitOf: limitOfABatchEntryWall,
        exception: '"noEnforceTaskTimeLimit": true to its entry',
      },
    },);
    return [];
  }
  catch (error) {
    return [caughtValueText(error,),];
  }
}
