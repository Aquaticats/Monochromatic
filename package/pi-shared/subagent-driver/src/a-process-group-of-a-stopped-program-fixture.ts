/**
 What a test does to a program it stopped: it kills the program's whole process group, not only the program, and waits
 until the kernel has no process left in that group before the folder the program worked in is removed.

 A program such as the GitHub runs writer starts children of its own, and a stopped leader's child that is still alive goes
 on writing into the fixture folder, which makes removing that folder fail with `ENOTEMPTY`.

 @module
 */

import { setTimeout as wait, } from 'node:timers/promises';

/**
 How long the test waits for a killed process group to leave the process table, in milliseconds.

 It only ends a hang: the group is killed with a signal no process can ignore, and the wait ends as soon as the kernel
 reports the group gone.
 */
const PROCESS_GROUP_GONE_BOUND_MILLISECONDS = 60_000;

/**
 How long to wait between two looks at a process group, in milliseconds.
 */
const LOOK_AGAIN_MILLISECONDS = 10;

/**
 Kills one process group and ignores one that is already gone.

 @param pid - the group leader's process number, whose negative is the group's own

 @example
 ```ts
 killProcessGroup({ pid: 1234, });
 ```
 */
export function killProcessGroup({ pid, }: { readonly pid: number },): void {
  try {
    process.kill(
      -pid,
      'SIGKILL',
    );
  }
  catch (error) {
    if (!Error.isError(error,)) {
      throw error;
    }
    if ((!('code' in error)) || (error.code !== 'ESRCH')) {
      throw error;
    }
  }
}

/**
 Waits, bounded, for a process group no process is left in.

 @param pid - the group leader's process number, whose negative is the group's own

 @param within - how long the wait may take, which only ends a hang

 @throws Error when the named bound passed with the group still there

 @example
 ```ts
 await waitForProcessGroupGone({ pid: 1234, });
 ```
 */
export async function waitForProcessGroupGone({
  pid,
  within = PROCESS_GROUP_GONE_BOUND_MILLISECONDS,
}: {
  readonly pid: number;
  readonly within?: number;
},): Promise<void> {
  /**
   When this wait gives up.
   */
  const deadline = Date.now() + within;
  /* oxlint-disable eslint/no-await-in-loop -- the kernel ends a killed group on its own schedule, so this looks again after a pause. */
  for (;;) {
    try {
      process.kill(
        -pid,
        0,
      );
    }
    catch (error) {
      if (!Error.isError(error,)) {
        throw error;
      }
      if (('code' in error) && (error.code === 'ESRCH')) {
        return;
      }
      throw error;
    }
    if (Date.now() >= deadline) {
      throw new Error(`process group ${String(pid,)} was still there after ${String(within,)} ms`,);
    }
    await wait(
      LOOK_AGAIN_MILLISECONDS,
    );
  }
  /* oxlint-enable eslint/no-await-in-loop */
}

/**
 Kills a stopped program's whole process group and waits until it is gone.

 @param pid - the group leader's process number

 @example
 ```ts
 await endProcessGroupAndWait({ pid: 1234, });
 ```
 */
export async function endProcessGroupAndWait({ pid, }: { readonly pid: number },): Promise<void> {
  killProcessGroup({ pid, },);
  await waitForProcessGroupGone({ pid, },);
}
