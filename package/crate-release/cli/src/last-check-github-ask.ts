/**
 Bounds the GitHub requests of one release-check report in both time and count, and turns a thrown error into a failed
 answer so the report never stops a release preparation.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  millisecondsPerSecond,
} from './constants.ts';
import type {
  BoundedAsker,
} from './last-check-github-reader.ts';
import type {
  ProgramCall,
  ProgramResult,
} from './run-program.ts';

/**
 Make an asker of GitHub with its own deadline and request bound.

 @param run - runner of one request

 @param timeoutSeconds - time bound in seconds

 @param requestLimit - most requests this asker makes

 @returns the asker

 @example
 ```ts
 const ask = createBoundedAsker({ run, timeoutSeconds: 30, requestLimit: 24 });
 ```
 */
export function createBoundedAsker({
  run,
  timeoutSeconds,
  requestLimit,
}: {
  readonly run: (call: ProgramCall) => Promise<ProgramResult>;
  readonly timeoutSeconds: number;
  readonly requestLimit: number;
}): BoundedAsker {
  /**
   Deadline of this report's GitHub asking.
   */
  const deadline = Date.now() + (timeoutSeconds * millisecondsPerSecond);
  /**
   Requests made so far, in a cell because every call after the first updates it.
   */
  const state = { requests: 0 };
  return async function ask(call: ProgramCall): Promise<ProgramResult> {
    if (state.requests >= requestLimit)
      return {
        status: 1,
        stdout: '',
        stderr: `GitHub was not asked again past the report's bound of ${String(requestLimit)} requests`,
      };
    /**
     Milliseconds left in the report's time bound.
     */
    const remaining = deadline - Date.now();
    if (remaining <= 0)
      return {
        status: 1,
        stdout: '',
        stderr: `GitHub was not asked past the report's ${String(timeoutSeconds)} second bound`,
      };
    state.requests += 1;
    /**
     Saving one request's result, and turning a throw into a failed result.

     @returns how the request ended
     */
    async function askOnce(): Promise<ProgramResult> {
      try {
        return await run({
          ...call,
          timeoutMilliseconds: remaining,
        });
      }
      catch (error) {
        return {
          status: 1,
          stdout: '',
          stderr: caughtValueText(error),
        };
      }
    }
    return await Promise.race([
      askOnce(),
      // oxlint-disable-next-line promise/avoid-new -- the timer is a callback API being bridged to the race; it resolves once.
      new Promise<ProgramResult>(function late(resolve) {
        /**
         Timer of the time bound, unref'd so a finished race leaves no handle behind.
         */
        const timer = setTimeout(
          function afterBound() {
            resolve({
              status: 1,
              stdout: '',
              stderr: `GitHub did not answer within the report's ${String(timeoutSeconds)} second bound`,
            });
          },
          remaining,
        );
        timer.unref();
      }),
    ]);
  };
}
