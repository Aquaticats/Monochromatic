/**
 The moment after which a shard of package tests starts no further package, read from `START_LIMIT_MINUTES`, which a
 workflow gives the step so that the job's own time limit is never what ends it.

 Imports only `node:` modules and sibling files that do, because the jobs run it with the runner's own Node.

 @module
 */

import { failWith, } from './github-actions-step-support.ts';

/**
 How many milliseconds one minute holds.
 */
const MILLISECONDS_PER_MINUTE = 60_000;

/**
 The moment after which this leg starts no further package.

 @param startedAt - when the step started

 @returns the moment, or no limit when `START_LIMIT_MINUTES` is unset

 @example
 ```ts
 startDeadlineOf(Date.now());
 ```
 */
export function startDeadlineOf(startedAt: number,): number {
  /**
   The workflow's limit, as text.
   */
  const text = process.env
    .START_LIMIT_MINUTES
    ?? '';
  if (text === '') return Number.POSITIVE_INFINITY;
  /**
   The limit as a number of minutes.
   */
  const minutes = Number(text,);
  if ((!Number.isFinite(minutes,)) || (minutes <= 0)) {
    failWith({
      message: `::error::START_LIMIT_MINUTES is not a number of minutes: ${text}`,
      status: 1,
    },);
  }
  return startedAt + (minutes * MILLISECONDS_PER_MINUTE);
}
