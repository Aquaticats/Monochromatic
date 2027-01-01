/**
 Reading the push runs a night's report needs, and keeping the waiting entries when the list cannot be read.

 @module
 */

import {
  listPushRuns,
  type PushCheckRun,
} from './daily-update-github-checks.ts';
import type { CheckEffects, } from './daily-update-package-check-types.ts';

/**
 Reads the push runs when a waiting entry or an open report needs them, keeping what was waiting when the list fails.

 @param checkEffects - the outside world of the report

 @param needed - whether a waiting entry or an open report needs the runs

 @param problems - where a listing failure is told to the owner

 @returns the runs and whether the listing was read

 @example
 ```ts
 const { runs, listed, } = await pushRunsForNight({ checkEffects, needed: false, problems: [], },);
 ```
 */
export async function pushRunsForNight({
  checkEffects,
  needed,
  problems,
}: {
  readonly checkEffects: CheckEffects;
  readonly needed: boolean;
  readonly problems: string[];
},): Promise<{
  readonly runs: readonly PushCheckRun[];
  readonly listed: boolean
}> {
  if (!needed)
    return {
      runs: [],
      listed: true,
    };
  try {
    return {
      runs: await listPushRuns({ checkEffects, },),
      listed: true,
    };
  }
  catch (error) {
    problems.push(`GitHub's push runs could not be listed, so their results are read by the next run: ${String(error,)}`,);
    return {
      runs: [],
      listed: false,
    };
  }
}
