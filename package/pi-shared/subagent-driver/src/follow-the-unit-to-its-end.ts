/**
 The step a launcher takes while its unit runs: it follows the unit's own process, waits for the unit to end within its bound, and
 says in one line what the launcher is doing as it ends.

 It stands in a file of its own because the launcher around it had outgrown the lines a file is allowed, and because this is the one
 place that knows which process the launcher ends: only the waiter, never the unit, which is the manager's.

 @module
 */

import { spawn, } from 'node:child_process';
import { env, } from 'node:process';
import { setTimeout as wait, } from 'node:timers/promises';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import { runCommandWithChildProcess, } from './run-command.ts';
import { unitNameOfGiven, } from './running-pi-units.ts';
import {
  launcherEndedLineOf,
  unitStateNow,
} from './the-line-a-launcher-ends-with.ts';
import {
  UNIT_WAIT_GRACE_SECONDS,
  waitForUnitToEnd,
} from './wait-for-a-unit-to-end.ts';

/**
 Waits between two looks at the unit's state, which is what keeps the launcher up while the run works.

 @param milliseconds - how long to wait

 @example
 ```ts
 await waitBetweenLooks(60_000);
 ```
 */
export async function waitBetweenLooks(milliseconds: number,): Promise<void> {
  await wait(milliseconds,);
}

/**
 What following one unit to its end answered.
 */
export type FollowedUnit = {
  /**
   The status the launcher ends with: the unit's own when its waiter ended in time, and a failure when the wait gave up.
   */
  readonly status: number;

  /**
   Whether the manager answered that the unit is not running, which is what a run's end is for its scratch folder.
   */
  readonly unitEnded: boolean;
};

/**
 Follows one unit to its end and prints the line that says the launcher is ending.

 @param unit - the unit's command and its words

 @param runName - the run's name, which names the unit

 @param wallSeconds - how long the run may last, which bounds the wait

 @param runFolder - the run's folder, which the line names

 @param worktree - the worktree the run works in, which the line names

 @returns the status to end with, and whether the unit had ended

 @example
 ```ts
 const followed = await followTheUnitToItsEnd({ unit, runName: 'a', wallSeconds: 600, runFolder: '/runs/a-1', worktree: '/repo/.claude/worktrees/pi-a' });
 ```
 */
export async function followTheUnitToItsEnd({
  unit,
  runName,
  wallSeconds,
  runFolder,
  worktree,
}: {
  readonly unit: {
    readonly command: string;
    readonly words: readonly string[]
  };
  readonly runName: string;
  readonly wallSeconds: number;
  readonly runFolder: string;
  readonly worktree: string;
},): Promise<FollowedUnit> {
  /**
   The process that follows the unit, which is ended here once the unit has ended rather than waiting on the manager's own signals.
   */
  const waiter = spawn(
    unit.command,
    [...unit.words,],
    {
      stdio: 'inherit',
      env,
    },
  );
  /**
   What ended the wait for the unit.
   */
  const waited = await waitForUnitToEnd({
    run: runCommandWithChildProcess,
    unitName: unitNameOfGiven({ name: runName, },),
    deadline: Date.now() + ((wallSeconds + UNIT_WAIT_GRACE_SECONDS) * MILLISECONDS_PER_SECOND),
    wait: waitBetweenLooks,
    now: Date.now,
    endWaiter: function endWaiter() {
      // Only the waiter is ended: the unit is the manager's, and it ends on its own terms or at its own RuntimeMaxSec.
      waiter.kill('SIGTERM',);
    },
    waiterIsGone: function waiterIsGone() {
      return (waiter.exitCode !== null) || (waiter.signalCode !== null);
    },
  },);
  /**
   The status this command answers with: the unit's own when its waiter ended in time, and a failure when the wait gave up.
   */
  const status = (waited.ended === 'the-unit-ended') ? (waiter.exitCode ?? 0) : 1;
  console.log(launcherEndedLineOf({
    runName,
    unitName: unitNameOfGiven({ name: runName, },),
    unitState: await unitStateNow({
      run: runCommandWithChildProcess,
      unitName: unitNameOfGiven({ name: runName, },),
    },),
    ended: waited.ended,
    status,
    runFolder,
    worktree,
  },),);
  return {
    status,
    unitEnded: waited.ended === 'the-unit-ended',
  };
}
