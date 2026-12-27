/**
 The state at which the SIGKILL step kills the app: after the first measured levels are in the facts file and while
 the rest are provably not yet written, or too late when the sweep already ended.

 @module
 */

/**
 What the kill step does next.
 */
export type KillState = 'kill' | 'too-late' | 'wait';

/**
 Decides the next action from the facts file and the sweep log.

 @param written - how many expected tracks have a measured level on disk

 @param total - how many expected tracks the library holds

 @param sweepEnded - whether the newest warming sweep has logged its end

 @returns `wait` before the first level, `kill` while some levels are written and others are not, and `too-late`
   when the sweep ended or all levels are already written

 @example
 ```ts
 killStateOf({ written: 10, total: 100, sweepEnded: false, }); // 'kill'
 ```
 */
export function killStateOf(
  {
    written,
    total,
    sweepEnded,
  }: {
    readonly sweepEnded: boolean;
    readonly total: number;
    readonly written: number;
  },
): KillState {
  if (sweepEnded || (written >= total))
    return 'too-late';
  if (written > 0)
    return 'kill';
  return 'wait';
}
