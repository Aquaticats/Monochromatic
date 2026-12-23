/**
 The time one agent's task has to fit in, and the refusal of a start whose limit passes it.

 The refusal is the owner's answer of 2026-12-23, "Use a flag instead. --no-enforce-... , otherwise refuse."
 (`doc/philosophy/agents.md`, "why the split is checked right before the start"). A start that names the flag goes ahead as it was
 asked for.

 The flag also travels where a program of this package has already checked the caller's own limit: a pool that answers more slowly
 gets a longer wall clock than the caller asked for, and that run is still one task that fits.

 @module
 */

import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import { durationTextOf, } from './duration-text-of.ts';
import {
  requiredSeconds,
  type RequiredOption,
} from './required-option-values.ts';

/**
 The time one agent's task has to fit in, in seconds: the owner's decision of one hour, which rule `1HR` of
 `.agents/skills/pi-as-subagent/SKILL.md` carries, and the time limit of every start this package makes by itself. No name, flag or
 message repeats the number.
 */
export const TASK_TIME_LIMIT_SECONDS: number = 3_600;

/**
 The option that lets one run last longer, without its leading dashes.
 */
export const TASK_TIME_LIMIT_NOT_ENFORCED_OPTION = 'no-enforce-task-time-limit';

/**
 The option as a command line carries it.
 */
export const TASK_TIME_LIMIT_NOT_ENFORCED_WORD: string = `--${TASK_TIME_LIMIT_NOT_ENFORCED_OPTION}`;

/**
 Whether a time limit passes the one of a task.

 @param wallSeconds - the time limit in seconds

 @returns true above the task's limit, false at the limit and below

 @example
 ```ts
 isAboveTheTaskTimeLimit(7_200,); // true
 ```
 */
export function isAboveTheTaskTimeLimit(wallSeconds: number,): boolean {
  return wallSeconds > TASK_TIME_LIMIT_SECONDS;
}

/**
 Says why a start above the task's limit is refused, what to do, and how one task that needs longer is started.

 @param wallSeconds - the time limit the start was given

 @param limit - the time limit as its writer named it, such as `--wall=7200`

 @param exception - what lets this one run last longer, as its writer would name it

 @returns the whole sentence

 @example
 ```ts
 const refusal = aboveTheTaskTimeLimitRefusalOf({ wallSeconds: 7_200, limit: '--wall=7200', exception: TASK_TIME_LIMIT_NOT_ENFORCED_WORD, },);
 ```
 */
export function aboveTheTaskTimeLimitRefusalOf({
  wallSeconds,
  limit,
  exception,
}: {
  readonly wallSeconds: number;
  readonly limit: string;
  readonly exception: string;
}): string {
  return `${limit} lets this run last ${
    durationTextOf(wallSeconds * MILLISECONDS_PER_SECOND,)
  }, and one agent gets one task that fits in ${durationTextOf(TASK_TIME_LIMIT_SECONDS * MILLISECONDS_PER_SECOND,)}. Split the brief when it holds more than one result, and give each start ${
    String(TASK_TIME_LIMIT_SECONDS,)
  } seconds or less (.agents/skills/pi-as-subagent/SKILL.md, rules A1T and 1HR). When this one task needs longer, add ${exception}.`;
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
   The time limit as a number of seconds.
   */
  const wallSeconds = requiredSeconds(option,);
  if (isAboveTheTaskTimeLimit(wallSeconds,) && (!notEnforced)) {
    throw option.errorOf(`${
      aboveTheTaskTimeLimitRefusalOf({
        wallSeconds,
        limit: `--${option.name}=${String(wallSeconds,)}`,
        exception: TASK_TIME_LIMIT_NOT_ENFORCED_WORD,
      },)
    }\nUsage: ${option.usage}`,);
  }
  return wallSeconds;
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
  if (((typeof wall) !== 'number')
    || notEnforced
    || (!isAboveTheTaskTimeLimit(wall,)))
    return [];
  return [
    aboveTheTaskTimeLimitRefusalOf({
      wallSeconds: wall,
      limit: `"wall": ${String(wall,)}`,
      exception: '"noEnforceTaskTimeLimit": true to its entry',
    },),
  ];
}
