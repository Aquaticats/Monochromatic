// Remembering child programs still running so a signal ends them before the suite goes.

import type {
  ChildProcess,
} from 'node:child_process';

//region The running child programs

/**
 Child programs this process started that are still running, so a signal ends them too.
 */
const runningChildren = new Set<ChildProcess>();

/**
 Remembers a child program so a signal ends it before the suite goes.

 @param child - the child program just started

 @example
 ```ts
 trackChildProgram(spawn('mvm', args));
 ```
 */
export function trackChildProgram(child: ChildProcess,): void {
  runningChildren.add(child,);
  child.once(
    'close',
    function ended() {
      runningChildren.delete(child,);
    },
  );
}

/**
 Ends every tracked child program with SIGKILL, for a signal or an archive that cannot come any more.

 @example
 ```ts
 killTrackedChildren();
 ```
 */
export function killTrackedChildren(): void {
  for (const child of runningChildren) {
    try {
      child.kill('SIGKILL',);
    }
    catch (error: unknown) {
      if (!(Error.isError(error,)))
        throw error;
    }
  }
  runningChildren.clear();
}

//endregion The running child programs
