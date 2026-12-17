/**
 The model-error fields a run's summary carries: the error nothing recovered from, how many attempts the run made at it, and what
 Pi reported of its own retry giving up on it.

 @module
 */

import type { ObservedPiRun, } from './observed-pi-run.ts';

/**
 The model error the summary carries, when Pi settled on one nothing recovered from.

 @param run - what the run's events said

 @param retries - how many attempts after a model error the run made before settling on this one

 @returns the summary's fields, or nothing

 @example
 ```ts
 const fields = modelErrorOf({ run, retries: 0 });
 ```
 */
export function modelErrorOf({
  run,
  retries,
}: {
  readonly run: ObservedPiRun;
  readonly retries: number
},): {
  readonly modelError?: string;
  readonly modelErrorAttempts?: number
} {
  /**
   What the run ended with.
   */
  const failure = run.unrecoveredModelError();
  return failure.failed ? {
    modelError: failure.problem,
    modelErrorAttempts: retries + 1,
  } : {};
}

/**
 What Pi reported of its own automatic retry giving up on the model error the run stands on, as the summary carries it.

 @param run - what the run's events said

 @returns the summary's fields, or nothing when Pi reported giving up on nothing

 @example
 ```ts
 const fields = piRetryOf(run);
 ```
 */
export function piRetryOf(run: ObservedPiRun,): {
  readonly piRetryGaveUp?: {
    readonly attempts: number;
    readonly problem: string;
  };
} {
  /**
   What Pi reported when it stopped retrying.
   */
  const stopped = run.piRetryGaveUp();
  return stopped.gaveUp ? {
    piRetryGaveUp: {
      attempts: stopped.attempts,
      problem: stopped.problem,
    },
  } : {};
}
