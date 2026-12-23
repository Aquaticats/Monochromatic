/**
 The time limit of one agent's task and the words that refuse a start above it.

 @module
 */

import {
  MILLISECONDS_PER_SECOND,
} from './driver-constants.ts';
import {
  durationTextOf,
} from './duration-text-of.ts';
import {
  TASK_TIME_LIMIT_NOT_ENFORCED_WORD,
  TASK_TIME_LIMIT_SECONDS,
} from './run-settings-of-one-run.ts';

export {
  TASK_TIME_LIMIT_NOT_ENFORCED_OPTION,
  TASK_TIME_LIMIT_NOT_ENFORCED_WORD,
  TASK_TIME_LIMIT_SECONDS,
} from './run-settings-of-one-run.ts';

/**
 Says whether a time limit passes the one of a task.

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
 The sentence a start above the task's limit without its exception is refused with.

 @param wallSeconds - the time limit the start was given

 @param limit - the time limit as its writer named it

 @returns the refusal sentence with the shared exception named

 @example
 ```ts
 const refusal = taskTimeLimitRefusalOf({ wallSeconds: 7_200, limit: '--wall=7200', });
 ```
 */
export function taskTimeLimitRefusalOf({
  wallSeconds,
  limit,
}: {
  readonly wallSeconds: number;
  readonly limit: string;
}): string {
  return aboveTheTaskTimeLimitRefusalOf({
    wallSeconds,
    limit,
    exception: TASK_TIME_LIMIT_NOT_ENFORCED_WORD,
  },);
}
