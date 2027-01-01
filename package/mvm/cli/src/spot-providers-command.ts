/**
 What `mvm spot-providers` prints: one line per provider whose spot machines
 were rented, with its verdict, end counts and naughty window, or one sentence
 when the log is empty.

 @module
 */

import { SPOT_PROVIDER_NAUGHTY_WINDOW_MS, } from './backend/run-report/spot-machine-log.ts';
import { spotProviderSummaries, } from './backend/run-report/spot-provider-summaries.ts';

/**
 Variable fixing the moment a test judges the log at, in milliseconds since 1970.
 */
const TEST_CLOCK_MS_ENV = 'MVM_TEST_CLOCK_MS';

/**
 Prints every provider the spot-machine log names.

 @example
 ```ts
 await printSpotProviders();
 ```
 */
export async function printSpotProviders(): Promise<void> {
  /**
   Value of the test clock variable, or nothing when unset or empty.
   */
  const clockMs = process.env[TEST_CLOCK_MS_ENV];
  /**
   Moment the summaries are judged at: the test's fixed moment when it named one, else now.
   */
  const at = ((clockMs === undefined) || (clockMs === ''))
    ? new Date()
    : new Date(Number(clockMs,),);
  /**
   One summary per provider named by a log line.
   */
  const summaries = await spotProviderSummaries({ at, },);
  if (summaries.length === 0) {
    console.log('no spot provider is in the spot-machine log yet',);
    return;
  }
  for (const summary of summaries) {
    /**
     When the last machine was taken away, and for a naughty provider when its window ends.
     */
    const lastTakenAway = (summary.lastTakenAwayAt === undefined)
      ? 'no machine taken away'
      : `last taken away ${summary.lastTakenAwayAt}${
        summary.naughty
          ? `, naughty until ${new Date(Date.parse(summary.lastTakenAwayAt,) + SPOT_PROVIDER_NAUGHTY_WINDOW_MS,).toISOString()}`
          : ''
      }`;
    console.log(
      `${summary.provider}: ${summary.naughty ? 'naughty' : 'good'}; last day ${String(summary.keptLastDay)} kept, ${String(summary.takenAwayLastDay)} taken away; all lines ${String(summary.keptTotal)} kept, ${String(summary.takenAwayTotal)} taken away; ${lastTakenAway}`,
    );
  }
}
