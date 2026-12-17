/**
 The bounded waits of one Pi connection: waiting for Pi to go within a grace, and waiting for the copy of Pi's standard error
 to end.

 @module
 */

import { setTimeout as wait, } from 'node:timers/promises';

/**
 Waits for Pi to go, within a bound. The timer holds nothing open once Pi has gone.

 @param closed - the promise that settles once Pi is known to have gone

 @param grace - longest wait

 @returns whether Pi went in time

 @example
 ```ts
 const went = await wentWithin({ closed: Promise.withResolvers<'closed'>().promise, grace: 1000, },);
 ```
 */
export async function wentWithin({
  closed,
  grace,
}: {
  readonly closed: Promise<'closed'>;
  readonly grace: number;
},): Promise<boolean> {
  /**
   Which came first.
   */
  const outcome = await Promise.race([
    closed,
    wait(
      grace,
      'still-running' as const,
      { ref: false, },
    ),
  ],);
  return outcome === 'closed';
}

/**
 Waits for Pi's standard error copy to end, so a failure of it is reported while the run still has a feed to report it to.

 @param standardErrorKept - the copy of Pi's standard error, which settles when it ends

 @param grace - longest wait

 @param onProblem - where a copy still running past the bound is reported

 @param file - file the copy writes, named in the line about a copy still running

 @returns nothing once the copy ended or the bound was reported

 @example
 ```ts
 await settleStandardError({ standardErrorKept: Promise.resolve(), grace: 1000, onProblem: report, file: 'stderr.log', },);
 ```
 */
export async function settleStandardError({
  standardErrorKept,
  grace,
  onProblem,
  file,
}: {
  readonly standardErrorKept: Promise<void>;
  readonly grace: number;
  readonly onProblem: (problem: string,) => void;
  readonly file: string;
},): Promise<void> {
  /**
   Which came first: the copy's end, or the bound.
   */
  const outcome = await Promise.race([
    standardErrorKept,
    wait(
      grace,
      'still-copying' as const,
      { ref: false, },
    ),
  ],);
  if (outcome === 'still-copying') {
    onProblem(
      `Pi's standard error was still being copied ${String(grace,)} ms after the run ended, so the rest of it is not in ${file}.`,
    );
  }
}
