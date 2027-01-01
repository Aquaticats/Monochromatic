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
 Child programs that end when the archive cannot come: the archive build and the guests' waits.
 */
const childrenEndingWithTheArchive = new Set<ChildProcess>();

/**
 Remembers a child program that ends when the archive cannot come.

 @param child - the archive build or guest wait just started

 @example
 ```ts
 trackChildThatEndsWithTheArchive(child);
 ```
 */
export function trackChildThatEndsWithTheArchive(child: ChildProcess,): void {
  childrenEndingWithTheArchive.add(child,);
  child.once(
    'close',
    function ended() {
      childrenEndingWithTheArchive.delete(child,);
    },
  );
}

/**
 Ends the archive build and the guests' waits when the archive cannot come, and no other child.

 @example
 ```ts
 killChildrenThatEndWithTheArchive();
 ```
 */
export function killChildrenThatEndWithTheArchive(): void {
  for (const child of childrenEndingWithTheArchive) {
    try {
      child.kill('SIGKILL',);
    }
    catch (error: unknown) {
      if (!(Error.isError(error,)))
        throw error;
    }
  }
  childrenEndingWithTheArchive.clear();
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
