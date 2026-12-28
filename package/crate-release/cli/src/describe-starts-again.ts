/**
 Describes the failed jobs a wait started again when GitHub had no machine for them.

 @module
 */

/**
 Say what a wait had done before it left a run.

 @param runId - numeric identifier of the run

 @param startedAfter - attempts after which the failed jobs were started again

 @returns a sentence to add to the reason, or an empty text when nothing was started again

 @example
 ```ts
 describeStartsAgain({ runId: '77', startedAfter: [1] });
 ```
 */
export function describeStartsAgain({
  runId,
  startedAfter,
}: {
  readonly runId: string;
  readonly startedAfter: readonly number[];
}): string {
  /**
   How many times the failed jobs were started again.
   */
  const starts = startedAfter.length;
  return starts === 0
    ? ''
    : ` GitHub had no machine for some of its jobs, so this wait started the failed jobs again ${String(starts)} ${
      starts === 1 ? 'time' : 'times'
    }. Look with gh run view ${runId}, then run this command again.`;
}
