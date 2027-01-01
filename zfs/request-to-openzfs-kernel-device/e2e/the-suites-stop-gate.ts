// The stop gate: once a suite stop begins, commands of the main flow, here and on a guest, never answer again.

import { once, } from 'node:events';

//region The stop gate state

/**
 Whether a suite stop began, and the signal whose event never fires because the stop ends the process.
 */
const stopState = {
  begun: false,
  signal: new AbortController(),
};

//endregion The stop gate state

//region The gate

/**
 Whether a suite stop has begun.

 @returns whether the stop is under way

 @example
 ```ts
 aSuiteStopHasBegun(); // false
 ```
 */
export function aSuiteStopHasBegun(): boolean {
  return stopState.begun;
}

/**
 Mark that a suite stop has begun, so main-flow host commands wait on it.

 @example
 ```ts
 beginTheSuiteStop();
 ```
 */
export function beginTheSuiteStop(): void {
  stopState.begun = true;
}

/**
 Wait on the suite stop, which ends only with the process, so a main-flow call never answers again.

 @example
 ```ts
 await waitPastTheSuiteStop();
 ```
 */
export async function waitPastTheSuiteStop(): Promise<never> {
  await once(
    stopState.signal
      .signal,
    'abort',
  );
  throw new Error('the suite stop ended without ending this process',);
}

//endregion The gate
